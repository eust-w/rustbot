//! Generated from `bot/knowledge/cooking_entries.py` by tools/py2rs.py.
//!
//! The cooking entries themselves, one list of them, kept out of cooking.py for size alone.
//!
//! The world refuses a file over 1 MB, and the list of how-to-cook questions was 411 KB of
//! cooking.py. Nothing about the questions changed when they moved: cooking.py copies this list
//! where it used to stand, so the entries are the same entries in the same order, in the one
//! cooking domain, with the same keys and the same replies. Every helper they use is imported from
//! cooking.py, which has already defined them by the time this module is imported.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 154;
const K: u32 = 17169;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 13184;
    pub const G_amends_to: u32 = 13185;
    pub const G_line_of: u32 = 13186;
    pub const G_KEEP_QUALITY_WORDS: u32 = 13187;
    pub const G_PAIRING_FOODS: u32 = 13188;
    pub const G_a_cooling_question_not_a_keeping_one: u32 = 13189;
    pub const G_soak_but_not_left_out: u32 = 13190;
    pub const G__not_how_to_keep_it_fresh: u32 = 13191;
    pub const G__not_just_a_hard_loaf: u32 = 13192;
    pub const G_DAY_WORDS: u32 = 13193;
    pub const G_JOB_GUARD: u32 = 13194;
    pub const G_PACK_DATE: u32 = 13195;
    pub const G_TOOTH_OUT: u32 = 13196;
    pub const G_entry: u32 = 13197;
    pub const G_not_the_flat_you_live_in: u32 = 13198;
    pub const G_not_a_present: u32 = 13199;
    pub const G_a_persons_temperature: u32 = 13200;
    pub const G__cooking_tables: u32 = 13201;
    pub const G_DECIDING: u32 = 13202;
    pub const G__line: u32 = 13203;
    pub const G_missing: u32 = 13204;
    pub const G_without: u32 = 13205;
    pub const G_BAKED_GOODS_WORDS: u32 = 13206;
    pub const G_CALORIE_ASKS: u32 = 13207;
    pub const G_COMING_APART: u32 = 13208;
    pub const G_COOK_VERBS: u32 = 13209;
    pub const G_COOK_WORDS: u32 = 13210;
    pub const G_DEFINITION_WORDS: u32 = 13211;
    pub const G_DIABETIC_PLATE: u32 = 13212;
    pub const G_FOOD_CALORIES: u32 = 13213;
    pub const G_FOOD_CALORIE_MEALS: u32 = 13214;
    pub const G_FOOD_NUTRIENTS: u32 = 13215;
    pub const G_FREEZER_KEEP: u32 = 13216;
    pub const G_FREEZE_FACTS: u32 = 13217;
    pub const G_GLUTEN_FACT_ASKS: u32 = 13218;
    pub const G_GLUTEN_FACT_FOODS: u32 = 13219;
    pub const G_GLUTEN_FREE_ASKS: u32 = 13220;
    pub const G_GLUTEN_FREE_DISHES: u32 = 13221;
    pub const G_KEEPING: u32 = 13222;
    pub const G_KEEP_ASK: u32 = 13223;
    pub const G_LEAFY: u32 = 13224;
    pub const G_LEAFY_AVOID: u32 = 13225;
    pub const G_MEATLESS_ROAST: u32 = 13226;
    pub const G_NOT_A_COOKING_LINE: u32 = 13227;
    pub const G_OPEN_ASK: u32 = 13228;
    pub const G_PET_LINE_WORDS: u32 = 13229;
    pub const G_PLAN_NAMES: u32 = 13230;
    pub const G_STAPLE_ASK: u32 = 13231;
    pub const G_STORAGE: u32 = 13232;
    pub const G_WANT_SOMETHING_ELSE: u32 = 13233;
    pub const G__BAKE_FAULT: u32 = 13234;
    pub const G__BAKE_THING: u32 = 13235;
    pub const G__CHEAP_AVOID: u32 = 13236;
    pub const G__EGG_DISH: u32 = 13237;
    pub const G__EGG_FAULT: u32 = 13238;
    pub const G__EGG_SAUCE: u32 = 13239;
    pub const G__FOOD: u32 = 13240;
    pub const G__A_TASTE: u32 = 13241;
    pub const G__FREEZE_AVOID: u32 = 13242;
    pub const G__GLUTEN_FREE_SKIP: u32 = 13243;
    pub const G__GRAIN_FOOD: u32 = 13244;
    pub const G__GRAIN_WORD: u32 = 13245;
    pub const G__MASH_NOT_THIS: u32 = 13246;
    pub const G__MEAL_ASK_AVOID: u32 = 13247;
    pub const G__NOT_MINE: u32 = 13248;
    pub const G__NO_MEAT: u32 = 13249;
    pub const G__NUTRIENT_ASK_WORDS: u32 = 13250;
    pub const G__NUTRIENT_WORDS: u32 = 13251;
    pub const G__OUT_ASK: u32 = 13252;
    pub const G__STAPLE_NAMES: u32 = 13253;
    pub const G__SWAP_ASK: u32 = 13254;
    pub const G__WET_FOOD: u32 = 13255;
    pub const G_asks_a_gluten_fact: u32 = 13256;
    pub const G__bake: u32 = 13257;
    pub const G__learn_to_cook: u32 = 13258;
    pub const G__not_a_portion_ask: u32 = 13259;
    pub const G__BAKE_FAULT_FAMILIES: u32 = 13260;
    pub const G__BAKE_FOLLOW_SHAPES: u32 = 13261;
    pub const G__BAKE_KEEP_SHAPES: u32 = 13262;
    pub const G__BAKE_KEEPING: u32 = 13263;
    pub const G__BAKED_GOODS: u32 = 13264;
    pub const G__CAKE_NAMES: u32 = 13265;
    pub const G__NO_CAKE_RISE: u32 = 13266;
    pub const G__NO_LOAF_RISE: u32 = 13267;
    pub const G__NO_SPREAD_RISE: u32 = 13268;
    pub const G__bake_follow: u32 = 13269;
    pub const G__bake_keep: u32 = 13270;
    pub const G__gummy: u32 = 13271;
    pub const G__a_soft_fruit_is_still_a_cooking_question: u32 = 13272;
    pub const G__bake_always: u32 = 13273;
    pub const G__bake_burning: u32 = 13274;
    pub const G__bake_fault: u32 = 13275;
    pub const G__bake_fruit: u32 = 13276;
    pub const G__baked_keep: u32 = 13277;
    pub const G__body: u32 = 13278;
    pub const G__bread: u32 = 13279;
    pub const G__bread_rise_answer: u32 = 13280;
    pub const G__breakfast_ideas: u32 = 13281;
    pub const G__burnt_dish: u32 = 13282;
    pub const G__burnt_pan: u32 = 13283;
    pub const G__cake_fault: u32 = 13284;
    pub const G__calories: u32 = 13285;
    pub const G__cauliflower_rice: u32 = 13286;
    pub const G__chicken_time: u32 = 13287;
    pub const G__chocolate: u32 = 13288;
    pub const G__coffee_fault: u32 = 13289;
    pub const G__container_keep: u32 = 13290;
    pub const G__cook_word: u32 = 13291;
    pub const G__cookies: u32 = 13292;
    pub const G__dip_fault: u32 = 13293;
    pub const G__dough: u32 = 13294;
    pub const G__dry: u32 = 13295;
    pub const G__egg_fault: u32 = 13296;
    pub const G__eggs: u32 = 13297;
    pub const G__falls_apart: u32 = 13298;
    pub const G__flat: u32 = 13299;
    pub const G__free_of_gluten_fact: u32 = 13300;
    pub const G__freeze_food: u32 = 13301;
    pub const G__gluten_free: u32 = 13302;
    pub const G__grainy: u32 = 13303;
    pub const G__MINCE_GRAIN_DISH: u32 = 13304;
    pub const G__MINCE_GRAIN_WORD: u32 = 13305;
    pub const G__mince_grainy: u32 = 13306;
    pub const G__crowd: u32 = 13307;
    pub const G__greasy: u32 = 13308;
    pub const G__herbs_keep: u32 = 13309;
    pub const G__honey_age: u32 = 13310;
    pub const G__kids_veg: u32 = 13311;
    pub const G__bans_of: u32 = 13312;
    pub const G__legs: u32 = 13313;
    pub const G__lentils: u32 = 13314;
    pub const G__lumpy: u32 = 13315;
    pub const G__lunch_ideas: u32 = 13316;
    pub const G_avoids_for_the_one_talked_about: u32 = 13317;
    pub const G__meal_ideas: u32 = 13318;
    pub const G__meal_plan: u32 = 13319;
    pub const G__meat_defrost: u32 = 13320;
    pub const G__mince: u32 = 13321;
    pub const G__non_stick_pan: u32 = 13322;
    pub const G__nut_free: u32 = 13323;
    pub const G__nutrients: u32 = 13324;
    pub const G__oil_smoking: u32 = 13325;
    pub const G__pancake_batch: u32 = 13326;
    pub const G__pancakes: u32 = 13327;
    pub const G__pasta_cook: u32 = 13328;
    pub const G__pastry_fault: u32 = 13329;
    pub const G__popcorn_keep: u32 = 13330;
    pub const G__popcorn_make: u32 = 13331;
    pub const G__protein: u32 = 13332;
    pub const G__pudding_ideas: u32 = 13333;
    pub const G__pulses: u32 = 13334;
    pub const G__rest_the_meat: u32 = 13335;
    pub const G__rice_time: u32 = 13336;
    pub const G__roast_joint: u32 = 13337;
    pub const G__roast_shopping: u32 = 13338;
    pub const G__salty: u32 = 13339;
    pub const G__scramble: u32 = 13340;
    pub const G__sides: u32 = 13341;
    pub const G__jacket: u32 = 13342;
    pub const G__jam_make: u32 = 13343;
    pub const G__mushroom_wash: u32 = 13344;
    pub const G__poach_fish: u32 = 13345;
    pub const G__soggy_lunch: u32 = 13346;
    pub const G__soup: u32 = 13347;
    pub const G__split: u32 = 13348;
    pub const G__staple: u32 = 13349;
    pub const G__tea_reply: u32 = 13350;
    pub const G__stuck_jar: u32 = 13351;
    pub const G__sugar_work: u32 = 13352;
    pub const G__sweet_potato: u32 = 13353;
    pub const G__tenders_are_a_piece: u32 = 13354;
    pub const G__tenders_method: u32 = 13355;
    pub const G__thighs: u32 = 13356;
    pub const G__time_budget: u32 = 13357;
    pub const G__tin_answer: u32 = 13358;
    pub const G__tough: u32 = 13359;
    pub const G__turkey: u32 = 13360;
    pub const G__turkey_cut: u32 = 13361;
    pub const G__undercooked: u32 = 13362;
    pub const G__vegan_bake: u32 = 13363;
    pub const G__watery: u32 = 13364;
    pub const G__EXTRA_BASICS: u32 = 13365;
    pub const G__EXTRA_GUARDS: u32 = 13366;
    pub const G__RICE_WAS_COOKED: u32 = 13367;
    pub const G__COOKED_RICE_KEEPS: u32 = 13368;
    pub const G__the_rice_was_cooked: u32 = 13369;
    pub const G__TAKEN_PERSON: u32 = 13370;
    pub const G__TAKING_SOMEBODY: u32 = 13371;
    pub const G__not_a_trip: u32 = 13372;
    pub const G__DAY_BEFORE: u32 = 13373;
    pub const G__ON_A_FLIGHT: u32 = 13374;
    pub const G__OTHER_PEOPLE_AT_LUNCH: u32 = 13375;
    pub const G__PACKED_LUNCH_NOUNS: u32 = 13376;
    pub const G__one_persons_lunch: u32 = 13377;
    pub const G__FREEZE_WORDS_NOT_IN_FACTS: u32 = 13378;
    pub const G__FREEZE_KEEPS_ITS_KEEPING: u32 = 13379;
    pub const G__FREEZE_FOOD_WORDS: u32 = 13380;
    pub const G__FREEZE_POINTING_WORDS: u32 = 13381;
    pub const G__FREEZE_ASKS: u32 = 13382;
    pub const G__AGE_WORDS: u32 = 13383;
    pub const G__open_wine: u32 = 13384;
    pub const G__SHORTAGE_ASK: u32 = 13385;
    pub const G__STAPLE_METHOD_AVOID: u32 = 13386;
    pub const G__porridge: u32 = 13387;
    pub const G_STOCK_BROWN: u32 = 13388;
    pub const G_STOCK_FISH: u32 = 13389;
    pub const G_STOCK_VEG: u32 = 13390;
    pub const G_STOCK_METHODS: u32 = 13391;
    pub const G_STOCK_KEEP: u32 = 13392;
    pub const G_STOCK_CUBES: u32 = 13393;
    pub const G_STOCK_CUBE_KEEP: u32 = 13394;
    pub const G_STOCK_SKIM: u32 = 13395;
    pub const G_STOCK_SLOW: u32 = 13396;
    pub const G_STOCK_FLAVOUR: u32 = 13397;
    pub const G_STOCK_HEALTH: u32 = 13398;
    pub const G_STOCK_AMOUNT: u32 = 13399;
    pub const G_STOCK_AVOID: u32 = 13400;
    pub const G__stock_answer: u32 = 13401;
    pub const G__SMOKE_THINGS: u32 = 13402;
    pub const G__SMOKE_REPLIES: u32 = 13403;
    pub const G__SMOKING_WORDS: u32 = 13404;
    pub const G__SMOKING_PHRASES: u32 = 13405;
    pub const G__asks_about_a_smoker: u32 = 13406;
    pub const G__smoke_food: u32 = 13407;
    pub const G_SHORT_OF_THE_HOUSE: u32 = 13408;
    pub const G__not_short_of: u32 = 13409;
    pub const G__make_it: u32 = 13410;
    pub const G__CHEESE_TROUBLE_WORDS: u32 = 13411;
    pub const G__CHEESE_KIND_KEEP: u32 = 13412;
    pub const G__the_kind_of_cheese_named: u32 = 13413;
    pub const G__not_a_serving_frame: u32 = 13414;
    pub const G__cheese_keep: u32 = 13415;
    pub const G_MAKE_IT_THICK: u32 = 13416;
    pub const G__OATS_HEALTH: u32 = 13417;
    pub const G__overnight_oats: u32 = 13418;
    pub const G__OVERNIGHT_OATS_RECIPE: u32 = 13419;
    pub const G_NO_SUGAR: u32 = 13420;
    pub const G_TEA_MILK_ORDER: u32 = 13421;
    pub const G_TEA_MILK_KIND: u32 = 13422;
    pub const G_TEA_MILK_AMOUNT: u32 = 13423;
    pub const G_TEA_MILK_PLANT: u32 = 13424;
    pub const G_TEA_MILK_AMOUNT_ASKS: u32 = 13425;
    pub const G_TEA_MILK_KIND_ASKS: u32 = 13426;
    pub const G_TEA_MILK_PLANT_SAID: u32 = 13427;
    pub const G_TEA_MILK_ASK: u32 = 13428;
    pub const G__TEA_MILK_DISH: u32 = 13429;
    pub const G__TEA_MILK_PAN: u32 = 13430;
    pub const G__TEA_MILK_BREW: u32 = 13431;
    pub const G__a_thread_of_a_pan: u32 = 13432;
    pub const G_MILK_FOR_COFFEE_KIND: u32 = 13433;
    pub const G_MILK_FOR_COFFEE_AMOUNT: u32 = 13434;
    pub const G_MILK_FOR_COFFEE_SPLIT: u32 = 13435;
    pub const G__the_milk_for_a_coffee: u32 = 13436;
    pub const G__tea_milk_reply: u32 = 13437;
    pub const G_SWAP_NOT_A_MEAL: u32 = 13438;
    pub const G__A_SUPPLY_VERB: u32 = 13439;
    pub const G__A_ITS_OWN_FAULT: u32 = 13440;
    pub const G__A_WITHOUT_SUBJECT: u32 = 13441;
    pub const G__an_outcome: u32 = 13442;
    pub const G__a_swap_and_not_a_step: u32 = 13443;
    pub const G__swap: u32 = 13444;
    pub const G__said_to_be_missing: u32 = 13445;
    pub const G__leaves_out: u32 = 13446;
    pub const G_BREAD_KEEP: u32 = 13447;
    pub const G_BREAD_LIFE: u32 = 13448;
    pub const G_BREAD_DATED: u32 = 13449;
    pub const G__A_SEASON_OF_A_SHOW: u32 = 13450;
    pub const G__not_a_season_of_a_show: u32 = 13451;
    pub const G__bread_kept: u32 = 13452;
    pub const G_NO_SANDWICH: u32 = 13453;
    pub const G__NO_SANDWICH_KID_ITEMS: u32 = 13454;
    pub const G__NO_SANDWICH_ADULT_ITEMS: u32 = 13455;
    pub const G__a_lunchbox_without: u32 = 13456;
    pub const G_CHILD_NAMES: u32 = 13457;
    pub const G_CHILDS_LUNCH_WORDS: u32 = 13458;
    pub const G__lunch_is_for_a_child: u32 = 13459;
    pub const G__said_no_sandwich: u32 = 13460;
    pub const G__lunch_ideas_after_a_no: u32 = 13461;
    pub const G__no_sandwich_lunch: u32 = 13462;
    pub const G__coffee_late: u32 = 13463;
    pub const G_NOT_A_KEEPING_ASK: u32 = 13464;
    pub const G__COOKING_CLOCK: u32 = 13465;
    pub const G__A_KEPT_THING: u32 = 13466;
    pub const G__MAKE_IT_ASK: u32 = 13467;
    pub const G__not_a_make_it_ask: u32 = 13468;
    pub const G__not_a_cooking_time: u32 = 13469;
    pub const G_KEEPING_WORDS: u32 = 13470;
    pub const G_STORE_ASKS: u32 = 13471;
    pub const G__BREAST_MILK: u32 = 13472;
    pub const G__milk_keep: u32 = 13473;
    pub const G__BAKE_KEEPING_SHAPED: u32 = 13474;
    pub const G__DRINK_NAMES: u32 = 13475;
    pub const G__ASK_WORDS: u32 = 13476;
    pub const G__DOSE_WORDS: u32 = 13477;
    pub const G__COOKING_WORDS: u32 = 13478;
    pub const G_not_a_cup_of_tea: u32 = 13479;
    pub const G__SNACK_OPTIONS: u32 = 13480;
    pub const G__SNACK_FAMILY_OF: u32 = 13481;
    pub const G__tag: u32 = 13482;
    pub const G__named: u32 = 13483;
    pub const G__word: u32 = 13484;
    pub const G__a_snack: u32 = 13485;
    pub const G__not_the_flat_you_live_in_bake: u32 = 13486;
    pub const G__COFFEE_LEADS: u32 = 13487;
    pub const G__THE_MILK_ONLY: u32 = 13488;
    pub const G__a_coffee: u32 = 13489;
    pub const G__COFFEE_MILK_TAIL: u32 = 13490;
    pub const G__THE_FROTH_CARD: u32 = 13491;
    pub const G__tins_keep: u32 = 13492;
    pub const G__tomato_sauce: u32 = 13493;
    pub const G_freeze_cooked_answer: u32 = 13494;
    pub const G_FREEZE_DISH_TIMES: u32 = 13495;
    pub const G_FREEZE_COOKED_STEP: u32 = 13496;
    pub const G__freeze_cooked: u32 = 13497;
    pub const G__HOT_SAID: u32 = 13498;
    pub const G__a_hot_thing_is_being_set_down: u32 = 13499;
    pub const G__BATTER: u32 = 13500;
    pub const G__BATTER_IN_A_TIN: u32 = 13501;
    pub const G__BATTER_IN_AN_IRON: u32 = 13502;
    pub const G__LOAF: u32 = 13503;
    pub const G__out_of_the_tin: u32 = 13504;
    pub const G__a_batter_that_sticks: u32 = 13505;
    pub const G__STUCK_TO_A_PAN: u32 = 13506;
    pub const G__FROZEN_SAID: u32 = 13507;
    pub const G__a_frozen_pizza: u32 = 13508;
    pub const G_SLICE_METHOD: u32 = 13509;
    pub const G_SLICE_THICK: u32 = 13510;
    pub const G_SLICE_WARM: u32 = 13511;
    pub const G_STALE_FAST: u32 = 13512;
    pub const G__A_PORTION_OF_SLICES: u32 = 13513;
    pub const G__STICKING_A_CUT: u32 = 13514;
    pub const G__bread_sliced: u32 = 13515;
    pub const G__no_named_food: u32 = 13516;
    pub const G__PORRIDGE_SALT: u32 = 13517;
    pub const G__PORRIDGE_BLAND: u32 = 13518;
    pub const G__porridge_fault: u32 = 13519;
    pub const G__HOT_PAN_TAKES: u32 = 13520;
    pub const G__HOT_PAN_REFUSES: u32 = 13521;
    pub const G__HOT_PAN_CAN: u32 = 13522;
    pub const G__HOT_PAN_NOT: u32 = 13523;
    pub const G__HOT_PAN_TIP: u32 = 13524;
    pub const G__a_hot_pan_surface: u32 = 13525;
    pub const G__the_hot_pan_place: u32 = 13526;
    pub const G_something_to_bake_in_the_oven: u32 = 13527;
    pub const G__ROAST_BURNT: u32 = 13528;
    pub const G__ROAST_STUCK: u32 = 13529;
    pub const G__ROAST_HARD: u32 = 13530;
    pub const G__JOINT_WORDS: u32 = 13531;
    pub const G__A_JOINT_TIMING: u32 = 13532;
    pub const G__A_FAT_WORD: u32 = 13533;
    pub const G__not_the_joint_timing: u32 = 13534;
    pub const G__roast_potatoes: u32 = 13535;
    pub const G_ENTRIES: u32 = 13536;
    pub const G_KEEP_HOW: u32 = 13537;
    pub const G_KEEP_QUALITIES: u32 = 13538;
    pub const G__KEEP_FOOD: u32 = 13539;
    pub const G__KEEP_MEAT: u32 = 13540;
    pub const G__KEEP_GRAIN_WORDS: u32 = 13541;
    pub const G__KEEP_STACK_WORDS: u32 = 13542;
    pub const G__KEEP_FLATBREAD_WORDS: u32 = 13543;
    pub const G__KEEP_POUR_WORDS: u32 = 13544;
    pub const G__KEEP_COVERED_WORDS: u32 = 13545;
    pub const G__KEEP_CRISP_HELD_WORDS: u32 = 13546;
    pub const G__KEEP_STICK_WORDS: u32 = 13547;
    pub const G__KEEP_HOT_WORDS: u32 = 13548;
    pub const G__KEEP_SOFT_WORDS: u32 = 13549;
    pub const G__KEEP_BOILED: u32 = 13550;
    pub const G__keep_how: u32 = 13551;
    pub const G_COLD_CUP_NAMES: u32 = 13552;
    pub const G_COLD_CUP_ASKS: u32 = 13553;
    pub const G__RICE_PUDDING_SLOW: u32 = 13554;
    pub const G__RICE_PUDDING_MICROWAVE: u32 = 13555;
    pub const G__RICE_PUDDING_PRESSURE: u32 = 13556;
    pub const G__rice_pudding_pot: u32 = 13557;
    pub const G__VEGETARIAN_FOODS: u32 = 13558;
    pub const G__VEG_SHAPE: u32 = 13559;
    pub const G__names: u32 = 13560;
    pub const G__verdict: u32 = 13561;
    pub const G_NO_APPLIANCE: u32 = 13562;
    pub const G__no_appliance: u32 = 13563;
    pub const G__SMOKED_FISH: u32 = 13564;
    pub const G__SMOKED_FISH_REPLY: u32 = 13565;
    pub const G_SMOKED_SALMON_ALREADY: u32 = 13566;
    pub const G__smoked_fish_reply: u32 = 13567;
    pub const G__smoked_fish: u32 = 13568;
}


pub fn _the_rice_was_cooked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o4 = rt::get(&{ let o6 = v_understood.clone(); if rt::truthy(&o6) { o6 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o4) { o4 } else { { let o1 = rt::get(&{ let o3 = v_understood.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__RICE_WAS_COOKED), "search", &[v_said.clone()], &[])?)));
}
static SIG__the_rice_was_cooked: rt::Sig = rt::Sig { name: "_the_rice_was_cooked", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is taking somebody somewhere, which is a day out and not a buffet.
pub fn _not_a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&{ let o8 = rt::get(&v_understood, rt::k(K + 3 /* norm_text */))?; if rt::truthy(&o8) { o8 } else { { let o7 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o7) { o7 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    return Ok(V::Bool(rt::is_none(&rt::method(&rt::g(n::G__TAKING_SOMEBODY), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_trip: rt::Sig = rt::Sig { name: "_not_a_trip", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is one person's lunch rather than a meal for other people.
///
/// A line that names a packed lunch or a lunchbox keeps the row whoever it is for: the
/// person words are about who eats it, not about whether it leaves the house, and
/// "packed lunch ideas for the family" is a lunchbox question before it is a table.
pub fn _one_persons_lunch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_lines = V::Undef;
    let mut v_said = V::Undef;
    let mut v_table = V::Undef;
    if !rt::truthy(&v_understood) {
        return Ok(V::Bool(false));
    }
    v_lines = V::list({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(rt::k(K + 4))? {
    let v_field = x10;
    l9.push(rt::lower(&rt::str(&{ let o11 = rt::get(&v_understood, &v_field)?; if rt::truthy(&o11) { o11 } else { rt::k(K + 0 /*  */).clone() } }))?);
    }
l9 });
    if !rt::truthy(&rt::b(B::any, &[v_lines.clone()], &[])?) {
        v_lines = V::list(vec![rt::lower(&rt::join(rt::k(K + 5 /*   */), { let mut l12: Vec<V> = Vec::new();
        for x13 in rt::iter(&{ let o14 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o14) { o14 } else { rt::k(K + 6).clone() } })? {
        let v_word = x13;
        l12.push(rt::str(&v_word));
        }
l12 })?)?]);
    }
    'l16: for x15 in rt::iter(&v_lines)? {
        v_said = x15;
        if { let mut r17 = false;
        'g17: for x18 in rt::iter(&rt::g(n::G__PACKED_LUNCH_NOUNS))? {
        let v_noun = x18;
        if rt::contains(&v_said, &v_noun)? { r17 = true; break 'g17; }
        }
r17 } {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::g(n::G__OTHER_PEOPLE_AT_LUNCH), "search", &[v_said.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
        v_table = crate::knowledge::cooking::_crowd(&[v_said.clone()])?;
        if (rt::ge(&v_table, &V::Int(6))? || (rt::ge(&v_table, &V::Int(3))? && rt::contains(&v_said, rt::k(K + 8 /* of us */))?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__one_persons_lunch: rt::Sig = rt::Sig { name: "_one_persons_lunch", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The three bottles people open: a cork, a screw cap, and a sparkling one.
///
/// A screw cap has no cork to turn, and a sparkling bottle is opened the other way round, so the
/// opening sentence is picked from the line: one card that leads with a corkscrew is wrong for two
/// of the three.
pub fn _open_wine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 5 /*   */), &{ let o19 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o19) { o19 } else { rt::k(K + 0 /*  */).clone() } })?, rt::k(K + 5 /*   */))?;
    if { let mut r20 = false;
    'g20: for x21 in rt::iter(rt::k(K + 9))? {
    let v_word = x21;
    if rt::contains(&v_line, &v_word)? { r20 = true; break 'g20; }
    }
r20 } {
        return Ok(rt::k(K + 10).clone());
    }
    if { let mut r22 = false;
    'g22: for x23 in rt::iter(rt::k(K + 11))? {
    let v_word = x23;
    if rt::contains(&v_line, &v_word)? { r22 = true; break 'g22; }
    }
r22 } {
        return Ok(rt::k(K + 12).clone());
    }
    return Ok(rt::k(K + 13).clone());
}
static SIG__open_wine: rt::Sig = rt::Sig { name: "_open_wine", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _porridge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o25 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o25) { o25 } else { { let o24 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o24) { o24 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if (rt::contains(&v_said, rt::k(K + 14 /* microwave */))? || rt::contains(&v_said, rt::k(K + 15 /* microwaving */))? || rt::contains(&rt::split(&v_said)?, rt::k(K + 16 /* micro */))?) {
        return Ok(rt::k(K + 17).clone());
    }
    return Ok(rt::k(K + 18).clone());
}
static SIG__porridge: rt::Sig = rt::Sig { name: "_porridge", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The stock pot this line is about: the kind of bone from the line, the ask from the line.
pub fn _stock_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_says = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_time_reply = V::Undef;
    let mut v_method = V::Undef;
    let mut v_cubes = V::Undef;
    let mut v_keeps = V::Undef;
    v_said = V::list({ let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&{ let o28 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } })? {
    let v_word = x27;
    l26.push(rt::lower(&rt::str(&v_word))?);
    }
l26 });
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_line = rt::rem(rt::k(K + 19 /*  %s  */), &rt::method(rt::k(K + 5 /*   */), "join", &[v_said.clone()], &[])?)?;
    v_says = { static SIG: rt::Sig = rt::Sig { name: "says", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_line = v_line.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool({ let mut r29 = false;
    'g29: for x30 in rt::iter(&v_words)? {
    let v_word = x30;
    if rt::contains(&v_line, &rt::rem(rt::k(K + 19 /*  %s  */), &v_word)?)? { r29 = true; break 'g29; }
    }
r29 }));
}) };
    if rt::truthy(&rt::call(&v_says.clone(), &{ let mut i31: Vec<V> = Vec::new();
i31.extend(rt::collect(&rt::g(n::G_STOCK_VEG))?); i31 }, &[])?) {
        v_kind = rt::k(K + 20 /* veg */).clone();
    } else {
        if rt::truthy(&rt::call(&v_says.clone(), &{ let mut i32: Vec<V> = Vec::new();
i32.extend(rt::collect(&rt::g(n::G_STOCK_FISH))?); i32 }, &[])?) {
            v_kind = rt::k(K + 21 /* fish */).clone();
        } else {
            if rt::truthy(&rt::call(&v_says.clone(), &{ let mut i33: Vec<V> = Vec::new();
i33.extend(rt::collect(&rt::g(n::G_STOCK_BROWN))?); i33 }, &[])?) {
                v_kind = rt::k(K + 22 /* brown */).clone();
            } else {
                v_kind = rt::k(K + 23 /* chicken */).clone();
            }
        }
    }
    let w34 = rt::index(&rt::g(n::G_STOCK_METHODS), &v_kind)?;
    let u34 = rt::unpack(&w34, 2)?;
    v_time_reply = u34[0].clone();
    v_method = u34[1].clone();
    v_cubes = rt::call(&v_says.clone(), &[rt::k(K + 24 /* cube */).clone(), rt::k(K + 25 /* cubes */).clone(), rt::k(K + 26 /* granule */).clone(), rt::k(K + 27 /* granules */).clone(), rt::k(K + 28 /* bouillon */).clone()], &[])?;
    v_keeps = rt::call(&v_says.clone(), &[rt::k(K + 29 /* keep */).clone(), rt::k(K + 30 /* keeps */).clone(), rt::k(K + 31 /* keeping */).clone(), rt::k(K + 32 /* keep it */).clone(), rt::k(K + 33 /* store */).clone(), rt::k(K + 34 /* storing */).clone(), rt::k(K + 35 /* last */).clone(), rt::k(K + 36 /* lasts */).clone(), rt::k(K + 37 /* freeze */).clone(), rt::k(K + 38 /* freezes */).clone(), rt::k(K + 39 /* freezing */).clone(), rt::k(K + 40 /* frozen */).clone(), rt::k(K + 41 /* freezer */).clone(), rt::k(K + 42 /* fridge */).clone(), rt::k(K + 43 /* use by */).clone(), rt::k(K + 44 /* go off */).clone(), rt::k(K + 45 /* gone off */).clone(), rt::k(K + 46 /* out of date */).clone(), rt::k(K + 47 /* expire */).clone(), rt::k(K + 48 /* expired */).clone(), rt::k(K + 49 /* best before */).clone()], &[])?;
    if (rt::truthy(&v_cubes) && rt::truthy(&v_keeps)) {
        return Ok(rt::g(n::G_STOCK_CUBE_KEEP));
    }
    if rt::truthy(&v_cubes) {
        return Ok(rt::g(n::G_STOCK_CUBES));
    }
    if rt::truthy(&v_keeps) {
        return Ok(rt::g(n::G_STOCK_KEEP));
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 50 /* slow cooker */).clone(), rt::k(K + 51 /* crockpot */).clone(), rt::k(K + 52 /* crock pot */).clone(), rt::k(K + 53 /* pressure cooker */).clone(), rt::k(K + 54 /* slow */).clone()], &[])?) {
        return Ok(rt::g(n::G_STOCK_SLOW));
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 55 /* skim */).clone(), rt::k(K + 56 /* skimming */).clone(), rt::k(K + 57 /* scum */).clone(), rt::k(K + 58 /* foam */).clone(), rt::k(K + 59 /* froth */).clone()], &[])?) {
        return Ok(rt::g(n::G_STOCK_SKIM));
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 60 /* healthy */).clone(), rt::k(K + 61 /* healthier */).clone(), rt::k(K + 62 /* good for */).clone(), rt::k(K + 63 /* benefit */).clone(), rt::k(K + 64 /* benefits */).clone(), rt::k(K + 65 /* collagen */).clone(), rt::k(K + 66 /* nutritious */).clone(), rt::k(K + 67 /* nutrition */).clone()], &[])?) {
        return Ok(rt::g(n::G_STOCK_HEALTH));
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 68 /* flavour */).clone(), rt::k(K + 69 /* flavor */).clone(), rt::k(K + 70 /* taste */).clone(), rt::k(K + 71 /* tastes */).clone(), rt::k(K + 72 /* bland */).clone(), rt::k(K + 73 /* better */).clone(), rt::k(K + 74 /* stronger */).clone(), rt::k(K + 75 /* strong */).clone(), rt::k(K + 76 /* rich */).clone(), rt::k(K + 77 /* richer */).clone()], &[])?) {
        return Ok(rt::g(n::G_STOCK_FLAVOUR));
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 78 /* how much */).clone(), rt::k(K + 79 /* how many */).clone()], &[])?) {
        return Ok(rt::g(n::G_STOCK_AMOUNT));
    }
    if rt::truthy(&rt::call(&v_says.clone(), &[rt::k(K + 80 /* how long */).clone(), rt::k(K + 81 /* long */).clone(), rt::k(K + 82 /* hours */).clone(), rt::k(K + 83 /* hour */).clone(), rt::k(K + 84 /* minutes */).clone(), rt::k(K + 85 /* minute */).clone(), rt::k(K + 86 /* time */).clone(), rt::k(K + 87 /* simmer */).clone(), rt::k(K + 88 /* simmering */).clone(), rt::k(K + 89 /* boil */).clone(), rt::k(K + 90 /* boiling */).clone(), rt::k(K + 91 /* cook */).clone(), rt::k(K + 92 /* cooking */).clone()], &[])?) {
        return Ok(v_time_reply.clone());
    }
    return Ok(v_method.clone());
}
static SIG__stock_answer: rt::Sig = rt::Sig { name: "_stock_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A guard: a food that is already smoked is a recipe, not a question about a smoker.
pub fn _asks_about_a_smoker(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o35 = rt::get(&{ let o37 = v_reading.clone(); if rt::truthy(&o37) { o37 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o35) { o35 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?;
    if !rt::contains(&v_words, rt::k(K + 94 /* smoked */))? {
        return Ok(V::Bool(true));
    }
    if rt::meets(&v_words, &V::set({ let mut t38 = rt::Set::default();
    for x39 in rt::iter(&rt::g(n::G__SMOKING_WORDS))? {
    let v_word = x39;
    if !!rt::eq_str(&v_word, "smoked") { continue; }
    let y38 = v_word.clone();
    rt::set_put(&mut t38, y38)?;
    }
t38 }))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::g(n::G__SMOKING_PHRASES))? {
    let v_phrase = x41;
    if rt::contains(&v_said, &v_phrase)? { r40 = true; break 'g40; }
    }
r40 }));
}
static SIG__asks_about_a_smoker: rt::Sig = rt::Sig { name: "_asks_about_a_smoker", params: &["reading"], positional: 1, vararg: false, kwarg: false };

pub fn _smoke_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    v_words = V::set({ let mut t42 = rt::Set::default();
    for x43 in rt::iter(&{ let o44 = rt::get(&v_reading, rt::k(K + 7 /* words */))?; if rt::truthy(&o44) { o44 } else { rt::k(K + 6).clone() } })? {
    let v_word = x43;
    let y42 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t42, y42)?;
    }
t42 });
    'l46: for x45 in rt::iter(&rt::g(n::G__SMOKE_THINGS))? {
        v_name = x45;
        if rt::contains(&v_words, &v_name)? {
            if rt::contains(rt::k(K + 95), &v_name)? {
                v_name = rt::k(K + 96 /* ribs */).clone();
            } else {
                if rt::contains(rt::k(K + 97), &v_name)? {
                    v_name = if rt::contains(&v_words, rt::k(K + 98 /* rib */))? { rt::k(K + 96 /* ribs */).clone() } else { rt::k(K + 99 /* default */).clone() };
                } else {
                    if rt::contains(rt::k(K + 100), &v_name)? {
                        v_name = rt::k(K + 23 /* chicken */).clone();
                    } else {
                        if rt::contains(rt::k(K + 101), &v_name)? {
                            v_name = rt::k(K + 102 /* salmon */).clone();
                        } else {
                            if rt::contains(rt::k(K + 103), &v_name)? {
                                v_name = rt::k(K + 99 /* default */).clone();
                            }
                        }
                    }
                }
            }
            return Ok(rt::index(&rt::g(n::G__SMOKE_REPLIES), &v_name)?);
        }
    }
    return Ok(rt::index(&rt::g(n::G__SMOKE_REPLIES), rt::k(K + 99 /* default */))?);
}
static SIG__smoke_food: rt::Sig = rt::Sig { name: "_smoke_food", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// A guard: stand the row down when the line says the house has none of these.
///
/// A guard rather than an `avoid` word, because the shortage and the food have to sit together
/// in the line: `out of` in an avoid list stands the row down for "peas out of the bag", and
/// `no` for "no need to thaw them first", which are both about cooking them.
pub fn _not_short_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_foods = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_guard = V::Undef;
    v_pattern = rt::b(B::re_compile, &[rt::rem(&rt::getattr(&rt::g(n::G_SHORT_OF_THE_HOUSE), "pattern")?, &rt::method(rt::k(K + 104 /* | */), "join", &[v_foods.clone()], &[])?)?], &[])?;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_pattern = v_pattern.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o47 = rt::get(&{ let o49 = v_understood.clone(); if rt::truthy(&o49) { o49 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o47) { o47 } else { rt::k(K + 0 /*  */).clone() } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&v_pattern, "search", &[v_said.clone()], &[])?)));
}) };
    return Ok(v_guard.clone());
}
static SIG__not_short_of: rt::Sig = rt::Sig { name: "_not_short_of", params: &[], positional: 0, vararg: true, kwarg: false };

pub fn _make_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_nouns = a[0].clone();
    let mut v_props = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_prop = V::Undef;
    v_out = V::list(vec![]);
    'l51: for x50 in rt::iter(&v_nouns)? {
        v_noun = x50;
        'l53: for x52 in rt::iter(&v_props)? {
            v_prop = x52;
            let _ = rt::method(&v_out, "extend", &[V::tuple(vec![rt::add(&rt::add(&rt::add(rt::k(K + 105 /* make  */), &v_noun)?, rt::k(K + 5 /*   */))?, &v_prop)?, rt::add(&rt::add(&rt::add(rt::k(K + 106 /* make my  */), &v_noun)?, rt::k(K + 5 /*   */))?, &v_prop)?])], &[])?;
        }
    }
    return Ok(rt::b(B::tuple, &[v_out.clone()], &[])?);
}
static SIG__make_it: rt::Sig = rt::Sig { name: "_make_it", params: &["nouns", "props"], positional: 2, vararg: false, kwarg: false };

/// Which kind of cheese the line names, or "" when it names none.
pub fn _the_kind_of_cheese_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_kind = V::Undef;
    let mut v_names = V::Undef;
    let _ = rt::import_from(crate::knowledge::keeping::ID, "BLUE_CHEESES")?;
    let _ = rt::import_from(crate::knowledge::keeping::ID, "CHEESE_NAMES")?;
    let _ = rt::import_from(crate::knowledge::keeping::ID, "SOFT_CHEESES")?;
    'l55: for x54 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 107 /* blue */).clone(), rt::g(crate::knowledge::keeping::n::G_BLUE_CHEESES)]), V::tuple(vec![rt::k(K + 108 /* soft */).clone(), rt::g(crate::knowledge::keeping::n::G_SOFT_CHEESES)])]))? {
        let w56 = x54;
        let u56 = rt::unpack(&w56, 2)?;
        v_kind = u56[0].clone();
        v_names = u56[1].clone();
        if { let mut r57 = false;
        'g57: for x58 in rt::iter(&v_names)? {
        let v_name = x58;
        if rt::contains(&v_said, &rt::rem(rt::k(K + 109 /*  %s */), &v_name)?)? { r57 = true; break 'g57; }
        }
r57 } {
            return Ok(v_kind.clone());
        }
    }
    if { let mut r59 = false;
    'g59: for x60 in rt::iter(&rt::g(crate::knowledge::keeping::n::G_CHEESE_NAMES))? {
    let v_name = x60;
    if rt::contains(&v_said, &rt::rem(rt::k(K + 109 /*  %s */), &v_name)?)? { r59 = true; break 'g59; }
    }
r59 } {
        return Ok(rt::k(K + 110 /* hard */).clone());
    }
    return Ok(rt::k(K + 0 /*  */).clone());
}
static SIG__the_kind_of_cheese_named: rt::Sig = rt::Sig { name: "_the_kind_of_cheese_named", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks what to put beside something.
///
/// "what pairs best with blue cheese" is a dinner: the cheese row keeps the word "blue" for the
/// veins going wrong, and it took the ask. A serving frame is a question about a plate, not about
/// the wedge in the fridge, so the row stands down and the pairing rule answers.
pub fn _not_a_serving_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    v_text = rt::lower(&rt::str(&{ let o64 = rt::get(&{ let o66 = v_reading.clone(); if rt::truthy(&o66) { o66 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o64) { o64 } else { { let o61 = rt::get(&{ let o63 = v_reading.clone(); if rt::truthy(&o63) { o63 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o61) { o61 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    return Ok(V::Bool(!rt::truthy(&crate::knowledge::dishes::asks_for_a_side_of_a_food(&[v_text.clone()])?)));
}
static SIG__not_a_serving_frame: rt::Sig = rt::Sig { name: "_not_a_serving_frame", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The mould verdict when the line is about the wedge going wrong, storage when it is not.
pub fn _cheese_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    v_said = rt::rem(rt::k(K + 19 /*  %s  */), &rt::lower(&rt::str(&{ let o67 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 0 /*  */).clone() } }))?)?;
    if { let mut r68 = false;
    'g68: for x69 in rt::iter(&rt::g(n::G__CHEESE_TROUBLE_WORDS))? {
    let v_word = x69;
    if (rt::contains(&v_said, &rt::rem(rt::k(K + 19 /*  %s  */), &v_word)?)? || rt::truthy(&rt::method(&rt::strip(&v_said)?, "startswith", &[v_word.clone()], &[])?)) { r68 = true; break 'g68; }
    }
r68 } {
        return Ok(rt::k(K + 111).clone());
    }
    v_kind = self::_the_kind_of_cheese_named(&[v_said.clone()])?;
    if rt::truthy(&v_kind) {
        return Ok(rt::index(&rt::g(n::G__CHEESE_KIND_KEEP), &v_kind)?);
    }
    return Ok(rt::k(K + 112).clone());
}
static SIG__cheese_keep: rt::Sig = rt::Sig { name: "_cheese_keep", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The recipe, or the health answer when the health is what was asked.
///
/// "are overnight oats healthy" is not a question about how to make them, and a reply that
/// starts with the ratio answers the wrong one. Same row, because it is the same breakfast.
pub fn _overnight_oats(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o70 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o70) { o70 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if { let mut r71 = false;
    'g71: for x72 in rt::iter(&rt::g(n::G__OATS_HEALTH))? {
    let v_word = x72;
    if rt::contains(&v_said, &v_word)? { r71 = true; break 'g71; }
    }
r71 } {
        return Ok(rt::k(K + 113).clone());
    }
    return Ok(rt::g(n::G__OVERNIGHT_OATS_RECIPE));
}
static SIG__overnight_oats: rt::Sig = rt::Sig { name: "_overnight_oats", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the turns just before this one were about a dish, not about a brew.
pub fn _a_thread_of_a_pan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_low = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_words = V::list(vec![]);
    'l75: for x73 in rt::iter(&rt::slice(&{ let o74 = rt::get(&v_memory, rt::k(K + 114 /* topics */))?; if rt::truthy(&o74) { o74 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x73;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l75;
        }
        let _ = rt::method(&v_words, "extend", &[{ let o76 = rt::get(&v_turn, rt::k(K + 7 /* words */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 6).clone() } }], &[])?;
        let _ = rt::method(&v_words, "extend", &[rt::split(&rt::str(&{ let o77 = rt::get(&v_turn, rt::k(K + 1 /* text */))?; if rt::truthy(&o77) { o77 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    }
    v_plan = rt::get(&{ let o79 = rt::get(&v_memory, rt::k(K + 115 /* user */))?; if rt::truthy(&o79) { o79 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 116 /* plan */))?;
    if rt::isa(&v_plan, &[B::str]) {
        let _ = rt::method(&v_words, "extend", &[rt::split(&v_plan)?], &[])?;
    }
    v_low = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::join(rt::k(K + 5 /*   */), { let mut l80: Vec<V> = Vec::new();
    for x81 in rt::iter(&v_words)? {
    let v_word = x81;
    l80.push(rt::lower(&rt::str(&v_word))?);
    }
l80 })?)?, rt::k(K + 5 /*   */))?;
    return Ok(V::Bool({ let mut r82 = false;
    'g82: for x83 in rt::iter(&rt::g(n::G__TEA_MILK_PAN))? {
    let v_dish = x83;
    if rt::contains(&v_low, &{ let mut s84 = String::new(); s84.push_str(" "); rt::push_str(&mut s84, &v_dish); s84.push_str(" "); V::from(s84) })? { r82 = true; break 'g82; }
    }
r82 }));
}
static SIG__a_thread_of_a_pan: rt::Sig = rt::Sig { name: "_a_thread_of_a_pan", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The kind of milk for a coffee, how much of it, or why it splits - whichever was asked.
pub fn _the_milk_for_a_coffee(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&{ let o85 = rt::get(&{ let o87 = v_understood.clone(); if rt::truthy(&o87) { o87 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o85) { o85 } else { rt::k(K + 0 /*  */).clone() } })?)?, rt::k(K + 5 /*   */))?;
    if { let mut r88 = false;
    'g88: for x89 in rt::iter(rt::k(K + 117))? {
    let v_said = x89;
    if rt::contains(&v_text, &v_said)? { r88 = true; break 'g88; }
    }
r88 } {
        return Ok(rt::g(n::G_MILK_FOR_COFFEE_SPLIT));
    }
    if { let mut r90 = false;
    'g90: for x91 in rt::iter(rt::k(K + 118))? {
    let v_said = x91;
    if rt::contains(&v_text, &v_said)? { r90 = true; break 'g90; }
    }
r90 } {
        return Ok(rt::g(n::G_MILK_FOR_COFFEE_AMOUNT));
    }
    return Ok(rt::g(n::G_MILK_FOR_COFFEE_KIND));
}
static SIG__the_milk_for_a_coffee: rt::Sig = rt::Sig { name: "_the_milk_for_a_coffee", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The amount, the kind, the order or the plant milk, whichever the line asked about.
///
/// One answer, not the whole page: the first half the line asked about leads, and only a
/// second question in the same line ("what milk and how much") gets a second paragraph.
pub fn _tea_milk_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_plant = V::Undef;
    v_text = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&{ let o92 = rt::get(&{ let o94 = v_understood.clone(); if rt::truthy(&o94) { o94 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 0 /*  */).clone() } })?)?, rt::k(K + 5 /*   */))?;
    if (!{ let mut r95 = false;
    'g95: for x96 in rt::iter(&rt::g(n::G__TEA_MILK_BREW))? {
    let v_word = x96;
    if rt::contains(&v_text, &{ let mut s97 = String::new(); s97.push_str(" "); rt::push_str(&mut s97, &v_word); s97.push_str(" "); V::from(s97) })? { r95 = true; break 'g95; }
    }
r95 } && rt::truthy(&self::_a_thread_of_a_pan(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    v_amount = V::Bool({ let mut r98 = false;
    'g98: for x99 in rt::iter(&rt::g(n::G_TEA_MILK_AMOUNT_ASKS))? {
    let v_ask = x99;
    if rt::contains(&v_text, &v_ask)? { r98 = true; break 'g98; }
    }
r98 });
    v_kind = V::Bool({ let mut r100 = false;
    'g100: for x101 in rt::iter(&rt::g(n::G_TEA_MILK_KIND_ASKS))? {
    let v_ask = x101;
    if rt::contains(&v_text, &v_ask)? { r100 = true; break 'g100; }
    }
r100 });
    v_plant = V::Bool({ let mut r102 = false;
    'g102: for x103 in rt::iter(&rt::g(n::G_TEA_MILK_PLANT_SAID))? {
    let v_said = x103;
    if rt::contains(&v_text, &{ let mut s104 = String::new(); s104.push_str(" "); rt::push_str(&mut s104, &v_said); s104.push_str(" "); V::from(s104) })? { r102 = true; break 'g102; }
    }
r102 });
    if rt::truthy(&v_amount) {
        return Ok(rt::add(&rt::add(&rt::g(n::G_TEA_MILK_AMOUNT), rt::k(K + 5 /*   */))?, &if rt::truthy(&v_plant) { rt::g(n::G_TEA_MILK_PLANT) } else { rt::g(n::G_TEA_MILK_KIND) })?);
    }
    if rt::truthy(&v_kind) {
        return Ok(rt::add(&rt::g(n::G_TEA_MILK_KIND), &if rt::truthy(&v_plant) { rt::add(rt::k(K + 5 /*   */), &rt::g(n::G_TEA_MILK_PLANT))? } else { rt::k(K + 0 /*  */).clone() })?);
    }
    if rt::truthy(&v_plant) {
        return Ok(rt::g(n::G_TEA_MILK_PLANT));
    }
    return Ok(rt::g(n::G_TEA_MILK_ORDER));
}
static SIG__tea_milk_reply: rt::Sig = rt::Sig { name: "_tea_milk_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True for a word that names what must not happen: "breaking", "going", "splitting".
pub fn _an_outcome(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::contains(&rt::g(n::G__A_ITS_OWN_FAULT), &v_word)? {
        return Ok(V::Bool(false));
    }
    return Ok({ let o105 = rt::method(&v_word, "endswith", &[rt::k(K + 119 /* ing */).clone()], &[])?; if !rt::truthy(&o105) { o105 } else { V::Bool(!rt::contains(&rt::g(n::G__A_SUPPLY_VERB), &v_word)?) } });
}
static SIG__an_outcome: rt::Sig = rt::Sig { name: "_an_outcome", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// False when the line's only "without" describes an outcome, so the swap is not asked.
pub fn _a_swap_and_not_a_step(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    v_clean = rt::str(&{ let o106 = rt::get(&{ let o108 = v_understood.clone(); if rt::truthy(&o108) { o108 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o106) { o106 } else { rt::k(K + 0 /*  */).clone() } });
    v_words = rt::split(&rt::b(B::re_sub, &[rt::k(K + 120 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 5 /*   */).clone(), rt::lower(&v_clean)?], &[])?)?;
    v_seen = V::Bool(false);
    'l110: for x109 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w111 = x109;
        let u111 = rt::unpack(&w111, 2)?;
        v_index = u111[0].clone();
        v_word = u111[1].clone();
        if !rt::eq_str(&v_word, "without") {
            continue 'l110;
        }
        v_seen = V::Bool(true);
        v_after = rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(4))?, &V::None)?;
        if !rt::truthy(&v_after) {
            continue 'l110;
        }
        if rt::contains(&rt::g(n::G__A_WITHOUT_SUBJECT), &rt::index(&v_after, &V::Int(0))?)? {
            if { let mut r112 = false;
            'g112: for x113 in rt::iter(&rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?)? {
            let v_word = x113;
            if rt::truthy(&self::_an_outcome(&[v_word.clone()])?) { r112 = true; break 'g112; }
            }
r112 } {
                continue 'l110;
            }
            return Ok(V::Bool(true));
        }
        if rt::truthy(&self::_an_outcome(&[rt::index(&v_after, &V::Int(0))?])?) {
            continue 'l110;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&v_seen)));
}
static SIG__a_swap_and_not_a_step: rt::Sig = rt::Sig { name: "_a_swap_and_not_a_step", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A swap entry that keeps out of the meals and out of the steps.
///
/// The stand-in card is about an ingredient inside a bake or a sauce, so a line that asks what
/// to have for a meal is answered by the meal ideas instead, whatever the ingredient word in it,
/// and a line that says what must not happen ("without breaking the yolk") is a cooking step and
/// not a shortage. A couple of these carry their own `avoid` as well, and all of it has to hold;
/// a guard of their own is combined with this one rather than replaced.
pub fn _swap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry_id = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_rest = a[3].clone();
    let mut v_avoid = V::Undef;
    let mut v_guard = V::Undef;
    v_avoid = rt::b(B::tuple, &[{ let o114 = rt::method(&v_rest, "pop", &[rt::k(K + 122 /* avoid */).clone(), rt::k(K + 6).clone()], &[])?; if rt::truthy(&o114) { o114 } else { rt::k(K + 6).clone() } }], &[])?;
    v_guard = rt::method(&v_rest, "pop", &[rt::k(K + 123 /* guard */).clone(), V::None], &[])?;
    if !rt::is_none(&v_guard) {
        let w116 = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_guard = v_guard.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_understood = a[0].clone();
        Ok({ let o115 = self::_a_swap_and_not_a_step(&[v_understood.clone()])?; if !rt::truthy(&o115) { o115 } else { rt::call(&v_guard.clone(), &[v_understood.clone()], &[])? } })
}) };
        rt::set_index(&v_rest, rt::k(K + 123 /* guard */), w116)?;
    } else {
        let w117 = rt::g(n::G__a_swap_and_not_a_step);
        rt::set_index(&v_rest, rt::k(K + 123 /* guard */), w117)?;
    }
    return Ok(rt::call(&rt::g(n::G_entry), &[v_entry_id.clone(), v_key.clone(), v_reply.clone()], &{ let mut w118: Vec<(&'static str, V)> = Vec::new(); w118.push(("avoid", rt::add(&rt::g(n::G_SWAP_NOT_A_MEAL), &v_avoid)?)); w118.extend(rt::keywords(&v_rest)?); w118 })?);
}
static SIG__swap: rt::Sig = rt::Sig { name: "_swap", params: &["entry_id", "key", "reply"], positional: 3, vararg: false, kwarg: true };

/// The words the line says are not there: the three after "without".
pub fn _said_to_be_missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_missing = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::split(&rt::b(B::re_sub, &[rt::k(K + 120 /* [^a-z0-9' ]+ */).clone(), rt::k(K + 5 /*   */).clone(), rt::lower(&rt::str(&{ let o119 = v_clean.clone(); if rt::truthy(&o119) { o119 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?)?;
    v_missing = rt::b(B::set, &[], &[])?;
    'l121: for x120 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w122 = x120;
        let u122 = rt::unpack(&w122, 2)?;
        v_index = u122[0].clone();
        v_word = u122[1].clone();
        if rt::eq_str(&v_word, "without") {
            let _ = rt::method(&v_missing, "update", &[rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(4))?, &V::None)?], &[])?;
        }
    }
    return Ok(v_missing.clone());
}
static SIG__said_to_be_missing: rt::Sig = rt::Sig { name: "_said_to_be_missing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A dish card stands down when the line says an ingredient it needs is not there.
///
/// Only the ingredients the card's own method would reach for are named, so a line about a
/// missing tin, oven or hour still gets the method: "how do i make a cake without a tin" is a
/// cake question, and "how do i make a cake without using eggs" is a substitution one.
pub fn _leaves_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ingredients = a[0].clone();
    let mut v_stems = V::Undef;
    let mut v_one = V::Undef;
    let mut v_guard = V::Undef;
    v_stems = rt::b(B::set, &[], &[])?;
    'l124: for x123 in rt::iter(&v_ingredients)? {
        v_one = x123;
        let _ = rt::method(&v_stems, "add", &[v_one.clone()], &[])?;
        let _ = rt::method(&v_stems, "add", &[if rt::truthy(&rt::method(&v_one, "endswith", &[rt::k(K + 124 /* s */).clone()], &[])?) { rt::slice(&v_one, &V::None, &V::Int(-1), &V::None)? } else { rt::add(&v_one, rt::k(K + 124 /* s */))? }], &[])?;
    }
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_stems = v_stems.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_said_to_be_missing(&[rt::get(&{ let o126 = v_understood.clone(); if rt::truthy(&o126) { o126 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?])?;
    return Ok(V::Bool(!{ let mut r127 = false;
    'g127: for x128 in rt::iter(&v_said)? {
    let v_word = x128;
    if rt::contains(&v_stems, &v_word)? { r127 = true; break 'g127; }
    }
r127 }));
}) };
    return Ok(v_guard.clone());
}
static SIG__leaves_out: rt::Sig = rt::Sig { name: "_leaves_out", params: &[], positional: 0, vararg: true, kwarg: false };

/// True unless "season" here is episodes, a league or a gym: then a pan is not the answer.
pub fn _not_a_season_of_a_show(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::join(rt::k(K + 5 /*   */), { let mut l129: Vec<V> = Vec::new();
    for x130 in rt::iter(rt::k(K + 125))? {
    let v_key = x130;
    l129.push(rt::str(&{ let o131 = rt::get(&{ let o133 = v_understood.clone(); if rt::truthy(&o133) { o133 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o131) { o131 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l129 })?)?)?, rt::k(K + 5 /*   */))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_SEASON_OF_A_SHOW), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_a_season_of_a_show: rt::Sig = rt::Sig { name: "_not_a_season_of_a_show", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The verdict for "is it ok to eat bread past the date", the paper bag for the rest.
pub fn _bread_kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 5 /*   */), { let mut l134: Vec<V> = Vec::new();
    for x135 in rt::iter(rt::k(K + 125))? {
    let v_key = x135;
    l134.push(rt::str(&{ let o136 = rt::get(&{ let o138 = v_understood.clone(); if rt::truthy(&o138) { o138 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o136) { o136 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l134 })?)?;
    if ({ let mut r139 = false;
    'g139: for x140 in rt::iter(&rt::g(n::G_PACK_DATE))? {
    let v_word = x140;
    if rt::contains(&v_said, &v_word)? { r139 = true; break 'g139; }
    }
r139 } || rt::contains(&v_said, rt::k(K + 126 /* the date */))?) {
        return Ok(rt::g(n::G_BREAD_DATED));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 127).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_BREAD_LIFE));
    }
    return Ok(rt::g(n::G_BREAD_KEEP));
}
static SIG__bread_kept: rt::Sig = rt::Sig { name: "_bread_kept", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The options that name nothing the chat has ruled out, in the order they were written.
///
/// Whatever survives is kept, however few of them there are. Reading the raw list again when
/// fewer than two were left dropped every ban exactly when the bans bit hardest: a child
/// allergic to dairy, egg, gluten and sesame was offered "cheese cubes and a boiled egg". A
/// list with nothing left comes back empty, and the caller says the list is short rather than
/// reading the banned food out.
pub fn _a_lunchbox_without(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_items = a[0].clone();
    let mut v_banned = a[1].clone();
    return Ok(V::list({ let mut l141: Vec<V> = Vec::new();
    for x142 in rt::iter(&v_items)? {
    let u143 = rt::unpack(&x142, 2)?;
    let v_food = u143[0].clone();
    let v_words = u143[1].clone();
    if !!rt::meets(&rt::b(B::set, &[rt::split(&v_words)?], &[])?, &v_banned)? { continue; }
    l141.push(v_food.clone());
    }
l141 }));
}
static SIG__a_lunchbox_without: rt::Sig = rt::Sig { name: "_a_lunchbox_without", params: &["items", "banned"], positional: 2, vararg: false, kwarg: false };

/// Whether the lunch in hand is a child's, from the line and from the person the chat is on.
pub fn _lunch_is_for_a_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_person = V::Undef;
    let mut v_who = V::Undef;
    let mut v_people = V::Undef;
    let mut v_one = V::Undef;
    v_whole = rt::b(B::set, &[rt::split(&rt::str(&{ let o144 = v_said.clone(); if rt::truthy(&o144) { o144 } else { rt::k(K + 0 /*  */).clone() } }))?], &[])?;
    if rt::meets(&v_whole, &rt::g(n::G_CHILD_NAMES))? {
        return Ok(V::Bool(true));
    }
    if { let mut r145 = false;
    'g145: for x146 in rt::iter(&rt::g(n::G_CHILDS_LUNCH_WORDS))? {
    let v_phrase = x146;
    if rt::contains(&v_said, &v_phrase)? { r145 = true; break 'g145; }
    }
r145 } {
        return Ok(V::Bool(true));
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_person = rt::get(&v_memory, rt::k(K + 128 /* person */))?;
    v_who = if rt::isa(&v_person, &[B::dict]) { rt::lower(&rt::strip(&rt::str(&{ let o147 = rt::get(&{ let o149 = v_person.clone(); if rt::truthy(&o149) { o149 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 129 /* who */))?; if rt::truthy(&o147) { o147 } else { rt::k(K + 0 /*  */).clone() } }))?)? } else { rt::k(K + 0 /*  */).clone() };
    if rt::contains(&rt::g(n::G_CHILD_NAMES), &v_who)? {
        return Ok(V::Bool(true));
    }
    v_people = if rt::isa(&rt::get(&v_memory, rt::k(K + 115 /* user */))?, &[B::dict]) { rt::get(&{ let o151 = rt::get(&v_memory, rt::k(K + 115 /* user */))?; if rt::truthy(&o151) { o151 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 130 /* people */))? } else { rt::k(K + 6).clone() };
    'l154: for x152 in rt::iter(&{ let o153 = v_people.clone(); if rt::truthy(&o153) { o153 } else { rt::k(K + 6).clone() } })? {
        v_one = x152;
        if rt::contains(&rt::g(n::G_CHILD_NAMES), &rt::lower(&rt::strip(&rt::str(&v_one))?)?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__lunch_is_for_a_child: rt::Sig = rt::Sig { name: "_lunch_is_for_a_child", params: &["memory", "said"], positional: 2, vararg: false, kwarg: false };

/// The chat has already turned a sandwich down, so the lunch after it is the same lunch.
///
/// "he wont eat sandwiches" then "what can i put in his lunchbox" got the sandwich sentence back,
/// which is the one thing the chat had ruled out. Only the last few turns are read: a person who
/// said it ten turns ago and has asked about something else since is not still on it.
pub fn _said_no_sandwich(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_turns = rt::get(&v_memory, rt::k(K + 131 /* turns */))?;
    'l157: for x155 in rt::iter(&rt::slice(&rt::b(B::list, &[{ let o156 = v_turns.clone(); if rt::truthy(&o156) { o156 } else { V::list(vec![]) } }], &[])?, &V::Int(-4), &V::None, &V::None)?)? {
        v_turn = x155;
        v_line = rt::lower(&rt::str(&if rt::isa(&v_turn, &[B::dict]) { rt::get(&{ let o159 = v_turn.clone(); if rt::truthy(&o159) { o159 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 115 /* user */))? } else { rt::k(K + 0 /*  */).clone() }))?;
        if { let mut r160 = false;
        'g160: for x161 in rt::iter(&rt::g(n::G_NO_SANDWICH))? {
        let v_phrase = x161;
        if rt::contains(&v_line, &v_phrase)? { r160 = true; break 'g160; }
        }
r160 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_no_sandwich: rt::Sig = rt::Sig { name: "_said_no_sandwich", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The packed lunch, unless the chat has already turned a sandwich down.
///
/// The no-sandwich card is keyed on the line ("what can i put in a lunchbox that isnt
/// sandwiches"), so the lunch asked for two turns later - "what can i put in his lunchbox" - was
/// answered with the sandwich sentence the chat had just ruled out. A fact said earlier outlives
/// the line it was said on, so the card reads the chat too.
pub fn _lunch_ideas_after_a_no(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_offers_one = V::Undef;
    v_reply = crate::knowledge::cooking::_lunch_ideas(&[v_memory.clone(), v_understood.clone()])?;
    v_offers_one = V::Bool((rt::contains(&rt::lower(&v_reply)?, rt::k(K + 133 /* sandwich */))? && !rt::contains(&rt::lower(&v_reply)?, rt::k(K + 132 /* not a sandwich */))?));
    if (rt::truthy(&v_offers_one) && rt::truthy(&self::_said_no_sandwich(&[v_memory.clone()])?)) {
        return Ok(self::_no_sandwich_lunch(&[v_memory.clone(), v_understood.clone()])?);
    }
    return Ok(v_reply.clone());
}
static SIG__lunch_ideas_after_a_no: rt::Sig = rt::Sig { name: "_lunch_ideas_after_a_no", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A packed lunch that is not a sandwich, said as what to put in it.
pub fn _no_sandwich_lunch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kid = V::Undef;
    let mut v_user = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_said_allergy = V::Undef;
    let mut v_word = V::Undef;
    let mut v_tag = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_who = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_how_many = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 5 /*   */), { let mut l162: Vec<V> = Vec::new();
    for x163 in rt::iter(&{ let o164 = rt::get(&{ let o166 = v_understood.clone(); if rt::truthy(&o166) { o166 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* words */))?; if rt::truthy(&o164) { o164 } else { rt::k(K + 6).clone() } })? {
    let v_word = x163;
    l162.push(rt::str(&v_word));
    }
l162 })?)?;
    v_kid = { let o169 = self::_lunch_is_for_a_child(&[v_memory.clone(), v_said.clone()])?; if rt::truthy(&o169) { o169 } else { V::Bool({ let mut r167 = false;
    'g167: for x168 in rt::iter(rt::k(K + 134))? {
    let v_word = x168;
    if rt::contains(&v_said, &v_word)? { r167 = true; break 'g167; }
    }
r167 }) } };
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o171 = v_memory.clone(); if rt::truthy(&o171) { o171 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 115 /* user */))? } else { V::None };
    v_banned = rt::bit_or(&rt::b(B::set, &[crate::knowledge::cooking::_bans_of(&[v_user.clone()])?], &[])?, &rt::b(B::set, &[crate::knowledge::cooking::avoids_for_the_one_talked_about(&[v_memory.clone()])?], &[])?)?;
    if rt::truthy(&v_banned) {
        'l176: for x172 in rt::iter(&{ let o173 = rt::get(&{ let o175 = v_user.clone(); if rt::truthy(&o175) { o175 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 135 /* allergies */))?; if rt::truthy(&o173) { o173 } else { rt::k(K + 6).clone() } })? {
            v_said_allergy = x172;
            'l178: for x177 in rt::iter(&rt::split(&rt::method(&rt::lower(&rt::str(&v_said_allergy))?, "replace", &[rt::k(K + 136 /* , */).clone(), rt::k(K + 5 /*   */).clone()], &[])?)?)? {
                v_word = x177;
                v_tag = rt::get(&rt::g(n::G__SNACK_FAMILY_OF), &v_word)?;
                if rt::truthy(&v_tag) {
                    let _ = rt::method(&v_banned, "add", &[v_tag.clone()], &[])?;
                }
            }
        }
        v_kept = self::_a_lunchbox_without(&[if rt::truthy(&v_kid) { rt::g(n::G__NO_SANDWICH_KID_ITEMS) } else { rt::g(n::G__NO_SANDWICH_ADULT_ITEMS) }, v_banned.clone()])?;
        if !rt::truthy(&v_kept) {
            v_who = if rt::truthy(&v_kid) { rt::k(K + 137 /* he */).clone() } else { rt::k(K + 138 /* you */).clone() };
            return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 139), &v_who)?, rt::k(K + 140))?, &if rt::truthy(&v_kid) { rt::k(K + 141).clone() } else { rt::k(K + 0 /*  */).clone() })?);
        }
        v_listed = if rt::gt(&V::int(rt::len(&v_kept)?), &V::Int(1))? { rt::add(&rt::add(&rt::method(rt::k(K + 142 /* ,  */), "join", &[rt::slice(&v_kept, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 143 /*  and  */))?, &rt::index(&v_kept, &V::Int(-1))?)? } else { rt::index(&v_kept, &V::Int(0))? };
        v_how_many = if rt::ge(&V::int(rt::len(&v_kept)?), &V::Int(3))? { rt::k(K + 144 /* any three of those and a drink is a lunch */).clone() } else { if rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(2)) { rt::k(K + 145 /* both of those and a drink is a lunch */).clone() } else { rt::k(K + 146 /* that and a drink is a lunch */).clone() } };
        if rt::truthy(&v_kid) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 147 /* For a lunchbox with no sandwich:  */), &v_listed)?, rt::k(K + 148 /*  -  */))?, &v_how_many)?, rt::k(K + 149))?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 150 /* For a packed lunch with no sandwich:  */), &v_listed)?, rt::k(K + 151 /*  travel */))?, &if rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(1)) { rt::k(K + 124 /* s */).clone() } else { rt::k(K + 0 /*  */).clone() })?, rt::k(K + 152 /*  well.  */))?, &rt::method(&v_how_many, "capitalize", &[], &[])?)?, rt::k(K + 153))?);
    }
    if rt::truthy(&v_kid) {
        return Ok(rt::k(K + 154).clone());
    }
    return Ok(rt::k(K + 155).clone());
}
static SIG__no_sandwich_lunch: rt::Sig = rt::Sig { name: "_no_sandwich_lunch", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The late cup gets its answer first; the jitters get the explanation.
///
/// "Should i have a coffee this late" and "is it too late for coffee" ask for a decision, and
/// main's answer - which opens with how caffeine peaks and clears - left the person to work it
/// out. "Coffee makes me anxious" is the other question the same row answers, and being told the
/// hour to stop by is no answer to it, so the two shapes are phrased separately.
pub fn _coffee_late(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_late = V::Undef;
    v_clean = rt::lower(&{ let o179 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o179) { o179 } else { rt::k(K + 0 /*  */).clone() } })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 156).clone(), v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 157).clone());
    }
    v_late = rt::k(K + 158).clone();
    if { let mut r180 = false;
    'g180: for x181 in rt::iter(&v_late)? {
    let v_word = x181;
    if rt::contains(&v_clean, &v_word)? { r180 = true; break 'g180; }
    }
r180 } {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 159).clone(), v_clean.clone()], &[])?) {
            return Ok(rt::k(K + 160).clone());
        }
        return Ok(rt::k(K + 161).clone());
    }
    return Ok(rt::k(K + 162).clone());
}
static SIG__coffee_late: rt::Sig = rt::Sig { name: "_coffee_late", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True unless the line asks what to make or do with the food rather than how it keeps.
pub fn _not_a_make_it_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o182 = rt::get(&{ let o184 = v_understood.clone(); if rt::truthy(&o184) { o184 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o182) { o182 } else { rt::k(K + 0 /*  */).clone() } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__MAKE_IT_ASK), "search", &[v_text.clone()], &[])?)));
}
static SIG__not_a_make_it_ask: rt::Sig = rt::Sig { name: "_not_a_make_it_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks how long a dish takes, saying nothing about how it is kept.
///
/// "how long does quinoa take" was answered with "That keeps 3 to 4 days in the fridge once it is
/// cooked", which is the wrong clock: the pan is on the hob (#7032's class rows, whose avoid list
/// catches "how long does couscous take to cook" by the word "cook" and not the shorter ask).
/// A line that says how the food is kept - "keep", "last", "in the fridge", "still good", "go
/// off" - keeps the keeping answer whatever else it says.
pub fn _not_a_cooking_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_joined = V::Undef;
    if !rt::truthy(&self::_not_a_make_it_ask(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l185: Vec<V> = Vec::new();
    for x186 in rt::iter(&{ let o187 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o187) { o187 } else { rt::k(K + 6).clone() } })? {
    let v_word = x186;
    l185.push(rt::lower(&rt::str(&v_word))?);
    }
l185 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_joined = rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G__COOKING_CLOCK), "search", &[v_joined.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_KEPT_THING), "search", &[v_joined.clone()], &[])?)));
}
static SIG__not_a_cooking_time: rt::Sig = rt::Sig { name: "_not_a_cooking_time", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A store question leads with the keeping; a gone-off milk question leads with the bin.
pub fn _milk_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_keeping = V::Undef;
    let mut v_spoilt = V::Undef;
    v_said = rt::rem(rt::k(K + 19 /*  %s  */), &rt::lower(&rt::join(rt::k(K + 5 /*   */), { let mut l188: Vec<V> = Vec::new();
    for x189 in rt::iter(rt::k(K + 125))? {
    let v_key = x189;
    l188.push(rt::str(&{ let o190 = rt::get(&{ let o192 = v_understood.clone(); if rt::truthy(&o192) { o192 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o190) { o190 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l188 })?)?)?;
    if (rt::contains(&v_said, rt::k(K + 163 /* formula */))? || rt::contains(&v_said, rt::k(K + 164 /* made up */))? || rt::contains(&v_said, rt::k(K + 165 /* made-up */))?) {
        return Ok(rt::k(K + 166).clone());
    }
    if { let mut r193 = false;
    'g193: for x194 in rt::iter(&rt::g(n::G__BREAST_MILK))? {
    let v_word = x194;
    if rt::contains(&v_said, &v_word)? { r193 = true; break 'g193; }
    }
r193 } {
        return Ok(rt::k(K + 167).clone());
    }
    v_keeping = rt::k(K + 168).clone();
    v_spoilt = rt::k(K + 169).clone();
    if (rt::contains(&v_said, rt::k(K + 170 /* fresh */))? || { let mut r195 = false;
    'g195: for x196 in rt::iter(&rt::g(n::G_STORE_ASKS))? {
    let v_shape = x196;
    if rt::contains(&v_said, &v_shape)? { r195 = true; break 'g195; }
    }
r195 }) {
        return Ok(rt::add(&rt::add(&v_keeping, rt::k(K + 5 /*   */))?, &v_spoilt)?);
    }
    return Ok(rt::add(&rt::add(&v_spoilt, rt::k(K + 5 /*   */))?, &v_keeping)?);
}
static SIG__milk_keep: rt::Sig = rt::Sig { name: "_milk_keep", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line asks how much of a drink is too much.
///
/// A cooking verb or a pot in the line means there is something left over, and that stays with
/// the freezing card. A drink with a measure in it and no cooking word is a dose question, and
/// the caffeine limit owns it. Anything else is not this caller's business, so it is let past.
pub fn not_a_cup_of_tea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_joined = V::Undef;
    v_words = V::list({ let mut l197: Vec<V> = Vec::new();
    for x198 in rt::iter(&{ let o199 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o199) { o199 } else { rt::k(K + 6).clone() } })? {
    let v_word = x198;
    l197.push(rt::lower(&rt::str(&v_word))?);
    }
l197 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_joined = rt::rem(rt::k(K + 19 /*  %s  */), &rt::method(rt::k(K + 5 /*   */), "join", &[v_words.clone()], &[])?)?;
    if !{ let mut r200 = false;
    'g200: for x201 in rt::iter(&rt::g(n::G__DRINK_NAMES))? {
    let v_name = x201;
    if rt::contains(&v_joined, &rt::rem(rt::k(K + 19 /*  %s  */), &v_name)?)? { r200 = true; break 'g200; }
    }
r200 } {
        return Ok(V::Bool(true));
    }
    if { let mut r202 = false;
    'g202: for x203 in rt::iter(&rt::g(n::G__COOKING_WORDS))? {
    let v_word = x203;
    if rt::contains(&v_joined, &rt::rem(rt::k(K + 19 /*  %s  */), &v_word)?)? { r202 = true; break 'g202; }
    }
r202 } {
        return Ok(V::Bool(true));
    }
    if !{ let mut r204 = false;
    'g204: for x205 in rt::iter(&rt::g(n::G__ASK_WORDS))? {
    let v_word = x205;
    if rt::contains(&v_joined, &rt::rem(rt::k(K + 19 /*  %s  */), &v_word)?)? { r204 = true; break 'g204; }
    }
r204 } {
        return Ok(V::Bool(true));
    }
    if { let mut r206 = false;
    'g206: for x207 in rt::iter(&rt::g(n::G__DOSE_WORDS))? {
    let v_word = x207;
    if rt::contains(&v_joined, &rt::rem(rt::k(K + 19 /*  %s  */), &v_word)?)? { r206 = true; break 'g206; }
    }
r206 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_not_a_cup_of_tea: rt::Sig = rt::Sig { name: "not_a_cup_of_tea", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Protein and fibre, from the options left once the chat's own bans are taken out.
pub fn _a_snack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_user = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_tag = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_listed = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o209 = v_memory.clone(); if rt::truthy(&o209) { o209 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 115 /* user */))? } else { V::None };
    v_banned = rt::b(B::set, &[crate::knowledge::cooking::_bans_of(&[v_user.clone()])?], &[])?;
    let z210 = rt::b(B::set, &[crate::knowledge::cooking::avoids_for_the_one_talked_about(&[v_memory.clone()])?], &[])?;
    rt::ior(&mut v_banned, &z210)?;
    'l215: for x211 in rt::iter(&{ let o212 = rt::get(&{ let o214 = v_user.clone(); if rt::truthy(&o214) { o214 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 135 /* allergies */))?; if rt::truthy(&o212) { o212 } else { rt::k(K + 6).clone() } })? {
        v_said = x211;
        'l217: for x216 in rt::iter(&rt::split(&rt::method(&rt::lower(&rt::str(&v_said))?, "replace", &[rt::k(K + 136 /* , */).clone(), rt::k(K + 5 /*   */).clone()], &[])?)?)? {
            v_word = x216;
            v_tag = rt::get(&rt::g(n::G__SNACK_FAMILY_OF), &v_word)?;
            if rt::truthy(&v_tag) {
                let _ = rt::method(&v_banned, "add", &[v_tag.clone()], &[])?;
            }
        }
    }
    v_chosen = V::list({ let mut l218: Vec<V> = Vec::new();
    for x219 in rt::iter(&rt::g(n::G__SNACK_OPTIONS))? {
    let u220 = rt::unpack(&x219, 2)?;
    let v_food = u220[0].clone();
    let v_words = u220[1].clone();
    if !!rt::meets(&rt::b(B::set, &[rt::split(&v_words)?], &[])?, &v_banned)? { continue; }
    l218.push(v_food.clone());
    }
l218 });
    if !rt::truthy(&v_chosen) {
        v_chosen = V::list(vec![rt::k(K + 171 /* whatever protein and fibre you can eat safely */).clone()]);
    }
    v_listed = rt::method(rt::k(K + 142 /* ,  */), "join", &[rt::slice(&v_chosen, &V::None, &V::Int(2), &V::None)?], &[])?;
    if rt::ge(&V::int(rt::len(&v_chosen)?), &V::Int(3))? {
        let z221 = rt::add(rt::k(K + 172 /*  or  */), &rt::index(&v_chosen, &V::Int(2))?)?;
        rt::iadd(&mut v_listed, &z221)?;
    }
    return Ok(rt::add(&rt::add(rt::k(K + 173), &v_listed)?, rt::k(K + 174))?);
}
static SIG__a_snack: rt::Sig = rt::Sig { name: "_a_snack", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The drink the line names, said first, then the milk.
///
/// Every one of these is a flat white's answer otherwise, and "how do i make a latte at home"
/// wants the latte in its first sentence, not the flat white's recipe with a note at the end.
pub fn _a_coffee(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_lead = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o225 = rt::get(&{ let o227 = v_understood.clone(); if rt::truthy(&o227) { o227 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* norm_text */))?; if rt::truthy(&o225) { o225 } else { { let o222 = rt::get(&{ let o224 = v_understood.clone(); if rt::truthy(&o224) { o224 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o222) { o222 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    'l229: for x228 in rt::iter(&rt::g(n::G__COFFEE_LEADS))? {
        let w230 = x228;
        let u230 = rt::unpack(&w230, 2)?;
        v_name = u230[0].clone();
        v_lead = u230[1].clone();
        if rt::contains(&v_said, &v_name)? {
            return Ok(rt::add(&rt::add(&v_lead, rt::k(K + 5 /*   */))?, &rt::g(n::G__COFFEE_MILK_TAIL))?);
        }
    }
    if { let mut r231 = false;
    'g231: for x232 in rt::iter(&rt::g(n::G__THE_MILK_ONLY))? {
    let v_phrase = x232;
    if rt::contains(&v_said, &v_phrase)? { r231 = true; break 'g231; }
    }
r231 } {
        return Ok(rt::g(n::G__THE_FROTH_CARD));
    }
    return Ok(rt::add(rt::k(K + 175), &rt::g(n::G__COFFEE_MILK_TAIL))?);
}
static SIG__a_coffee: rt::Sig = rt::Sig { name: "_a_coffee", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A tin keeps for years; the acidic ones are best inside 18 months.
///
/// "how long do tins last", "how long does a tin of beans keep" and "is a tin of tomatoes ok
/// after the date" all want the tin in the first sentence. The opened tin is a different
/// question and stands this row down.
pub fn _tins_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 176).clone());
}
static SIG__tins_keep: rt::Sig = rt::Sig { name: "_tins_keep", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The sauce, opening with the time when the line asks how long it takes.
///
/// "how long should i simmer a tomato sauce", "how long do i cook tinned tomatoes" and "how long
/// should i simmer tomatoes" all asked for the minutes and got the drawer card or a hedge. The
/// recipe is the same one; only the first sentence changes.
pub fn _tomato_sauce(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(rt::k(K + 5 /*   */), &rt::str(&{ let o236 = rt::get(&{ let o238 = v_understood.clone(); if rt::truthy(&o238) { o238 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o236) { o236 } else { { let o233 = rt::get(&{ let o235 = v_understood.clone(); if rt::truthy(&o235) { o235 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o233) { o233 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    v_said = rt::add(&rt::lower(&v_said)?, rt::k(K + 5 /*   */))?;
    if { let mut r239 = false;
    'g239: for x240 in rt::iter(rt::k(K + 177))? {
    let v_phrase = x240;
    if rt::contains(&v_said, &v_phrase)? { r239 = true; break 'g239; }
    }
r239 } {
        return Ok(rt::k(K + 178).clone());
    }
    return Ok(rt::k(K + 179).clone());
}
static SIG__tomato_sauce: rt::Sig = rt::Sig { name: "_tomato_sauce", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The public name for the cooked dish's freezing answer, for the rows beside this one.
pub fn freeze_cooked_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_freeze_cooked(&[v_memory.clone(), v_understood.clone()])?);
}
static SIG_freeze_cooked_answer: rt::Sig = rt::Sig { name: "freeze_cooked_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How long the cooked dish in the line keeps in the freezer, said for that dish.
///
/// The dish is the one the line or the chat is on, and none named gets the general rule with the
/// figures in it: a person who asks "can i freeze it" has not said what it is.
pub fn _freeze_cooked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_names = V::Undef;
    let mut v_keeps = V::Undef;
    v_said = rt::rem(rt::k(K + 19 /*  %s  */), &rt::join(rt::k(K + 5 /*   */), { let mut l241: Vec<V> = Vec::new();
    for x242 in rt::iter(&{ let o243 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o243) { o243 } else { rt::k(K + 6).clone() } })? {
    let v_word = x242;
    l241.push(rt::lower(&rt::str(&v_word))?);
    }
l241 })?)?;
    'l245: for x244 in rt::iter(&rt::g(n::G_FREEZE_DISH_TIMES))? {
        let w246 = x244;
        let u246 = rt::unpack(&w246, 2)?;
        v_names = u246[0].clone();
        v_keeps = u246[1].clone();
        if { let mut r247 = false;
        'g247: for x248 in rt::iter(&v_names)? {
        let v_name = x248;
        if (rt::contains(&v_said, &rt::rem(rt::k(K + 19 /*  %s  */), &v_name)?)? || rt::contains(&v_said, &rt::rem(rt::k(K + 180 /*  %ss  */), &v_name)?)?) { r247 = true; break 'g247; }
        }
r247 } {
            return Ok(rt::rem(rt::k(K + 181), &V::tuple(vec![v_keeps.clone(), rt::g(n::G_FREEZE_COOKED_STEP)]))?);
        }
    }
    return Ok(rt::rem(rt::k(K + 182), &rt::g(n::G_FREEZE_COOKED_STEP))?);
}
static SIG__freeze_cooked: rt::Sig = rt::Sig { name: "_freeze_cooked", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the thing was hot, or that it marked what it stood on.
pub fn _a_hot_thing_is_being_set_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o250 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o250) { o250 } else { { let o249 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o249) { o249 } else { rt::k(K + 0 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 5 /*   */), "join", &[{ let o251 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o251) { o251 } else { rt::k(K + 6).clone() } }], &[])?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__HOT_SAID), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG__a_hot_thing_is_being_set_down: rt::Sig = rt::Sig { name: "_a_hot_thing_is_being_set_down", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A bake that stuck to its tin, said for a cake or for a loaf.
///
/// Both want the tin lined before they go in, and both come out the same way round, but a loaf
/// has no crumb to press back together and its own trick is the strip of paper that overhangs.
pub fn _out_of_the_tin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o252 = rt::get(&v_reading, rt::k(K + 7 /* words */))?; if rt::truthy(&o252) { o252 } else { rt::k(K + 6).clone() } }], &[])?;
    if rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__LOAF)], &[])?) {
        return Ok(rt::k(K + 183).clone());
    }
    return Ok(rt::k(K + 184).clone());
}
static SIG__out_of_the_tin: rt::Sig = rt::Sig { name: "_out_of_the_tin", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// How to stop a batter sticking, read off what it is cooked in.
///
/// A pancake in a pan, a waffle in an iron and a Yorkshire pudding in a tin are one fault with
/// three cures, and the line's own words pick the one that answers it. A batter in a pan wants a
/// hotter pan and a wiped film of oil; an iron wants the same and the lid left alone; a tin wants
/// the fat hotter than the batter and the oven door shut.
pub fn _a_batter_that_sticks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o253 = rt::get(&v_reading, rt::k(K + 7 /* words */))?; if rt::truthy(&o253) { o253 } else { rt::k(K + 6).clone() } }], &[])?;
    if rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__BATTER_IN_AN_IRON)], &[])?) {
        return Ok(rt::k(K + 185).clone());
    }
    if rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__BATTER_IN_A_TIN)], &[])?) {
        return Ok(rt::k(K + 186).clone());
    }
    return Ok(rt::k(K + 187).clone());
}
static SIG__a_batter_that_sticks: rt::Sig = rt::Sig { name: "_a_batter_that_sticks", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the pizza came out of a freezer (or a chiller).
pub fn _a_frozen_pizza(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__FROZEN_SAID), "intersection", &[{ let o254 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o254) { o254 } else { rt::k(K + 6).clone() } }], &[])?)));
}
static SIG__a_frozen_pizza: rt::Sig = rt::Sig { name: "_a_frozen_pizza", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How to cut a loaf, how thick, whether warm, or why it stales - the line says which.
pub fn _bread_sliced(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::str(&{ let o258 = rt::get(&{ let o260 = v_understood.clone(); if rt::truthy(&o260) { o260 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* clean */))?; if rt::truthy(&o258) { o258 } else { { let o255 = rt::get(&{ let o257 = v_understood.clone(); if rt::truthy(&o257) { o257 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o255) { o255 } else { rt::k(K + 0 /*  */).clone() } } } }))?)?, rt::k(K + 5 /*   */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__A_PORTION_OF_SLICES), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__STICKING_A_CUT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if { let mut r261 = false;
    'g261: for x262 in rt::iter(rt::k(K + 188))? {
    let v_word = x262;
    if rt::contains(&v_said, &v_word)? { r261 = true; break 'g261; }
    }
r261 } {
        return Ok(rt::g(n::G_STALE_FAST));
    }
    if { let mut r263 = false;
    'g263: for x264 in rt::iter(rt::k(K + 189))? {
    let v_word = x264;
    if rt::contains(&v_said, &v_word)? { r263 = true; break 'g263; }
    }
r263 } {
        return Ok(rt::g(n::G_SLICE_THICK));
    }
    if { let mut r265 = false;
    'g265: for x266 in rt::iter(rt::k(K + 190))? {
    let v_word = x266;
    if rt::contains(&v_said, &v_word)? { r265 = true; break 'g265; }
    }
r265 } {
        return Ok(rt::g(n::G_SLICE_WARM));
    }
    return Ok(rt::g(n::G_SLICE_METHOD));
}
static SIG__bread_sliced: rt::Sig = rt::Sig { name: "_bread_sliced", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _no_named_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_key = V::Undef;
    let mut v_forms = V::Undef;
    let _ = rt::import_from(crate::knowledge::meals::ID, "INGREDIENTS")?;
    v_words = rt::b(B::set, &[{ let o267 = rt::get(&v_understood, rt::k(K + 7 /* words */))?; if rt::truthy(&o267) { o267 } else { rt::k(K + 6).clone() } }], &[])?;
    v_named = rt::b(B::set, &[], &[])?;
    'l269: for x268 in rt::iter(&rt::method(&rt::g(crate::knowledge::meals::n::G_INGREDIENTS), "items", &[], &[])?)? {
        let w270 = x268;
        let u270 = rt::unpack(&w270, 2)?;
        v_key = u270[0].clone();
        v_forms = u270[1].clone();
        if rt::eq_str(&v_key, "veg") {
            continue 'l269;
        }
        let _ = rt::method(&v_named, "update", &[v_forms.clone()], &[])?;
    }
    return Ok(V::Bool(!rt::meets(&v_words, &v_named)?));
}
static SIG__no_named_food: rt::Sig = rt::Sig { name: "_no_named_food", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _porridge_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o272 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o272) { o272 } else { { let o271 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o271) { o271 } else { rt::k(K + 0 /*  */).clone() } } } }))?;
    if { let mut r273 = false;
    'g273: for x274 in rt::iter(&rt::g(n::G__PORRIDGE_SALT))? {
    let v_word = x274;
    if rt::contains(&v_said, &v_word)? { r273 = true; break 'g273; }
    }
r273 } {
        return Ok(rt::k(K + 191).clone());
    }
    if { let mut r275 = false;
    'g275: for x276 in rt::iter(&rt::g(n::G__PORRIDGE_BLAND))? {
    let v_word = x276;
    if rt::contains(&v_said, &v_word)? { r275 = true; break 'g275; }
    }
r275 } {
        return Ok(rt::k(K + 192).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 193 /* overnight */))? || rt::contains(&v_said, rt::k(K + 194 /* soak */))? || rt::contains(&v_said, rt::k(K + 195 /* soaked */))? || rt::contains(&v_said, rt::k(K + 196 /* in a jar */))?) {
        return Ok(rt::k(K + 197).clone());
    }
    return Ok(rt::k(K + 198).clone());
}
static SIG__porridge_fault: rt::Sig = rt::Sig { name: "_porridge_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The verdict for the surface this line names, and the surface as it is called.
///
/// Returns ("yes", name, "") for a surface built to take a hot pan, ("no", name, the reason) for
/// one the heat damages, and (None, None, "") when the line names no surface at all. The reason
/// is the surface's own - wood scorches and stone cracks - because one sentence for all of them
/// told a person with a wooden worktop that the heat shock would crack their stone.
pub fn _a_hot_pan_surface(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_reason = V::Undef;
    v_said = rt::rem(rt::k(K + 19 /*  %s  */), &rt::lower(&{ let o277 = v_text.clone(); if rt::truthy(&o277) { o277 } else { rt::k(K + 0 /*  */).clone() } })?)?;
    'l279: for x278 in rt::iter(&rt::g(n::G__HOT_PAN_REFUSES))? {
        let w280 = x278;
        let u280 = rt::unpack(&w280, 3)?;
        v_name = u280[0].clone();
        v_pattern = u280[1].clone();
        v_reason = u280[2].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 199 /* (?:%s) */), &v_pattern)?, v_said.clone()], &[])?) {
            return Ok(V::tuple(vec![rt::k(K + 200 /* no */).clone(), v_name.clone(), v_reason.clone()]));
        }
    }
    'l282: for x281 in rt::iter(&rt::g(n::G__HOT_PAN_TAKES))? {
        let w283 = x281;
        let u283 = rt::unpack(&w283, 2)?;
        v_name = u283[0].clone();
        v_pattern = u283[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 199 /* (?:%s) */), &v_pattern)?, v_said.clone()], &[])?) {
            return Ok(V::tuple(vec![rt::k(K + 201 /* yes */).clone(), v_name.clone(), rt::k(K + 0 /*  */).clone()]));
        }
    }
    return Ok(rt::k(K + 202).clone());
}
static SIG__a_hot_pan_surface: rt::Sig = rt::Sig { name: "_a_hot_pan_surface", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The surface answer, opening on the verdict when the line names the surface.
pub fn _the_hot_pan_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_verdict = V::Undef;
    let mut v_surface = V::Undef;
    let mut v_reason = V::Undef;
    let w284 = self::_a_hot_pan_surface(&[crate::knowledge::cooking::_line(&[v_understood.clone()])?])?;
    let u284 = rt::unpack(&w284, 3)?;
    v_verdict = u284[0].clone();
    v_surface = u284[1].clone();
    v_reason = u284[2].clone();
    if rt::eq_str(&v_verdict, "no") {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 203 /* No - not on  */), &v_surface)?, rt::k(K + 204 /* :  */))?, &v_reason)?, rt::k(K + 205 /* .  */))?, &rt::g(n::G__HOT_PAN_CAN))?, rt::k(K + 5 /*   */))?, &rt::g(n::G__HOT_PAN_TIP))?);
    }
    if rt::eq_str(&v_verdict, "yes") {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 206 /* Yes -  */), &v_surface)?, rt::k(K + 207 /*  takes it straight off the ring.  */))?, &rt::g(n::G__HOT_PAN_NOT))?, rt::k(K + 5 /*   */))?, &rt::g(n::G__HOT_PAN_TIP))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::g(n::G__HOT_PAN_CAN), rt::k(K + 5 /*   */))?, &rt::g(n::G__HOT_PAN_NOT))?, rt::k(K + 5 /*   */))?, &rt::g(n::G__HOT_PAN_TIP))?);
}
static SIG__the_hot_pan_place: rt::Sig = rt::Sig { name: "_the_hot_pan_place", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a dish, whose own heat the dish table answers.
///
/// The oven row answers the oven's own heat - a dial that runs hot, a thermometer that reads
/// wrong - and a line that names a dish wants that dish's number instead.
pub fn something_to_bake_in_the_oven(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = rt::str(&{ let o286 = rt::get(&v_understood, rt::k(K + 2 /* clean */))?; if rt::truthy(&o286) { o286 } else { { let o285 = rt::get(&v_understood, rt::k(K + 1 /* text */))?; if rt::truthy(&o285) { o285 } else { rt::k(K + 0 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    return Ok(V::Bool(rt::truthy(&crate::knowledge::dishes::dish_in(&[v_text.clone()])?)));
}
static SIG_something_to_bake_in_the_oven: rt::Sig = rt::Sig { name: "something_to_bake_in_the_oven", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks a joint's cooking time: then the joint's own row answers.
pub fn _not_the_joint_timing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 5 /*   */), &rt::lower(&rt::join(rt::k(K + 5 /*   */), { let mut l287: Vec<V> = Vec::new();
    for x288 in rt::iter(rt::k(K + 125))? {
    let v_key = x288;
    l287.push(rt::str(&{ let o289 = rt::get(&{ let o291 = v_understood.clone(); if rt::truthy(&o291) { o291 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o289) { o289 } else { rt::k(K + 0 /*  */).clone() } }));
    }
l287 })?)?)?, rt::k(K + 5 /*   */))?;
    if !{ let mut r292 = false;
    'g292: for x293 in rt::iter(&rt::g(n::G__JOINT_WORDS))? {
    let v_word = x293;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 208 /* \\b */), &v_word)?, rt::k(K + 208 /* \\b */))?, v_said.clone()], &[])?) { r292 = true; break 'g292; }
    }
r292 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_FAT_WORD), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_JOINT_TIMING), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_the_joint_timing: rt::Sig = rt::Sig { name: "_not_the_joint_timing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A roast potato question: the reason the edges caught or stuck, or the method.
pub fn _roast_potatoes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o294 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o294) { o294 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if { let mut r295 = false;
    'g295: for x296 in rt::iter(&rt::g(n::G__ROAST_STUCK))? {
    let v_word = x296;
    if rt::contains(&v_clean, &v_word)? { r295 = true; break 'g295; }
    }
r295 } {
        return Ok(rt::k(K + 209).clone());
    }
    if { let mut r297 = false;
    'g297: for x298 in rt::iter(&rt::g(n::G__ROAST_HARD))? {
    let v_word = x298;
    if rt::contains(&v_clean, &v_word)? { r297 = true; break 'g297; }
    }
r297 } {
        return Ok(rt::k(K + 210).clone());
    }
    if { let mut r299 = false;
    'g299: for x300 in rt::iter(&rt::g(n::G__ROAST_BURNT))? {
    let v_word = x300;
    if rt::contains(&v_clean, &v_word)? { r299 = true; break 'g299; }
    }
r299 } {
        return Ok(rt::k(K + 211).clone());
    }
    return Ok(rt::k(K + 212).clone());
}
static SIG__roast_potatoes: rt::Sig = rt::Sig { name: "_roast_potatoes", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// How to keep a dish the way it should be, read off the quality the line asks for.
///
/// Passes when the line names no quality, no food, or no meat for a juiciness answer, so the
/// entry below it gets its turn: a cake kept moist is a tin and a fridge, not a pan and a rest.
pub fn _keep_how(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_held = V::Undef;
    v_words = rt::b(B::set, &[{ let o301 = rt::get(&v_reading, rt::k(K + 7 /* words */))?; if rt::truthy(&o301) { o301 } else { rt::k(K + 6).clone() } }], &[])?;
    if (!rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G_KEEP_QUALITIES)], &[])?) || !rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__KEEP_FOOD)], &[])?)) {
        return Ok(V::None);
    }
    if rt::meets(&v_words, &rt::g(n::G__KEEP_STICK_WORDS))? {
        if rt::contains(&v_words, rt::k(K + 213 /* rice */))? {
            return Ok(V::None);
        }
        if !rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__KEEP_BOILED)], &[])?) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 214).clone());
    }
    if rt::meets(&v_words, &rt::g(n::G__KEEP_HOT_WORDS))? {
        if rt::le(&rt::const_set(rt::k(K + 215), false), &v_words)? {
            v_words = rt::bit_or(&v_words, &rt::const_set(rt::k(K + 216), false))?;
        }
        if rt::contains(&v_words, rt::k(K + 213 /* rice */))? {
            return Ok(rt::k(K + 217).clone());
        }
        v_held = rt::k(K + 218).clone();
        if rt::meets(&v_words, &rt::g(n::G__KEEP_GRAIN_WORDS))? {
            return Ok(rt::add(&v_held, rt::k(K + 219))?);
        }
        if rt::meets(&v_words, &rt::g(n::G__KEEP_POUR_WORDS))? {
            return Ok(rt::k(K + 220).clone());
        }
        if rt::meets(&v_words, &rt::g(n::G__KEEP_COVERED_WORDS))? {
            return Ok(rt::k(K + 221).clone());
        }
        if rt::meets(&v_words, &rt::g(n::G__KEEP_FLATBREAD_WORDS))? {
            return Ok(rt::k(K + 222).clone());
        }
        if rt::meets(&v_words, &rt::g(n::G__KEEP_STACK_WORDS))? {
            return Ok(rt::add(&v_held, rt::k(K + 223))?);
        }
        if rt::meets(&v_words, &rt::g(n::G__KEEP_CRISP_HELD_WORDS))? {
            return Ok(rt::add(&v_held, rt::k(K + 224))?);
        }
        return Ok(rt::add(&v_held, rt::k(K + 225))?);
    }
    if rt::meets(&v_words, &rt::g(n::G__KEEP_SOFT_WORDS))? {
        if !rt::truthy(&rt::method(&v_words, "intersection", &[rt::g(n::G__KEEP_MEAT)], &[])?) {
            return Ok(V::None);
        }
        return Ok(rt::k(K + 226).clone());
    }
    return Ok(rt::k(K + 227).clone());
}
static SIG__keep_how: rt::Sig = rt::Sig { name: "_keep_how", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The pot the line named, worded for that pot.
pub fn _rice_pudding_pot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o303 = rt::get(&v_reading, rt::k(K + 2 /* clean */))?; if rt::truthy(&o303) { o303 } else { rt::method(rt::k(K + 5 /*   */), "join", &[{ let o302 = rt::get(&v_reading, rt::k(K + 7 /* words */))?; if rt::truthy(&o302) { o302 } else { V::list(vec![]) } }], &[])? } }))?;
    if { let mut r304 = false;
    'g304: for x305 in rt::iter(rt::k(K + 228))? {
    let v_one = x305;
    if rt::contains(&v_said, &v_one)? { r304 = true; break 'g304; }
    }
r304 } {
        return Ok(rt::g(n::G__RICE_PUDDING_PRESSURE));
    }
    if { let mut r306 = false;
    'g306: for x307 in rt::iter(rt::k(K + 229))? {
    let v_one = x307;
    if rt::contains(&v_said, &v_one)? { r306 = true; break 'g306; }
    }
r306 } {
        return Ok(rt::g(n::G__RICE_PUDDING_MICROWAVE));
    }
    return Ok(rt::g(n::G__RICE_PUDDING_SLOW));
}
static SIG__rice_pudding_pot: rt::Sig = rt::Sig { name: "_rice_pudding_pot", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The answer for a kitchen missing an appliance, or None when the line is about something else.
pub fn _no_appliance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_gone = V::Undef;
    let mut v_said = V::Undef;
    let mut v_before = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_gone = crate::knowledge::cooking::missing(&[v_understood.clone()])?;
    if !rt::truthy(&v_gone) {
        return Ok(V::None);
    }
    v_said = crate::knowledge::cooking::_line(&[v_understood.clone()])?;
    if { let mut r308 = false;
    'g308: for x309 in rt::iter(&rt::g(n::G_DECIDING))? {
    let v_word = x309;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 208 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 208 /* \\b */))?, v_said.clone()], &[])?) { r308 = true; break 'g308; }
    }
r308 } {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::ID, "last_bot")?;
    v_before = rt::lower(&rt::str(&{ let o310 = crate::memory::last_bot(&[v_memory.clone()])?; if rt::truthy(&o310) { o310 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if { let mut r311 = false;
    'g311: for x312 in rt::iter(rt::k(K + 230))? {
    let v_came = x312;
    if rt::contains(&v_before, &v_came)? { r311 = true; break 'g311; }
    }
r311 } {
        return Ok(V::None);
    }
    return Ok(crate::knowledge::cooking::without(&[v_understood.clone()])?);
}
static SIG__no_appliance: rt::Sig = rt::Sig { name: "_no_appliance", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The smoked fish the line names, in the answer that fish wants.
pub fn _smoked_fish_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o313 = rt::get(&{ let o315 = v_reading.clone(); if rt::truthy(&o315) { o315 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o313) { o313 } else { rt::k(K + 0 /*  */).clone() } }))?;
    if (rt::contains(&v_said, rt::k(K + 231 /* smoked salmon */))? || rt::contains(&v_said, rt::k(K + 232 /* lox */))?) {
        return Ok(rt::g(n::G_SMOKED_SALMON_ALREADY));
    }
    return Ok(rt::method(&rt::g(n::G__SMOKED_FISH_REPLY), "format", &[], &[("fish", self::_smoked_fish(&[v_reading.clone()])?)])?);
}
static SIG__smoked_fish_reply: rt::Sig = rt::Sig { name: "_smoked_fish_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

pub fn _smoked_fish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o316 = rt::get(&{ let o318 = v_reading.clone(); if rt::truthy(&o318) { o318 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 1 /* text */))?; if rt::truthy(&o316) { o316 } else { rt::k(K + 0 /*  */).clone() } }))?;
    'l320: for x319 in rt::iter(&rt::g(n::G__SMOKED_FISH))? {
        v_name = x319;
        if rt::contains(&v_said, &v_name)? {
            if rt::contains(rt::k(K + 233), &v_name)? {
                return Ok(rt::k(K + 234 /* kipper */).clone());
            }
            return Ok(if rt::truthy(&rt::method(&v_name, "startswith", &[rt::k(K + 235 /* smoked  */).clone()], &[])?) { rt::slice(&v_name, &V::int(rt::len(rt::k(K + 235 /* smoked  */))?), &V::None, &V::None)? } else { v_name.clone() });
        }
    }
    return Ok(rt::k(K + 236 /* haddock */).clone());
}
static SIG__smoked_fish: rt::Sig = rt::Sig { name: "_smoked_fish", params: &["reading"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_amends_to, rt::import_from(crate::compose::repair::ID, "amends_to")?);
    rt::gset(n::G_line_of, rt::import_from(crate::compose::repair::ID, "line_of")?);
    rt::gset(n::G_KEEP_QUALITY_WORDS, rt::import_from(crate::knowledge::dishes::ID, "KEEP_QUALITY_WORDS")?);
    rt::gset(n::G_PAIRING_FOODS, rt::import_from(crate::knowledge::dishes::ID, "PAIRING_FOODS")?);
    rt::gset(n::G_a_cooling_question_not_a_keeping_one, rt::import_from(crate::knowledge::freshness::ID, "a_cooling_question_not_a_keeping_one")?);
    rt::gset(n::G_soak_but_not_left_out, rt::import_from(crate::knowledge::freshness::ID, "soak_but_not_left_out")?);
    rt::gset(n::G__not_how_to_keep_it_fresh, rt::import_from(crate::knowledge::freshness::ID, "_not_how_to_keep_it_fresh")?);
    rt::gset(n::G__not_just_a_hard_loaf, rt::import_from(crate::knowledge::freshness::ID, "_not_just_a_hard_loaf")?);
    rt::gset(n::G_DAY_WORDS, rt::import_from(crate::knowledge::lookup::ID, "DAY_WORDS")?);
    rt::gset(n::G_JOB_GUARD, rt::import_from(crate::knowledge::lookup::ID, "JOB_GUARD")?);
    rt::gset(n::G_PACK_DATE, rt::import_from(crate::knowledge::lookup::ID, "PACK_DATE")?);
    rt::gset(n::G_TOOTH_OUT, rt::import_from(crate::knowledge::lookup::ID, "TOOTH_OUT")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_the_flat_you_live_in, rt::import_from(crate::knowledge::lookup::ID, "not_the_flat_you_live_in")?);
    rt::gset(n::G_not_a_present, rt::import_from(crate::knowledge::shopping::ID, "not_a_present")?);
    rt::gset(n::G_a_persons_temperature, rt::import_from(crate::knowledge::body::ID, "a_persons_temperature")?);
    rt::gset(n::G__cooking_tables, rt::import_from(crate::knowledge::ID, "cooking")?);
    rt::gset(n::G_DECIDING, rt::import_from(crate::knowledge::cooking::ID, "DECIDING")?);
    rt::gset(n::G__line, rt::import_from(crate::knowledge::cooking::ID, "_line")?);
    rt::gset(n::G_missing, rt::import_from(crate::knowledge::cooking::ID, "missing")?);
    rt::gset(n::G_without, rt::import_from(crate::knowledge::cooking::ID, "without")?);
    rt::gset(n::G_BAKED_GOODS_WORDS, rt::import_from(crate::knowledge::cooking::ID, "BAKED_GOODS_WORDS")?);
    rt::gset(n::G_CALORIE_ASKS, rt::import_from(crate::knowledge::cooking::ID, "CALORIE_ASKS")?);
    rt::gset(n::G_COMING_APART, rt::import_from(crate::knowledge::cooking::ID, "COMING_APART")?);
    rt::gset(n::G_COOK_VERBS, rt::import_from(crate::knowledge::cooking::ID, "COOK_VERBS")?);
    rt::gset(n::G_COOK_WORDS, rt::import_from(crate::knowledge::cooking::ID, "COOK_WORDS")?);
    rt::gset(n::G_DEFINITION_WORDS, rt::import_from(crate::knowledge::cooking::ID, "DEFINITION_WORDS")?);
    rt::gset(n::G_DIABETIC_PLATE, rt::import_from(crate::knowledge::cooking::ID, "DIABETIC_PLATE")?);
    rt::gset(n::G_FOOD_CALORIES, rt::import_from(crate::knowledge::cooking::ID, "FOOD_CALORIES")?);
    rt::gset(n::G_FOOD_CALORIE_MEALS, rt::import_from(crate::knowledge::cooking::ID, "FOOD_CALORIE_MEALS")?);
    rt::gset(n::G_FOOD_NUTRIENTS, rt::import_from(crate::knowledge::cooking::ID, "FOOD_NUTRIENTS")?);
    rt::gset(n::G_FREEZER_KEEP, rt::import_from(crate::knowledge::cooking::ID, "FREEZER_KEEP")?);
    rt::gset(n::G_FREEZE_FACTS, rt::import_from(crate::knowledge::cooking::ID, "FREEZE_FACTS")?);
    rt::gset(n::G_GLUTEN_FACT_ASKS, rt::import_from(crate::knowledge::cooking::ID, "GLUTEN_FACT_ASKS")?);
    rt::gset(n::G_GLUTEN_FACT_FOODS, rt::import_from(crate::knowledge::cooking::ID, "GLUTEN_FACT_FOODS")?);
    rt::gset(n::G_GLUTEN_FREE_ASKS, rt::import_from(crate::knowledge::cooking::ID, "GLUTEN_FREE_ASKS")?);
    rt::gset(n::G_GLUTEN_FREE_DISHES, rt::import_from(crate::knowledge::cooking::ID, "GLUTEN_FREE_DISHES")?);
    rt::gset(n::G_KEEPING, rt::import_from(crate::knowledge::cooking::ID, "KEEPING")?);
    rt::gset(n::G_KEEP_ASK, rt::import_from(crate::knowledge::cooking::ID, "KEEP_ASK")?);
    rt::gset(n::G_LEAFY, rt::import_from(crate::knowledge::cooking::ID, "LEAFY")?);
    rt::gset(n::G_LEAFY_AVOID, rt::import_from(crate::knowledge::cooking::ID, "LEAFY_AVOID")?);
    rt::gset(n::G_MEATLESS_ROAST, rt::import_from(crate::knowledge::cooking::ID, "MEATLESS_ROAST")?);
    rt::gset(n::G_NOT_A_COOKING_LINE, rt::import_from(crate::knowledge::cooking::ID, "NOT_A_COOKING_LINE")?);
    rt::gset(n::G_OPEN_ASK, rt::import_from(crate::knowledge::cooking::ID, "OPEN_ASK")?);
    rt::gset(n::G_PET_LINE_WORDS, rt::import_from(crate::knowledge::cooking::ID, "PET_LINE_WORDS")?);
    rt::gset(n::G_PLAN_NAMES, rt::import_from(crate::knowledge::cooking::ID, "PLAN_NAMES")?);
    rt::gset(n::G_STAPLE_ASK, rt::import_from(crate::knowledge::cooking::ID, "STAPLE_ASK")?);
    rt::gset(n::G_STORAGE, rt::import_from(crate::knowledge::cooking::ID, "STORAGE")?);
    rt::gset(n::G_WANT_SOMETHING_ELSE, rt::import_from(crate::knowledge::cooking::ID, "WANT_SOMETHING_ELSE")?);
    rt::gset(n::G__BAKE_FAULT, rt::import_from(crate::knowledge::cooking::ID, "_BAKE_FAULT")?);
    rt::gset(n::G__BAKE_THING, rt::import_from(crate::knowledge::cooking::ID, "_BAKE_THING")?);
    rt::gset(n::G__CHEAP_AVOID, rt::import_from(crate::knowledge::cooking::ID, "_CHEAP_AVOID")?);
    rt::gset(n::G__EGG_DISH, rt::import_from(crate::knowledge::cooking::ID, "_EGG_DISH")?);
    rt::gset(n::G__EGG_FAULT, rt::import_from(crate::knowledge::cooking::ID, "_EGG_FAULT")?);
    rt::gset(n::G__EGG_SAUCE, rt::import_from(crate::knowledge::cooking::ID, "_EGG_SAUCE")?);
    rt::gset(n::G__FOOD, rt::import_from(crate::knowledge::cooking::ID, "_FOOD")?);
    rt::gset(n::G__A_TASTE, rt::import_from(crate::knowledge::cooking::ID, "_A_TASTE")?);
    rt::gset(n::G__FREEZE_AVOID, rt::import_from(crate::knowledge::cooking::ID, "_FREEZE_AVOID")?);
    rt::gset(n::G__GLUTEN_FREE_SKIP, rt::import_from(crate::knowledge::cooking::ID, "_GLUTEN_FREE_SKIP")?);
    rt::gset(n::G__GRAIN_FOOD, rt::import_from(crate::knowledge::cooking::ID, "_GRAIN_FOOD")?);
    rt::gset(n::G__GRAIN_WORD, rt::import_from(crate::knowledge::cooking::ID, "_GRAIN_WORD")?);
    rt::gset(n::G__MASH_NOT_THIS, rt::import_from(crate::knowledge::cooking::ID, "_MASH_NOT_THIS")?);
    rt::gset(n::G__MEAL_ASK_AVOID, rt::import_from(crate::knowledge::cooking::ID, "_MEAL_ASK_AVOID")?);
    rt::gset(n::G__NOT_MINE, rt::import_from(crate::knowledge::cooking::ID, "_NOT_MINE")?);
    rt::gset(n::G__NO_MEAT, rt::import_from(crate::knowledge::cooking::ID, "_NO_MEAT")?);
    rt::gset(n::G__NUTRIENT_ASK_WORDS, rt::import_from(crate::knowledge::cooking::ID, "_NUTRIENT_ASK_WORDS")?);
    rt::gset(n::G__NUTRIENT_WORDS, rt::import_from(crate::knowledge::cooking::ID, "_NUTRIENT_WORDS")?);
    rt::gset(n::G__OUT_ASK, rt::import_from(crate::knowledge::cooking::ID, "_OUT_ASK")?);
    rt::gset(n::G__STAPLE_NAMES, rt::import_from(crate::knowledge::cooking::ID, "_STAPLE_NAMES")?);
    rt::gset(n::G__SWAP_ASK, rt::import_from(crate::knowledge::cooking::ID, "_SWAP_ASK")?);
    rt::gset(n::G__WET_FOOD, rt::import_from(crate::knowledge::cooking::ID, "_WET_FOOD")?);
    rt::gset(n::G_asks_a_gluten_fact, rt::import_from(crate::knowledge::cooking::ID, "asks_a_gluten_fact")?);
    rt::gset(n::G__bake, rt::import_from(crate::knowledge::cooking::ID, "_bake")?);
    rt::gset(n::G__learn_to_cook, rt::import_from(crate::knowledge::cooking::ID, "_learn_to_cook")?);
    rt::gset(n::G__not_a_portion_ask, rt::import_from(crate::knowledge::cooking::ID, "_not_a_portion_ask")?);
    rt::gset(n::G__BAKE_FAULT_FAMILIES, rt::import_from(crate::knowledge::cooking::ID, "_BAKE_FAULT_FAMILIES")?);
    rt::gset(n::G__BAKE_FOLLOW_SHAPES, rt::import_from(crate::knowledge::cooking::ID, "_BAKE_FOLLOW_SHAPES")?);
    rt::gset(n::G__BAKE_KEEP_SHAPES, rt::import_from(crate::knowledge::cooking::ID, "_BAKE_KEEP_SHAPES")?);
    rt::gset(n::G__BAKE_KEEPING, rt::import_from(crate::knowledge::cooking::ID, "_BAKE_KEEPING")?);
    rt::gset(n::G__BAKED_GOODS, rt::import_from(crate::knowledge::cooking::ID, "_BAKED_GOODS")?);
    rt::gset(n::G__CAKE_NAMES, rt::import_from(crate::knowledge::cooking::ID, "_CAKE_NAMES")?);
    rt::gset(n::G__NO_CAKE_RISE, rt::import_from(crate::knowledge::cooking::ID, "_NO_CAKE_RISE")?);
    rt::gset(n::G__NO_LOAF_RISE, rt::import_from(crate::knowledge::cooking::ID, "_NO_LOAF_RISE")?);
    rt::gset(n::G__NO_SPREAD_RISE, rt::import_from(crate::knowledge::cooking::ID, "_NO_SPREAD_RISE")?);
    rt::gset(n::G__bake_follow, rt::import_from(crate::knowledge::cooking::ID, "_bake_follow")?);
    rt::gset(n::G__bake_keep, rt::import_from(crate::knowledge::cooking::ID, "_bake_keep")?);
    rt::gset(n::G__gummy, rt::import_from(crate::knowledge::cooking::ID, "_gummy")?);
    rt::gset(n::G__a_soft_fruit_is_still_a_cooking_question, rt::import_from(crate::knowledge::cooking::ID, "_a_soft_fruit_is_still_a_cooking_question")?);
    rt::gset(n::G__bake_always, rt::import_from(crate::knowledge::cooking::ID, "_bake_always")?);
    rt::gset(n::G__bake_burning, rt::import_from(crate::knowledge::cooking::ID, "_bake_burning")?);
    rt::gset(n::G__bake_fault, rt::import_from(crate::knowledge::cooking::ID, "_bake_fault")?);
    rt::gset(n::G__bake_fruit, rt::import_from(crate::knowledge::cooking::ID, "_bake_fruit")?);
    rt::gset(n::G__baked_keep, rt::import_from(crate::knowledge::cooking::ID, "_baked_keep")?);
    rt::gset(n::G__body, rt::import_from(crate::knowledge::cooking::ID, "_body")?);
    rt::gset(n::G__bread, rt::import_from(crate::knowledge::cooking::ID, "_bread")?);
    rt::gset(n::G__bread_rise_answer, rt::import_from(crate::knowledge::cooking::ID, "_bread_rise_answer")?);
    rt::gset(n::G__breakfast_ideas, rt::import_from(crate::knowledge::cooking::ID, "_breakfast_ideas")?);
    rt::gset(n::G__burnt_dish, rt::import_from(crate::knowledge::cooking::ID, "_burnt_dish")?);
    rt::gset(n::G__burnt_pan, rt::import_from(crate::knowledge::cooking::ID, "_burnt_pan")?);
    rt::gset(n::G__cake_fault, rt::import_from(crate::knowledge::cooking::ID, "_cake_fault")?);
    rt::gset(n::G__calories, rt::import_from(crate::knowledge::cooking::ID, "_calories")?);
    rt::gset(n::G__cauliflower_rice, rt::import_from(crate::knowledge::cooking::ID, "_cauliflower_rice")?);
    rt::gset(n::G__chicken_time, rt::import_from(crate::knowledge::cooking::ID, "_chicken_time")?);
    rt::gset(n::G__chocolate, rt::import_from(crate::knowledge::cooking::ID, "_chocolate")?);
    rt::gset(n::G__coffee_fault, rt::import_from(crate::knowledge::cooking::ID, "_coffee_fault")?);
    rt::gset(n::G__container_keep, rt::import_from(crate::knowledge::cooking::ID, "_container_keep")?);
    rt::gset(n::G__cook_word, rt::import_from(crate::knowledge::cooking::ID, "_cook_word")?);
    rt::gset(n::G__cookies, rt::import_from(crate::knowledge::cooking::ID, "_cookies")?);
    rt::gset(n::G__dip_fault, rt::import_from(crate::knowledge::cooking::ID, "_dip_fault")?);
    rt::gset(n::G__dough, rt::import_from(crate::knowledge::cooking::ID, "_dough")?);
    rt::gset(n::G__dry, rt::import_from(crate::knowledge::cooking::ID, "_dry")?);
    rt::gset(n::G__egg_fault, rt::import_from(crate::knowledge::cooking::ID, "_egg_fault")?);
    rt::gset(n::G__eggs, rt::import_from(crate::knowledge::cooking::ID, "_eggs")?);
    rt::gset(n::G__falls_apart, rt::import_from(crate::knowledge::cooking::ID, "_falls_apart")?);
    rt::gset(n::G__flat, rt::import_from(crate::knowledge::cooking::ID, "_flat")?);
    rt::gset(n::G__free_of_gluten_fact, rt::import_from(crate::knowledge::cooking::ID, "_free_of_gluten_fact")?);
    rt::gset(n::G__freeze_food, rt::import_from(crate::knowledge::cooking::ID, "_freeze_food")?);
    rt::gset(n::G__gluten_free, rt::import_from(crate::knowledge::cooking::ID, "_gluten_free")?);
    rt::gset(n::G__grainy, rt::import_from(crate::knowledge::cooking::ID, "_grainy")?);
    rt::gset(n::G__MINCE_GRAIN_DISH, rt::import_from(crate::knowledge::cooking::ID, "_MINCE_GRAIN_DISH")?);
    rt::gset(n::G__MINCE_GRAIN_WORD, rt::import_from(crate::knowledge::cooking::ID, "_MINCE_GRAIN_WORD")?);
    rt::gset(n::G__mince_grainy, rt::import_from(crate::knowledge::cooking::ID, "_mince_grainy")?);
    rt::gset(n::G__crowd, rt::import_from(crate::knowledge::cooking::ID, "_crowd")?);
    rt::gset(n::G__greasy, rt::import_from(crate::knowledge::cooking::ID, "_greasy")?);
    rt::gset(n::G__herbs_keep, rt::import_from(crate::knowledge::cooking::ID, "_herbs_keep")?);
    rt::gset(n::G__honey_age, rt::import_from(crate::knowledge::cooking::ID, "_honey_age")?);
    rt::gset(n::G__kids_veg, rt::import_from(crate::knowledge::cooking::ID, "_kids_veg")?);
    rt::gset(n::G__bans_of, rt::import_from(crate::knowledge::cooking::ID, "_bans_of")?);
    rt::gset(n::G__legs, rt::import_from(crate::knowledge::cooking::ID, "_legs")?);
    rt::gset(n::G__lentils, rt::import_from(crate::knowledge::cooking::ID, "_lentils")?);
    rt::gset(n::G__lumpy, rt::import_from(crate::knowledge::cooking::ID, "_lumpy")?);
    rt::gset(n::G__lunch_ideas, rt::import_from(crate::knowledge::cooking::ID, "_lunch_ideas")?);
    rt::gset(n::G_avoids_for_the_one_talked_about, rt::import_from(crate::knowledge::cooking::ID, "avoids_for_the_one_talked_about")?);
    rt::gset(n::G__meal_ideas, rt::import_from(crate::knowledge::cooking::ID, "_meal_ideas")?);
    rt::gset(n::G__meal_plan, rt::import_from(crate::knowledge::cooking::ID, "_meal_plan")?);
    rt::gset(n::G__meat_defrost, rt::import_from(crate::knowledge::cooking::ID, "_meat_defrost")?);
    rt::gset(n::G__mince, rt::import_from(crate::knowledge::cooking::ID, "_mince")?);
    rt::gset(n::G__non_stick_pan, rt::import_from(crate::knowledge::cooking::ID, "_non_stick_pan")?);
    rt::gset(n::G__nut_free, rt::import_from(crate::knowledge::cooking::ID, "_nut_free")?);
    rt::gset(n::G__nutrients, rt::import_from(crate::knowledge::cooking::ID, "_nutrients")?);
    rt::gset(n::G__oil_smoking, rt::import_from(crate::knowledge::cooking::ID, "_oil_smoking")?);
    rt::gset(n::G__pancake_batch, rt::import_from(crate::knowledge::cooking::ID, "_pancake_batch")?);
    rt::gset(n::G__pancakes, rt::import_from(crate::knowledge::cooking::ID, "_pancakes")?);
    rt::gset(n::G__pasta_cook, rt::import_from(crate::knowledge::cooking::ID, "_pasta_cook")?);
    rt::gset(n::G__pastry_fault, rt::import_from(crate::knowledge::cooking::ID, "_pastry_fault")?);
    rt::gset(n::G__popcorn_keep, rt::import_from(crate::knowledge::cooking::ID, "_popcorn_keep")?);
    rt::gset(n::G__popcorn_make, rt::import_from(crate::knowledge::cooking::ID, "_popcorn_make")?);
    rt::gset(n::G__protein, rt::import_from(crate::knowledge::cooking::ID, "_protein")?);
    rt::gset(n::G__pudding_ideas, rt::import_from(crate::knowledge::cooking::ID, "_pudding_ideas")?);
    rt::gset(n::G__pulses, rt::import_from(crate::knowledge::cooking::ID, "_pulses")?);
    rt::gset(n::G__rest_the_meat, rt::import_from(crate::knowledge::cooking::ID, "_rest_the_meat")?);
    rt::gset(n::G__rice_time, rt::import_from(crate::knowledge::cooking::ID, "_rice_time")?);
    rt::gset(n::G__roast_joint, rt::import_from(crate::knowledge::cooking::ID, "_roast_joint")?);
    rt::gset(n::G__roast_shopping, rt::import_from(crate::knowledge::cooking::ID, "_roast_shopping")?);
    rt::gset(n::G__salty, rt::import_from(crate::knowledge::cooking::ID, "_salty")?);
    rt::gset(n::G__scramble, rt::import_from(crate::knowledge::cooking::ID, "_scramble")?);
    rt::gset(n::G__sides, rt::import_from(crate::knowledge::cooking::ID, "_sides")?);
    rt::gset(n::G__jacket, rt::import_from(crate::knowledge::cooking::ID, "_jacket")?);
    rt::gset(n::G__jam_make, rt::import_from(crate::knowledge::cooking::ID, "_jam_make")?);
    rt::gset(n::G__mushroom_wash, rt::import_from(crate::knowledge::cooking::ID, "_mushroom_wash")?);
    rt::gset(n::G__poach_fish, rt::import_from(crate::knowledge::cooking::ID, "_poach_fish")?);
    rt::gset(n::G__soggy_lunch, rt::import_from(crate::knowledge::cooking::ID, "_soggy_lunch")?);
    rt::gset(n::G__soup, rt::import_from(crate::knowledge::cooking::ID, "_soup")?);
    rt::gset(n::G__split, rt::import_from(crate::knowledge::cooking::ID, "_split")?);
    rt::gset(n::G__staple, rt::import_from(crate::knowledge::cooking::ID, "_staple")?);
    rt::gset(n::G__tea_reply, rt::import_from(crate::knowledge::cooking::ID, "_tea_reply")?);
    rt::gset(n::G__stuck_jar, rt::import_from(crate::knowledge::cooking::ID, "_stuck_jar")?);
    rt::gset(n::G__sugar_work, rt::import_from(crate::knowledge::cooking::ID, "_sugar_work")?);
    rt::gset(n::G__sweet_potato, rt::import_from(crate::knowledge::cooking::ID, "_sweet_potato")?);
    rt::gset(n::G__tenders_are_a_piece, rt::import_from(crate::knowledge::cooking::ID, "_tenders_are_a_piece")?);
    rt::gset(n::G__tenders_method, rt::import_from(crate::knowledge::cooking::ID, "_tenders_method")?);
    rt::gset(n::G__thighs, rt::import_from(crate::knowledge::cooking::ID, "_thighs")?);
    rt::gset(n::G__time_budget, rt::import_from(crate::knowledge::cooking::ID, "_time_budget")?);
    rt::gset(n::G__tin_answer, rt::import_from(crate::knowledge::cooking::ID, "_tin_answer")?);
    rt::gset(n::G__tough, rt::import_from(crate::knowledge::cooking::ID, "_tough")?);
    rt::gset(n::G__turkey, rt::import_from(crate::knowledge::cooking::ID, "_turkey")?);
    rt::gset(n::G__turkey_cut, rt::import_from(crate::knowledge::cooking::ID, "_turkey_cut")?);
    rt::gset(n::G__undercooked, rt::import_from(crate::knowledge::cooking::ID, "_undercooked")?);
    rt::gset(n::G__vegan_bake, rt::import_from(crate::knowledge::cooking::ID, "_vegan_bake")?);
    rt::gset(n::G__watery, rt::import_from(crate::knowledge::cooking::ID, "_watery")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::cooking::ID, "entry")?);
    rt::gset(n::G__EXTRA_BASICS, rt::k(K + 237).clone());
    rt::gset(n::G__EXTRA_GUARDS, rt::k(K + 238).clone());
    if !rt::contains(&rt::method(&rt::g_checked(crate::knowledge::cooking::n::G_NOT_WANTED, "NOT_WANTED")?, "get", &[rt::k(K + 21 /* fish */).clone(), rt::k(K + 6).clone()], &[])?, rt::k(K + 239 /* whole */))? {
        let w321 = rt::add(rt::k(K + 240), &rt::b(B::tuple, &[rt::method(&rt::g_checked(crate::knowledge::cooking::n::G_NOT_WANTED, "NOT_WANTED")?, "get", &[rt::k(K + 21 /* fish */).clone(), rt::k(K + 6).clone()], &[])?], &[])?)?;
        rt::set_index(&rt::g_checked(crate::knowledge::cooking::n::G_NOT_WANTED, "NOT_WANTED")?, rt::k(K + 21 /* fish */), w321)?;
    }
    let w322 = rt::add(&rt::b(B::tuple, &[rt::index(&rt::g_checked(n::G__EXTRA_GUARDS, "_EXTRA_GUARDS")?, rt::k(K + 241 /* rabbit */))?], &[])?, rt::k(K + 242))?;
    rt::set_index(&rt::g_checked(n::G__EXTRA_GUARDS, "_EXTRA_GUARDS")?, rt::k(K + 241 /* rabbit */), w322)?;
    let _ = rt::method(&rt::g_checked(crate::knowledge::cooking::n::G_NOT_WANTED, "NOT_WANTED")?, "update", &[rt::g_checked(n::G__EXTRA_GUARDS, "_EXTRA_GUARDS")?], &[])?;
    let w323 = rt::add(&rt::b(B::tuple, &[rt::g_checked(crate::knowledge::cooking::n::G_BASICS, "BASICS")?], &[])?, &rt::g_checked(n::G__EXTRA_BASICS, "_EXTRA_BASICS")?)?;
    rt::setattr(&V::Module(crate::knowledge::cooking::ID), "BASICS", w323)?;
    rt::gset(n::G__STAPLE_NAMES, rt::add(&rt::g_checked(n::G__STAPLE_NAMES, "_STAPLE_NAMES")?, &V::tuple({ let mut l324: Vec<V> = Vec::new();
    for x325 in rt::iter(&rt::g_checked(n::G__EXTRA_BASICS, "_EXTRA_BASICS")?)? {
    let u326 = rt::unpack(&x325, 2)?;
    let v__names = u326[0].clone();
    let v__reply = u326[1].clone();
    for x327 in rt::iter(&v__names)? {
    let v_name = x327;
    l324.push(v_name.clone());
    }
    }
l324 }))?);
    rt::gset(n::G__RICE_WAS_COOKED, rt::pattern(rt::k(K + 243), &V::Int(0))?);
    rt::gset(n::G__COOKED_RICE_KEEPS, rt::k(K + 244).clone());
    rt::gset(n::G__the_rice_was_cooked, rt::def(&SIG__the_rice_was_cooked, vec![], self::_the_rice_was_cooked));
    rt::gset(n::G__TAKEN_PERSON, rt::k(K + 245).clone());
    rt::gset(n::G__TAKING_SOMEBODY, rt::pattern(&rt::add(&rt::add(rt::k(K + 246), &rt::g_checked(n::G__TAKEN_PERSON, "_TAKEN_PERSON")?)?, rt::k(K + 247 /* (?!'s)\\b */))?, &V::Int(0))?);
    rt::gset(n::G__not_a_trip, rt::def(&SIG__not_a_trip, vec![], self::_not_a_trip));
    rt::gset(n::G__DAY_BEFORE, rt::k(K + 248).clone());
    rt::gset(n::G__ON_A_FLIGHT, rt::k(K + 249).clone());
    rt::gset(n::G__OTHER_PEOPLE_AT_LUNCH, rt::pattern(rt::k(K + 250), &V::Int(0))?);
    rt::gset(n::G__PACKED_LUNCH_NOUNS, rt::k(K + 251).clone());
    rt::gset(n::G__one_persons_lunch, rt::def(&SIG__one_persons_lunch, vec![], self::_one_persons_lunch));
    rt::gset(n::G__FREEZE_WORDS_NOT_IN_FACTS, rt::k(K + 252).clone());
    rt::gset(n::G__FREEZE_KEEPS_ITS_KEEPING, rt::k(K + 253).clone());
    rt::gset(n::G__FREEZE_FOOD_WORDS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::sub(&rt::bit_or(&V::set({ let mut t328 = rt::Set::default();
    for x329 in rt::iter(&rt::g_checked(n::G_FREEZE_FACTS, "FREEZE_FACTS")?)? {
    let u330 = rt::unpack(&x329, 2)?;
    let v__names = u330[0].clone();
    let v__fact = u330[1].clone();
    for x331 in rt::iter(&v__names)? {
    let v__name = x331;
    let y328 = rt::lower(&rt::str(&v__name))?;
    rt::set_put(&mut t328, y328)?;
    }
    }
t328 }), &rt::b(B::set, &[rt::g_checked(n::G__FREEZE_WORDS_NOT_IN_FACTS, "_FREEZE_WORDS_NOT_IN_FACTS")?], &[])?)?, &rt::b(B::set, &[rt::g_checked(n::G__FREEZE_KEEPS_ITS_KEEPING, "_FREEZE_KEEPS_ITS_KEEPING")?], &[])?)?], &[])?], &[])?);
    rt::gset(n::G__FREEZE_POINTING_WORDS, rt::k(K + 254).clone());
    rt::gset(n::G__FREEZE_ASKS, rt::k(K + 255).clone());
    rt::gset(n::G__AGE_WORDS, rt::k(K + 256).clone());
    rt::gset(n::G__open_wine, rt::def(&SIG__open_wine, vec![], self::_open_wine));
    rt::gset(n::G__SHORTAGE_ASK, rt::k(K + 257).clone());
    rt::gset(n::G__STAPLE_METHOD_AVOID, rt::k(K + 258).clone());
    rt::gset(n::G__porridge, rt::def(&SIG__porridge, vec![], self::_porridge));
    rt::gset(n::G_STOCK_BROWN, rt::k(K + 259).clone());
    rt::gset(n::G_STOCK_FISH, rt::k(K + 260).clone());
    rt::gset(n::G_STOCK_VEG, rt::k(K + 261).clone());
    rt::gset(n::G_STOCK_METHODS, rt::k(K + 262).clone());
    rt::gset(n::G_STOCK_KEEP, rt::k(K + 263).clone());
    rt::gset(n::G_STOCK_CUBES, rt::k(K + 264).clone());
    rt::gset(n::G_STOCK_CUBE_KEEP, rt::k(K + 265).clone());
    rt::gset(n::G_STOCK_SKIM, rt::k(K + 266).clone());
    rt::gset(n::G_STOCK_SLOW, rt::k(K + 267).clone());
    rt::gset(n::G_STOCK_FLAVOUR, rt::k(K + 268).clone());
    rt::gset(n::G_STOCK_HEALTH, rt::k(K + 269).clone());
    rt::gset(n::G_STOCK_AMOUNT, rt::k(K + 270).clone());
    rt::gset(n::G_STOCK_AVOID, rt::k(K + 271).clone());
    rt::gset(n::G__stock_answer, rt::def(&SIG__stock_answer, vec![], self::_stock_answer));
    rt::gset(n::G__SMOKE_THINGS, rt::k(K + 272).clone());
    rt::gset(n::G__SMOKE_REPLIES, rt::k(K + 273).clone());
    rt::gset(n::G__SMOKING_WORDS, rt::const_set(rt::k(K + 274), true));
    rt::gset(n::G__SMOKING_PHRASES, rt::k(K + 275).clone());
    rt::gset(n::G__asks_about_a_smoker, rt::def(&SIG__asks_about_a_smoker, vec![], self::_asks_about_a_smoker));
    rt::gset(n::G__smoke_food, rt::def(&SIG__smoke_food, vec![], self::_smoke_food));
    rt::gset(n::G_SHORT_OF_THE_HOUSE, rt::pattern(rt::k(K + 276), &V::Int(0))?);
    rt::gset(n::G__not_short_of, rt::def(&SIG__not_short_of, vec![], self::_not_short_of));
    rt::gset(n::G__make_it, rt::def(&SIG__make_it, vec![], self::_make_it));
    rt::gset(n::G__CHEESE_TROUBLE_WORDS, rt::k(K + 277).clone());
    rt::gset(n::G__CHEESE_KIND_KEEP, rt::k(K + 278).clone());
    rt::gset(n::G__the_kind_of_cheese_named, rt::def(&SIG__the_kind_of_cheese_named, vec![], self::_the_kind_of_cheese_named));
    rt::gset(n::G__not_a_serving_frame, rt::def(&SIG__not_a_serving_frame, vec![], self::_not_a_serving_frame));
    rt::gset(n::G__cheese_keep, rt::def(&SIG__cheese_keep, vec![], self::_cheese_keep));
    rt::gset(n::G_MAKE_IT_THICK, self::_make_it(&[rt::k(K + 279).clone(), rt::k(K + 280).clone()])?);
    rt::gset(n::G__OATS_HEALTH, rt::k(K + 281).clone());
    rt::gset(n::G__overnight_oats, rt::def(&SIG__overnight_oats, vec![], self::_overnight_oats));
    rt::gset(n::G__OVERNIGHT_OATS_RECIPE, rt::k(K + 282).clone());
    rt::gset(n::G_NO_SUGAR, rt::k(K + 283).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_TEA_MILK_ORDER, rt::k(K + 284).clone());
    rt::gset(n::G_TEA_MILK_KIND, rt::k(K + 285).clone());
    rt::gset(n::G_TEA_MILK_AMOUNT, rt::k(K + 286).clone());
    rt::gset(n::G_TEA_MILK_PLANT, rt::k(K + 287).clone());
    rt::gset(n::G_TEA_MILK_AMOUNT_ASKS, rt::k(K + 288).clone());
    rt::gset(n::G_TEA_MILK_KIND_ASKS, rt::k(K + 289).clone());
    rt::gset(n::G_TEA_MILK_PLANT_SAID, rt::k(K + 290).clone());
    rt::gset(n::G_TEA_MILK_ASK, rt::k(K + 291).clone());
    rt::gset(n::G__TEA_MILK_DISH, rt::k(K + 292).clone());
    rt::gset(n::G__TEA_MILK_PAN, rt::add(&rt::g_checked(n::G__TEA_MILK_DISH, "_TEA_MILK_DISH")?, rt::k(K + 293))?);
    rt::gset(n::G__TEA_MILK_BREW, rt::k(K + 294).clone());
    rt::gset(n::G__a_thread_of_a_pan, rt::def(&SIG__a_thread_of_a_pan, vec![], self::_a_thread_of_a_pan));
    rt::gset(n::G_MILK_FOR_COFFEE_KIND, rt::k(K + 295).clone());
    rt::gset(n::G_MILK_FOR_COFFEE_AMOUNT, rt::k(K + 296).clone());
    rt::gset(n::G_MILK_FOR_COFFEE_SPLIT, rt::k(K + 297).clone());
    rt::gset(n::G__the_milk_for_a_coffee, rt::def(&SIG__the_milk_for_a_coffee, vec![], self::_the_milk_for_a_coffee));
    rt::gset(n::G__tea_milk_reply, rt::def(&SIG__tea_milk_reply, vec![], self::_tea_milk_reply));
    rt::gset(n::G_SWAP_NOT_A_MEAL, rt::k(K + 298).clone());
    rt::gset(n::G__A_SUPPLY_VERB, rt::k(K + 299).clone());
    rt::gset(n::G__A_ITS_OWN_FAULT, rt::k(K + 300).clone());
    rt::gset(n::G__A_WITHOUT_SUBJECT, rt::k(K + 301).clone());
    rt::gset(n::G__an_outcome, rt::def(&SIG__an_outcome, vec![], self::_an_outcome));
    rt::gset(n::G__a_swap_and_not_a_step, rt::def(&SIG__a_swap_and_not_a_step, vec![], self::_a_swap_and_not_a_step));
    rt::gset(n::G__swap, rt::def(&SIG__swap, vec![], self::_swap));
    rt::gset(n::G__said_to_be_missing, rt::def(&SIG__said_to_be_missing, vec![], self::_said_to_be_missing));
    rt::gset(n::G__leaves_out, rt::def(&SIG__leaves_out, vec![], self::_leaves_out));
    rt::gset(n::G_BREAD_KEEP, rt::k(K + 302).clone());
    rt::gset(n::G_BREAD_LIFE, rt::k(K + 303).clone());
    rt::gset(n::G_BREAD_DATED, rt::k(K + 304).clone());
    rt::gset(n::G__A_SEASON_OF_A_SHOW, rt::pattern(rt::k(K + 305), &V::Int(0))?);
    rt::gset(n::G__not_a_season_of_a_show, rt::def(&SIG__not_a_season_of_a_show, vec![], self::_not_a_season_of_a_show));
    rt::gset(n::G__bread_kept, rt::def(&SIG__bread_kept, vec![], self::_bread_kept));
    rt::gset(n::G_NO_SANDWICH, rt::k(K + 306).clone());
    rt::gset(n::G__NO_SANDWICH_KID_ITEMS, rt::k(K + 307).clone());
    rt::gset(n::G__NO_SANDWICH_ADULT_ITEMS, rt::k(K + 308).clone());
    rt::gset(n::G__a_lunchbox_without, rt::def(&SIG__a_lunchbox_without, vec![], self::_a_lunchbox_without));
    rt::gset(n::G_CHILD_NAMES, rt::b(B::frozenset, &[rt::k(K + 309).clone()], &[])?);
    rt::gset(n::G_CHILDS_LUNCH_WORDS, rt::k(K + 310).clone());
    rt::gset(n::G__lunch_is_for_a_child, rt::def(&SIG__lunch_is_for_a_child, vec![], self::_lunch_is_for_a_child));
    rt::gset(n::G__said_no_sandwich, rt::def(&SIG__said_no_sandwich, vec![], self::_said_no_sandwich));
    rt::gset(n::G__lunch_ideas_after_a_no, rt::def(&SIG__lunch_ideas_after_a_no, vec![], self::_lunch_ideas_after_a_no));
    rt::gset(n::G__no_sandwich_lunch, rt::def(&SIG__no_sandwich_lunch, vec![], self::_no_sandwich_lunch));
    rt::gset(n::G__coffee_late, rt::def(&SIG__coffee_late, vec![], self::_coffee_late));
    rt::gset(n::G_NOT_A_KEEPING_ASK, rt::k(K + 311).clone());
    rt::gset(n::G__COOKING_CLOCK, rt::pattern(rt::k(K + 312 /* \\bhow long\\b[^.?!]*?\\btak(?:e|es|en|ing)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_KEPT_THING, rt::pattern(rt::k(K + 313), &V::Int(0))?);
    rt::gset(n::G__MAKE_IT_ASK, rt::pattern(rt::k(K + 314), &V::Int(0))?);
    rt::gset(n::G__not_a_make_it_ask, rt::def(&SIG__not_a_make_it_ask, vec![], self::_not_a_make_it_ask));
    rt::gset(n::G__not_a_cooking_time, rt::def(&SIG__not_a_cooking_time, vec![], self::_not_a_cooking_time));
    rt::gset(n::G_KEEPING_WORDS, rt::k(K + 315).clone());
    rt::gset(n::G_STORE_ASKS, rt::k(K + 316).clone());
    rt::gset(n::G__BREAST_MILK, rt::k(K + 317).clone());
    rt::gset(n::G__milk_keep, rt::def(&SIG__milk_keep, vec![], self::_milk_keep));
    rt::gset(n::G__BAKE_KEEPING_SHAPED, rt::add(&V::tuple({ let mut l332: Vec<V> = Vec::new();
    for x333 in rt::iter(&rt::g_checked(n::G__BAKE_KEEPING, "_BAKE_KEEPING")?)? {
    let v_word = x333;
    if !!rt::contains(rt::k(K + 318), &v_word)? { continue; }
    l332.push(v_word.clone());
    }
l332 }), &rt::g_checked(n::G__BAKE_KEEP_SHAPES, "_BAKE_KEEP_SHAPES")?)?);
    rt::gset(n::G__DRINK_NAMES, rt::k(K + 319).clone());
    rt::gset(n::G__ASK_WORDS, rt::k(K + 320).clone());
    rt::gset(n::G__DOSE_WORDS, rt::k(K + 321).clone());
    rt::gset(n::G__COOKING_WORDS, rt::k(K + 322).clone());
    rt::gset(n::G_not_a_cup_of_tea, rt::def(&SIG_not_a_cup_of_tea, vec![], self::not_a_cup_of_tea));
    rt::gset(n::G__SNACK_OPTIONS, rt::k(K + 323).clone());
    rt::gset(n::G__SNACK_FAMILY_OF, V::dict(rt::Dict::default()));
    'l336: for x335 in rt::iter(rt::k(K + 324))? {
        let w337 = x335;
        let u337 = rt::unpack(&w337, 2)?;
        rt::gset(n::G__tag, u337[0].clone());
        rt::gset(n::G__named, u337[1].clone());
        'l339: for x338 in rt::iter(&rt::split(&rt::g_checked(n::G__named, "_named")?)?)? {
            rt::gset(n::G__word, x338);
            let w340 = rt::g_checked(n::G__tag, "_tag")?;
            rt::set_index(&rt::g_checked(n::G__SNACK_FAMILY_OF, "_SNACK_FAMILY_OF")?, &rt::g_checked(n::G__word, "_word")?, w340)?;
        }
    }
    rt::gset(n::G__a_snack, rt::def(&SIG__a_snack, vec![], self::_a_snack));
    rt::gset(n::G__not_the_flat_you_live_in_bake, rt::g(crate::knowledge::lookup::n::G_not_the_flat_you_live_in));
    rt::gset(n::G__COFFEE_LEADS, rt::k(K + 325).clone());
    rt::gset(n::G__THE_MILK_ONLY, rt::k(K + 326).clone());
    rt::gset(n::G__a_coffee, rt::def(&SIG__a_coffee, vec![], self::_a_coffee));
    rt::gset(n::G__COFFEE_MILK_TAIL, rt::k(K + 327).clone());
    rt::gset(n::G__THE_FROTH_CARD, rt::k(K + 328).clone());
    rt::gset(n::G__tins_keep, rt::def(&SIG__tins_keep, vec![], self::_tins_keep));
    rt::gset(n::G__tomato_sauce, rt::def(&SIG__tomato_sauce, vec![], self::_tomato_sauce));
    rt::gset(n::G_freeze_cooked_answer, rt::def(&SIG_freeze_cooked_answer, vec![], self::freeze_cooked_answer));
    rt::gset(n::G_FREEZE_DISH_TIMES, rt::k(K + 329).clone());
    rt::gset(n::G_FREEZE_COOKED_STEP, rt::k(K + 330).clone());
    rt::gset(n::G__freeze_cooked, rt::def(&SIG__freeze_cooked, vec![], self::_freeze_cooked));
    rt::gset(n::G__HOT_SAID, rt::pattern(rt::k(K + 331), &V::Int(2))?);
    rt::gset(n::G__a_hot_thing_is_being_set_down, rt::def(&SIG__a_hot_thing_is_being_set_down, vec![], self::_a_hot_thing_is_being_set_down));
    rt::gset(n::G__BATTER, rt::k(K + 332).clone());
    rt::gset(n::G__BATTER_IN_A_TIN, rt::k(K + 333).clone());
    rt::gset(n::G__BATTER_IN_AN_IRON, rt::k(K + 334).clone());
    rt::gset(n::G__LOAF, rt::k(K + 335).clone());
    rt::gset(n::G__out_of_the_tin, rt::def(&SIG__out_of_the_tin, vec![], self::_out_of_the_tin));
    rt::gset(n::G__a_batter_that_sticks, rt::def(&SIG__a_batter_that_sticks, vec![], self::_a_batter_that_sticks));
    rt::gset(n::G__STUCK_TO_A_PAN, rt::k(K + 336).clone());
    rt::gset(n::G__FROZEN_SAID, rt::b(B::frozenset, &[rt::k(K + 337).clone()], &[])?);
    rt::gset(n::G__a_frozen_pizza, rt::def(&SIG__a_frozen_pizza, vec![], self::_a_frozen_pizza));
    rt::gset(n::G_SLICE_METHOD, rt::k(K + 338).clone());
    rt::gset(n::G_SLICE_THICK, rt::k(K + 339).clone());
    rt::gset(n::G_SLICE_WARM, rt::k(K + 340).clone());
    rt::gset(n::G_STALE_FAST, rt::k(K + 341).clone());
    rt::gset(n::G__A_PORTION_OF_SLICES, rt::pattern(rt::k(K + 342), &V::Int(0))?);
    rt::gset(n::G__STICKING_A_CUT, rt::pattern(rt::k(K + 343 /* \\b(?:how|why|should|which way|what is the best way)\\b */), &V::Int(0))?);
    rt::gset(n::G__bread_sliced, rt::def(&SIG__bread_sliced, vec![], self::_bread_sliced));
    rt::gset(n::G__no_named_food, rt::def(&SIG__no_named_food, vec![], self::_no_named_food));
    rt::gset(n::G__PORRIDGE_SALT, rt::k(K + 344).clone());
    rt::gset(n::G__PORRIDGE_BLAND, rt::k(K + 345).clone());
    rt::gset(n::G__porridge_fault, rt::def(&SIG__porridge_fault, vec![], self::_porridge_fault));
    rt::gset(n::G__HOT_PAN_TAKES, rt::k(K + 346).clone());
    rt::gset(n::G__HOT_PAN_REFUSES, rt::k(K + 347).clone());
    rt::gset(n::G__HOT_PAN_CAN, rt::k(K + 348).clone());
    rt::gset(n::G__HOT_PAN_NOT, rt::k(K + 349).clone());
    rt::gset(n::G__HOT_PAN_TIP, rt::k(K + 350).clone());
    rt::gset(n::G__a_hot_pan_surface, rt::def(&SIG__a_hot_pan_surface, vec![], self::_a_hot_pan_surface));
    rt::gset(n::G__the_hot_pan_place, rt::def(&SIG__the_hot_pan_place, vec![], self::_the_hot_pan_place));
    rt::gset(n::G_something_to_bake_in_the_oven, rt::def(&SIG_something_to_bake_in_the_oven, vec![], self::something_to_bake_in_the_oven));
    rt::gset(n::G__ROAST_BURNT, rt::k(K + 351).clone());
    rt::gset(n::G__ROAST_STUCK, rt::k(K + 352).clone());
    rt::gset(n::G__ROAST_HARD, rt::k(K + 353).clone());
    rt::gset(n::G__JOINT_WORDS, rt::k(K + 354).clone());
    rt::gset(n::G__A_JOINT_TIMING, rt::pattern(rt::k(K + 355), &V::Int(0))?);
    rt::gset(n::G__A_FAT_WORD, rt::pattern(rt::k(K + 356 /* \\bfat\\b|\\bdripping\\b|\\bdrippings\\b|\\blard\\b|\\btallow\\b */), &V::Int(0))?);
    rt::gset(n::G__not_the_joint_timing, rt::def(&SIG__not_the_joint_timing, vec![], self::_not_the_joint_timing));
    rt::gset(n::G__roast_potatoes, rt::def(&SIG__roast_potatoes, vec![], self::_roast_potatoes));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i341: Vec<V> = Vec::new();
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 357 /* a-batter-that-sticks */).clone(), V::tuple(vec![rt::g_checked(n::G__BATTER, "_BATTER")?, rt::k(K + 358).clone()]), rt::g(n::G__a_batter_that_sticks)], &[("bias", V::Int(2)), ("avoid", rt::k(K + 359).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 360 /* slow-cooker-left-on */).clone(), rt::k(K + 361).clone(), rt::k(K + 362).clone()], &[("avoid", rt::k(K + 363).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 364 /* burnt-toast */).clone(), rt::k(K + 365).clone(), rt::k(K + 366).clone()], &[("avoid", rt::k(K + 367).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 368 /* cracked-egg */).clone(), rt::k(K + 369).clone(), rt::k(K + 370).clone()], &[("avoid", rt::k(K + 371).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 372 /* crack-egg */).clone(), rt::k(K + 373).clone(), rt::k(K + 374).clone()], &[("avoid", rt::k(K + 375).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 376 /* broken-yolk */).clone(), rt::k(K + 377).clone(), rt::k(K + 378).clone()], &[("avoid", rt::k(K + 379).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 380 /* separate-egg */).clone(), rt::k(K + 381).clone(), rt::k(K + 382).clone()], &[("avoid", rt::k(K + 383).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 384 /* meringue-stiffen */).clone(), rt::k(K + 385).clone(), rt::k(K + 386).clone()], &[("avoid", rt::k(K + 387).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 388 /* hummus-grainy */).clone(), rt::k(K + 389).clone(), rt::k(K + 390).clone()], &[("avoid", rt::k(K + 391).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 392 /* freeze-hummus */).clone(), rt::k(K + 393).clone(), rt::k(K + 394).clone()], &[("avoid", rt::k(K + 395).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 396 /* roast-cauliflower */).clone(), rt::k(K + 397).clone(), rt::k(K + 398).clone()], &[("avoid", rt::k(K + 399).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 400 /* bake-fruit */).clone(), rt::k(K + 401).clone(), rt::g(crate::knowledge::cooking::n::G__bake_fruit)], &[("avoid", rt::k(K + 402).clone()), ("ask", rt::k(K + 403).clone()), ("guard", rt::g(crate::knowledge::cooking::n::G__a_soft_fruit_is_still_a_cooking_question))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 404 /* slow-roast */).clone(), rt::k(K + 405).clone(), rt::k(K + 406).clone()], &[("avoid", rt::k(K + 407).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 408 /* non-stick-pan */).clone(), rt::k(K + 409).clone(), rt::g(crate::knowledge::cooking::n::G__non_stick_pan)], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 410 /* cast-iron-pan */).clone(), rt::k(K + 411).clone(), rt::k(K + 412).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 413).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 414 /* season-new-pan */).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone()], &[("avoid", rt::k(K + 417).clone()), ("guard", rt::g(n::G__not_a_season_of_a_show)), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 418 /* burnt-smell */).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 421 /* simmer-or-boil */).clone(), rt::k(K + 422).clone(), rt::k(K + 423).clone()], &[("avoid", rt::k(K + 424).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 425 /* learn-to-cook */).clone(), rt::k(K + 426).clone(), rt::g(crate::knowledge::cooking::n::G__learn_to_cook)], &[("avoid", rt::k(K + 427).clone()), ("bias", V::Int(-2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 428 /* first-curry */).clone(), rt::k(K + 429).clone(), rt::k(K + 430).clone()], &[("avoid", rt::k(K + 431).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 432 /* pudding-store-cupboard */).clone(), rt::k(K + 433).clone(), rt::k(K + 434).clone()], &[("avoid", rt::k(K + 435).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 436 /* rice-sticky */).clone(), rt::k(K + 437).clone(), rt::k(K + 438).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 439 /* sticky-rice */).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone()], &[("avoid", rt::k(K + 442).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 443 /* rice-leftover */).clone(), rt::k(K + 444).clone(), rt::k(K + 445).clone()], &[("avoid", rt::k(K + 446).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 447 /* rice-left-out */).clone(), rt::k(K + 448).clone(), rt::k(K + 449).clone()], &[("avoid", rt::k(K + 450).clone()), ("guard", rt::g(crate::knowledge::freshness::n::G_soak_but_not_left_out))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 451 /* rice-soak */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone()], &[("avoid", rt::k(K + 454).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 455 /* pasta-soak */).clone(), rt::k(K + 456).clone(), rt::k(K + 457).clone()], &[("avoid", rt::k(K + 458).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 459 /* pasta-rinse */).clone(), rt::k(K + 460).clone(), rt::k(K + 461).clone()], &[("avoid", rt::k(K + 462).clone()), ("ask", rt::k(K + 463).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 464 /* pasta-drain */).clone(), rt::k(K + 465).clone(), rt::k(K + 466).clone()], &[("avoid", rt::k(K + 467).clone()), ("ask", rt::k(K + 468).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 469 /* soak-nuts */).clone(), rt::k(K + 470).clone(), rt::k(K + 471).clone()], &[("avoid", rt::k(K + 472).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 473 /* pasta-left-out */).clone(), rt::k(K + 474).clone(), rt::k(K + 475).clone()], &[("avoid", rt::k(K + 476).clone()), ("guard", rt::g(crate::knowledge::freshness::n::G_soak_but_not_left_out))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 477 /* fridge-hot-food */).clone(), rt::k(K + 478).clone(), rt::k(K + 479).clone()], &[("avoid", rt::k(K + 480).clone()), ("bias", V::Int(2)), ("guard", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok({ let o342 = V::Bool(!rt::truthy(&rt::get(&v_reading, rt::k(K + 481 /* kept */))?)); if !rt::truthy(&o342) { o342 } else { crate::knowledge::freshness::a_cooling_question_not_a_keeping_one(&[v_reading.clone()])? } })
}) })])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 482 /* bbq-sticking */).clone(), rt::k(K + 483).clone(), rt::k(K + 484).clone()], &[("avoid", rt::k(K + 485).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 486 /* rice-cooked-tomorrow */).clone(), rt::k(K + 487).clone(), rt::g_checked(n::G__COOKED_RICE_KEEPS, "_COOKED_RICE_KEEPS")?], &[("avoid", rt::k(K + 488).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 489 /* rice-cooked-still-ok */).clone(), rt::k(K + 490).clone(), rt::g_checked(n::G__COOKED_RICE_KEEPS, "_COOKED_RICE_KEEPS")?], &[("avoid", rt::k(K + 491).clone()), ("bias", V::Int(2)), ("guard", rt::g(n::G__the_rice_was_cooked))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 492 /* rice-storage */).clone(), rt::k(K + 493).clone(), rt::k(K + 494).clone()], &[("avoid", rt::k(K + 495).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 496 /* pasta-portion */).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone()], &[("avoid", rt::k(K + 499).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 500 /* pasta-water */).clone(), rt::k(K + 501).clone(), rt::k(K + 502).clone()], &[("avoid", rt::k(K + 503).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 504 /* slow-cooker-burning */).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone()], &[("avoid", rt::k(K + 507).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 508 /* rice-portion */).clone(), rt::k(K + 509).clone(), rt::k(K + 510).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 511 /* rice-water */).clone(), rt::k(K + 512).clone(), rt::g(crate::knowledge::cooking::n::G__rice_time)], &[("avoid", rt::k(K + 513).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 514 /* quinoa */).clone(), rt::k(K + 515).clone(), rt::k(K + 516).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 517 /* porridge */).clone(), rt::k(K + 518).clone(), rt::g(n::G__porridge)], &[("avoid", rt::k(K + 519).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 520 /* porridge-fault */).clone(), rt::k(K + 521).clone(), rt::g(n::G__porridge_fault)], &[("avoid", rt::k(K + 522).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 523 /* overnight-oats */).clone(), rt::k(K + 524).clone(), rt::g(n::G__overnight_oats)], &[("avoid", rt::k(K + 525).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 526 /* couscous */).clone(), rt::k(K + 527).clone(), rt::k(K + 528).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 529 /* pasta-salt */).clone(), rt::k(K + 530).clone(), rt::k(K + 531).clone()], &[("avoid", rt::k(K + 532).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 533 /* pasta-cook */).clone(), rt::k(K + 534).clone(), rt::g(crate::knowledge::cooking::n::G__pasta_cook)], &[("avoid", rt::add(&rt::add(&V::tuple({ let mut i343: Vec<V> = Vec::new();
i343.push(rt::k(K + 535 /* portion */).clone());
i343.push(rt::k(K + 536 /* portions */).clone());
i343.push(rt::k(K + 537 /* per person */).clone());
i343.push(rt::k(K + 78 /* how much */).clone());
i343.push(rt::k(K + 538 /* serving */).clone());
i343.push(rt::k(K + 539 /* boil over */).clone());
i343.push(rt::k(K + 540 /* boils over */).clone());
i343.push(rt::k(K + 541 /* boiling over */).clone());
i343.push(rt::k(K + 542 /* boiled over */).clone());
i343.push(rt::k(K + 543 /* overflow */).clone());
i343.push(rt::k(K + 544 /* overflows */).clone());
i343.push(rt::k(K + 545 /* spill */).clone());
i343.push(rt::k(K + 546 /* spills */).clone());
i343.push(rt::k(K + 547 /* spilling */).clone());
i343.push(rt::k(K + 548 /* spilled */).clone());
i343.push(rt::k(K + 549 /* spilt */).clone());
i343.push(rt::k(K + 550 /* sticks to the pan */).clone());
i343.push(rt::k(K + 551 /* stuck to the pan */).clone());
i343.push(rt::k(K + 552 /* sticking to the pan */).clone());
i343.push(rt::k(K + 553 /* glued to the pan */).clone());
i343.push(rt::k(K + 554 /* bottom of the pan */).clone());
i343.push(rt::k(K + 555 /* bottom of my pan */).clone());
i343.push(rt::k(K + 556 /* saucepan */).clone());
i343.push(rt::k(K + 42 /* fridge */).clone());
i343.push(rt::k(K + 557 /* in the fridge */).clone());
i343.push(rt::k(K + 558 /* leftover */).clone());
i343.push(rt::k(K + 559 /* left over */).clone());
i343.push(rt::k(K + 560 /* next day */).clone());
i343.push(rt::k(K + 45 /* gone off */).clone());
i343.extend(rt::collect(&rt::g_checked(n::G__DAY_BEFORE, "_DAY_BEFORE")?)?);
i343.push(rt::k(K + 561 /* for tomorrow */).clone());
i343.push(rt::k(K + 562 /* until tomorrow */).clone());
i343.push(rt::k(K + 563 /* til tomorrow */).clone());
i343.push(rt::k(K + 564 /* till tomorrow */).clone());
i343.push(rt::k(K + 565 /* ok tomorrow */).clone());
i343.push(rt::k(K + 566 /* okay tomorrow */).clone());
i343.push(rt::k(K + 567 /* still ok tomorrow */).clone());
i343.push(rt::k(K + 568 /* tomorrow ok */).clone());
i343.push(rt::k(K + 569 /* ok overnight */).clone());
i343.push(rt::k(K + 570 /* okay overnight */).clone());
i343.push(rt::k(K + 571 /* still ok overnight */).clone());
i343.push(rt::k(K + 572 /* ok the next day */).clone());
i343.push(rt::k(K + 573 /* okay the next day */).clone());
i343.push(rt::k(K + 574 /* keep overnight */).clone());
i343.push(rt::k(K + 575 /* store overnight */).clone());
i343.push(rt::k(K + 576 /* in the fridge overnight */).clone());
i343.push(rt::k(K + 577 /* overnight in the fridge */).clone());
i343.push(rt::k(K + 578 /* left out overnight */).clone());
i343.push(rt::k(K + 579 /* sat out overnight */).clone());
i343.push(rt::k(K + 32 /* keep it */).clone());
i343.push(rt::k(K + 580 /* keep the rest */).clone());
i343.push(rt::k(K + 581 /* keep leftovers */).clone());
i343.push(rt::k(K + 582 /* keep leftover */).clone());
i343.push(rt::k(K + 583 /* store it */).clone());
i343.push(rt::k(K + 34 /* storing */).clone());
i343.push(rt::k(K + 584 /* store the rest */).clone());
i343.push(rt::k(K + 585 /* stored */).clone());
i343.push(rt::k(K + 586 /* keep cooked */).clone());
i343.push(rt::k(K + 587 /* keeps cooked */).clone());
i343.push(rt::k(K + 588 /* keeping cooked */).clone());
i343.push(rt::k(K + 589 /* kept cooked */).clone());
i343.push(rt::k(K + 590 /* keep the cooked */).clone());
i343.push(rt::k(K + 591 /* store cooked */).clone());
i343.push(rt::k(K + 592 /* stores cooked */).clone());
i343.push(rt::k(K + 593 /* storing cooked */).clone());
i343.push(rt::k(K + 594 /* stored cooked */).clone());
i343.push(rt::k(K + 595 /* store the cooked */).clone());
i343.push(rt::k(K + 37 /* freeze */).clone());
i343.push(rt::k(K + 39 /* freezing */).clone());
i343.push(rt::k(K + 40 /* frozen */).clone());
i343.push(rt::k(K + 41 /* freezer */).clone());
i343.push(rt::k(K + 596 /* defrost */).clone());
i343.push(rt::k(K + 597 /* defrosting */).clone());
i343.push(rt::k(K + 598 /* bake */).clone());
i343.push(rt::k(K + 599 /* baked */).clone());
i343.push(rt::k(K + 600 /* oven */).clone());
i343.push(rt::k(K + 601 /* baking */).clone());
i343.push(rt::k(K + 35 /* last */).clone());
i343.push(rt::k(K + 36 /* lasts */).clone());
i343.push(rt::k(K + 602 /* lasting */).clone());
i343.push(rt::k(K + 603 /* days */).clone());
i343.push(rt::k(K + 604 /* day */).clone()); i343 }), &rt::g_checked(n::G__MEAL_ASK_AVOID, "_MEAL_ASK_AVOID")?)?, &rt::g_checked(n::G_WANT_SOMETHING_ELSE, "WANT_SOMETHING_ELSE")?)?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 605 /* pasta-keep */).clone(), rt::k(K + 606).clone(), rt::k(K + 607).clone()], &[("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?), ("bias", V::Int(1)), ("avoid", rt::add(rt::k(K + 608), &rt::g_checked(n::G_KEEP_QUALITY_WORDS, "KEEP_QUALITY_WORDS")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 609 /* pasta-sauce */).clone(), rt::k(K + 610).clone(), rt::g(n::G__tomato_sauce)], &[("avoid", rt::k(K + 611).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 612 /* egg-cook */).clone(), rt::k(K + 613).clone(), rt::k(K + 614).clone()], &[("avoid", rt::k(K + 615).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 616 /* egg-boil */).clone(), rt::k(K + 617).clone(), rt::k(K + 618).clone()], &[("avoid", rt::add(rt::k(K + 619), &rt::g_checked(n::G__NUTRIENT_ASK_WORDS, "_NUTRIENT_ASK_WORDS")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 620 /* egg-boil-soft */).clone(), rt::k(K + 621).clone(), rt::k(K + 622).clone()], &[("bias", V::Int(1)), ("avoid", rt::add(rt::k(K + 623), &rt::g_checked(n::G__NUTRIENT_ASK_WORDS, "_NUTRIENT_ASK_WORDS")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 624 /* egg-crack-boiling */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone()], &[("ask", rt::k(K + 627).clone()), ("avoid", rt::k(K + 628).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 629 /* egg-scramble */).clone(), rt::k(K + 630).clone(), rt::g(crate::knowledge::cooking::n::G__scramble)], &[("avoid", rt::k(K + 631).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 632 /* egg-poach */).clone(), rt::k(K + 633).clone(), rt::k(K + 634).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 635 /* egg-fresh */).clone(), rt::k(K + 636).clone(), rt::g(crate::knowledge::cooking::n::G__eggs)], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 637 /* omelette */).clone(), rt::k(K + 638).clone(), rt::k(K + 639).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 640 /* creme-anglaise */).clone(), V::tuple(vec![rt::g_checked(n::G__EGG_SAUCE, "_EGG_SAUCE")?, rt::k(K + 641).clone()]), rt::k(K + 642).clone()], &[("avoid", rt::k(K + 643).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 644 /* egg-dish-fault */).clone(), V::tuple(vec![rt::g_checked(n::G__EGG_DISH, "_EGG_DISH")?, rt::g_checked(n::G__EGG_FAULT, "_EGG_FAULT")?]), rt::g(crate::knowledge::cooking::n::G__egg_fault)], &[("avoid", rt::k(K + 645).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 646 /* chicken-done */).clone(), rt::k(K + 647).clone(), rt::k(K + 648).clone()], &[("bias", V::Int(1)), ("ask", rt::k(K + 649).clone()), ("avoid", rt::k(K + 650).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 651 /* roast-chicken */).clone(), rt::k(K + 652).clone(), rt::g(crate::knowledge::cooking::n::G__chicken_time)], &[("avoid", rt::add(&rt::add(rt::k(K + 653), &rt::g_checked(n::G_WANT_SOMETHING_ELSE, "WANT_SOMETHING_ELSE")?)?, &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 654 /* chicken-tenders */).clone(), rt::k(K + 655).clone(), rt::g(crate::knowledge::cooking::n::G__tenders_method)], &[("guard", rt::g(crate::knowledge::cooking::n::G__tenders_are_a_piece)), ("bias", V::Int(3)), ("avoid", rt::k(K + 656).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 657 /* chicken-stuffed */).clone(), rt::k(K + 658).clone(), rt::k(K + 659).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 660 /* chicken-breast */).clone(), rt::k(K + 661).clone(), rt::k(K + 662).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 663 /* chicken-thighs */).clone(), rt::k(K + 664).clone(), rt::g(crate::knowledge::cooking::n::G__thighs)], &[("bias", V::Int(1)), ("avoid", rt::k(K + 665).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 666 /* chicken-legs */).clone(), rt::k(K + 667).clone(), rt::g(crate::knowledge::cooking::n::G__legs)], &[("bias", V::Int(1)), ("avoid", rt::k(K + 668).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 669 /* chicken-defrost */).clone(), rt::k(K + 670).clone(), rt::k(K + 671).clone()], &[("avoid", rt::k(K + 672).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 673 /* chicken-storage */).clone(), rt::k(K + 674).clone(), rt::k(K + 675).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?, rt::k(K + 676))?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 677 /* chicken-pink */).clone(), rt::k(K + 678).clone(), rt::k(K + 679).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?, rt::k(K + 680))?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 681 /* pork-pink */).clone(), rt::k(K + 682).clone(), rt::k(K + 683).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?, rt::k(K + 684))?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 685 /* mince-pink */).clone(), rt::k(K + 686).clone(), rt::k(K + 687).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?, rt::k(K + 688))?), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 689 /* fish-raw */).clone(), rt::k(K + 690).clone(), rt::k(K + 691).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?, rt::k(K + 692))?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 693 /* fix-falls-apart */).clone(), V::tuple(vec![rt::g_checked(n::G_COMING_APART, "COMING_APART")?, rt::add(&rt::g_checked(n::G__FOOD, "_FOOD")?, rt::k(K + 694))?]), rt::g(crate::knowledge::cooking::n::G__falls_apart)], &[("bias", V::Int(1)), ("avoid", rt::add(&rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?, rt::k(K + 695))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 696 /* roast-shopping */).clone(), rt::k(K + 697).clone(), rt::g(crate::knowledge::cooking::n::G__roast_shopping)], &[("bias", V::Int(1)), ("avoid", V::tuple({ let mut i344: Vec<V> = Vec::new();
i344.push(rt::k(K + 698 /* wine */).clone());
i344.push(rt::k(K + 80 /* how long */).clone());
i344.push(rt::k(K + 558 /* leftover */).clone());
i344.push(rt::k(K + 559 /* left over */).clone());
i344.push(rt::k(K + 37 /* freeze */).clone());
i344.push(rt::k(K + 40 /* frozen */).clone());
i344.push(rt::k(K + 42 /* fridge */).clone());
i344.push(rt::k(K + 699 /* tin */).clone());
i344.push(rt::k(K + 700 /* tray */).clone());
i344.push(rt::k(K + 701 /* pan */).clone());
i344.push(rt::k(K + 702 /* dish */).clone());
i344.push(rt::k(K + 703 /* sauce */).clone());
i344.push(rt::k(K + 704 /* gravy granules */).clone());
i344.push(rt::k(K + 705 /* vegan */).clone());
i344.push(rt::k(K + 706 /* veggie */).clone());
i344.push(rt::k(K + 707 /* vegetarian */).clone());
i344.push(rt::k(K + 708 /* no meat */).clone());
i344.push(rt::g_checked(n::G_MEATLESS_ROAST, "MEATLESS_ROAST")?);
i344.push(rt::k(K + 709 /* allergy */).clone());
i344.push(rt::k(K + 710 /* allergic */).clone());
i344.push(rt::k(K + 84 /* minutes */).clone());
i344.push(rt::k(K + 711 /* longer */).clone());
i344.push(rt::k(K + 712 /* another */).clone());
i344.push(rt::k(K + 713 /* resting */).clone());
i344.push(rt::k(K + 714 /* rest */).clone());
i344.push(rt::k(K + 715 /* done */).clone());
i344.push(rt::k(K + 716 /* gas mark */).clone());
i344.push(rt::k(K + 717 /* temperature */).clone());
i344.push(rt::k(K + 600 /* oven */).clone());
i344.push(rt::k(K + 603 /* days */).clone());
i344.push(rt::k(K + 718 /* weeks */).clone());
i344.push(rt::k(K + 719 /* when */).clone());
i344.push(rt::k(K + 720 /* before */).clone());
i344.push(rt::k(K + 721 /* early */).clone());
i344.push(rt::k(K + 722 /* advance */).clone());
i344.push(rt::k(K + 723 /* order */).clone());
i344.push(rt::k(K + 724 /* potato */).clone());
i344.push(rt::k(K + 725 /* potatoes */).clone());
i344.push(rt::k(K + 726 /* carrot */).clone());
i344.push(rt::k(K + 727 /* carrots */).clone());
i344.push(rt::k(K + 728 /* parsnip */).clone());
i344.push(rt::k(K + 729 /* parsnips */).clone());
i344.push(rt::k(K + 730 /* sprout */).clone());
i344.push(rt::k(K + 731 /* sprouts */).clone());
i344.push(rt::k(K + 732 /* cabbage */).clone());
i344.push(rt::k(K + 733 /* broccoli */).clone());
i344.push(rt::k(K + 734 /* peas */).clone());
i344.push(rt::k(K + 735 /* cauliflower */).clone());
i344.push(rt::k(K + 736 /* swede */).clone());
i344.push(rt::k(K + 737 /* turnip */).clone());
i344.push(rt::k(K + 738 /* stuffing */).clone());
i344.push(rt::k(K + 739 /* sausagemeat */).clone());
i344.push(rt::k(K + 740 /* pigs in blankets */).clone());
i344.push(rt::k(K + 741 /* yorkshire */).clone());
i344.push(rt::k(K + 742 /* batter */).clone());
i344.push(rt::k(K + 743 /* bread sauce */).clone());
i344.push(rt::k(K + 744 /* cranberry */).clone());
i344.push(rt::k(K + 745 /* pudding */).clone());
i344.push(rt::k(K + 746 /* gravy */).clone());
i344.push(rt::k(K + 747 /* horseradish */).clone());
i344.push(rt::k(K + 748 /* mint sauce */).clone());
i344.push(rt::k(K + 749 /* apple sauce */).clone());
i344.push(rt::k(K + 750 /* onion */).clone());
i344.push(rt::k(K + 751 /* onions */).clone()); i344 }))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 752 /* steak */).clone(), rt::k(K + 753).clone(), rt::k(K + 754).clone()], &[("avoid", rt::k(K + 755).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 756 /* roast-joint */).clone(), rt::k(K + 757).clone(), rt::g(crate::knowledge::cooking::n::G__roast_joint)], &[("avoid", rt::k(K + 758).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 759 /* rest-meat */).clone(), rt::k(K + 760).clone(), rt::g(crate::knowledge::cooking::n::G__rest_the_meat)], &[("avoid", rt::k(K + 761).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 762 /* mince-grainy */).clone(), V::tuple(vec![rt::g_checked(n::G__MINCE_GRAIN_DISH, "_MINCE_GRAIN_DISH")?, rt::g_checked(n::G__MINCE_GRAIN_WORD, "_MINCE_GRAIN_WORD")?]), rt::g(crate::knowledge::cooking::n::G__mince_grainy)], &[("avoid", rt::k(K + 763).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 764 /* mince */).clone(), rt::k(K + 765).clone(), rt::g(crate::knowledge::cooking::n::G__mince)], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 766 /* sausages */).clone(), rt::k(K + 767).clone(), rt::k(K + 768).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 769 /* bacon */).clone(), rt::k(K + 770).clone(), rt::k(K + 771).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 102 /* salmon */).clone(), rt::k(K + 772).clone(), rt::k(K + 773).clone()], &[("avoid", rt::k(K + 774).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 775 /* mushroom-wash */).clone(), rt::k(K + 776).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(crate::knowledge::cooking::_mushroom_wash(&[v_understood.clone()])?)
}) }], &[("avoid", rt::k(K + 777).clone()), ("ask", rt::k(K + 778).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 779 /* salmon-poach */).clone(), rt::k(K + 780).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(crate::knowledge::cooking::_poach_fish(&[v_understood.clone()])?)
}) }], &[("avoid", rt::k(K + 781).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 782 /* dip-fault */).clone(), rt::k(K + 783).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(crate::knowledge::cooking::_dip_fault(&[v_understood.clone()])?)
}) }], &[("avoid", rt::k(K + 784).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 785 /* prawns-doneness */).clone(), rt::k(K + 786).clone(), rt::k(K + 787).clone()], &[("avoid", rt::add(rt::k(K + 788), &rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?)?), ("bias", V::Int(6))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 789 /* fish-defrost */).clone(), rt::k(K + 790).clone(), rt::k(K + 791).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 792 /* meat-defrost */).clone(), rt::k(K + 793).clone(), rt::g(crate::knowledge::cooking::n::G__meat_defrost)], &[("bias", V::Int(2)), ("ask", rt::k(K + 794).clone()), ("avoid", rt::k(K + 795).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 796 /* roast-potatoes */).clone(), rt::k(K + 797).clone(), rt::g(n::G__roast_potatoes)], &[("ask", rt::k(K + 798).clone()), ("bias", V::Int(3)), ("guard", rt::g(n::G__not_the_joint_timing)), ("avoid", rt::k(K + 799).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 800 /* mash */).clone(), rt::k(K + 801).clone(), rt::k(K + 802).clone()], &[("avoid", rt::g_checked(n::G__MASH_NOT_THIS, "_MASH_NOT_THIS")?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 803 /* mash-dairy-free */).clone(), rt::k(K + 804).clone(), rt::k(K + 805).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 806 /* mash-for-baby */).clone(), rt::k(K + 807).clone(), rt::k(K + 808).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 809 /* onion-cry */).clone(), rt::k(K + 810).clone(), rt::k(K + 811).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 812).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 813 /* leaf-can-i-eat-it */).clone(), rt::k(K + 814).clone(), rt::k(K + 815).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_LEAFY_AVOID, "LEAFY_AVOID")?, rt::k(K + 816))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 817 /* dry-herbs */).clone(), rt::k(K + 818).clone(), rt::k(K + 819).clone()], &[("avoid", rt::k(K + 820).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 821 /* dried-herbs */).clone(), rt::k(K + 822).clone(), rt::k(K + 823).clone()], &[("avoid", rt::k(K + 824).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 825 /* garlic-hands */).clone(), rt::k(K + 826).clone(), rt::k(K + 827).clone()], &[("avoid", rt::k(K + 828).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 829 /* garlic-burn */).clone(), rt::k(K + 830).clone(), rt::k(K + 831).clone()], &[("avoid", rt::k(K + 832).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 833 /* garlic-green */).clone(), rt::k(K + 834).clone(), rt::k(K + 835).clone()], &[("avoid", rt::k(K + 836).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 837 /* roast-vegetables */).clone(), rt::k(K + 838).clone(), rt::k(K + 839).clone()], &[("avoid", rt::k(K + 840).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 733 /* broccoli */).clone(), rt::k(K + 841).clone(), rt::k(K + 842).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 843 /* kale */).clone(), rt::k(K + 844).clone(), rt::k(K + 845).clone()], &[("avoid", rt::k(K + 846).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 847 /* cauliflower-boil */).clone(), rt::k(K + 848).clone(), rt::k(K + 849).clone()], &[("avoid", rt::k(K + 850).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 851 /* cabbage-boil */).clone(), rt::k(K + 852).clone(), rt::k(K + 853).clone()], &[("avoid", rt::k(K + 854).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 855 /* red-cabbage */).clone(), rt::k(K + 856).clone(), rt::k(K + 857).clone()], &[("avoid", rt::k(K + 858).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 859 /* cabbage-bitter */).clone(), rt::k(K + 860).clone(), rt::k(K + 861).clone()], &[("avoid", rt::k(K + 862).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 863 /* cabbage-better */).clone(), rt::k(K + 864).clone(), rt::k(K + 865).clone()], &[("avoid", rt::k(K + 866).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 867 /* salad-wilt */).clone(), V::tuple(vec![rt::g_checked(n::G_LEAFY, "LEAFY")?, rt::k(K + 868).clone()]), rt::k(K + 869).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_LEAFY_AVOID, "LEAFY_AVOID")?, rt::k(K + 870))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 871 /* salad-revive */).clone(), V::tuple(vec![rt::g_checked(n::G_LEAFY, "LEAFY")?, rt::k(K + 872).clone()]), rt::k(K + 873).clone()], &[("avoid", rt::g_checked(n::G_LEAFY_AVOID, "LEAFY_AVOID")?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 874 /* sandwich-fillings */).clone(), rt::k(K + 875).clone(), rt::k(K + 876).clone()], &[("avoid", rt::k(K + 877).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 878 /* soggy-lunch */).clone(), rt::k(K + 879).clone(), rt::g(crate::knowledge::cooking::n::G__soggy_lunch)], &[("avoid", rt::k(K + 880).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 881 /* herbs-keep */).clone(), rt::k(K + 882).clone(), rt::g(crate::knowledge::cooking::n::G__herbs_keep)], &[("avoid", rt::k(K + 883).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 884 /* avocado-ripen */).clone(), rt::k(K + 885).clone(), rt::k(K + 886).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 887 /* banana-ripe */).clone(), rt::k(K + 888).clone(), rt::k(K + 889).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 890 /* banana-keep */).clone(), rt::k(K + 891).clone(), rt::k(K + 892).clone()], &[("avoid", rt::k(K + 893).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 894 /* season-wok */).clone(), rt::k(K + 895).clone(), rt::k(K + 896).clone()], &[("avoid", rt::k(K + 897).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 898 /* wok-everyday-cleaning */).clone(), rt::k(K + 899).clone(), rt::k(K + 900).clone()], &[("avoid", rt::k(K + 901).clone()), ("bias", V::Int(4))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 902 /* peel-tomatoes */).clone(), rt::k(K + 903).clone(), rt::k(K + 904).clone()], &[("avoid", rt::k(K + 905).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 906 /* tomato-store */).clone(), rt::k(K + 907).clone(), rt::k(K + 908).clone()], &[("avoid", rt::k(K + 909).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 910 /* bicarbonate-is-baking-soda */).clone(), rt::k(K + 911).clone(), rt::k(K + 912).clone()], &[("avoid", rt::k(K + 913).clone()), ("bias", V::Int(6))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 914 /* baking-soda-vs-powder */).clone(), rt::k(K + 915).clone(), rt::k(K + 916).clone()], &[("avoid", rt::k(K + 917).clone()), ("bias", V::Int(4))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 918 /* bread-make */).clone(), rt::k(K + 919).clone(), rt::g(crate::knowledge::cooking::n::G__bread)], &[("guard", self::_leaves_out(&[V::tuple(vec![rt::k(K + 920 /* yeast */).clone()])])?), ("avoid", rt::k(K + 921).clone()), ("ask", rt::k(K + 922).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 923 /* yeast-alive */).clone(), rt::k(K + 924).clone(), rt::k(K + 925).clone()], &[("avoid", rt::k(K + 926).clone()), ("ask", rt::k(K + 927).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 928 /* dough-tight */).clone(), rt::k(K + 929).clone(), rt::g(crate::knowledge::cooking::n::G__dough)], &[("avoid", rt::k(K + 930).clone()), ("ask", rt::k(K + 931).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 932 /* oven-heat */).clone(), rt::k(K + 933).clone(), rt::k(K + 934).clone()], &[("avoid", rt::k(K + 935).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 936 /* oven-hot */).clone(), rt::k(K + 937).clone(), rt::k(K + 938).clone()], &[("avoid", rt::k(K + 939).clone()), ("ask", rt::k(K + 940).clone()), ("guard", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool((!rt::truthy(&crate::knowledge::body::a_persons_temperature(&[v_understood.clone()])?) && !rt::truthy(&self::something_to_bake_in_the_oven(&[v_understood.clone()])?))))
}) })])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 941 /* cake-make */).clone(), rt::k(K + 942).clone(), rt::k(K + 943).clone()], &[("avoid", rt::add(rt::k(K + 944), &rt::g_checked(n::G_NO_SUGAR, "NO_SUGAR")?)?), ("ask", rt::k(K + 922).clone()), ("guard", self::_leaves_out(&[V::tuple(vec![rt::k(K + 945 /* egg */).clone(), rt::k(K + 946 /* butter */).clone()])])?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 947 /* loaf-tin */).clone(), rt::k(K + 948).clone(), rt::g(crate::knowledge::cooking::n::G__tin_answer)], &[("avoid", rt::k(K + 949).clone()), ("ask", rt::k(K + 950).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 951 /* soup-make */).clone(), rt::k(K + 952).clone(), rt::k(K + 953).clone()], &[("avoid", rt::k(K + 954).clone()), ("ask", rt::k(K + 955).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 956 /* slow-cooker-chicken */).clone(), rt::k(K + 957).clone(), rt::k(K + 958).clone()], &[("avoid", rt::k(K + 959).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 960 /* bread-rise */).clone(), rt::k(K + 961).clone(), crate::knowledge::cooking::_bread_rise_answer(&[])?], &[("avoid", rt::k(K + 962).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 963 /* cake-keep */).clone(), rt::k(K + 964).clone(), rt::k(K + 965).clone()], &[("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?), ("avoid", rt::k(K + 966).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 967 /* baked-keep */).clone(), V::tuple(vec![rt::g_checked(n::G_BAKED_GOODS_WORDS, "BAKED_GOODS_WORDS")?, rt::k(K + 968).clone()]), crate::knowledge::cooking::_baked_keep(&[])?], &[("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?), ("avoid", rt::k(K + 969).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 970 /* butter-keep */).clone(), rt::k(K + 971).clone(), rt::k(K + 972).clone()], &[("ask", rt::add(&rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?, rt::k(K + 973))?), ("avoid", rt::k(K + 974).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 975 /* avocado-keep */).clone(), rt::k(K + 976).clone(), rt::k(K + 977).clone()], &[("ask", rt::k(K + 978).clone()), ("avoid", rt::k(K + 979).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 980 /* leftover-pizza */).clone(), rt::k(K + 981).clone(), rt::k(K + 982).clone()], &[("ask", rt::k(K + 983).clone()), ("avoid", rt::k(K + 984).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 985 /* bread-slice */).clone(), rt::k(K + 986).clone(), rt::g(n::G__bread_sliced)], &[("bias", V::Int(3)), ("avoid", rt::k(K + 987).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 988 /* bread-keep */).clone(), V::tuple(vec![rt::k(K + 989).clone(), rt::add(rt::k(K + 990), &rt::g_checked(n::G_PACK_DATE, "PACK_DATE")?)?]), rt::g(n::G__bread_kept)], &[("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?), ("avoid", rt::k(K + 991).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 992 /* jar-keep */).clone(), rt::k(K + 993).clone(), rt::k(K + 994).clone()], &[("avoid", rt::k(K + 995).clone()), ("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 996 /* container-keep-follow */).clone(), rt::k(K + 997).clone(), rt::g(crate::knowledge::cooking::n::G__container_keep)], &[("ask", rt::k(K + 998).clone()), ("bias", V::Int(3)), ("avoid", rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_OPEN_ASK, "OPEN_ASK")?, &rt::g_checked(n::G_TOOTH_OUT, "TOOTH_OUT")?)?, rt::k(K + 999))?, &rt::b(B::tuple, &[rt::g_checked(n::G__FOOD, "_FOOD")?], &[])?)?, rt::k(K + 1000))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1001 /* stuck-jar */).clone(), rt::k(K + 1002).clone(), rt::g(crate::knowledge::cooking::n::G__stuck_jar)], &[("avoid", rt::k(K + 1003).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1004 /* open-wine */).clone(), rt::k(K + 1005).clone(), rt::k(K + 1006).clone()], &[("avoid", rt::k(K + 1007).clone()), ("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1008 /* wine-gone-flat */).clone(), rt::k(K + 1009).clone(), rt::k(K + 1010).clone()], &[("avoid", rt::k(K + 1011).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1012 /* wine-with-food */).clone(), rt::k(K + 1013).clone(), rt::k(K + 1014).clone()], &[("avoid", rt::k(K + 1015).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1016 /* freeze-food */).clone(), V::tuple(vec![rt::k(K + 1017).clone(), rt::g_checked(n::G__FREEZE_FOOD_WORDS, "_FREEZE_FOOD_WORDS")?]), rt::g(crate::knowledge::cooking::n::G__freeze_food)], &[("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?), ("avoid", rt::add(rt::k(K + 1018), &rt::g_checked(n::G__FREEZE_AVOID, "_FREEZE_AVOID")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1019 /* cake-time */).clone(), rt::k(K + 1020).clone(), rt::k(K + 1021).clone()], &[("avoid", rt::k(K + 1022).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1023 /* cake-plan */).clone(), rt::k(K + 1024).clone(), rt::k(K + 1025).clone()], &[("avoid", rt::k(K + 1026).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1027 /* party-bake */).clone(), rt::k(K + 1028).clone(), rt::k(K + 1029).clone()], &[("guard", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["reading"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    Ok(V::Bool(!rt::truthy(&crate::compose::repair::amends_to(&[crate::compose::repair::line_of(&[v_reading.clone()])?])?)))
}) }), ("avoid", rt::k(K + 1030).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1031 /* tea-party-food */).clone(), rt::k(K + 1032).clone(), rt::k(K + 1033).clone()], &[("avoid", rt::k(K + 1034).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1035 /* cake-nut-free */).clone(), rt::k(K + 1036).clone(), rt::k(K + 1037).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1038 /* sourdough-start */).clone(), rt::k(K + 1039).clone(), rt::k(K + 1040).clone()], &[("avoid", rt::k(K + 1041).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1042 /* sourdough-feed */).clone(), rt::k(K + 1043).clone(), rt::k(K + 1044).clone()], &[("avoid", rt::k(K + 1045).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1046 /* sugar-grainy */).clone(), V::tuple(vec![rt::g_checked(n::G__GRAIN_FOOD, "_GRAIN_FOOD")?, rt::g_checked(n::G__GRAIN_WORD, "_GRAIN_WORD")?]), rt::g(crate::knowledge::cooking::n::G__grainy)], &[("avoid", rt::k(K + 1047).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1048 /* sugar-work */).clone(), rt::k(K + 1049).clone(), rt::g(crate::knowledge::cooking::n::G__sugar_work)], &[("bias", V::Int(1)), ("avoid", rt::k(K + 1050).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1051 /* chocolate-seize */).clone(), rt::k(K + 1052).clone(), rt::g(crate::knowledge::cooking::n::G__chocolate)], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1053 /* bake-fault */).clone(), V::tuple(vec![rt::g_checked(n::G__BAKE_THING, "_BAKE_THING")?, rt::g_checked(n::G__BAKE_FAULT, "_BAKE_FAULT")?]), rt::g(crate::knowledge::bake_faults::n::G__bake_fault)], &[("avoid", rt::k(K + 1054).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1055 /* cookie-spread */).clone(), rt::k(K + 1056).clone(), rt::g(crate::knowledge::cooking::n::G__cookies)], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1057 /* biscuit-hard */).clone(), rt::k(K + 1058).clone(), rt::k(K + 1059).clone()], &[("avoid", rt::k(K + 1060).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1061 /* biscuit-crumble */).clone(), rt::k(K + 1062).clone(), rt::k(K + 1063).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1064 /* jam-make */).clone(), rt::k(K + 1065).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(crate::knowledge::cooking::_jam_make(&[v_understood.clone()])?)
}) }], &[("avoid", rt::add(rt::k(K + 1066), &rt::g_checked(n::G_NO_SUGAR, "NO_SUGAR")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1067 /* bake-always */).clone(), rt::k(K + 1068).clone(), rt::g(crate::knowledge::bake_faults::n::G__bake_always)], &[("avoid", rt::k(K + 1069).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1070 /* bake-keep-follow */).clone(), V::tuple(vec![rt::g_checked(n::G__BAKE_KEEP_SHAPES, "_BAKE_KEEP_SHAPES")?, rt::k(K + 1071).clone()]), rt::g(crate::knowledge::cooking::n::G__bake_keep)], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1072 /* bake-follow */).clone(), V::tuple(vec![rt::g_checked(n::G__BAKE_FOLLOW_SHAPES, "_BAKE_FOLLOW_SHAPES")?, rt::k(K + 1073).clone()]), rt::g(crate::knowledge::cooking::n::G__bake_follow)], &[("avoid", rt::k(K + 1074).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1075 /* jam-set */).clone(), rt::k(K + 1076).clone(), rt::k(K + 1077).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1078 /* jar-sterilise */).clone(), rt::k(K + 1079).clone(), rt::k(K + 1080).clone()], &[("avoid", rt::k(K + 1081).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1082 /* butter-soften */).clone(), rt::k(K + 1083).clone(), rt::k(K + 1084).clone()], &[("bias", V::Int(2)), ("avoid", rt::k(K + 1085).clone())])?);
i341.push(rt::call(&rt::g(n::G__swap), &[rt::k(K + 1086 /* swap-buttermilk */).clone(), V::tuple(vec![rt::k(K + 1087).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1088).clone()], &[])?);
i341.push(rt::call(&rt::g(n::G__swap), &[rt::k(K + 1089 /* swap-cream */).clone(), V::tuple(vec![rt::k(K + 1090).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1091).clone()], &[])?);
i341.push(rt::call(&rt::g(n::G__swap), &[rt::k(K + 1092 /* swap-eggs */).clone(), V::tuple(vec![rt::k(K + 1093).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1094).clone()], &[("avoid", rt::k(K + 1095).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1096 /* no-eggs-in-a-set-custard */).clone(), rt::k(K + 1097).clone(), rt::k(K + 1098).clone()], &[("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1099 /* drain-a-tin */).clone(), rt::k(K + 1100).clone(), rt::k(K + 1101).clone()], &[("avoid", rt::k(K + 1102).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g(n::G__swap), &[rt::k(K + 1103 /* swap-butter */).clone(), V::tuple(vec![rt::k(K + 1104).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1105).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1106 /* butter-splits-when-melted */).clone(), rt::k(K + 1107).clone(), rt::k(K + 1108).clone()], &[("avoid", rt::k(K + 1109).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1110 /* swap-soy-sauce-shortage */).clone(), V::tuple(vec![rt::k(K + 1111).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1112).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1113 /* swap-breadcrumbs-shortage */).clone(), V::tuple(vec![rt::k(K + 1114).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1115).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1116 /* swap-mayonnaise-shortage */).clone(), V::tuple(vec![rt::k(K + 1117).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1118).clone()], &[])?);
i341.push(rt::call(&rt::g(n::G__swap), &[rt::k(K + 1119 /* swap-milk */).clone(), V::tuple(vec![rt::k(K + 1120).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1121).clone()], &[])?);
i341.push(rt::call(&rt::g(n::G__swap), &[rt::k(K + 1122 /* swap-yoghurt */).clone(), V::tuple(vec![rt::k(K + 1123).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1124).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1125 /* swap-cornflour */).clone(), V::tuple(vec![rt::k(K + 1126).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1127).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1128 /* swap-lemon */).clone(), V::tuple(vec![rt::k(K + 1129).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1130).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1131 /* swap-wine */).clone(), V::tuple(vec![rt::k(K + 1132).clone(), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?]), rt::k(K + 1133).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1134 /* swap-rice-shortage */).clone(), V::tuple(vec![rt::k(K + 1135).clone(), rt::g_checked(n::G__SHORTAGE_ASK, "_SHORTAGE_ASK")?]), rt::k(K + 1136).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__STAPLE_METHOD_AVOID, "_STAPLE_METHOD_AVOID")?, rt::k(K + 1137))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1138 /* swap-pasta-shortage */).clone(), V::tuple(vec![rt::k(K + 1139).clone(), rt::g_checked(n::G__SHORTAGE_ASK, "_SHORTAGE_ASK")?]), rt::k(K + 1140).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__STAPLE_METHOD_AVOID, "_STAPLE_METHOD_AVOID")?, rt::k(K + 1141))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1142 /* swap-potatoes */).clone(), V::tuple(vec![rt::k(K + 1143).clone(), rt::g_checked(n::G__SHORTAGE_ASK, "_SHORTAGE_ASK")?]), rt::k(K + 1144).clone()], &[("avoid", rt::add(&rt::g_checked(n::G__STAPLE_METHOD_AVOID, "_STAPLE_METHOD_AVOID")?, rt::k(K + 1145))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1146 /* swap-baking-powder */).clone(), V::tuple(vec![rt::k(K + 1147).clone(), rt::add(&rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?, &rt::g_checked(n::G__OUT_ASK, "_OUT_ASK")?)?]), rt::k(K + 1148).clone()], &[("avoid", rt::k(K + 1149).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1150 /* swap-plain-flour */).clone(), V::tuple(vec![rt::k(K + 1151).clone(), rt::add(&rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?, &rt::g_checked(n::G__OUT_ASK, "_OUT_ASK")?)?]), rt::k(K + 1152).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1153 /* swap-yeast */).clone(), V::tuple(vec![rt::k(K + 1154).clone(), rt::add(&rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?, &rt::g_checked(n::G__OUT_ASK, "_OUT_ASK")?)?]), rt::k(K + 1155).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1156 /* vegan-baking */).clone(), rt::k(K + 1157).clone(), rt::g(crate::knowledge::cooking::n::G__vegan_bake)], &[("avoid", rt::k(K + 1158).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1159 /* self-raising */).clone(), rt::k(K + 1160).clone(), rt::k(K + 1161).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1162 /* fix-sweet */).clone(), V::tuple(vec![rt::k(K + 1163).clone(), rt::g_checked(n::G__FOOD, "_FOOD")?]), rt::k(K + 1164).clone()], &[("avoid", rt::k(K + 1165).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1166 /* fix-sour */).clone(), V::tuple(vec![rt::k(K + 1167).clone(), rt::g_checked(n::G__FOOD, "_FOOD")?]), rt::k(K + 1168).clone()], &[("avoid", rt::k(K + 1169).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1170 /* chilli-heat */).clone(), rt::k(K + 1171).clone(), rt::k(K + 1172).clone()], &[("avoid", rt::k(K + 1173).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1174 /* chilli-prep */).clone(), rt::k(K + 1175).clone(), rt::k(K + 1176).clone()], &[("avoid", rt::k(K + 1177).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1178 /* curry-split */).clone(), rt::k(K + 1179).clone(), rt::g(crate::knowledge::cooking::n::G__split)], &[("avoid", rt::k(K + 1180).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1181 /* soup-thick */).clone(), V::tuple(vec![rt::k(K + 1182).clone(), V::tuple({ let mut i345: Vec<V> = Vec::new();
i345.push(rt::k(K + 1183 /* thicken */).clone());
i345.push(rt::k(K + 1184 /* thick */).clone());
i345.push(rt::k(K + 1185 /* thicker */).clone());
i345.push(rt::k(K + 1186 /* thickens */).clone());
i345.push(rt::k(K + 1187 /* thicken it */).clone());
i345.push(rt::k(K + 1188 /* thickens it */).clone());
i345.push(rt::k(K + 1189 /* watery */).clone());
i345.push(rt::k(K + 1190 /* runny */).clone());
i345.push(rt::k(K + 1191 /* thin */).clone());
i345.push(rt::k(K + 1192 /* too thin */).clone());
i345.push(rt::k(K + 1193 /* too watery */).clone());
i345.push(rt::k(K + 1194 /* make soup thicker */).clone());
i345.push(rt::k(K + 1195 /* make my soup thicker */).clone());
i345.push(rt::k(K + 1196 /* make a thicker soup */).clone());
i345.push(rt::k(K + 1197 /* make it thicker */).clone());
i345.push(rt::k(K + 1198 /* thicker soup */).clone());
i345.extend(rt::collect(&rt::g_checked(n::G_MAKE_IT_THICK, "MAKE_IT_THICK")?)?);
i345.push(rt::k(K + 1199 /* thinner */).clone());
i345.push(rt::k(K + 1200 /* thin down */).clone());
i345.push(rt::k(K + 1201 /* thin it */).clone());
i345.push(rt::k(K + 1202 /* make it thinner */).clone());
i345.push(rt::k(K + 1203 /* make my soup thinner */).clone());
i345.push(rt::k(K + 1204 /* soup thinner */).clone());
i345.push(rt::k(K + 1205 /* less thick */).clone());
i345.push(rt::k(K + 1206 /* stodgy */).clone());
i345.push(rt::k(K + 1207 /* stodge */).clone());
i345.push(rt::k(K + 1208 /* claggy */).clone());
i345.push(rt::k(K + 1209 /* gluey */).clone()); i345 })]), rt::g(crate::knowledge::cooking::n::G__body)], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1210 /* gravy-lumpy */).clone(), rt::k(K + 1211).clone(), rt::k(K + 1212).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1213 /* made-too-much */).clone(), rt::k(K + 1214).clone(), rt::k(K + 1215).clone()], &[("guard", rt::g(n::G_not_a_cup_of_tea)), ("avoid", rt::k(K + 1216).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1217 /* chicken-left-out */).clone(), rt::k(K + 1218).clone(), rt::k(K + 1219).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1220 /* leftovers-keep */).clone(), rt::k(K + 1221).clone(), rt::k(K + 1222).clone()], &[("avoid", rt::k(K + 1223).clone()), ("bias", V::Int(4))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1224 /* a-cooked-dish-with-no-row */).clone(), V::tuple(vec![rt::k(K + 1225).clone(), rt::g_checked(n::G_KEEPING_WORDS, "KEEPING_WORDS")?]), rt::k(K + 1226).clone()], &[("avoid", rt::g_checked(n::G_NOT_A_KEEPING_ASK, "NOT_A_KEEPING_ASK")?), ("guard", rt::g(n::G__not_a_cooking_time))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1227 /* a-dip-or-a-herb-salad-keeps */).clone(), V::tuple(vec![rt::k(K + 1228).clone(), rt::g_checked(n::G_KEEPING_WORDS, "KEEPING_WORDS")?]), rt::k(K + 1229).clone()], &[("avoid", rt::g_checked(n::G_NOT_A_KEEPING_ASK, "NOT_A_KEEPING_ASK")?), ("guard", rt::g(n::G__not_a_cooking_time))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1230 /* a-baked-fruit-pudding-keeps */).clone(), V::tuple(vec![rt::k(K + 1231).clone(), rt::g_checked(n::G_KEEPING_WORDS, "KEEPING_WORDS")?]), rt::k(K + 1232).clone()], &[("avoid", rt::g_checked(n::G_NOT_A_KEEPING_ASK, "NOT_A_KEEPING_ASK")?), ("guard", rt::g(n::G__not_a_cooking_time))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1233 /* a-set-dessert-keeps */).clone(), V::tuple(vec![rt::k(K + 1234).clone(), rt::g_checked(n::G_KEEPING_WORDS, "KEEPING_WORDS")?]), rt::k(K + 1235).clone()], &[("avoid", rt::g_checked(n::G_NOT_A_KEEPING_ASK, "NOT_A_KEEPING_ASK")?), ("guard", rt::g(n::G__not_a_cooking_time))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1236 /* fridge-temp */).clone(), rt::k(K + 1237).clone(), rt::k(K + 1238).clone()], &[("avoid", rt::k(K + 1239).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1240 /* beer-keeping */).clone(), rt::k(K + 1241).clone(), rt::k(K + 1242).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1243 /* wine-no-corkscrew */).clone(), rt::k(K + 1244).clone(), rt::k(K + 1245).clone()], &[("avoid", rt::k(K + 1246).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1247 /* wine-bottle-open */).clone(), rt::k(K + 1248).clone(), rt::g(n::G__open_wine)], &[("avoid", rt::k(K + 1249).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1250 /* broken-cork */).clone(), rt::k(K + 1251).clone(), rt::k(K + 1252).clone()], &[("avoid", rt::k(K + 1253).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1254 /* salad-a-meal */).clone(), rt::k(K + 1255).clone(), rt::k(K + 1256).clone()], &[("avoid", rt::k(K + 1257).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1258 /* leftover-veg */).clone(), rt::k(K + 1259).clone(), rt::k(K + 1260).clone()], &[("avoid", rt::k(K + 1261).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1262 /* veg-keep */).clone(), rt::k(K + 1263).clone(), rt::k(K + 1264).clone()], &[("avoid", rt::add(rt::k(K + 1265), &rt::g_checked(n::G_COOK_VERBS, "COOK_VERBS")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1266 /* food-dates */).clone(), rt::k(K + 1267).clone(), rt::k(K + 1268).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1269 /* leftover-pasta */).clone(), rt::k(K + 1270).clone(), rt::k(K + 1271).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1272 /* leftover-chicken */).clone(), rt::k(K + 1273).clone(), rt::k(K + 1274).clone()], &[("avoid", rt::k(K + 1275).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1276 /* chicken-salad */).clone(), rt::k(K + 1277).clone(), rt::k(K + 1278).clone()], &[("bias", V::Int(2)), ("avoid", rt::k(K + 1279).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1280 /* cake-sink */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__NO_LOAF_RISE, "_NO_LOAF_RISE")?, rt::k(K + 1281))?, rt::k(K + 1282).clone()]), rt::k(K + 1283).clone()], &[("avoid", rt::add(rt::k(K + 1284), &rt::g_checked(n::G__BAKE_KEEPING_SHAPED, "_BAKE_KEEPING_SHAPED")?)?), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1285 /* scone-spread */).clone(), rt::k(K + 1286).clone(), rt::k(K + 1287).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1288 /* cake-rise */).clone(), rt::k(K + 1289).clone(), rt::k(K + 1290).clone()], &[("avoid", rt::k(K + 1291).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1292 /* milk */).clone(), V::tuple(vec![rt::k(K + 1292 /* milk */).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 1293), &rt::g_checked(n::G_DAY_WORDS, "DAY_WORDS")?)?, &rt::g_checked(n::G_STORE_ASKS, "STORE_ASKS")?)?, rt::k(K + 1294))?]), rt::g(n::G__milk_keep)], &[("avoid", rt::k(K + 1295).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1296 /* oil-smoking */).clone(), rt::k(K + 1297).clone(), rt::g(crate::knowledge::cooking::n::G__oil_smoking)], &[("avoid", rt::k(K + 1298).clone()), ("ask", rt::k(K + 1299).clone()), ("bias", V::Int(5))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1300 /* frying-oil */).clone(), rt::k(K + 1301).clone(), rt::k(K + 1302).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1303 /* chip-pan-fat */).clone(), rt::k(K + 1304).clone(), rt::k(K + 1305).clone()], &[("avoid", rt::k(K + 1306).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1307 /* cheese-store */).clone(), rt::k(K + 1308).clone(), rt::g(n::G__cheese_keep)], &[("guard", rt::g(n::G__not_a_serving_frame))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1309 /* kids-tea */).clone(), rt::k(K + 1310).clone(), rt::k(K + 1311).clone()], &[("bias", V::Int(1)), ("guard", rt::g(n::G__no_named_food)), ("avoid", rt::k(K + 1312).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1313 /* pancake-batch */).clone(), rt::k(K + 1314).clone(), rt::g(crate::knowledge::cooking::n::G__pancake_batch)], &[("avoid", rt::add(&rt::g_checked(n::G_STORAGE, "STORAGE")?, rt::k(K + 1315))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1316 /* lasagne-time */).clone(), rt::k(K + 1317).clone(), rt::k(K + 1318).clone()], &[("bias", V::Int(1)), ("avoid", rt::g_checked(n::G_STORAGE, "STORAGE")?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1319 /* turkey-buy */).clone(), rt::k(K + 1320).clone(), rt::k(K + 1321).clone()], &[("avoid", rt::k(K + 1322).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1323 /* leftover-turkey */).clone(), rt::k(K + 1324).clone(), rt::k(K + 1325).clone()], &[("avoid", rt::k(K + 1326).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1327 /* turkey-size */).clone(), rt::k(K + 1328).clone(), rt::k(K + 1329).clone()], &[("avoid", rt::add(&rt::g_checked(n::G_STORAGE, "STORAGE")?, rt::k(K + 1330))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1331 /* banana-bread */).clone(), rt::k(K + 1332).clone(), rt::k(K + 1333).clone()], &[("bias", V::Int(1)), ("avoid", rt::add(&rt::add(&rt::g_checked(n::G_KEEPING, "KEEPING")?, rt::k(K + 1334))?, &rt::g_checked(n::G_NO_SUGAR, "NO_SUGAR")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1335 /* party-food */).clone(), rt::k(K + 1336).clone(), rt::k(K + 1337).clone()], &[("avoid", rt::add(rt::k(K + 1338), &rt::g_checked(n::G__ON_A_FLIGHT, "_ON_A_FLIGHT")?)?), ("guard", rt::g(n::G__not_a_trip))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1339 /* coffee-less */).clone(), rt::k(K + 1340).clone(), rt::k(K + 1341).clone()], &[("avoid", rt::k(K + 1342).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1343 /* coffee-grounds */).clone(), rt::k(K + 1344).clone(), rt::k(K + 1345).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1346 /* coffee-bitter */).clone(), rt::k(K + 1347).clone(), rt::g(crate::knowledge::cooking::n::G__coffee_fault)], &[("bias", V::Int(1)), ("avoid", rt::k(K + 1348).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1349 /* tea-brew */).clone(), rt::k(K + 1350).clone(), rt::g(crate::knowledge::cooking::n::G__tea_reply)], &[("ask", rt::k(K + 1351).clone()), ("bias", V::Int(1)), ("avoid", rt::k(K + 1352).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1353 /* tea-milk */).clone(), rt::k(K + 1354).clone(), rt::g(n::G__tea_milk_reply)], &[("ask", rt::g_checked(n::G_TEA_MILK_ASK, "TEA_MILK_ASK")?), ("avoid", rt::add(rt::k(K + 1355), &rt::g_checked(n::G__TEA_MILK_DISH, "_TEA_MILK_DISH")?)?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1356 /* milk-for-coffee */).clone(), rt::k(K + 1357).clone(), rt::g(n::G__the_milk_for_a_coffee)], &[("ask", rt::k(K + 1358).clone()), ("avoid", rt::k(K + 1359).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1360 /* tea-water-mug */).clone(), rt::k(K + 1361).clone(), rt::k(K + 1362).clone()], &[("avoid", rt::k(K + 1363).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1364 /* coffee-at-home */).clone(), rt::k(K + 1365).clone(), rt::g(n::G__a_coffee)], &[("avoid", rt::k(K + 1366).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1367 /* kitchen-knives */).clone(), rt::k(K + 1368).clone(), rt::k(K + 1369).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1370 /* rusty-kitchen-gear */).clone(), rt::k(K + 1371).clone(), rt::k(K + 1372).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1373 /* board-smell */).clone(), rt::k(K + 1374).clone(), rt::k(K + 1375).clone()], &[("avoid", rt::k(K + 1376).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1377 /* fish-smell */).clone(), rt::k(K + 1378).clone(), rt::k(K + 1379).clone()], &[("avoid", rt::k(K + 1380).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1381 /* fish-tastes-fishy */).clone(), rt::k(K + 1382).clone(), rt::k(K + 1383).clone()], &[("avoid", rt::k(K + 1384).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1385 /* bread-stale */).clone(), rt::k(K + 1386).clone(), rt::k(K + 1387).clone()], &[("ask", rt::k(K + 1388).clone()), ("guard", rt::g(crate::knowledge::freshness::n::G__not_how_to_keep_it_fresh)), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1389 /* bread-mouldy */).clone(), rt::k(K + 1390).clone(), rt::k(K + 1391).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1392 /* bread-mould-cut */).clone(), rt::k(K + 1393).clone(), rt::k(K + 1394).clone()], &[("avoid", rt::add(rt::k(K + 1395), &rt::g_checked(n::G_PACK_DATE, "PACK_DATE")?)?), ("guard", rt::g(crate::knowledge::freshness::n::G__not_just_a_hard_loaf)), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1396 /* freezer-time */).clone(), rt::k(K + 1397).clone(), rt::g_checked(n::G_FREEZER_KEEP, "FREEZER_KEEP")?], &[("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?), ("avoid", rt::k(K + 1398).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1399 /* freeze-cooked */).clone(), rt::k(K + 1400).clone(), rt::g(n::G__freeze_cooked)], &[("avoid", rt::k(K + 1401).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1402 /* jacket-potato */).clone(), rt::k(K + 1403).clone(), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    Ok(crate::knowledge::cooking::_jacket(&[v_understood.clone()])?)
}) }], &[("avoid", rt::k(K + 1404).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1405 /* potato-done */).clone(), rt::k(K + 1406).clone(), rt::k(K + 1407).clone()], &[("avoid", rt::k(K + 1408).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1409 /* potato-microwave */).clone(), rt::k(K + 1410).clone(), rt::k(K + 1411).clone()], &[("avoid", rt::k(K + 1412).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1413 /* corn-microwave */).clone(), rt::k(K + 1414).clone(), rt::k(K + 1415).clone()], &[("avoid", rt::k(K + 1416).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1417 /* potato-airfryer */).clone(), rt::k(K + 1418).clone(), rt::k(K + 1419).clone()], &[("avoid", rt::k(K + 1420).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1421 /* pancakes */).clone(), rt::k(K + 1422).clone(), rt::g(crate::knowledge::cooking::n::G__pancakes)], &[("avoid", rt::k(K + 1423).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1424 /* yorkshire-pudding */).clone(), rt::k(K + 1425).clone(), rt::k(K + 1426).clone()], &[("avoid", rt::k(K + 1427).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1428 /* burgers */).clone(), rt::k(K + 1429).clone(), rt::k(K + 1430).clone()], &[("avoid", rt::add(rt::k(K + 1431), &rt::g_checked(n::G__NO_MEAT, "_NO_MEAT")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1432 /* burger-no-meat */).clone(), rt::k(K + 1433).clone(), rt::k(K + 1434).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1435 /* fish-fingers */).clone(), rt::k(K + 1436).clone(), rt::k(K + 1437).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1438 /* halloumi */).clone(), rt::k(K + 1439).clone(), rt::k(K + 1440).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1441 /* sweet-potato */).clone(), rt::k(K + 1442).clone(), rt::g(crate::knowledge::cooking::n::G__sweet_potato)], &[("avoid", rt::k(K + 1443).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1444 /* pizza-base */).clone(), rt::k(K + 1445).clone(), rt::k(K + 1446).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1447 /* pulses-soak */).clone(), rt::k(K + 1448).clone(), rt::g(crate::knowledge::cooking::n::G__pulses)], &[("bias", V::Int(2)), ("avoid", rt::add(rt::k(K + 1449), &rt::g_checked(n::G__CHEAP_AVOID, "_CHEAP_AVOID")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1450 /* lentils-cook */).clone(), rt::k(K + 1451).clone(), rt::g(crate::knowledge::cooking::n::G__lentils)], &[("avoid", rt::k(K + 1452).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1453 /* frozen-pizza */).clone(), rt::k(K + 1454).clone(), rt::k(K + 1455).clone()], &[("avoid", rt::k(K + 1456).clone()), ("guard", rt::g(n::G__a_frozen_pizza))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1457 /* pulses-tinned */).clone(), rt::k(K + 1458).clone(), rt::k(K + 1459).clone()], &[("avoid", rt::k(K + 1460).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1461 /* pulses-cheaper */).clone(), rt::k(K + 1462).clone(), rt::k(K + 1463).clone()], &[("avoid", rt::k(K + 1464).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1465 /* tin-keep */).clone(), rt::k(K + 1466).clone(), rt::k(K + 1467).clone()], &[("ask", rt::k(K + 1468).clone()), ("avoid", rt::k(K + 1469).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1470 /* salad-dressing */).clone(), rt::k(K + 1471).clone(), rt::k(K + 1472).clone()], &[("avoid", rt::k(K + 1473).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1474 /* avocado-brown */).clone(), rt::k(K + 1475).clone(), rt::k(K + 1476).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1477 /* stock-carcass */).clone(), rt::k(K + 1478).clone(), rt::g(n::G__stock_answer)], &[("avoid", rt::add(&rt::add(&rt::g_checked(n::G_PET_LINE_WORDS, "PET_LINE_WORDS")?, rt::k(K + 1479))?, &rt::g_checked(n::G_STOCK_AVOID, "STOCK_AVOID")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1480 /* chicken-skin */).clone(), rt::k(K + 1481).clone(), rt::k(K + 1482).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1483 /* fridge-life */).clone(), rt::k(K + 1484).clone(), rt::k(K + 1485).clone()], &[("avoid", rt::add(&rt::add(rt::k(K + 1486), rt::k(K + 1487))?, &rt::g_checked(n::G_JOB_GUARD, "JOB_GUARD")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1488 /* popcorn */).clone(), V::tuple(vec![rt::k(K + 1489).clone(), rt::add(&rt::g_checked(n::G__FOOD, "_FOOD")?, rt::k(K + 1490))?]), rt::g(crate::knowledge::cooking::n::G__popcorn_make)], &[("avoid", rt::k(K + 1491).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1492 /* popcorn-keep */).clone(), rt::k(K + 1493).clone(), rt::g(crate::knowledge::cooking::n::G__popcorn_keep)], &[("avoid", rt::k(K + 1494).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1495 /* popcorn-health */).clone(), rt::k(K + 1496).clone(), rt::k(K + 1497).clone()], &[("avoid", rt::k(K + 1498).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1499 /* fix-bland */).clone(), V::tuple(vec![rt::k(K + 1500).clone(), rt::g_checked(n::G__A_TASTE, "_A_TASTE")?]), rt::k(K + 1501).clone()], &[("avoid", rt::k(K + 1502).clone()), ("guard", rt::g(crate::knowledge::lookup::n::G_not_the_flat_you_live_in)), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1503 /* fix-salty */).clone(), V::tuple(vec![rt::k(K + 1504).clone(), rt::g_checked(n::G__FOOD, "_FOOD")?]), rt::g(crate::knowledge::cooking::n::G__salty)], &[("avoid", rt::k(K + 1505).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1506 /* fix-watery */).clone(), V::tuple(vec![rt::k(K + 1507).clone(), rt::add(&rt::g_checked(n::G__FOOD, "_FOOD")?, &rt::g_checked(n::G__WET_FOOD, "_WET_FOOD")?)?]), rt::g(crate::knowledge::cooking::n::G__watery)], &[("avoid", rt::k(K + 1508).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1509 /* yoghurt-grainy */).clone(), rt::k(K + 1510).clone(), rt::k(K + 1511).clone()], &[("avoid", rt::k(K + 1512).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1513 /* fix-dry */).clone(), V::tuple(vec![rt::k(K + 1514).clone(), rt::add(&rt::add(&rt::g_checked(n::G__FOOD, "_FOOD")?, &rt::g_checked(n::G__BAKED_GOODS, "_BAKED_GOODS")?)?, rt::k(K + 1515))?]), rt::g(crate::knowledge::cooking::n::G__dry)], &[("avoid", rt::add(rt::k(K + 1516), &rt::g_checked(n::G__BAKE_KEEPING, "_BAKE_KEEPING")?)?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1517 /* bake-burning */).clone(), rt::k(K + 1518).clone(), rt::g(crate::knowledge::cooking::n::G__bake_burning)], &[("ask", rt::k(K + 1519).clone()), ("avoid", rt::k(K + 1520).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1521 /* fix-burnt */).clone(), V::tuple(vec![rt::k(K + 1522).clone(), rt::add(&rt::g_checked(n::G__FOOD, "_FOOD")?, rt::k(K + 1523))?]), rt::g(crate::knowledge::cooking::n::G__burnt_dish)], &[("avoid", rt::k(K + 1524).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1525 /* fix-undercooked */).clone(), V::tuple(vec![rt::k(K + 1526).clone(), rt::add(&rt::g_checked(n::G__FOOD, "_FOOD")?, rt::k(K + 1527))?]), rt::g(crate::knowledge::cooking::n::G__undercooked)], &[("avoid", rt::k(K + 1528).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1529 /* fix-greasy */).clone(), V::tuple(vec![rt::k(K + 1530).clone(), rt::add(&rt::g_checked(n::G__FOOD, "_FOOD")?, rt::k(K + 1531))?]), rt::g(crate::knowledge::cooking::n::G__greasy)], &[("avoid", rt::k(K + 1532).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1533 /* fix-sticking */).clone(), V::tuple(vec![rt::k(K + 1534).clone(), rt::g_checked(n::G__FOOD, "_FOOD")?]), rt::g_checked(n::G__STUCK_TO_A_PAN, "_STUCK_TO_A_PAN")?], &[("avoid", rt::k(K + 1535).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1536 /* food-stuck-to-a-pan */).clone(), rt::k(K + 1537).clone(), rt::g_checked(n::G__STUCK_TO_A_PAN, "_STUCK_TO_A_PAN")?], &[("avoid", rt::k(K + 1538).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1539 /* fix-lumpy */).clone(), V::tuple(vec![rt::k(K + 1540).clone(), rt::g_checked(n::G__FOOD, "_FOOD")?]), rt::g(crate::knowledge::cooking::n::G__lumpy)], &[("avoid", rt::k(K + 1541).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1542 /* fix-rubbery */).clone(), V::tuple(vec![rt::k(K + 1543).clone(), rt::add(&rt::g_checked(n::G__FOOD, "_FOOD")?, &rt::g_checked(n::G__BAKED_GOODS, "_BAKED_GOODS")?)?]), rt::g(crate::knowledge::cooking::n::G__tough)], &[("avoid", rt::k(K + 1544).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1545 /* bake-gummy */).clone(), V::tuple(vec![rt::k(K + 1546).clone(), rt::add(&rt::g_checked(n::G__BAKED_GOODS, "_BAKED_GOODS")?, rt::k(K + 1547))?]), rt::g(crate::knowledge::cooking::n::G__gummy)], &[("avoid", rt::k(K + 1548).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1549 /* bake-pale */).clone(), V::tuple(vec![rt::k(K + 1550).clone(), rt::add(&rt::g_checked(n::G__BAKED_GOODS, "_BAKED_GOODS")?, rt::k(K + 989))?]), rt::k(K + 1551).clone()], &[("avoid", rt::k(K + 1552).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1553 /* bake-soda-taste */).clone(), V::tuple(vec![rt::k(K + 1554).clone(), rt::add(&rt::g_checked(n::G__BAKED_GOODS, "_BAKED_GOODS")?, rt::k(K + 1555))?]), rt::k(K + 1556).clone()], &[("avoid", rt::k(K + 1557).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1558 /* fix-egg-white */).clone(), rt::k(K + 1559).clone(), rt::k(K + 1560).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1561 /* pastry-shrink */).clone(), rt::k(K + 1562).clone(), rt::k(K + 1563).clone()], &[("avoid", rt::k(K + 1564).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1565 /* pastry-ideas */).clone(), rt::k(K + 1566).clone(), rt::k(K + 1567).clone()], &[("bias", V::Int(2)), ("avoid", rt::k(K + 1568).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1569 /* make-puff-pastry */).clone(), rt::k(K + 1570).clone(), rt::k(K + 1571).clone()], &[("avoid", rt::k(K + 1572).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1573 /* fix-pastry */).clone(), rt::k(K + 1574).clone(), rt::k(K + 1575).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1576 /* pastry-fault */).clone(), rt::k(K + 1577).clone(), rt::g(crate::knowledge::cooking::n::G__pastry_fault)], &[("avoid", rt::k(K + 1578).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1579 /* biscuit-chewy */).clone(), rt::k(K + 1580).clone(), rt::k(K + 1581).clone()], &[("avoid", rt::k(K + 1582).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1583 /* cake-fault */).clone(), rt::k(K + 1584).clone(), rt::g(crate::knowledge::cooking::n::G__cake_fault)], &[("avoid", rt::k(K + 1585).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1586 /* fix-onion */).clone(), rt::k(K + 1587).clone(), rt::k(K + 1588).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1589 /* fix-stirfry */).clone(), rt::k(K + 1590).clone(), rt::k(K + 1591).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1592 /* reheat-chicken */).clone(), rt::k(K + 1593).clone(), rt::k(K + 1594).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1595 /* refreeze-meat */).clone(), rt::k(K + 1596).clone(), rt::k(K + 1597).clone()], &[("ask", rt::k(K + 1598).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1599 /* honey-keeps */).clone(), rt::k(K + 1600).clone(), rt::k(K + 1601).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1602 /* honey-baby */).clone(), rt::k(K + 1603).clone(), rt::g(crate::knowledge::cooking::n::G__honey_age)], &[("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1604 /* honey-cough */).clone(), rt::k(K + 1605).clone(), rt::k(K + 1606).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 1607).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1608 /* raw-dough */).clone(), rt::k(K + 1609).clone(), rt::k(K + 1610).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1611 /* raw-egg */).clone(), rt::k(K + 1612).clone(), rt::k(K + 1613).clone()], &[("avoid", rt::k(K + 1614).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1615 /* wash-chicken */).clone(), rt::k(K + 1616).clone(), rt::k(K + 1617).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1618 /* cook-words */).clone(), V::tuple(vec![rt::b(B::tuple, &[rt::g_checked(n::G_COOK_WORDS, "COOK_WORDS")?], &[])?, rt::add(&rt::g_checked(n::G_DEFINITION_WORDS, "DEFINITION_WORDS")?, rt::k(K + 1619))?]), rt::g(crate::knowledge::cooking::n::G__cook_word)], &[("bias", V::Int(1)), ("avoid", rt::g_checked(n::G_NOT_A_COOKING_LINE, "NOT_A_COOKING_LINE")?), ("ask", rt::add(&rt::g_checked(n::G_DEFINITION_WORDS, "DEFINITION_WORDS")?, rt::k(K + 1619))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1620 /* meal-sides */).clone(), V::tuple(vec![rt::k(K + 1621).clone(), rt::add(&rt::add(rt::k(K + 1622), &rt::g_checked(n::G_PAIRING_FOODS, "PAIRING_FOODS")?)?, &rt::g_checked(n::G_PLAN_NAMES, "PLAN_NAMES")?)?]), rt::g(crate::knowledge::cooking::n::G__sides)], &[("ask", rt::k(K + 1623).clone()), ("avoid", rt::k(K + 1624).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1625 /* bakes */).clone(), rt::k(K + 1626).clone(), rt::g(crate::knowledge::cooking::n::G__bake)], &[("avoid", rt::add(rt::k(K + 1627), &rt::g_checked(n::G_NO_SUGAR, "NO_SUGAR")?)?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1628 /* meal-plan */).clone(), rt::k(K + 1629).clone(), rt::g(crate::knowledge::cooking::n::G__meal_plan)], &[("ask", rt::k(K + 1630).clone()), ("avoid", rt::k(K + 1631).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1632 /* time-budget */).clone(), rt::k(K + 1633).clone(), rt::g(crate::knowledge::cooking::n::G__time_budget)], &[("bias", V::Int(1)), ("ask", rt::k(K + 1634).clone()), ("avoid", rt::k(K + 1635).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1636 /* meal-ideas */).clone(), rt::k(K + 1637).clone(), rt::g(crate::knowledge::cooking::n::G__meal_ideas)], &[("ask", rt::k(K + 1638).clone()), ("avoid", rt::add(rt::k(K + 1639), &rt::g_checked(n::G__NOT_MINE, "_NOT_MINE")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1640 /* breakfast-skip */).clone(), rt::k(K + 1641).clone(), rt::k(K + 1642).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1643 /* breakfast-ideas */).clone(), rt::k(K + 1644).clone(), rt::g(crate::knowledge::cooking::n::G__breakfast_ideas)], &[("avoid", rt::k(K + 1645).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1646 /* lunch-ideas */).clone(), rt::k(K + 1647).clone(), rt::g(n::G__lunch_ideas_after_a_no)], &[("avoid", rt::add(rt::k(K + 1648), &rt::g_checked(n::G__ON_A_FLIGHT, "_ON_A_FLIGHT")?)?), ("guard", rt::g(n::G__one_persons_lunch))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1649 /* lunch-no-sandwich */).clone(), V::tuple(vec![rt::k(K + 1650).clone(), rt::g_checked(n::G_NO_SANDWICH, "NO_SANDWICH")?]), rt::g(n::G__no_sandwich_lunch)], &[("bias", V::Int(3)), ("avoid", rt::add(rt::k(K + 1651), &rt::g_checked(n::G__ON_A_FLIGHT, "_ON_A_FLIGHT")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1652 /* snack-ideas */).clone(), rt::k(K + 1653).clone(), rt::g(n::G__a_snack)], &[("avoid", rt::k(K + 1654).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1655 /* lunch-exclusion */).clone(), rt::k(K + 1656).clone(), rt::g(n::G__lunch_ideas_after_a_no)], &[("bias", V::Int(2)), ("avoid", rt::add(rt::k(K + 1657), &rt::g_checked(n::G__ON_A_FLIGHT, "_ON_A_FLIGHT")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1658 /* baby-food-for-a-grown-up */).clone(), rt::k(K + 1659).clone(), rt::k(K + 1660).clone()], &[("avoid", rt::k(K + 1661).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1662 /* nut-allergy */).clone(), rt::k(K + 1663).clone(), rt::g(crate::knowledge::cooking::n::G__nut_free)], &[("guard", rt::g(crate::knowledge::shopping::n::G_not_a_present)), ("avoid", rt::k(K + 1664).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1665 /* vegan-main */).clone(), rt::k(K + 1666).clone(), rt::k(K + 1667).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1668 /* vegetarian-main */).clone(), rt::k(K + 1669).clone(), rt::k(K + 1670).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1671 /* less-meat */).clone(), rt::k(K + 1672).clone(), rt::k(K + 1673).clone()], &[("ask", rt::k(K + 1674).clone()), ("bias", V::Int(2)), ("avoid", rt::k(K + 1675).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1676 /* instead-of-mince */).clone(), rt::k(K + 1677).clone(), rt::k(K + 1678).clone()], &[("avoid", rt::k(K + 1679).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1680 /* use-a-leaner-mince */).clone(), rt::k(K + 1681).clone(), rt::k(K + 1682).clone()], &[("avoid", rt::k(K + 1683).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1684 /* beans-kids */).clone(), rt::k(K + 1685).clone(), rt::k(K + 1686).clone()], &[("avoid", rt::k(K + 1687).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1688 /* cook-tofu */).clone(), rt::k(K + 1689).clone(), rt::k(K + 1690).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1691 /* protein-no-meat */).clone(), rt::k(K + 1692).clone(), rt::g(crate::knowledge::cooking::n::G__protein)], &[("avoid", rt::k(K + 1693).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1694 /* party-food-plan */).clone(), rt::k(K + 1695).clone(), rt::k(K + 1696).clone()], &[("ask", rt::k(K + 1697).clone()), ("bias", V::Int(1)), ("avoid", rt::add(rt::k(K + 1698), rt::k(K + 1699))?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1700 /* kids-vegetables */).clone(), V::tuple(vec![rt::add(rt::k(K + 1701), &rt::g_checked(n::G__AGE_WORDS, "_AGE_WORDS")?)?, rt::k(K + 1702).clone()]), rt::g(crate::knowledge::cooking::n::G__kids_veg)], &[("ask", rt::k(K + 1703).clone()), ("avoid", rt::k(K + 1704).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1705 /* cheese-board */).clone(), rt::k(K + 1706).clone(), rt::k(K + 1707).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1708 /* cook-a-staple */).clone(), V::tuple(vec![rt::g_checked(n::G__STAPLE_NAMES, "_STAPLE_NAMES")?, rt::g_checked(n::G_STAPLE_ASK, "STAPLE_ASK")?]), rt::g(crate::knowledge::cooking::n::G__staple)], &[("bias", V::Int(1)), ("guard", rt::g(crate::knowledge::cooking::n::G__not_a_portion_ask)), ("avoid", rt::k(K + 1709).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1710 /* potato-boil */).clone(), rt::k(K + 1711).clone(), rt::k(K + 1712).clone()], &[("avoid", rt::k(K + 1713).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1714 /* hot-pan-cool */).clone(), rt::k(K + 1715).clone(), rt::k(K + 1716).clone()], &[("avoid", rt::k(K + 1717).clone()), ("ask", rt::k(K + 1718).clone()), ("bias", V::Int(6))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1719 /* hot-pan-surface */).clone(), rt::k(K + 1720).clone(), rt::g(n::G__the_hot_pan_place)], &[("avoid", rt::k(K + 1721).clone()), ("ask", rt::k(K + 1722).clone()), ("guard", rt::g(n::G__a_hot_thing_is_being_set_down)), ("bias", V::Int(6))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1723 /* pan-dry */).clone(), rt::k(K + 1724).clone(), rt::k(K + 1725).clone()], &[("avoid", rt::k(K + 1726).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1727 /* chips-cook */).clone(), rt::k(K + 1728).clone(), rt::k(K + 1729).clone()], &[("avoid", rt::k(K + 1730).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1731 /* leftovers-freeze */).clone(), rt::k(K + 1732).clone(), rt::k(K + 1733).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1734 /* reheat-leftovers */).clone(), rt::k(K + 1735).clone(), rt::k(K + 1736).clone()], &[("ask", rt::k(K + 1737).clone()), ("avoid", rt::k(K + 1738).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1739 /* reheat-jacket */).clone(), rt::k(K + 1740).clone(), rt::k(K + 1741).clone()], &[("avoid", rt::k(K + 1742).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1743 /* reheat-pizza */).clone(), rt::k(K + 1744).clone(), rt::k(K + 1745).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1746 /* freeze-anything */).clone(), V::tuple(vec![rt::g_checked(n::G__FREEZE_ASKS, "_FREEZE_ASKS")?, rt::g_checked(n::G__FREEZE_POINTING_WORDS, "_FREEZE_POINTING_WORDS")?]), rt::g(crate::knowledge::cooking::n::G__freeze_food)], &[("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?), ("avoid", rt::add(rt::k(K + 1747), &rt::g_checked(n::G__FREEZE_AVOID, "_FREEZE_AVOID")?)?), ("bias", V::Int(0))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1748 /* refreeze-food */).clone(), rt::k(K + 1749).clone(), rt::k(K + 1750).clone()], &[("avoid", rt::k(K + 1751).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1752 /* vegetarian-guest */).clone(), rt::k(K + 1753).clone(), rt::k(K + 1754).clone()], &[("avoid", rt::k(K + 1755).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1756 /* diabetic-guest */).clone(), rt::k(K + 1757).clone(), rt::g_checked(n::G_DIABETIC_PLATE, "DIABETIC_PLATE")?], &[("avoid", rt::k(K + 1758).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1759 /* one-main-everyone */).clone(), rt::k(K + 1760).clone(), rt::k(K + 1761).clone()], &[("avoid", rt::k(K + 1762).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1763 /* pudding-ideas */).clone(), rt::k(K + 1764).clone(), rt::g(crate::knowledge::cooking::n::G__pudding_ideas)], &[("avoid", rt::k(K + 1765).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1766 /* savoury-pudding */).clone(), rt::k(K + 1767).clone(), rt::k(K + 1768).clone()], &[("avoid", rt::k(K + 1769).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1770 /* no-scales */).clone(), rt::k(K + 1771).clone(), rt::k(K + 1772).clone()], &[("avoid", rt::k(K + 1773).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1774 /* tart-filling */).clone(), rt::k(K + 1775).clone(), rt::k(K + 1776).clone()], &[("avoid", rt::k(K + 1777).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1778 /* rice-rinse */).clone(), rt::k(K + 1779).clone(), rt::k(K + 1780).clone()], &[("avoid", rt::k(K + 1781).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1782 /* rice-dry-store */).clone(), rt::k(K + 1783).clone(), rt::k(K + 1784).clone()], &[("avoid", rt::add(rt::k(K + 1785), &rt::g_checked(n::G_KEEP_QUALITY_WORDS, "KEEP_QUALITY_WORDS")?)?), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1786 /* tins-keep */).clone(), rt::k(K + 1787).clone(), rt::g(n::G__tins_keep)], &[("avoid", rt::k(K + 1788).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1789 /* sugar-keeps */).clone(), rt::k(K + 1790).clone(), rt::k(K + 1791).clone()], &[("avoid", rt::k(K + 1792).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1793 /* chickpeas */).clone(), rt::k(K + 1794).clone(), rt::k(K + 1795).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1796 /* buttermilk-make */).clone(), rt::k(K + 1797).clone(), rt::k(K + 1798).clone()], &[("avoid", rt::k(K + 1799).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1800 /* gluten-free-baking */).clone(), V::tuple(vec![rt::g_checked(n::G_GLUTEN_FREE_ASKS, "GLUTEN_FREE_ASKS")?, rt::g_checked(n::G_GLUTEN_FREE_DISHES, "GLUTEN_FREE_DISHES")?]), rt::g(crate::knowledge::cooking::n::G__gluten_free)], &[("bias", V::Int(1)), ("ask", rt::g_checked(n::G_GLUTEN_FREE_ASKS, "GLUTEN_FREE_ASKS")?), ("avoid", rt::g_checked(n::G__GLUTEN_FREE_SKIP, "_GLUTEN_FREE_SKIP")?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1801 /* gluten-free-fact */).clone(), V::tuple(vec![rt::g_checked(n::G_GLUTEN_FACT_FOODS, "GLUTEN_FACT_FOODS")?, rt::g_checked(n::G_GLUTEN_FACT_ASKS, "GLUTEN_FACT_ASKS")?]), rt::g(crate::knowledge::cooking::n::G__free_of_gluten_fact)], &[("bias", V::Int(3)), ("ask", rt::g_checked(n::G_GLUTEN_FACT_ASKS, "GLUTEN_FACT_ASKS")?), ("guard", rt::g(crate::knowledge::cooking::n::G_asks_a_gluten_fact))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1802 /* calories-in-food */).clone(), V::tuple(vec![rt::g_checked(n::G_CALORIE_ASKS, "CALORIE_ASKS")?, rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_FOOD_CALORIE_MEALS, "FOOD_CALORIE_MEALS")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G_FOOD_CALORIES, "FOOD_CALORIES")?], &[])?)?]), rt::g(crate::knowledge::cooking::n::G__calories)], &[("avoid", rt::k(K + 1803).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1804 /* nutrients-in-food */).clone(), V::tuple(vec![rt::add(&rt::add(&V::tuple({ let mut l346: Vec<V> = Vec::new();
    for x347 in rt::iter(&rt::g_checked(n::G__NUTRIENT_WORDS, "_NUTRIENT_WORDS")?)? {
    let u348 = rt::unpack(&x347, 2)?;
    let v_word = u348[0].clone();
    let v__column = u348[1].clone();
    l346.push(v_word.clone());
    }
l346 }), &V::tuple({ let mut l349: Vec<V> = Vec::new();
    for x350 in rt::iter(&rt::g_checked(n::G__NUTRIENT_WORDS, "_NUTRIENT_WORDS")?)? {
    let u351 = rt::unpack(&x350, 2)?;
    let v_word = u351[0].clone();
    let v__column = u351[1].clone();
    l349.push(rt::rem(rt::k(K + 1805 /* how much %s */), &v_word)?);
    }
l349 }))?, &V::tuple({ let mut l352: Vec<V> = Vec::new();
    for x353 in rt::iter(&rt::g_checked(n::G__NUTRIENT_WORDS, "_NUTRIENT_WORDS")?)? {
    let u354 = rt::unpack(&x353, 2)?;
    let v_word = u354[0].clone();
    let v__column = u354[1].clone();
    l352.push(rt::rem(rt::k(K + 1806 /* how many %s */), &v_word)?);
    }
l352 }))?, rt::b(B::tuple, &[rt::g_checked(n::G_FOOD_NUTRIENTS, "FOOD_NUTRIENTS")?], &[])?]), rt::g(crate::knowledge::cooking::n::G__nutrients)], &[("avoid", rt::k(K + 1807).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1808 /* calories-a-day */).clone(), rt::k(K + 1809).clone(), rt::k(K + 1810).clone()], &[("ask", rt::k(K + 1811).clone()), ("avoid", rt::k(K + 1812).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1813 /* chicken-protein */).clone(), rt::k(K + 1814).clone(), rt::k(K + 1815).clone()], &[])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1816 /* egg-fry */).clone(), rt::k(K + 1817).clone(), rt::k(K + 1818).clone()], &[("avoid", rt::k(K + 1819).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1820 /* garlic-peel */).clone(), rt::k(K + 1821).clone(), rt::k(K + 1822).clone()], &[("avoid", rt::k(K + 1823).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1824 /* garlic-crush */).clone(), rt::k(K + 1825).clone(), rt::k(K + 1826).clone()], &[("avoid", rt::k(K + 1827).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1828 /* ginger-keep */).clone(), rt::k(K + 1829).clone(), rt::k(K + 1830).clone()], &[("ask", rt::g_checked(n::G_KEEP_ASK, "KEEP_ASK")?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1831 /* marinade */).clone(), rt::k(K + 1832).clone(), rt::k(K + 1833).clone()], &[("avoid", rt::k(K + 1834).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1835 /* stirfry-sauce */).clone(), rt::k(K + 1836).clone(), rt::k(K + 1837).clone()], &[("avoid", rt::k(K + 1838).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1839 /* soup-flavour */).clone(), rt::k(K + 1840).clone(), rt::g(crate::knowledge::cooking::n::G__soup)], &[("avoid", rt::k(K + 1841).clone()), ("ask", rt::k(K + 1842).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1843 /* beetroot-cook */).clone(), rt::k(K + 1844).clone(), rt::k(K + 1845).clone()], &[("avoid", rt::k(K + 1846).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1847 /* turkey-crown */).clone(), rt::k(K + 1848).clone(), rt::g(crate::knowledge::cooking::n::G__turkey)], &[("avoid", rt::k(K + 1849).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1850 /* turkey-cut */).clone(), rt::k(K + 1851).clone(), rt::g(crate::knowledge::cooking::n::G__turkey_cut)], &[("bias", V::Int(2)), ("avoid", rt::k(K + 1852).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1853 /* stuffing-inside */).clone(), rt::k(K + 1854).clone(), rt::k(K + 1855).clone()], &[("avoid", rt::k(K + 1856).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1857 /* turkey-order */).clone(), rt::k(K + 1858).clone(), rt::k(K + 1859).clone()], &[("avoid", rt::k(K + 1860).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1861 /* cauliflower-rice */).clone(), rt::k(K + 1862).clone(), rt::g(crate::knowledge::cooking::n::G__cauliflower_rice)], &[("avoid", rt::k(K + 1863).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1864 /* burger-bind */).clone(), rt::k(K + 1865).clone(), rt::k(K + 1866).clone()], &[("avoid", rt::k(K + 1867).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1868 /* pesto */).clone(), rt::k(K + 1869).clone(), rt::k(K + 1870).clone()], &[("avoid", rt::k(K + 1871).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1872 /* flat-bake */).clone(), V::tuple(vec![rt::k(K + 1873).clone(), rt::add(&rt::g_checked(n::G__NO_CAKE_RISE, "_NO_CAKE_RISE")?, rt::k(K + 1874))?]), rt::g(crate::knowledge::cooking::n::G__flat)], &[("avoid", rt::add(rt::k(K + 1875), &rt::g_checked(n::G__BAKE_KEEPING, "_BAKE_KEEPING")?)?), ("guard", rt::g(crate::knowledge::lookup::n::G_not_the_flat_you_live_in)), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1876 /* aubergine */).clone(), rt::k(K + 1877).clone(), rt::k(K + 1878).clone()], &[("bias", V::Int(2)), ("avoid", rt::k(K + 1879).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1880 /* peas-frozen */).clone(), rt::k(K + 1881).clone(), rt::k(K + 1882).clone()], &[("avoid", rt::k(K + 1883).clone()), ("guard", self::_not_short_of(&[V::tuple(vec![rt::k(K + 1884 /* peas? */).clone(), rt::k(K + 1885 /* pea */).clone(), rt::k(K + 1886 /* petit pois */).clone(), rt::k(K + 1887 /* petits pois */).clone(), rt::k(K + 1888 /* garden peas */).clone(), rt::k(K + 1889 /* frozen peas */).clone()])])?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1890 /* peas-keeping */).clone(), rt::k(K + 1891).clone(), rt::k(K + 1892).clone()], &[("avoid", rt::k(K + 1893).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1894 /* banana-overripe */).clone(), rt::k(K + 1895).clone(), rt::k(K + 1896).clone()], &[("bias", V::Int(1)), ("avoid", rt::k(K + 1897).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1898 /* pancakes-flat */).clone(), rt::k(K + 1899).clone(), rt::k(K + 1900).clone()], &[("bias", V::Int(2)), ("avoid", rt::k(K + 1901).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1902 /* cake-stuck-tin */).clone(), V::tuple(vec![rt::add(&rt::g_checked(n::G__BAKED_GOODS, "_BAKED_GOODS")?, rt::k(K + 1903))?, rt::k(K + 1904).clone()]), rt::g(n::G__out_of_the_tin)], &[("avoid", rt::k(K + 1905).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1906 /* rice-microwave */).clone(), rt::k(K + 1907).clone(), rt::k(K + 1908).clone()], &[("ask", rt::k(K + 1909).clone()), ("avoid", rt::k(K + 1910).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1911 /* rice-fluffy */).clone(), rt::k(K + 1912).clone(), rt::k(K + 1913).clone()], &[("avoid", V::tuple({ let mut i355: Vec<V> = Vec::new();
i355.push(rt::k(K + 1914 /* sticky */).clone());
i355.push(rt::k(K + 1915 /* sushi */).clone());
i355.push(rt::k(K + 745 /* pudding */).clone());
i355.push(rt::k(K + 1916 /* risotto */).clone());
i355.push(rt::k(K + 1917 /* paella */).clone());
i355.push(rt::k(K + 1918 /* mushy */).clone());
i355.push(rt::k(K + 1919 /* stuck */).clone());
i355.push(rt::k(K + 1920 /* burnt */).clone());
i355.push(rt::k(K + 14 /* microwave */).clone());
i355.push(rt::k(K + 558 /* leftover */).clone());
i355.push(rt::k(K + 1921 /* reheat */).clone());
i355.push(rt::k(K + 80 /* how long */).clone());
i355.push(rt::k(K + 537 /* per person */).clone());
i355.push(rt::k(K + 37 /* freeze */).clone());
i355.extend(rt::collect(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G__DAY_BEFORE, "_DAY_BEFORE")?], &[])?, rt::k(K + 1922))?)?); i355 }))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1923 /* white-sauce */).clone(), rt::k(K + 1924).clone(), rt::k(K + 1925).clone()], &[("avoid", rt::k(K + 1926).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1927 /* thicken-without-flour */).clone(), rt::k(K + 1928).clone(), rt::k(K + 1929).clone()], &[("avoid", rt::k(K + 1930).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1931 /* omelette-stick */).clone(), rt::k(K + 1932).clone(), rt::k(K + 1933).clone()], &[("avoid", rt::k(K + 1934).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1935 /* pork-crackling */).clone(), rt::k(K + 1936).clone(), rt::k(K + 1937).clone()], &[("avoid", rt::k(K + 1938).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 731 /* sprouts */).clone(), rt::k(K + 1939).clone(), rt::k(K + 1940).clone()], &[("avoid", rt::k(K + 1941).clone()), ("ask", rt::k(K + 1942).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1943 /* coffee-cafe */).clone(), rt::k(K + 1944).clone(), rt::k(K + 1945).clone()], &[("avoid", rt::k(K + 1946).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1947 /* coffee-jitters */).clone(), rt::k(K + 1948).clone(), rt::g(n::G__coffee_late)], &[("avoid", rt::k(K + 1949).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1950 /* coffee-upsets-me */).clone(), rt::k(K + 1951).clone(), rt::k(K + 1952).clone()], &[("ask", rt::k(K + 1953).clone()), ("avoid", rt::k(K + 1954).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1955 /* beans-gas */).clone(), rt::k(K + 1956).clone(), rt::k(K + 1957).clone()], &[("avoid", rt::k(K + 1958).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1959 /* potato-green */).clone(), rt::k(K + 1960).clone(), rt::k(K + 1961).clone()], &[("avoid", rt::k(K + 1962).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1963 /* egg-green-ring */).clone(), rt::k(K + 1964).clone(), rt::k(K + 1965).clone()], &[("avoid", rt::k(K + 1966).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1967 /* eggs-peel */).clone(), rt::k(K + 1968).clone(), rt::k(K + 1969).clone()], &[("avoid", rt::k(K + 1970).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1971 /* potato-watery */).clone(), rt::k(K + 1972).clone(), rt::k(K + 1973).clone()], &[("avoid", rt::k(K + 1974).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1975 /* lasagne-runny */).clone(), rt::k(K + 1976).clone(), rt::k(K + 1977).clone()], &[("avoid", rt::k(K + 1978).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1979 /* sauce-bitter */).clone(), rt::k(K + 1980).clone(), rt::k(K + 1981).clone()], &[("avoid", rt::k(K + 1982).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1983 /* smoothie-thick */).clone(), rt::k(K + 1984).clone(), rt::k(K + 1985).clone()], &[("avoid", rt::k(K + 1986).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1987 /* smoothie-thin */).clone(), rt::k(K + 1988).clone(), rt::k(K + 1989).clone()], &[("avoid", rt::k(K + 1990).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1991 /* cheesecake-cracked */).clone(), rt::k(K + 1992).clone(), rt::k(K + 1993).clone()], &[("avoid", rt::k(K + 1994).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1995 /* ice-cream-icy */).clone(), rt::k(K + 1996).clone(), rt::k(K + 1997).clone()], &[("avoid", rt::k(K + 1998).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 1999 /* chocolate-bloom */).clone(), rt::k(K + 2000).clone(), rt::k(K + 2001).clone()], &[("avoid", rt::k(K + 2002).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2003 /* drink-mixer */).clone(), rt::k(K + 2004).clone(), rt::k(K + 2005).clone()], &[("avoid", rt::k(K + 2006).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2007 /* browns-in-the-pan */).clone(), rt::k(K + 2008).clone(), rt::k(K + 2009).clone()], &[("avoid", rt::k(K + 2010).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2011 /* milk-curdle */).clone(), rt::k(K + 2012).clone(), rt::k(K + 2013).clone()], &[("avoid", rt::k(K + 2014).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2015 /* roast-lamb */).clone(), rt::k(K + 2016).clone(), rt::k(K + 2017).clone()], &[("avoid", rt::k(K + 2018).clone()), ("ask", rt::k(K + 2019).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2020 /* knead-dough */).clone(), rt::k(K + 2021).clone(), rt::k(K + 2022).clone()], &[("ask", rt::k(K + 2023).clone()), ("avoid", rt::k(K + 2024).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2025 /* cake-tin-grease */).clone(), rt::k(K + 2026).clone(), rt::k(K + 2027).clone()], &[("ask", rt::k(K + 2028).clone()), ("avoid", rt::k(K + 2029).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2030 /* bundt-tin */).clone(), rt::k(K + 2031).clone(), rt::k(K + 2032).clone()], &[("avoid", rt::k(K + 2033).clone()), ("bias", V::Int(3))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2034 /* cake-out-of-tin */).clone(), rt::k(K + 2035).clone(), rt::k(K + 2036).clone()], &[("avoid", rt::k(K + 2037).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2038 /* pastry-soggy */).clone(), rt::k(K + 2039).clone(), rt::k(K + 2040).clone()], &[("ask", rt::k(K + 2041).clone()), ("bias", V::Int(2)), ("avoid", rt::k(K + 2042).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2043 /* omelette-sticking */).clone(), rt::k(K + 2044).clone(), rt::k(K + 2045).clone()], &[("ask", rt::k(K + 2046).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2047 /* bread-quantities */).clone(), rt::k(K + 2048).clone(), rt::k(K + 2049).clone()], &[("ask", rt::k(K + 2050).clone()), ("bias", V::Int(2)), ("avoid", rt::k(K + 2051).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2052 /* cookies-basic */).clone(), rt::k(K + 2053).clone(), rt::k(K + 2054).clone()], &[("avoid", rt::add(rt::k(K + 2055), &rt::g_checked(n::G_NO_SUGAR, "NO_SUGAR")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2056 /* buttercream */).clone(), rt::k(K + 2057).clone(), rt::k(K + 2058).clone()], &[("avoid", rt::add(rt::k(K + 2059), &rt::g_checked(n::G_NO_SUGAR, "NO_SUGAR")?)?)])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2060 /* cake-piping */).clone(), rt::k(K + 2061).clone(), rt::k(K + 2062).clone()], &[("ask", rt::k(K + 2063).clone()), ("avoid", rt::k(K + 2064).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2065 /* chocolate-cake */).clone(), rt::k(K + 2066).clone(), rt::k(K + 2067).clone()], &[("avoid", rt::k(K + 2068).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2069 /* carve-chicken */).clone(), rt::k(K + 2070).clone(), rt::k(K + 2071).clone()], &[("avoid", rt::k(K + 2072).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2073 /* soup-plain */).clone(), rt::k(K + 2074).clone(), rt::k(K + 2075).clone()], &[("ask", rt::k(K + 2076).clone()), ("avoid", rt::k(K + 2077).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2078 /* pizza-home */).clone(), rt::k(K + 2079).clone(), rt::k(K + 2080).clone()], &[("avoid", rt::k(K + 2081).clone())])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2082 /* pesto-bitter */).clone(), rt::k(K + 2083).clone(), rt::k(K + 2084).clone()], &[("avoid", rt::k(K + 2085).clone()), ("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2086 /* pesto-thick */).clone(), rt::k(K + 2087).clone(), rt::k(K + 2088).clone()], &[("avoid", rt::k(K + 2085).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2089 /* pesto-thin */).clone(), rt::k(K + 2090).clone(), rt::k(K + 2091).clone()], &[("avoid", rt::k(K + 2085).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2092 /* pesto-brown */).clone(), rt::k(K + 2093).clone(), rt::k(K + 2094).clone()], &[("avoid", rt::k(K + 2085).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2095 /* pesto-freeze */).clone(), rt::k(K + 2096).clone(), rt::k(K + 2097).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2098 /* pesto-nuts */).clone(), rt::k(K + 2099).clone(), rt::k(K + 2100).clone()], &[("bias", V::Int(1))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2101 /* pesto-vegetarian */).clone(), rt::k(K + 2102).clone(), rt::k(K + 2103).clone()], &[("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2104 /* pesto-salt */).clone(), rt::k(K + 2105).clone(), rt::k(K + 2106).clone()], &[("avoid", rt::k(K + 2107).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2108 /* rusty-cake-tin */).clone(), rt::k(K + 2109).clone(), rt::k(K + 2110).clone()], &[("avoid", rt::k(K + 2111).clone()), ("bias", V::Int(2))])?);
i341.push(rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2112 /* smoke-meat */).clone(), rt::k(K + 2113).clone(), rt::g(n::G__smoke_food)], &[("avoid", rt::k(K + 2114).clone()), ("ask", rt::k(K + 2115).clone()), ("guard", rt::g(n::G__asks_about_a_smoker)), ("bias", V::Int(3))])?); i341 }));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_KEEP_HOW, rt::k(K + 2116).clone());
    rt::gset(n::G_KEEP_QUALITIES, rt::k(K + 2117).clone());
    rt::gset(n::G__KEEP_FOOD, rt::k(K + 2118).clone());
    rt::gset(n::G__KEEP_MEAT, rt::k(K + 2119).clone());
    rt::gset(n::G__KEEP_GRAIN_WORDS, rt::const_set(rt::k(K + 2120), true));
    rt::gset(n::G__KEEP_STACK_WORDS, rt::const_set(rt::k(K + 2121), true));
    rt::gset(n::G__KEEP_FLATBREAD_WORDS, rt::const_set(rt::k(K + 2122), true));
    rt::gset(n::G__KEEP_POUR_WORDS, rt::const_set(rt::k(K + 2123), true));
    rt::gset(n::G__KEEP_COVERED_WORDS, rt::const_set(rt::k(K + 2124), true));
    rt::gset(n::G__KEEP_CRISP_HELD_WORDS, rt::const_set(rt::k(K + 2125), true));
    rt::gset(n::G__KEEP_STICK_WORDS, rt::const_set(rt::k(K + 2126), true));
    rt::gset(n::G__KEEP_HOT_WORDS, rt::const_set(rt::k(K + 2127), true));
    rt::gset(n::G__KEEP_SOFT_WORDS, rt::const_set(rt::k(K + 2128), true));
    rt::gset(n::G__KEEP_BOILED, rt::k(K + 2129).clone());
    rt::gset(n::G__keep_how, rt::def(&SIG__keep_how, vec![], self::_keep_how));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2130 /* keep-how */).clone(), V::tuple(vec![rt::g_checked(n::G_KEEP_HOW, "KEEP_HOW")?, rt::g_checked(n::G_KEEP_QUALITIES, "KEEP_QUALITIES")?, rt::g_checked(n::G__FOOD, "_FOOD")?]), rt::g(n::G__keep_how)], &[("bias", V::Int(-1)), ("ask", rt::g_checked(n::G_KEEP_QUALITIES, "KEEP_QUALITIES")?), ("avoid", rt::k(K + 2131).clone())])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2132 /* ribs-low-and-slow */).clone(), rt::k(K + 2133).clone(), rt::k(K + 2134).clone()], &[("avoid", rt::k(K + 2135).clone()), ("bias", V::Int(2))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2136 /* prick-sausages */).clone(), rt::k(K + 2137).clone(), rt::k(K + 2138).clone()], &[("avoid", rt::k(K + 2139).clone()), ("bias", V::Int(2))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2140 /* jelly-wont-set */).clone(), rt::k(K + 2141).clone(), rt::k(K + 2142).clone()], &[("avoid", rt::k(K + 2143).clone()), ("bias", V::Int(2))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2144 /* peas-that-stay-hard */).clone(), rt::k(K + 2145).clone(), rt::k(K + 2146).clone()], &[("avoid", rt::k(K + 2147).clone()), ("bias", V::Int(2))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2148 /* bread-machine-loaf-failed */).clone(), rt::k(K + 2149).clone(), rt::k(K + 2150).clone()], &[("avoid", rt::k(K + 2151).clone()), ("bias", V::Int(2))])?], &[])?;
    rt::gset(n::G_COLD_CUP_NAMES, rt::k(K + 2152).clone());
    rt::gset(n::G_COLD_CUP_ASKS, rt::k(K + 2153).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2154 /* a-cup-going-cold */).clone(), V::tuple(vec![rt::g_checked(n::G_COLD_CUP_NAMES, "COLD_CUP_NAMES")?, rt::g_checked(n::G_COLD_CUP_ASKS, "COLD_CUP_ASKS")?]), rt::k(K + 2155).clone()], &[("ask", rt::g_checked(n::G_COLD_CUP_ASKS, "COLD_CUP_ASKS")?), ("avoid", rt::k(K + 2156).clone()), ("bias", V::Int(3))])?], &[])?;
    rt::gset(n::G__RICE_PUDDING_SLOW, rt::k(K + 2157).clone());
    rt::gset(n::G__RICE_PUDDING_MICROWAVE, rt::k(K + 2158).clone());
    rt::gset(n::G__RICE_PUDDING_PRESSURE, rt::k(K + 2159).clone());
    rt::gset(n::G__rice_pudding_pot, rt::def(&SIG__rice_pudding_pot, vec![], self::_rice_pudding_pot));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2160 /* rice-pudding-pot */).clone(), rt::k(K + 2161).clone(), rt::g(n::G__rice_pudding_pot)], &[("avoid", rt::k(K + 2162).clone()), ("ask", rt::k(K + 2163).clone()), ("bias", V::Int(2))])?], &[])?;
    rt::gset(n::G__VEGETARIAN_FOODS, rt::k(K + 2164).clone());
    rt::gset(n::G__VEG_SHAPE, rt::k(K + 2165).clone());
    'l357: for x356 in rt::iter(&rt::g_checked(n::G__VEGETARIAN_FOODS, "_VEGETARIAN_FOODS")?)? {
        let w358 = x356;
        let u358 = rt::unpack(&w358, 2)?;
        rt::gset(n::G__names, u358[0].clone());
        rt::gset(n::G__verdict, u358[1].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::add(rt::k(K + 2166 /* is-veg- */), &rt::method(&rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?, "replace", &[rt::k(K + 5 /*   */).clone(), rt::k(K + 2167 /* - */).clone()], &[])?)?, V::tuple(vec![rt::g_checked(n::G__names, "_names")?, rt::g_checked(n::G__VEG_SHAPE, "_VEG_SHAPE")?]), rt::g_checked(n::G__verdict, "_verdict")?], &[("ask", rt::k(K + 2168).clone()), ("bias", V::Int(2))])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2169 /* vegetarian-label */).clone(), rt::k(K + 2170).clone(), rt::k(K + 2171).clone()], &[("avoid", rt::k(K + 2172).clone()), ("bias", V::Int(1))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2173 /* tenderise-cheap-meat */).clone(), rt::k(K + 2174).clone(), rt::k(K + 2175).clone()], &[("avoid", rt::k(K + 2176).clone()), ("bias", V::Int(1))])?], &[])?;
    rt::gset(n::G_NO_APPLIANCE, rt::k(K + 2177).clone());
    rt::gset(n::G__no_appliance, rt::def(&SIG__no_appliance, vec![], self::_no_appliance));
    Ok(())
}

fn init_4() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2178 /* kitchen-without-an-appliance */).clone(), V::tuple(vec![rt::g_checked(n::G_NO_APPLIANCE, "NO_APPLIANCE")?, rt::k(K + 2179).clone()]), rt::g(n::G__no_appliance)], &[("avoid", rt::k(K + 2180).clone()), ("bias", V::Int(2))])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2181 /* duck-eggs */).clone(), rt::k(K + 2182).clone(), rt::k(K + 2183).clone()], &[("bias", V::Int(3)), ("avoid", rt::k(K + 2184).clone())])?], &[])?;
    rt::gset(n::G__SMOKED_FISH, rt::k(K + 2185).clone());
    rt::gset(n::G__SMOKED_FISH_REPLY, rt::k(K + 2186).clone());
    rt::gset(n::G_SMOKED_SALMON_ALREADY, rt::k(K + 2187).clone());
    rt::gset(n::G__smoked_fish_reply, rt::def(&SIG__smoked_fish_reply, vec![], self::_smoked_fish_reply));
    rt::gset(n::G__smoked_fish, rt::def(&SIG__smoked_fish, vec![], self::_smoked_fish));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::call(&rt::g_checked(n::G_entry, "entry")?, &[rt::k(K + 2188 /* smoked-fish */).clone(), rt::k(K + 2189).clone(), rt::g(n::G__smoked_fish_reply)], &[("avoid", rt::k(K + 2190).clone()), ("bias", V::Int(2))])?], &[])?;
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
