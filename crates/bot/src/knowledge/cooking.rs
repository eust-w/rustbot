//! Generated from `bot/knowledge/cooking.py` by tools/py2rs.py.
//!
//! Cooking and food: everyday how-tos, timings, fixes and food safety.
//!
//! The answers lane owns this domain. Everything here is data plus a few small functions:
//! one Entry per thing people ask about, keyed by the words that identify it (a dish, an
//! ingredient, a kitchen problem), and phrased the way a good cook would explain it. The
//! matcher in bot/knowledge/lookup.py finds the entry; bot/modules/answers.py answers.
//!
//! Timings are for a home oven and say so; fan ovens run about 20C cooler in Celsius
//! terms, so the entries give both where it matters.
//!
//! Two kinds of entry sit side by side: a technique ("how long do I boil potatoes") and a dish
//! ("what can I make with potatoes and cheese"). The dish entries are keyed by the thing in the
//! fridge, so "half a cabbage", "a tin of chickpeas" and "bananas going brown" each reach a
//! recipe; the general "what shall I cook" entry keeps out of any line that names a food, because
//! the food's own entry answers it better.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 153;
const K: u32 = 15299;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 12198;
    pub const G_line_as_read: u32 = 12199;
    pub const G_KEEP_QUALITY_WORDS: u32 = 12200;
    pub const G_PLAN_NAMES: u32 = 12201;
    pub const G_COOKED_KEEP_ASK: u32 = 12202;
    pub const G_COOKED_KEEP_AVOID: u32 = 12203;
    pub const G_COOKED_KEEPS: u32 = 12204;
    pub const G_entry: u32 = 12205;
    pub const G_find: u32 = 12206;
    pub const G_kinds_entries: u32 = 12207;
    pub const G__says_it_has_gone_off: u32 = 12208;
    pub const G_TOOTH_OR_GUM: u32 = 12209;
    pub const G__NOT_MINE: u32 = 12210;
    pub const G__says_a_diet: u32 = 12211;
    pub const G__BAKE_FAULT: u32 = 12212;
    pub const G__BAKE_FAULT_FAMILIES: u32 = 12213;
    pub const G__BAKE_THING: u32 = 12214;
    pub const G__bake_always: u32 = 12215;
    pub const G__bake_fault: u32 = 12216;
    pub const G_a_price_is_judged: u32 = 12217;
    pub const G_BIRD_GRAMS: u32 = 12218;
    pub const G_people_in_groups: u32 = 12219;
    pub const G_NOT_WANTED: u32 = 12220;
    pub const G_MEAL_IDEAS: u32 = 12221;
    pub const G_SIDES: u32 = 12222;
    pub const G_SEASONINGS: u32 = 12223;
    pub const G_DIET_VARIANTS: u32 = 12224;
    pub const G_FREEZE_FACTS: u32 = 12225;
    pub const G_FOOD_CALORIES: u32 = 12226;
    pub const G_FOOD_NUTRIENTS: u32 = 12227;
    pub const G_FOOD_CALORIE_MEALS: u32 = 12228;
    pub const G_BAKES: u32 = 12229;
    pub const G_KEEPS: u32 = 12230;
    pub const G_PANTRY: u32 = 12231;
    pub const G_DISHES: u32 = 12232;
    pub const G_RECIPES: u32 = 12233;
    pub const G_ANSWERS: u32 = 12234;
    pub const G_BREAD_TIP: u32 = 12235;
    pub const G_BAKED_GOODS: u32 = 12236;
    pub const G_BAKED_GOODS_WORDS: u32 = 12237;
    pub const G_CONTAINER_FOODS: u32 = 12238;
    pub const G_CONTAINER_MONTHS: u32 = 12239;
    pub const G__container_keep: u32 = 12240;
    pub const G__stuck_jar: u32 = 12241;
    pub const G__baked_keep: u32 = 12242;
    pub const G_KEEP_ASK: u32 = 12243;
    pub const G_OPEN_ASK: u32 = 12244;
    pub const G__FOOD: u32 = 12245;
    pub const G__A_FAULT_SAID: u32 = 12246;
    pub const G__A_TASTE: u32 = 12247;
    pub const G__corn: u32 = 12248;
    pub const G_BASICS: u32 = 12249;
    pub const G__STAPLE_NAMES: u32 = 12250;
    pub const G__learn_to_cook: u32 = 12251;
    pub const G_NOT_A_METHOD: u32 = 12252;
    pub const G_KNOWS_READY: u32 = 12253;
    pub const G_DISH_BEFORE: u32 = 12254;
    pub const G_DISH_AFTER: u32 = 12255;
    pub const G_STAPLE_ASK: u32 = 12256;
    pub const G__BODY_TOO_THICK: u32 = 12257;
    pub const G__BODY_TOO_THIN: u32 = 12258;
    pub const G__TOO_THICK_SAID: u32 = 12259;
    pub const G__REST_BODY: u32 = 12260;
    pub const G__REST_CUT: u32 = 12261;
    pub const G__REST_CUT_PHRASE: u32 = 12262;
    pub const G__resting_a_body_part: u32 = 12263;
    pub const G__rest_the_meat: u32 = 12264;
    pub const G__body: u32 = 12265;
    pub const G_CHILD_WORDS: u32 = 12266;
    pub const G__about_a_child: u32 = 12267;
    pub const G_KIDS_VEG: u32 = 12268;
    pub const G_ADULT_VEG: u32 = 12269;
    pub const G__more_veg: u32 = 12270;
    pub const G__the_veg_card_was_just_said: u32 = 12271;
    pub const G__kids_veg: u32 = 12272;
    pub const G__harvest_crops: u32 = 12273;
    pub const G__done_words: u32 = 12274;
    pub const G__A_HEAT_OR_TIME: u32 = 12275;
    pub const G__A_HOW_MUCH: u32 = 12276;
    pub const G__A_SIDE_SAID: u32 = 12277;
    pub const G__not_a_portion_ask: u32 = 12278;
    pub const G__staple: u32 = 12279;
    pub const G__AN_APPLIANCE: u32 = 12280;
    pub const G__an_appliance_has_the_line: u32 = 12281;
    pub const G__a_guard_said: u32 = 12282;
    pub const G__pancakes: u32 = 12283;
    pub const G__pancake_batch: u32 = 12284;
    pub const G__sweet_potato: u32 = 12285;
    pub const G_PET_LINE_WORDS: u32 = 12286;
    pub const G__thighs: u32 = 12287;
    pub const G__weight_words: u32 = 12288;
    pub const G__legs: u32 = 12289;
    pub const G__legs_method: u32 = 12290;
    pub const G_TENDER_ADJECTIVE_BEFORE: u32 = 12291;
    pub const G__tenders_are_a_piece: u32 = 12292;
    pub const G__tenders_method: u32 = 12293;
    pub const G__bird_weight: u32 = 12294;
    pub const G__hours_words: u32 = 12295;
    pub const G__in_words: u32 = 12296;
    pub const G__chicken_time: u32 = 12297;
    pub const G_SEASONING_ASKS: u32 = 12298;
    pub const G__A_RUB: u32 = 12299;
    pub const G__a_seasoning: u32 = 12300;
    pub const G_SIDE_ASKS: u32 = 12301;
    pub const G__ONES: u32 = 12302;
    pub const G__TEENS: u32 = 12303;
    pub const G__TENS: u32 = 12304;
    pub const G__spelled_counts: u32 = 12305;
    pub const G__CROWD_NUMBERS: u32 = 12306;
    pub const G__CROWD_SPELLED: u32 = 12307;
    pub const G__CROWD_FOR: u32 = 12308;
    pub const G__CROWD_WITHIN: u32 = 12309;
    pub const G__CROWD_PHRASES: u32 = 12310;
    pub const G__OCCASIONS: u32 = 12311;
    pub const G__NOT_A_TABLE: u32 = 12312;
    pub const G__people_after: u32 = 12313;
    pub const G__crowd: u32 = 12314;
    pub const G__TABLE_PHRASES: u32 = 12315;
    pub const G__NAMED_TABLE: u32 = 12316;
    pub const G__named_table: u32 = 12317;
    pub const G__table_text: u32 = 12318;
    pub const G__CROWD_VERBS: u32 = 12319;
    pub const G__CROWD_FOOD: u32 = 12320;
    pub const G__CROWD_QUANTITY: u32 = 12321;
    pub const G__CROWD_NOT_A_MEAL: u32 = 12322;
    pub const G__crowd_ask: u32 = 12323;
    pub const G__CROWD_WORDS: u32 = 12324;
    pub const G__trays: u32 = 12325;
    pub const G__crowd_meal: u32 = 12326;
    pub const G__occasion: u32 = 12327;
    pub const G__crowd_or_any: u32 = 12328;
    pub const G_A_TIME_OR_HEAT_ASK: u32 = 12329;
    pub const G__sides: u32 = 12330;
    pub const G_plan_side: u32 = 12331;
    pub const G_side_for: u32 = 12332;
    pub const G__table_side: u32 = 12333;
    pub const G__plan_side: u32 = 12334;
    pub const G_ANY_MEAL: u32 = 12335;
    pub const G_DIABETIC_PLATE: u32 = 12336;
    pub const G_DIABETES_WORDS: u32 = 12337;
    pub const G__says_diabetes: u32 = 12338;
    pub const G_PLAN_WEEK: u32 = 12339;
    pub const G_PLAN_CHEAP: u32 = 12340;
    pub const G_PLAN_BATCH: u32 = 12341;
    pub const G_MONTHS_SAID: u32 = 12342;
    pub const G_GOING_SAID: u32 = 12343;
    pub const G_EATING_WORDS: u32 = 12344;
    pub const G_PLAN_WORDS: u32 = 12345;
    pub const G_CHEAP_PLAN_WORDS: u32 = 12346;
    pub const G_TONIGHT_WORDS: u32 = 12347;
    pub const G_TIME_PHRASES: u32 = 12348;
    pub const G_TIME_WORDS: u32 = 12349;
    pub const G_TIME_TWENTY: u32 = 12350;
    pub const G_TIME_SOON: u32 = 12351;
    pub const G_TIME_MIDDLING: u32 = 12352;
    pub const G__minutes_named: u32 = 12353;
    pub const G__time_budget: u32 = 12354;
    pub const G_CHEAP_DISHES: u32 = 12355;
    pub const G_CHEAP_TAIL: u32 = 12356;
    pub const G_CHEAP_TAIL_MEATFREE: u32 = 12357;
    pub const G__cheap_dinners: u32 = 12358;
    pub const G_PROTEIN_SOURCES: u32 = 12359;
    pub const G_PROTEIN_COMPLETE: u32 = 12360;
    pub const G__protein: u32 = 12361;
    pub const G_BAKED_APPLES: u32 = 12362;
    pub const G_BAKED_FRUIT: u32 = 12363;
    pub const G_STEWED_FRUIT: u32 = 12364;
    pub const G_MICROWAVED_FRUIT: u32 = 12365;
    pub const G__SOFT_FRUIT: u32 = 12366;
    pub const G__SOFT_FRUIT_WANTS_THE_OVEN: u32 = 12367;
    pub const G__a_soft_fruit_is_still_a_cooking_question: u32 = 12368;
    pub const G__the_baked_fruit: u32 = 12369;
    pub const G__bake_fruit: u32 = 12370;
    pub const G_JACKET_BAKE: u32 = 12371;
    pub const G_JACKET_FILL: u32 = 12372;
    pub const G__jacket: u32 = 12373;
    pub const G_JAM_RECIPE: u32 = 12374;
    pub const G_CHUTNEY_RECIPE: u32 = 12375;
    pub const G__jam_make: u32 = 12376;
    pub const G_POACH_FISH: u32 = 12377;
    pub const G__poach_fish: u32 = 12378;
    pub const G_MUSHROOM_WASH: u32 = 12379;
    pub const G_MUSHROOM_PEEL: u32 = 12380;
    pub const G__mushroom_wash: u32 = 12381;
    pub const G__meal_plan: u32 = 12382;
    pub const G__same: u32 = 12383;
    pub const G__BAKED_GOODS: u32 = 12384;
    pub const G__NO_SPREAD_RISE: u32 = 12385;
    pub const G__CAKE_NAMES: u32 = 12386;
    pub const G__NO_CAKE_RISE: u32 = 12387;
    pub const G__NO_LOAF_RISE: u32 = 12388;
    pub const G__BAKE_KEEPING: u32 = 12389;
    pub const G__BAKED: u32 = 12390;
    pub const G__BAKE_NAMES: u32 = 12391;
    pub const G__the_bake_named: u32 = 12392;
    pub const G__BAKE_DISH: u32 = 12393;
    pub const G__RICE_DISH: u32 = 12394;
    pub const G__DIP_DISH: u32 = 12395;
    pub const G__SAUCE_DISH: u32 = 12396;
    pub const G__asks_why: u32 = 12397;
    pub const G__dry: u32 = 12398;
    pub const G__bread: u32 = 12399;
    pub const G_COMING_APART: u32 = 12400;
    pub const G__FISH_NAMES: u32 = 12401;
    pub const G__COMING_APART_ON_PURPOSE: u32 = 12402;
    pub const G__MUSHY_OWN_ROW: u32 = 12403;
    pub const G__falls_apart: u32 = 12404;
    pub const G__DOUGH_WET: u32 = 12405;
    pub const G__DOUGH_DRY: u32 = 12406;
    pub const G__DOUGH_NOT: u32 = 12407;
    pub const G__dough: u32 = 12408;
    pub const G__MASH_DISH: u32 = 12409;
    pub const G__CHICKPEA_WET: u32 = 12410;
    pub const G__GREEN_DIP_WET: u32 = 12411;
    pub const G__OLIVE_DIP_WET: u32 = 12412;
    pub const G__DIP_DISH_WET: u32 = 12413;
    pub const G__AVOCADO_WET: u32 = 12414;
    pub const G__PASTRY_WET: u32 = 12415;
    pub const G__PASTRY_DOUGH_WET: u32 = 12416;
    pub const G__DUMPLING_WET: u32 = 12417;
    pub const G__RICE_WET: u32 = 12418;
    pub const G__RISOTTO_WET: u32 = 12419;
    pub const G__COUSCOUS_WET: u32 = 12420;
    pub const G__WET_FOOD: u32 = 12421;
    pub const G__BAKE_WET: u32 = 12422;
    pub const G__FRY_MIX_WET: u32 = 12423;
    pub const G__BREAD_DOUGH_WET: u32 = 12424;
    pub const G__BATTER_WET: u32 = 12425;
    pub const G__PORRIDGE_WET: u32 = 12426;
    pub const G__WET_CUSTARD: u32 = 12427;
    pub const G__WET_ICING: u32 = 12428;
    pub const G__WET_DRINK: u32 = 12429;
    pub const G__WET_YOGHURT: u32 = 12430;
    pub const G__WET_DIP_WORDS: u32 = 12431;
    pub const G__WET_DAL: u32 = 12432;
    pub const G__WET_SLAW: u32 = 12433;
    pub const G__PLANT_MILK: u32 = 12434;
    pub const G__PLANT_MILK_DISH: u32 = 12435;
    pub const G__watery: u32 = 12436;
    pub const G__lumpy: u32 = 12437;
    pub const G__FREEZE_AVOID: u32 = 12438;
    pub const G__CHEAP_AVOID: u32 = 12439;
    pub const G__MEAL_ASK_AVOID: u32 = 12440;
    pub const G_WANT_SOMETHING_ELSE: u32 = 12441;
    pub const G__CLUMP_WORDS: u32 = 12442;
    pub const G__EGG_STORE: u32 = 12443;
    pub const G__EGG_STORE_TEXT: u32 = 12444;
    pub const G__EGG_TEST_TEXT: u32 = 12445;
    pub const G__eggs: u32 = 12446;
    pub const G__pasta_cook: u32 = 12447;
    pub const G__popcorn_make: u32 = 12448;
    pub const G__popcorn_keep: u32 = 12449;
    pub const G__STEWED_FRUIT: u32 = 12450;
    pub const G__STEWED_WHY: u32 = 12451;
    pub const G__stewed_fruit: u32 = 12452;
    pub const G__tough: u32 = 12453;
    pub const G__BAKE: u32 = 12454;
    pub const G__salty: u32 = 12455;
    pub const G__scramble: u32 = 12456;
    pub const G__EGG_DISH: u32 = 12457;
    pub const G__EGG_FAULT: u32 = 12458;
    pub const G__EGG_PAN: u32 = 12459;
    pub const G__EGG_FRITTATA: u32 = 12460;
    pub const G__EGG_QUICHE: u32 = 12461;
    pub const G__EGG_FRIED: u32 = 12462;
    pub const G__EGG_SAUCE: u32 = 12463;
    pub const G__egg_fault: u32 = 12464;
    pub const G__cookies: u32 = 12465;
    pub const G__chocolate: u32 = 12466;
    pub const G__GRAIN_FOOD: u32 = 12467;
    pub const G__GRAIN_WORD: u32 = 12468;
    pub const G__grainy: u32 = 12469;
    pub const G__SUGAR_MAKING: u32 = 12470;
    pub const G__SUGAR_TROUBLE: u32 = 12471;
    pub const G__sugar_work: u32 = 12472;
    pub const G__soup: u32 = 12473;
    pub const G__flat: u32 = 12474;
    pub const G__FROM_FROZEN: u32 = 12475;
    pub const G__FROZEN_TIME: u32 = 12476;
    pub const G__FROZEN_WHAT: u32 = 12477;
    pub const G__FROZEN_ASK: u32 = 12478;
    pub const G__FROZEN_CUTS: u32 = 12479;
    pub const G__FROZEN_WHOLE: u32 = 12480;
    pub const G__FROZEN_ONE: u32 = 12481;
    pub const G__FROZEN_MANY: u32 = 12482;
    pub const G__frozen_from_the_bag: u32 = 12483;
    pub const G__FROZEN_CUT_WORDS: u32 = 12484;
    pub const G__frozen_cook_reply: u32 = 12485;
    pub const G__meat_defrost: u32 = 12486;
    pub const G__turkey: u32 = 12487;
    pub const G__cut_time: u32 = 12488;
    pub const G__turkey_cut: u32 = 12489;
    pub const G__hummus: u32 = 12490;
    pub const G_JOINT_BEEF: u32 = 12491;
    pub const G_JOINT_PORK: u32 = 12492;
    pub const G_GOING_OFF_ASK: u32 = 12493;
    pub const G_KEEPING_VERB: u32 = 12494;
    pub const G_IN_THE_OVEN: u32 = 12495;
    pub const G__roast_joint: u32 = 12496;
    pub const G_KEEPING_SENSE: u32 = 12497;
    pub const G__MINCE_GRAIN_DISH: u32 = 12498;
    pub const G__MINCE_GRAIN_WORD: u32 = 12499;
    pub const G__MINCE_PIE_PHRASE: u32 = 12500;
    pub const G__BOLOGNESE_WORDS: u32 = 12501;
    pub const G__mince_grainy: u32 = 12502;
    pub const G__mince: u32 = 12503;
    pub const G_VAGUE: u32 = 12504;
    pub const G__VAGUE_KEYS: u32 = 12505;
    pub const G_MEAT: u32 = 12506;
    pub const G_FISH: u32 = 12507;
    pub const G_DAIRY: u32 = 12508;
    pub const G_CHEESES: u32 = 12509;
    pub const G_EGGS: u32 = 12510;
    pub const G_NUTS: u32 = 12511;
    pub const G_GLUTEN: u32 = 12512;
    pub const G_SHELLFISH: u32 = 12513;
    pub const G_FAMILIES: u32 = 12514;
    pub const G_NO_MEAT_DIET: u32 = 12515;
    pub const G_CONDITION_BANS: u32 = 12516;
    pub const G_NOT_THIS: u32 = 12517;
    pub const G_FOOD: u32 = 12518;
    pub const G_AVOIDED: u32 = 12519;
    pub const G_FREEFROM: u32 = 12520;
    pub const G_TROUBLE: u32 = 12521;
    pub const G__said_so_far: u32 = 12522;
    pub const G__PEOPLE_AFTER: u32 = 12523;
    pub const G__COUNT_WORD_SHAPES: u32 = 12524;
    pub const G__COUNT_VALUE: u32 = 12525;
    pub const G_MEATLESS_ROAST: u32 = 12526;
    pub const G__head_count: u32 = 12527;
    pub const G__roast_shopping: u32 = 12528;
    pub const G__DIET_ASKED: u32 = 12529;
    pub const G__DIET_ASK_NOT_A_FOOD: u32 = 12530;
    pub const G__ask_about_the_food: u32 = 12531;
    pub const G__excluded: u32 = 12532;
    pub const G__LACTOSE_WORDS: u32 = 12533;
    pub const G__NOT_LACTOSE_WORDS: u32 = 12534;
    pub const G__a_lactose_intolerance: u32 = 12535;
    pub const G__record_says_lactose: u32 = 12536;
    pub const G__their_diet_is_a_lactose_intolerance: u32 = 12537;
    pub const G_LIST_JOINERS: u32 = 12538;
    pub const G_LIST_FOODS: u32 = 12539;
    pub const G__families_of: u32 = 12540;
    pub const G__foods_in_list: u32 = 12541;
    pub const G__list_words: u32 = 12542;
    pub const G__denied_at: u32 = 12543;
    pub const G_EAT_ASK: u32 = 12544;
    pub const G_FANCY_ASK: u32 = 12545;
    pub const G_EAT_ASK_THEM: u32 = 12546;
    pub const G_MADE_OF: u32 = 12547;
    pub const G__names: u32 = 12548;
    pub const G__families: u32 = 12549;
    pub const G__name: u32 = 12550;
    pub const G_FAMILY_SAY: u32 = 12551;
    pub const G_SELF_SAY: u32 = 12552;
    pub const G_FISH_SPLIT: u32 = 12553;
    pub const G_EAT_ASK_BARE: u32 = 12554;
    pub const G_EAT_ASK_IF: u32 = 12555;
    pub const G_EAT_ANY: u32 = 12556;
    pub const G_EAT_ANY_WORDS: u32 = 12557;
    pub const G_MAY_HAVE: u32 = 12558;
    pub const G_BAN_SAY: u32 = 12559;
    pub const G_ANY_FAMILY: u32 = 12560;
    pub const G__food_named: u32 = 12561;
    pub const G__foods_named: u32 = 12562;
    pub const G_SINGULAR_IN_S: u32 = 12563;
    pub const G__is_plural: u32 = 12564;
    pub const G__named_as: u32 = 12565;
    pub const G__bans_for: u32 = 12566;
    pub const G_THIRD_PERSON: u32 = 12567;
    pub const G__mine_only: u32 = 12568;
    pub const G__bans_from_store: u32 = 12569;
    pub const G__bans_of: u32 = 12570;
    pub const G__named_families: u32 = 12571;
    pub const G__bans_said: u32 = 12572;
    pub const G_BAN_SAY_NAME: u32 = 12573;
    pub const G_FREE_OF: u32 = 12574;
    pub const G__the_guest: u32 = 12575;
    pub const G__food_may: u32 = 12576;
    pub const G__someones_else_can_eat: u32 = 12577;
    pub const G__not_for_them: u32 = 12578;
    pub const G__POINTING: u32 = 12579;
    pub const G__LEAVE_IT_OUT: u32 = 12580;
    pub const G__foods_a_line_points_at: u32 = 12581;
    pub const G_pointed_at_a_food: u32 = 12582;
    pub const G_suits_them: u32 = 12583;
    pub const G_considered: u32 = 12584;
    pub const G__free_of: u32 = 12585;
    pub const G_NOT_SETTLED_BY_THE_RECIPE: u32 = 12586;
    pub const G__bans_it: u32 = 12587;
    pub const G__food_they_avoid: u32 = 12588;
    pub const G_LACTOSE_LOW: u32 = 12589;
    pub const G_LACTOSE_HIGH: u32 = 12590;
    pub const G__LACTOSE_SAYS: u32 = 12591;
    pub const G__LACTOSE_FREE_ASK: u32 = 12592;
    pub const G__lactose_answer: u32 = 12593;
    pub const G__one_food_answer: u32 = 12594;
    pub const G__no_meat_also_means_fish: u32 = 12595;
    pub const G__bans: u32 = 12596;
    pub const G_MEAT_SAYS: u32 = 12597;
    pub const G_FISH_SAYS: u32 = 12598;
    pub const G_DAIRY_SAYS: u32 = 12599;
    pub const G_EGG_SAYS: u32 = 12600;
    pub const G_NUT_SAYS: u32 = 12601;
    pub const G_SHELLFISH_SAYS: u32 = 12602;
    pub const G_DAIRY_SWAPS: u32 = 12603;
    pub const G_NUT_SWAPS: u32 = 12604;
    pub const G_GLUTEN_WORDS: u32 = 12605;
    pub const G_GLUTEN_SWAPS: u32 = 12606;
    pub const G_NOT_THE_DAIRY: u32 = 12607;
    pub const G_CAUTION_SAID: u32 = 12608;
    pub const G_PLANT_SAID: u32 = 12609;
    pub const G_SWAP_BEFORE: u32 = 12610;
    pub const G_SWAP_AFTER: u32 = 12611;
    pub const G_SWAP_WINDOW: u32 = 12612;
    pub const G__a_swap_not_a_dish: u32 = 12613;
    pub const G__says_a_food: u32 = 12614;
    pub const G_avoids: u32 = 12615;
    pub const G__family_of: u32 = 12616;
    pub const G_avoids_for_the_one_talked_about: u32 = 12617;
    pub const G__the_banned_words: u32 = 12618;
    pub const G_SWAP_CLAUSE: u32 = 12619;
    pub const G_SAYS_THE_FOOD_IS_OUT: u32 = 12620;
    pub const G_GLUTEN_FREE_ALREADY: u32 = 12621;
    pub const G_SUBSTITUTE_ASK: u32 = 12622;
    pub const G__rewritten_outside_swaps: u32 = 12623;
    pub const G__uncautioned: u32 = 12624;
    pub const G__nut_swapped: u32 = 12625;
    pub const G__a_nut_swap_is_safe: u32 = 12626;
    pub const G_fitted_for_the_one_talked_about: u32 = 12627;
    pub const G_names_a_banned_food: u32 = 12628;
    pub const G_fits_the_diet: u32 = 12629;
    pub const G__the_card_without_that_sentence: u32 = 12630;
    pub const G__any_meal: u32 = 12631;
    pub const G__NOT_A_DISH: u32 = 12632;
    pub const G__cauliflower_rice: u32 = 12633;
    pub const G__recipe_for_unknown_dish: u32 = 12634;
    pub const G__first_sentence: u32 = 12635;
    pub const G__leftover: u32 = 12636;
    pub const G__PULSES_HARD: u32 = 12637;
    pub const G__PULSES_NO_SOAK: u32 = 12638;
    pub const G__PULSES_TIN: u32 = 12639;
    pub const G__PULSES_FRESH: u32 = 12640;
    pub const G__PULSES_DRIED: u32 = 12641;
    pub const G__PULSES_APPLIANCE: u32 = 12642;
    pub const G__PULSES_KIDNEY: u32 = 12643;
    pub const G__pulses: u32 = 12644;
    pub const G__lentils: u32 = 12645;
    pub const G__PLAN_ASK: u32 = 12646;
    pub const G__keeps_its_own_name: u32 = 12647;
    pub const G_PET_ANIMALS: u32 = 12648;
    pub const G__PET_OWNED: u32 = 12649;
    pub const G__PET_EATING: u32 = 12650;
    pub const G__ORDER_NOT_A_MEAL: u32 = 12651;
    pub const G__MILK_IN_TEA_NOT_A_MEAL: u32 = 12652;
    pub const G__a_brew_not_a_dinner: u32 = 12653;
    pub const G__an_order_not_a_dinner: u32 = 12654;
    pub const G__PLANT_NOT_A_DINNER: u32 = 12655;
    pub const G__PLANT_GARDEN_VERB: u32 = 12656;
    pub const G__PLANT_COOK_ASK: u32 = 12657;
    pub const G__PLANT_SOURCE: u32 = 12658;
    pub const G__PLANT_KITCHEN_PLANT: u32 = 12659;
    pub const G__PLANT_BEARS: u32 = 12660;
    pub const G__PLANT_DO_WITH: u32 = 12661;
    pub const G__the_garden_has_this_plant: u32 = 12662;
    pub const G__PLANT_WOODY: u32 = 12663;
    pub const G__PLANT_PURCHASE: u32 = 12664;
    pub const G__a_plant_from_the_shop: u32 = 12665;
    pub const G__a_plant_not_a_dinner: u32 = 12666;
    pub const G__FEEDING_ANIMALS: u32 = 12667;
    pub const G_FEEDING_EATS: u32 = 12668;
    pub const G_FEEDING_GIVEN: u32 = 12669;
    pub const G_FEEDING_SAFE_FOR: u32 = 12670;
    pub const G_FEEDING_NOT_FOOD: u32 = 12671;
    pub const G__feeding_ask: u32 = 12672;
    pub const G__pet_not_dinner: u32 = 12673;
    pub const G_PET_MEAT_ANIMALS: u32 = 12674;
    pub const G_PET_HOME: u32 = 12675;
    pub const G_PET_NOT_FOOD: u32 = 12676;
    pub const G_PET_CARE: u32 = 12677;
    pub const G_PET_COOKING_ASK: u32 = 12678;
    pub const G__reads_as_a_pet: u32 = 12679;
    pub const G__pet_or_meat: u32 = 12680;
    pub const G__meal_ideas: u32 = 12681;
    pub const G_pantry_idea: u32 = 12682;
    pub const G__pantry_idea: u32 = 12683;
    pub const G_ANY_BREAKFAST: u32 = 12684;
    pub const G__porridge: u32 = 12685;
    pub const G_BREAKFAST_CHOICES: u32 = 12686;
    pub const G_BREAKFAST_TAIL: u32 = 12687;
    pub const G_SHORT_OF_ASK: u32 = 12688;
    pub const G__short_of_food: u32 = 12689;
    pub const G__rushed: u32 = 12690;
    pub const G__breakfast_ideas: u32 = 12691;
    pub const G_ANY_LUNCH: u32 = 12692;
    pub const G__lunch_ideas: u32 = 12693;
    pub const G_FREEZER_KEEP: u32 = 12694;
    pub const G_FREEZE_ANY: u32 = 12695;
    pub const G_HONEY_BABY: u32 = 12696;
    pub const G_HONEY_OLDER: u32 = 12697;
    pub const G__honey_age: u32 = 12698;
    pub const G__FREEZE_WORD_FORMS: u32 = 12699;
    pub const G__FREEZE_POINTS_AT: u32 = 12700;
    pub const G__points_at_something: u32 = 12701;
    pub const G__freeze_units: u32 = 12702;
    pub const G__a_freeze_fact: u32 = 12703;
    pub const G__NOT_A_FREEZER: u32 = 12704;
    pub const G__names_one_food: u32 = 12705;
    pub const G__the_dish_the_chat_names: u32 = 12706;
    pub const G__freeze_food: u32 = 12707;
    pub const G_SOYA: u32 = 12708;
    pub const G_ALSO_OUT: u32 = 12709;
    pub const G__nut_free: u32 = 12710;
    pub const G__HAVE_NONE: u32 = 12711;
    pub const G__OUT_ASK: u32 = 12712;
    pub const G__vegan_bake: u32 = 12713;
    pub const G__VEGAN_ASK: u32 = 12714;
    pub const G__asks_vegan: u32 = 12715;
    pub const G__SWAP_ASK: u32 = 12716;
    pub const G_SUBSTITUTE_PHRASES: u32 = 12717;
    pub const G_KEEPING: u32 = 12718;
    pub const G_COOK_VERBS: u32 = 12719;
    pub const G_STORAGE: u32 = 12720;
    pub const G_NUTRIENT_COLUMNS: u32 = 12721;
    pub const G_NUTRIENT_CONTEXT: u32 = 12722;
    pub const G__MINERALS: u32 = 12723;
    pub const G__NUTRIENT_WORDS: u32 = 12724;
    pub const G__NUTRIENT_ASK_WORDS: u32 = 12725;
    pub const G__NUTRIENT_DISH: u32 = 12726;
    pub const G__NUTRIENT_JOIN: u32 = 12727;
    pub const G__COUNT_WORDS: u32 = 12728;
    pub const G__plurals: u32 = 12729;
    pub const G__portion_count: u32 = 12730;
    pub const G__squashed: u32 = 12731;
    pub const G__one_letter_apart: u32 = 12732;
    pub const G__the_food_named_by_a_slip: u32 = 12733;
    pub const G__a_food_word_misspelt: u32 = 12734;
    pub const G__nutrient_food: u32 = 12735;
    pub const G__nutrient_asked: u32 = 12736;
    pub const G__PROTEIN_SHARES: u32 = 12737;
    pub const G__grams: u32 = 12738;
    pub const G__WEIGHT_WORDS: u32 = 12739;
    pub const G__AMOUNT_ASKED: u32 = 12740;
    pub const G__portion_size: u32 = 12741;
    pub const G__weight_in_the_line: u32 = 12742;
    pub const G__figure: u32 = 12743;
    pub const G__nutrients: u32 = 12744;
    pub const G__CALORIE_PLURAL: u32 = 12745;
    pub const G__CALORIE_NOT_A_DISH: u32 = 12746;
    pub const G_CALORIE_ASKS: u32 = 12747;
    pub const G__CALORIE_OWN: u32 = 12748;
    pub const G__CALORIE_DISH: u32 = 12749;
    pub const G__CALORIE_JOIN: u32 = 12750;
    pub const G__names_a_food: u32 = 12751;
    pub const G__calories: u32 = 12752;
    pub const G_GLUTEN_FREE_ASKS: u32 = 12753;
    pub const G_GLUTEN_FREE_DISHES: u32 = 12754;
    pub const G__GLUTEN_FREE_SKIP: u32 = 12755;
    pub const G__GLUTEN_MAKING: u32 = 12756;
    pub const G__gluten_free: u32 = 12757;
    pub const G_GLUTEN_FACT_DIET: u32 = 12758;
    pub const G_GLUTEN_FACT_ASKS: u32 = 12759;
    pub const G_GLUTEN_FACT_FOODS: u32 = 12760;
    pub const G_GLUTEN_FACT_SWAPS: u32 = 12761;
    pub const G_GLUTEN_FACT_NAMED_SWAP: u32 = 12762;
    pub const G_GLUTEN_FACT_NOT_PLAIN: u32 = 12763;
    pub const G_GLUTEN_FACT_OPENING: u32 = 12764;
    pub const G_GLUTEN_FACT_MAKING: u32 = 12765;
    pub const G_asks_a_gluten_fact: u32 = 12766;
    pub const G__free_of_gluten_fact: u32 = 12767;
    pub const G__SWAP_VERDICTS: u32 = 12768;
    pub const G_LACKS: u32 = 12769;
    pub const G_REQUIRES: u32 = 12770;
    pub const G_LACK_HEADS: u32 = 12771;
    pub const G_LACK_NOUNS: u32 = 12772;
    pub const G_LACK_SAID: u32 = 12773;
    pub const G_LACK_ATTACHED: u32 = 12774;
    pub const G__says_gone: u32 = 12775;
    pub const G__line: u32 = 12776;
    pub const G_missing: u32 = 12777;
    pub const G_TURNS_DOWN: u32 = 12778;
    pub const G_DECIDING: u32 = 12779;
    pub const G__sentences: u32 = 12780;
    pub const G_unusable: u32 = 12781;
    pub const G_NO_OVEN: u32 = 12782;
    pub const G_NO_HOB: u32 = 12783;
    pub const G_NO_BAKING: u32 = 12784;
    pub const G__GRIDDLE_DOUGH: u32 = 12785;
    pub const G__GRIDDLE_BATTER: u32 = 12786;
    pub const G__GRIDDLE_WARM: u32 = 12787;
    pub const G_GRIDDLE_BAKES: u32 = 12788;
    pub const G_GRIDDLE_DOUGH: u32 = 12789;
    pub const G_GRIDDLE_BATTER: u32 = 12790;
    pub const G__GRIDDLE_TAIL: u32 = 12791;
    pub const G__griddle_answer: u32 = 12792;
    pub const G_NO_OVEN_BREAD: u32 = 12793;
    pub const G_NO_KETTLE: u32 = 12794;
    pub const G_NO_OVEN_ONLY: u32 = 12795;
    pub const G_NO_MICROWAVE: u32 = 12796;
    pub const G_LISTING: u32 = 12797;
    pub const G_COOKING_ASKS: u32 = 12798;
    pub const G_SWEET_ASK: u32 = 12799;
    pub const G_CROWD: u32 = 12800;
    pub const G_BREAD: u32 = 12801;
    pub const G_CAKEISH: u32 = 12802;
    pub const G__asks_for_sweet: u32 = 12803;
    pub const G__no_baking: u32 = 12804;
    pub const G_PUDDING_IDEAS: u32 = 12805;
    pub const G__pudding_ideas: u32 = 12806;
    pub const G_without: u32 = 12807;
    pub const G_ONLY_ONE: u32 = 12808;
    pub const G_HAVE_ONE: u32 = 12809;
    pub const G_available: u32 = 12810;
    pub const G__herbs_keep: u32 = 12811;
    pub const G_COOK_WORDS: u32 = 12812;
    pub const G_NEEDS_DEFINITION: u32 = 12813;
    pub const G_WORD_SUBJECT: u32 = 12814;
    pub const G_NOT_A_COOKING_LINE: u32 = 12815;
    pub const G_DEFINITION_WORDS: u32 = 12816;
    pub const G__names_a_subject: u32 = 12817;
    pub const G__cook_word_hit: u32 = 12818;
    pub const G__cook_word: u32 = 12819;
    pub const G__MASH_NOT_THIS: u32 = 12820;
    pub const G__NO_MEAT: u32 = 12821;
    pub const G__BAKE_ALIASES: u32 = 12822;
    pub const G__bake_aliases: u32 = 12823;
    pub const G__TIMING_ASKS: u32 = 12824;
    pub const G__PANTRY_AS_WORDS: u32 = 12825;
    pub const G__pantry_words: u32 = 12826;
    pub const G__bake_hits: u32 = 12827;
    pub const G__names_a_bake: u32 = 12828;
    pub const G__ALREADY_BAKED_WORDS: u32 = 12829;
    pub const G__ALREADY_BAKED_PHRASES: u32 = 12830;
    pub const G__already_baked: u32 = 12831;
    pub const G__bake: u32 = 12832;
    pub const G__NONSTICK_CLEAN: u32 = 12833;
    pub const G__NONSTICK_KEEP: u32 = 12834;
    pub const G__non_stick_pan: u32 = 12835;
    pub const G_TEA_METHOD_TEXT: u32 = 12836;
    pub const G_TEA_POT_TEXT: u32 = 12837;
    pub const G_TEA_ICED_TEXT: u32 = 12838;
    pub const G_TEA_CLOUDY_TEXT: u32 = 12839;
    pub const G_TEA_FAULT_TEXT: u32 = 12840;
    pub const G_TEA_GREEN_TEXT: u32 = 12841;
    pub const G_TEA_TWICE_TEXT: u32 = 12842;
    pub const G__ASKS_WHAT_TO_HAVE: u32 = 12843;
    pub const G__FOR_A_MEAL: u32 = 12844;
    pub const G__tea_reply: u32 = 12845;
    pub const G__rice_time: u32 = 12846;
    pub const G__NO_YEAST: u32 = 12847;
    pub const G__bread_rise_answer: u32 = 12848;
    pub const G__COFFEE_BITTER: u32 = 12849;
    pub const G__COFFEE_SOUR: u32 = 12850;
    pub const G__COFFEE_BURNT: u32 = 12851;
    pub const G__coffee_fault: u32 = 12852;
    pub const G_LEAFY: u32 = 12853;
    pub const G_LEAFY_AVOID: u32 = 12854;
    pub const G__PAN_DISH: u32 = 12855;
    pub const G__PAN_CLEAN: u32 = 12856;
    pub const G__BURNT_PAN_REPLY: u32 = 12857;
    pub const G__PAN_WORDS: u32 = 12858;
    pub const G__REMOVAL_FROM_A_PAN: u32 = 12859;
    pub const G__BURNT_ON_A_PAN: u32 = 12860;
    pub const G__burnt_on_the_pan: u32 = 12861;
    pub const G__BURNT_DISH_REPLY: u32 = 12862;
    pub const G__BURNT_MEAT: u32 = 12863;
    pub const G__BURNT_MEAT_REPLY: u32 = 12864;
    pub const G__BURNT_VEG: u32 = 12865;
    pub const G__BURNT_VEG_REPLY: u32 = 12866;
    pub const G__BURNT_BATTER: u32 = 12867;
    pub const G__BURNT_BATTER_REPLY: u32 = 12868;
    pub const G__BURNT_EATING_ASK: u32 = 12869;
    pub const G__BURNT_EATING_REPLY: u32 = 12870;
    pub const G__ROAST_PARTS: u32 = 12871;
    pub const G__ROAST_PART_REPLY: u32 = 12872;
    pub const G__burnt_dish: u32 = 12873;
    pub const G__BAKE_NOUNS: u32 = 12874;
    pub const G__GRIME_WORDS: u32 = 12875;
    pub const G__TIN_OR_OVEN: u32 = 12876;
    pub const G__BURNT_ON: u32 = 12877;
    pub const G__VESSEL_PHRASES: u32 = 12878;
    pub const G__words_and_text: u32 = 12879;
    pub const G__says: u32 = 12880;
    pub const G__burnt_pan: u32 = 12881;
    pub const G__BAKED_BURNT: u32 = 12882;
    pub const G__TIN_SIZE: u32 = 12883;
    pub const G__TIN_FILL: u32 = 12884;
    pub const G__TIN_LINE: u32 = 12885;
    pub const G__TIN_GREASE: u32 = 12886;
    pub const G__TIN_FRUIT: u32 = 12887;
    pub const G__TIN_GREASE_WORDS: u32 = 12888;
    pub const G__TIN_LINE_WORDS: u32 = 12889;
    pub const G__TIN_FRUIT_WORDS: u32 = 12890;
    pub const G__tin_answer: u32 = 12891;
    pub const G__CAKE_FAULT_WORDS: u32 = 12892;
    pub const G__cake_fault: u32 = 12893;
    pub const G__PASTRY_SHRINK_WORDS: u32 = 12894;
    pub const G__pastry_fault: u32 = 12895;
    pub const G__BAKE_PREVENTION: u32 = 12896;
    pub const G__BAKE_BURNT: u32 = 12897;
    pub const G__BAKE_BOTTOM: u32 = 12898;
    pub const G__BAKE_BOTTOM_REPLY: u32 = 12899;
    pub const G__BAKE_STOP: u32 = 12900;
    pub const G__BAKE_DONE: u32 = 12901;
    pub const G__bake_burning: u32 = 12902;
    pub const G__burnt: u32 = 12903;
    pub const G__FRIED_GREASY: u32 = 12904;
    pub const G__POT_GREASY: u32 = 12905;
    pub const G__MEAT_GREASY: u32 = 12906;
    pub const G__PASTRY_GREASY: u32 = 12907;
    pub const G__greasy: u32 = 12908;
    pub const G__CUSTARD_NAMES: u32 = 12909;
    pub const G__split: u32 = 12910;
    pub const G__UNDER_BAKE: u32 = 12911;
    pub const G__UNDER_BREAD: u32 = 12912;
    pub const G__UNDER_STARCH: u32 = 12913;
    pub const G__UNDER_VEG: u32 = 12914;
    pub const G__undercooked: u32 = 12915;
    pub const G__DIP_FIXES: u32 = 12916;
    pub const G__DIP_PLAIN: u32 = 12917;
    pub const G_OIL_SMOKE_POINTS: u32 = 12918;
    pub const G__BODY_PART: u32 = 12919;
    pub const G__ONTO_A_PERSON: u32 = 12920;
    pub const G__a_dish_with_a_heat: u32 = 12921;
    pub const G__fat_has_landed_on_a_person: u32 = 12922;
    pub const G__SOMETHING_IS_WRONG_WITH_THE_PAN: u32 = 12923;
    pub const G__oil_smoking: u32 = 12924;
    pub const G__dip_fault: u32 = 12925;
    pub const G__SOGGY_BREAD: u32 = 12926;
    pub const G__SOGGY_LEAF: u32 = 12927;
    pub const G__soggy_lunch: u32 = 12928;
    pub const G__BAKE_FOLLOW_SHAPES: u32 = 12929;
    pub const G__NEXT_SHAPES: u32 = 12930;
    pub const G__USE_SHAPES: u32 = 12931;
    pub const G__BAKE_KEEP_SHAPES: u32 = 12932;
    pub const G__bake_keep_sentence: u32 = 12933;
    pub const G__bake_keep: u32 = 12934;
    pub const G__bake_follow: u32 = 12935;
    pub const G__BREAD_WORDS: u32 = 12936;
    pub const G__GUMMY_CAKE: u32 = 12937;
    pub const G__GUMMY_BREAD: u32 = 12938;
    pub const G__gummy: u32 = 12939;
    pub const G__LISTED_ENTRIES: u32 = 12940;
    pub const G__NO_SUGAR: u32 = 12941;
    pub const G_ENTRIES: u32 = 12942;
    pub const G__KINDS: u32 = 12943;
    pub const G__offered: u32 = 12944;
    pub const G__replaced: u32 = 12945;
    pub const G__verdict: u32 = 12946;
    pub const G_FREEZER_WORDS: u32 = 12947;
    pub const G_STILL_FROZEN_WORDS: u32 = 12948;
    pub const G_COOKING_VERBS: u32 = 12949;
    pub const G__already_cooked_is_the_question: u32 = 12950;
    pub const G_KEEP_WORDS: u32 = 12951;
    pub const G_COOKED_WORDS: u32 = 12952;
    pub const G_USE_UP_WORDS: u32 = 12953;
    pub const G_COOKING_WORDS: u32 = 12954;
    pub const G_STORING: u32 = 12955;
    pub const G_KEEP_DATE_WORDS: u32 = 12956;
    pub const G_KEEP_EXTRA_WORDS: u32 = 12957;
    pub const G_MOULD_WORDS: u32 = 12958;
    pub const G__SPOILT_WORDS: u32 = 12959;
    pub const G_KEEP_STAND_DOWN: u32 = 12960;
    pub const G_METHOD_WORDS: u32 = 12961;
    pub const G_DONENESS: u32 = 12962;
    pub const G_GREEN_SAFETY_WORDS: u32 = 12963;
    pub const G_BAKED_LINE_WORDS: u32 = 12964;
    pub const G__COOKED_KEEPING: u32 = 12965;
    pub const G__KEEPING_ASK: u32 = 12966;
    pub const G__row: u32 = 12967;
    pub const G__A_BLANK_FILLER: u32 = 12968;
    pub const G__a_food_and_not_a_blank: u32 = 12969;
    pub const G__OFF_ASK: u32 = 12970;
    pub const G__OFF_THE_THING: u32 = 12971;
    pub const G_KEEP_AHEAD_OF_THE_GENERAL: u32 = 12972;
    pub const G__reply: u32 = 12973;
    pub const G__avoid: u32 = 12974;
    pub const G__key: u32 = 12975;
    pub const G__bias: u32 = 12976;
    pub const G_KEEPS_COOKED: u32 = 12977;
    pub const G_KEEPS_COOKED_WORDS: u32 = 12978;
    pub const G_LEFTOVER_IDEAS: u32 = 12979;
    pub const G__NAMED_FOODS: u32 = 12980;
    pub const G__FOODS_SAID: u32 = 12981;
    pub const G__foods_said: u32 = 12982;
    pub const G_LEFTOVER_SOUP: u32 = 12983;
    pub const G__leftover_meal_reply: u32 = 12984;
    pub const G_NOT_THIS_FOOD: u32 = 12985;
    pub const G_PLANT_MILKS: u32 = 12986;
    pub const G_LEFTOVER_WORDS: u32 = 12987;
    pub const G_LEFT_POINTER: u32 = 12988;
    pub const G_LEFTOVER_PHRASES: u32 = 12989;
    pub const G_JOINERS: u32 = 12990;
    pub const G__words_just_before: u32 = 12991;
    pub const G_MEAL_CUES: u32 = 12992;
    pub const G_MEAL_WANTS: u32 = 12993;
    pub const G_MEAL_PHRASES: u32 = 12994;
    pub const G_BOUGHT_PHRASES: u32 = 12995;
    pub const G_MEAL_ASK_PHRASES: u32 = 12996;
    pub const G_FOOD_CUES: u32 = 12997;
    pub const G_NOT_MEAL_ASKS: u32 = 12998;
    pub const G_USE_UP_ASKS: u32 = 12999;
    pub const G_RESTRICTED_EATING: u32 = 13000;
    pub const G_SUBSTITUTE_WORDS: u32 = 13001;
    pub const G_PROBLEM_WORDS: u32 = 13002;
    pub const G_ACTIVITY_PHRASES: u32 = 13003;
    pub const G_MAKING_IT_YOURSELF_PHRASES: u32 = 13004;
    pub const G_ILLNESS_PHRASES: u32 = 13005;
    pub const G_SICK_PHRASES: u32 = 13006;
    pub const G_SICK_EAT_WORDS: u32 = 13007;
    pub const G_PREVENTION_ASK: u32 = 13008;
    pub const G_AWAY_FROM_HOME: u32 = 13009;
    pub const G__SICK_FROM_FOOD: u32 = 13010;
    pub const G_FOOD_SAFETY_RULES: u32 = 13011;
    pub const G__eat_when_ill: u32 = 13012;
    pub const G_PROBLEM_PHRASES: u32 = 13013;
    pub const G_EMPTY_PHRASES: u32 = 13014;
    pub const G_EMPTY_ASK_PHRASES: u32 = 13015;
    pub const G_MEAL_WORDS: u32 = 13016;
    pub const G_PET_WORDS: u32 = 13017;
    pub const G_EMPTY_KITCHEN: u32 = 13018;
    pub const G__INGREDIENT_WORDS: u32 = 13019;
    pub const G__fold: u32 = 13020;
    pub const G__fold_meal_ideas: u32 = 13021;
    pub const G__aliases: u32 = 13022;
    pub const G__idea: u32 = 13023;
    pub const G__alias: u32 = 13024;
    pub const G__ALIASES_BY_LENGTH: u32 = 13025;
    pub const G__ALIAS_TEXT: u32 = 13026;
    pub const G_FORMS: u32 = 13027;
    pub const G_OUT_ASKS: u32 = 13028;
    pub const G_OUT_OF_FRESH: u32 = 13029;
    pub const G_OUT_OF_FORM: u32 = 13030;
    pub const G_FORM_ADVICE: u32 = 13031;
    pub const G_FROZEN_MEAT: u32 = 13032;
    pub const G_FROZEN_FRUIT: u32 = 13033;
    pub const G_FRUIT_WORDS: u32 = 13034;
    pub const G__form_word: u32 = 13035;
    pub const G__form_swap: u32 = 13036;
    pub const G_FORM_FOODS: u32 = 13037;
    pub const G__FORM_FOOD_WORDS: u32 = 13038;
    pub const G_FORM_SWAP_WORDS: u32 = 13039;
    pub const G_NEGATIONS: u32 = 13040;
    pub const G_RULING_OUT_PHRASES: u32 = 13041;
    pub const G_REFUSAL_REACH: u32 = 13042;
    pub const G_CLAUSE_BREAK: u32 = 13043;
    pub const G__refused_before: u32 = 13044;
    pub const G_FOOD_CLASSES: u32 = 13045;
    pub const G_DIETS: u32 = 13046;
    pub const G_FILLER: u32 = 13047;
    pub const G__DIET_WORDS: u32 = 13048;
    pub const G_NEGATION_REACH: u32 = 13049;
    pub const G_COOKED_REACH: u32 = 13050;
    pub const G_SOFTENED: u32 = 13051;
    pub const G_EVENT_HEADS: u32 = 13052;
    pub const G__renamed_by_an_event: u32 = 13053;
    pub const G__READ_FOR_INGREDIENTS: u32 = 13054;
    pub const G__READ_FOR_INGREDIENTS_KEEP: u32 = 13055;
    pub const G__named_ingredients: u32 = 13056;
    pub const G__work_out_ingredients: u32 = 13057;
    pub const G_REFUSAL_JOINERS: u32 = 13058;
    pub const G__on_a_list_already_ruled_out: u32 = 13059;
    pub const G_diet_exclusions: u32 = 13060;
    pub const G_WITHOUT: u32 = 13061;
    pub const G__is_food_list: u32 = 13062;
    pub const G_ingredients: u32 = 13063;
    pub const G_negated_ingredients: u32 = 13064;
    pub const G__mentions: u32 = 13065;
    pub const G_cooked_ingredients: u32 = 13066;
    pub const G_MEAT_SWAPS: u32 = 13067;
    pub const G__VEG_WORDS: u32 = 13068;
    pub const G__VEG_PHRASES: u32 = 13069;
    pub const G__VEG_GUESTS: u32 = 13070;
    pub const G__VEG_DINNER: u32 = 13071;
    pub const G__VEG_DINNER_CHEAP: u32 = 13072;
    pub const G__VEG_ELSEWHERE: u32 = 13073;
    pub const G__SELF_VEG: u32 = 13074;
    pub const G__plain_words: u32 = 13075;
    pub const G__veg_dinner: u32 = 13076;
    pub const G__diet: u32 = 13077;
    pub const G__recent_user_turns: u32 = 13078;
    pub const G__diet_from_turns: u32 = 13079;
    pub const G__BARE_NO_CUES: u32 = 13080;
    pub const G_SHORTAGE_AFTER: u32 = 13081;
    pub const G__refused_foods: u32 = 13082;
    pub const G_refused_foods: u32 = 13083;
    pub const G_DINNER_ASK_WORDS: u32 = 13084;
    pub const G_NOT_A_DINNER_LIMIT: u32 = 13085;
    pub const G_AND_NO: u32 = 13086;
    pub const G_DINNER_NAMED: u32 = 13087;
    pub const G_SHORTAGE_WORDS: u32 = 13088;
    pub const G_LUNCH_AND_BREAKFAST: u32 = 13089;
    pub const G__STAND_IN_ASK: u32 = 13090;
    pub const G__STAND_IN_USE: u32 = 13091;
    pub const G_asks_for_a_stand_in: u32 = 13092;
    pub const G_a_dinner_without: u32 = 13093;
    pub const G__REFUSAL_CUES: u32 = 13094;
    pub const G__REFUSAL_JOINERS: u32 = 13095;
    pub const G__REFUSAL_FILLER: u32 = 13096;
    pub const G__dishes_without: u32 = 13097;
    pub const G__best_dish: u32 = 13098;
    pub const G_SENTENCE: u32 = 13099;
    pub const G__served_without: u32 = 13100;
    pub const G__without_the_trimmings: u32 = 13101;
    pub const G_dish: u32 = 13102;
    pub const G__WHAT_IS_IT: u32 = 13103;
    pub const G__reads_as_news: u32 = 13104;
    pub const G__CHOICE_WORDS: u32 = 13105;
    pub const G__COOKING_MEDIUM: u32 = 13106;
    pub const G__ANY_FOOD_TEXT: u32 = 13107;
    pub const G__any_food_text: u32 = 13108;
    pub const G__a_choice_of_foods: u32 = 13109;
    pub const G_meal: u32 = 13110;
    pub const G__meal_texts: u32 = 13111;
    pub const G__MEAL_TEXTS: u32 = 13112;
    pub const G__MEAL_METHODS: u32 = 13113;
    pub const G__is_meal_answer: u32 = 13114;
    pub const G__NUMBER_WORD: u32 = 13115;
    pub const G__TIMING: u32 = 13116;
    pub const G__BACK_REFERENCE: u32 = 13117;
    pub const G__WORD: u32 = 13118;
    pub const G__KEEP_WORDS: u32 = 13119;
    pub const G__KEEP_TIME: u32 = 13120;
    pub const G__KEEP_TIME_ASK: u32 = 13121;
    pub const G__COOKING_SENSE: u32 = 13122;
    pub const G_COOKED_KEEPING: u32 = 13123;
    pub const G__SPEAKS_OF_KEEPING: u32 = 13124;
    pub const G_speaks_of_keeping: u32 = 13125;
    pub const G_keeping_ask: u32 = 13126;
    pub const G__TOTAL_TIME: u32 = 13127;
    pub const G__RECIPE_STEP: u32 = 13128;
    pub const G__the_answer_names_a_food: u32 = 13129;
    pub const G_keeping_followup: u32 = 13130;
    pub const G_timing_followup: u32 = 13131;
    pub const G__RECIPE_ASK: u32 = 13132;
    pub const G__RECIPE_ASK_WORDS: u32 = 13133;
    pub const G__DISH_ON_ITS_OWN_FILLER: u32 = 13134;
    pub const G__this_line_only: u32 = 13135;
    pub const G__names_nothing_but_the_dish: u32 = 13136;
    pub const G__WANT_PHRASES: u32 = 13137;
    pub const G__WANT_ACTION: u32 = 13138;
    pub const G__WANT_TO_COOK: u32 = 13139;
    pub const G__WANT_TO_LEARN_COOK: u32 = 13140;
    pub const G__wants_the_dish: u32 = 13141;
    pub const G__RECIPE_NOT_THIS: u32 = 13142;
    pub const G__RECIPE_ANSWERS: u32 = 13143;
    pub const G__recipe_only_when_asked_for_this: u32 = 13144;
    pub const G__RECIPE_KEEPING: u32 = 13145;
    pub const G__RECIPE_COOKING: u32 = 13146;
    pub const G__RECIPE_GROWING_WORDS: u32 = 13147;
    pub const G_ANNOUNCED_DISH: u32 = 13148;
    pub const G__A_POT_ALREADY_MADE: u32 = 13149;
    pub const G__a_made_pot_is_not_its_recipe: u32 = 13150;
    pub const G__RECIPE_FAULT_WORDS: u32 = 13151;
    pub const G__alone: u32 = 13152;
    pub const G__USE_UP_WORDS: u32 = 13153;
    pub const G__PANTRY_FOODS: u32 = 13154;
    pub const G_names_a_dish: u32 = 13155;
    pub const G_POINT_BACK: u32 = 13156;
    pub const G_POINT_BACK_BARE: u32 = 13157;
    pub const G_THE_FOOD_OR_THE_MEAL: u32 = 13158;
    pub const G_POINT_BACK_OBJECT: u32 = 13159;
    pub const G__ideas_are_for_something_else: u32 = 13160;
    pub const G_PAIRING_WORDS: u32 = 13161;
    pub const G_SECOND_IDEA: u32 = 13162;
    pub const G_POINT_BACK_STOP: u32 = 13163;
    pub const G_recent_replies: u32 = 13164;
    pub const G__words_of: u32 = 13165;
    pub const G__food_before: u32 = 13166;
    pub const G_pointed: u32 = 13167;
    pub const G__PLANNED_FOOD: u32 = 13168;
    pub const G_SCALE_DOWN: u32 = 13169;
    pub const G_SCALE_UP: u32 = 13170;
    pub const G_SCALE_UP_WORDS: u32 = 13171;
    pub const G__scaling_reply: u32 = 13172;
    pub const G__TAIL_ENTRIES: u32 = 13173;
    pub const G_PLAN_KEYS: u32 = 13174;
    pub const G_asks_a_food_fact: u32 = 13175;
    pub const G_first_plan: u32 = 13176;
    pub const G_follow_up: u32 = 13177;
    pub const G_minutes_said: u32 = 13178;
    pub const G_plan_recent: u32 = 13179;
    pub const G_remembered: u32 = 13180;
    pub const G_wants: u32 = 13181;
    pub const G__clean: u32 = 13182;
    pub const G__said_words: u32 = 13183;
}


/// The keeping sentence for the container named a turn ago, or "" when none was named.
pub fn _container_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_food = V::Undef;
    let mut v_keep = V::Undef;
    v_turns = { let o1 = rt::get(&{ let o3 = v_memory.clone(); if rt::truthy(&o3) { o3 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))?; if rt::truthy(&o1) { o1 } else { V::list(vec![]) } };
    'l5: for x4 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
        v_turn = x4;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o6 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
        v_named = V::list({ let mut l7: Vec<V> = Vec::new();
        for x8 in rt::iter(&rt::g(n::G_CONTAINER_FOODS))? {
        let v_word = x8;
        if !rt::contains(&v_said, &v_word)? { continue; }
        l7.push(v_word.clone());
        }
l7 });
        if rt::truthy(&v_named) {
            v_food = rt::method(&rt::index(&v_named, &V::Int(0))?, "capitalize", &[], &[])?;
            if rt::contains(&rt::g(n::G_CONTAINER_MONTHS), &rt::index(&v_named, &V::Int(0))?)? {
                v_keep = if rt::truthy(&rt::method(&v_food, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) { rt::k(K + 4 /* keep */).clone() } else { rt::k(K + 5 /* keeps */).clone() };
                return Ok({ let mut s9 = String::new(); rt::push_str(&mut s9, &v_food); s9.push_str(" "); rt::push_str(&mut s9, &v_keep); s9.push_str(" for months in the fridge once it is opened, and an opened sauce or pesto 1 to 2 weeks. The label's once-opened line beats any general rule, so bin it if it smells sharp or the lid bulges."); V::from(s9) });
            }
            return Ok({ let mut s10 = String::new(); s10.push_str("An opened "); rt::push_str(&mut s10, &rt::index(&v_named, &V::Int(0))?); s10.push_str(" is best within 1 to 2 weeks, kept in the fridge, and the label's once-opened line beats any general rule. Bin it if it smells sharp, looks odd or the lid bulges."); V::from(s10) });
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__container_keep: rt::Sig = rt::Sig { name: "_container_keep", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The lid answer, with the keeping sentence when the jar holds something worth keeping.
pub fn _stuck_jar(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o14 = rt::get(&{ let o16 = v_reading.clone(); if rt::truthy(&o16) { o16 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o14) { o14 } else { { let o11 = rt::get(&{ let o13 = v_reading.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_said = rt::k(K + 8).clone();
    if { let mut r17 = false;
    'g17: for x18 in rt::iter(&rt::g(n::G_CONTAINER_FOODS))? {
    let v_word = x18;
    if rt::contains(&v_line, &v_word)? { r17 = true; break 'g17; }
    }
r17 } {
        let z19 = rt::k(K + 9).clone();
        rt::iadd(&mut v_said, &z19)?;
    }
    return Ok(v_said.clone());
}
static SIG__stuck_jar: rt::Sig = rt::Sig { name: "_stuck_jar", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The keeping answer for the small baked things, from the row the line names.
pub fn _baked_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_name = V::Undef;
    let mut v_label = V::Undef;
    let mut v_keeps = V::Undef;
    let mut v_frozen = V::Undef;
    let mut v_tip = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o21 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o21) { o21 } else { { let o20 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    'l23: for x22 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_BAKED_GOODS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x22;
        if rt::contains(&v_line, &v_name)? {
            let w24 = rt::index(&rt::g(n::G_BAKED_GOODS), &v_name)?;
            let u24 = rt::unpack(&w24, 4)?;
            v_label = u24[0].clone();
            v_keeps = u24[1].clone();
            v_frozen = u24[2].clone();
            v_tip = u24[3].clone();
            return Ok({ let mut s25 = String::new(); rt::push_str(&mut s25, &v_label); s25.push_str(" keep "); rt::push_str(&mut s25, &v_keeps); s25.push_str(". "); rt::push_str(&mut s25, &v_frozen); s25.push_str(" "); rt::push_str(&mut s25, &v_tip); V::from(s25) });
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}) };
    return Ok(v_reply.clone());
}
static SIG__baked_keep: rt::Sig = rt::Sig { name: "_baked_keep", params: &[], positional: 0, vararg: false, kwarg: false };

/// Sweetcorn, leading with the way the line asks for it.
///
/// The row answered the boil and the grill and nothing else, so "how do i microwave corn on the
/// cob" and "can you microwave sweetcorn" were a search punt while the row sat there with the
/// wrong method in it. The equipment named in the line is the tell, and the microwave is the way
/// most people cook a cob at home.
pub fn _corn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::join(rt::k(K + 10 /*   */), { let mut l26: Vec<V> = Vec::new();
    for x27 in rt::iter(&{ let o28 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } })? {
    let v_word = x27;
    l26.push(rt::lower(&rt::str(&v_word))?);
    }
l26 })?)?, rt::k(K + 10 /*   */))?;
    if { let mut r29 = false;
    'g29: for x30 in rt::iter(rt::k(K + 12))? {
    let v_cue = x30;
    if rt::contains(&v_said, &v_cue)? { r29 = true; break 'g29; }
    }
r29 } {
        return Ok(rt::k(K + 13).clone());
    }
    if { let mut r31 = false;
    'g31: for x32 in rt::iter(rt::k(K + 14))? {
    let v_cue = x32;
    if rt::contains(&v_said, &v_cue)? { r31 = true; break 'g31; }
    }
r31 } {
        return Ok(rt::k(K + 15).clone());
    }
    if { let mut r33 = false;
    'g33: for x34 in rt::iter(rt::k(K + 16))? {
    let v_cue = x34;
    if rt::contains(&v_said, &v_cue)? { r33 = true; break 'g33; }
    }
r33 } {
        return Ok(rt::k(K + 17).clone());
    }
    return Ok(rt::k(K + 18).clone());
}
static SIG__corn: rt::Sig = rt::Sig { name: "_corn", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _learn_to_cook(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = V::set({ let mut t35 = rt::Set::default();
    for x36 in rt::iter(&{ let o37 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o37) { o37 } else { rt::k(K + 19).clone() } })? {
    let v_word = x36;
    let y35 = self::_fold(&[rt::lower(&rt::str(&v_word))?])?;
    rt::set_put(&mut t35, y35)?;
    }
t35 });
    if rt::meets(&v_said, &self::_foods_said(&[])?)? {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 20).clone());
}
static SIG__learn_to_cook: rt::Sig = rt::Sig { name: "_learn_to_cook", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about resting a body, not about standing meat.
pub fn _resting_a_body_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_body = V::Undef;
    let mut v_cut = V::Undef;
    v_body = V::Bool({ let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::g(n::G__REST_BODY))? {
    let v_word = x39;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 10 /*   */), &v_word)?, rt::k(K + 10 /*   */))?)? { r38 = true; break 'g38; }
    }
r38 });
    v_cut = V::Bool({ let mut r40 = false;
    'g40: for x41 in rt::iter(&rt::g(n::G__REST_CUT))? {
    let v_word = x41;
    if rt::contains(&v_said, &rt::add(&rt::add(rt::k(K + 10 /*   */), &v_word)?, rt::k(K + 10 /*   */))?)? { r40 = true; break 'g40; }
    }
r40 });
    if (rt::truthy(&v_body) && !{ let mut r42 = false;
    'g42: for x43 in rt::iter(&rt::g(n::G__REST_CUT_PHRASE))? {
    let v_phrase = x43;
    if rt::contains(&v_said, &v_phrase)? { r42 = true; break 'g42; }
    }
r42 }) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o44 = v_body.clone(); if !rt::truthy(&o44) { o44 } else { V::Bool(!rt::truthy(&v_cut)) } });
}
static SIG__resting_a_body_part: rt::Sig = rt::Sig { name: "_resting_a_body_part", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// How long to rest the meat, unless the dish table already has the rest for this dish.
///
/// `do i need to rest a steak` and `why should i rest a chicken` were answered by the dish rows
/// in dishes.py, each with the minutes for that one dish and the reason in the same sentence. A
/// four-meat paragraph is a worse answer to a line that names one of them, so this entry turns
/// the line down and the dish row answers, the way the roast rows stand down for a rest question.
pub fn _rest_the_meat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_next_row = V::Undef;
    let mut v_minutes = V::Undef;
    let mut v_reason = V::Undef;
    let _ = rt::import_from(crate::knowledge::dishes::ID, "ask_kind")?;
    let _ = rt::import_from(crate::knowledge::dishes::ID, "reply")?;
    let _ = rt::import_from(crate::knowledge::lookup::ID, "find")?;
    v_said = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::join(rt::k(K + 10 /*   */), { let mut l45: Vec<V> = Vec::new();
    for x46 in rt::iter(&{ let o47 = rt::get(&{ let o49 = v_understood.clone(); if rt::truthy(&o49) { o49 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o47) { o47 } else { V::list(vec![]) } })? {
    let v_word = x46;
    l45.push(rt::str(&v_word));
    }
l45 })?)?, rt::k(K + 10 /*   */))?;
    if (rt::contains(&v_said, rt::k(K + 21 /*  the rest  */))? || rt::contains(&v_said, rt::k(K + 22 /*  rest of  */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_resting_a_body_part(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    if (rt::eq_str(&crate::knowledge::dishes::ask_kind(&[v_understood.clone()])?, "rest") && rt::truthy(&crate::knowledge::dishes::reply(&[rt::k(K + 23 /* rest */).clone(), v_memory.clone(), v_understood.clone()])?)) {
        v_next_row = crate::knowledge::lookup::find(&[v_understood.clone(), V::None, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_item = a[0].clone();
        Ok(V::Bool(rt::eq_str(&rt::getattr(&v_item, "id")?, "rest-meat")))
}) }, V::Bool(false)])?;
        if rt::eq_str(&rt::b(B::getattr_, &[v_next_row.clone(), rt::k(K + 26 /* id */).clone(), V::None], &[])?, "plan-followup") {
            return Ok(V::None);
        }
    }
    v_minutes = rt::k(K + 27).clone();
    v_reason = rt::k(K + 28).clone();
    if rt::contains(&{ let o50 = rt::get(&{ let o52 = v_understood.clone(); if rt::truthy(&o52) { o52 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 29 /* asks */))?; if rt::truthy(&o50) { o50 } else { rt::k(K + 19).clone() } }, rt::k(K + 30 /* why */))? {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 31 /* Rest it because  */), &v_reason)?, rt::k(K + 32 /*  -  */))?, &v_minutes)?, rt::k(K + 33))?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::index(&v_minutes, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_minutes, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 34 /* .  */))?, &rt::method(&rt::index(&v_reason, &V::Int(0))?, "upper", &[], &[])?)?, &rt::slice(&v_reason, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 33))?);
}
static SIG__rest_the_meat: rt::Sig = rt::Sig { name: "_rest_the_meat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Which way the pot is wrong, so the reply leads with the fix the person asked for.
pub fn _body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_thickening = V::Undef;
    let mut v_complaining = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::join(rt::k(K + 10 /*   */), { let mut l53: Vec<V> = Vec::new();
    for x54 in rt::iter(&{ let o55 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o55) { o55 } else { V::list(vec![]) } })? {
    let v_word = x54;
    l53.push(self::_fold(&[rt::str(&v_word)])?);
    }
l53 })?)?, rt::k(K + 10 /*   */))?;
    v_thickening = V::Bool((rt::contains(&v_said, rt::k(K + 36 /* thicken */))? || rt::contains(&v_said, rt::k(K + 37 /* thicker */))? || rt::contains(&v_said, rt::k(K + 35 /* thickening */))?));
    v_complaining = V::Bool({ let mut r56 = false;
    'g56: for x57 in rt::iter(&rt::g(n::G__TOO_THICK_SAID))? {
    let v_shape = x57;
    if rt::contains(&v_said, &v_shape)? { r56 = true; break 'g56; }
    }
r56 });
    if (rt::truthy(&v_complaining) && !rt::truthy(&v_thickening)) {
        return Ok(rt::g(n::G__BODY_TOO_THICK));
    }
    return Ok(rt::g(n::G__BODY_TOO_THIN));
}
static SIG__body: rt::Sig = rt::Sig { name: "_body", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the veg question is a parent's, here or in the last few turns.
pub fn _about_a_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 10 /*   */), &{ let o58 = rt::get(&{ let o60 = v_understood.clone(); if rt::truthy(&o60) { o60 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 1 /*  */).clone() } })?, rt::k(K + 10 /*   */))?;
    if { let mut r61 = false;
    'g61: for x62 in rt::iter(&rt::g(n::G_CHILD_WORDS))? {
    let v_word = x62;
    if rt::contains(&v_line, &v_word)? { r61 = true; break 'g61; }
    }
r61 } {
        return Ok(V::Bool(true));
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l64: for x63 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x63;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::add(&rt::add(rt::k(K + 10 /*   */), &{ let o65 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o65) { o65 } else { rt::k(K + 1 /*  */).clone() } })?, rt::k(K + 10 /*   */))? } else { rt::k(K + 1 /*  */).clone() };
        if { let mut r66 = false;
        'g66: for x67 in rt::iter(&rt::g(n::G_CHILD_WORDS))? {
        let v_word = x67;
        if rt::contains(&v_said, &v_word)? { r66 = true; break 'g66; }
        }
r66 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__about_a_child: rt::Sig = rt::Sig { name: "_about_a_child", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The same question from a parent gets the feeding answer, not the adult portions one.
pub fn _more_veg(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&self::_about_a_child(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(rt::g(n::G_ADULT_VEG));
    }
    return Ok(if rt::truthy(&self::_the_veg_card_was_just_said(&[v_memory.clone()])?) { V::None } else { rt::g(n::G_KIDS_VEG) });
}
static SIG__more_veg: rt::Sig = rt::Sig { name: "_more_veg", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's last turn already opened with this card.
pub fn _the_veg_card_was_just_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_opening = V::Undef;
    let mut v_last = V::Undef;
    v_opening = rt::lower(&rt::slice(&rt::g(n::G_KIDS_VEG), &V::None, &V::Int(40), &V::None)?)?;
    'l70: for x68 in rt::iter(&rt::slice(&{ let o69 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o69) { o69 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_last = x68;
        if (rt::isa(&v_last, &[B::dict]) && rt::contains(&rt::lower(&{ let o71 = rt::get(&v_last, rt::k(K + 38 /* bot */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 1 /*  */).clone() } })?, &v_opening)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_veg_card_was_just_said: rt::Sig = rt::Sig { name: "_the_veg_card_was_just_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The feeding answer, or nothing when the conversation has no child in it.
///
/// Once the card has been given, saying it again is the repeat STYLE.md forbids: a bare "any
/// tips" or "how do i get him to try it" one turn after it is the same question, and the answer
/// is the paragraph the person has just read. The row stands down and lets whatever else can
/// answer the turn take it - the composer reads the card the person already has.
pub fn _kids_veg(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    if !rt::truthy(&self::_about_a_child(&[v_memory.clone(), v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&self::_the_veg_card_was_just_said(&[v_memory.clone()])?) { V::None } else { rt::g(n::G_KIDS_VEG) });
}
static SIG__kids_veg: rt::Sig = rt::Sig { name: "_kids_veg", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The crops with a harvest row, imported where they are used so the two tables stay apart.
pub fn _harvest_crops(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let _ = rt::import_from(crate::knowledge::garden::ID, "harvest_crops")?;
    return Ok(crate::knowledge::garden::harvest_crops(&[])?);
}
static SIG__harvest_crops: rt::Sig = rt::Sig { name: "_harvest_crops", params: &[], positional: 0, vararg: false, kwarg: false };

/// The words that make a crop question a pan question, shared with the harvest rows.
pub fn _done_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let _ = rt::import_from(crate::knowledge::garden::ID, "DONE_NOT")?;
    return Ok(rt::g(crate::knowledge::garden::n::G_DONE_NOT));
}
static SIG__done_words: rt::Sig = rt::Sig { name: "_done_words", params: &[], positional: 0, vararg: false, kwarg: false };

/// False when a "how much" line asks an amount, or a "side" line means the plate.
pub fn _not_a_portion_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o74 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o74) { o74 } else { { let o73 = rt::get(&v_understood, rt::k(K + 39 /* norm_text */))?; if rt::truthy(&o73) { o73 } else { rt::method(rt::k(K + 10 /*   */), "join", &[{ let o72 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o72) { o72 } else { V::list(vec![]) } }], &[])? } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__A_HOW_MUCH), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_HEAT_OR_TIME), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_SIDE_SAID), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_HEAT_OR_TIME), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__not_a_portion_ask: rt::Sig = rt::Sig { name: "_not_a_portion_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// How to cook the everyday staple the line names, or nothing when it names none.
pub fn _staple(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_done = V::Undef;
    let mut v__harvest = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_size = V::Undef;
    let mut v_start = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_guards = V::Undef;
    let mut v_own = V::Undef;
    v_said = V::list({ let mut l75: Vec<V> = Vec::new();
    for x76 in rt::iter(&{ let o77 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o77) { o77 } else { V::list(vec![]) } })? {
    let v_word = x76;
    l75.push(self::_fold(&[rt::lower(&rt::str(&v_word))?])?);
    }
l75 });
    v_joined = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(rt::k(K + 10 /*   */), "join", &[v_said.clone()], &[])?)?, rt::k(K + 10 /*   */))?;
    'l79: for x78 in rt::iter(&rt::g(n::G_NOT_A_METHOD))? {
        v_phrase = x78;
        if rt::contains(&v_joined, &v_phrase)? {
            return Ok(V::None);
        }
    }
    if { let mut r80 = false;
    'g80: for x81 in rt::iter(&rt::g(n::G_KNOWS_READY))? {
    let v_phrase = x81;
    if rt::contains(&v_joined, &v_phrase)? { r80 = true; break 'g80; }
    }
r80 } {
        v_done = self::_done_words(&[])?;
        if !{ let mut r82 = false;
        'g82: for x83 in rt::iter(&v_done)? {
        let v_word = x83;
        if rt::contains(&v_joined, &rt::rem(rt::k(K + 40 /*  %s  */), &v_word)?)? { r82 = true; break 'g82; }
        }
r82 } {
            v__harvest = self::_harvest_crops(&[])?;
            if { let mut r84 = false;
            'g84: for x85 in rt::iter(&v__harvest)? {
            let v_crop = x85;
            if rt::contains(&v_joined, &rt::rem(rt::k(K + 40 /*  %s  */), &v_crop)?)? { r84 = true; break 'g84; }
            }
r84 } {
                return Ok(V::None);
            }
        }
    }
    'l87: for x86 in rt::iter(&rt::g(n::G_BASICS))? {
        let w88 = x86;
        let u88 = rt::unpack(&w88, 2)?;
        v_names = u88[0].clone();
        v_reply = u88[1].clone();
        'l90: for x89 in rt::iter(&v_names)? {
            v_name = x89;
            v_parts = V::list({ let mut l91: Vec<V> = Vec::new();
            for x92 in rt::iter(&rt::split(&v_name)?)? {
            let v_piece = x92;
            l91.push(self::_fold(&[v_piece.clone()])?);
            }
l91 });
            v_size = V::int(rt::len(&v_parts)?);
            'l94: for x93 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_said)?), &v_size)?, &V::Int(1))?], &[])?)? {
                v_start = x93;
                if !rt::eq(&rt::slice(&v_said, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?, &v_parts) {
                    continue 'l94;
                }
                v_before = if rt::truthy(&v_start) { rt::index(&v_said, &rt::sub(&v_start, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() };
                v_after = if rt::lt(&rt::add(&v_start, &v_size)?, &V::int(rt::len(&v_said)?))? { rt::index(&v_said, &rt::add(&v_start, &v_size)?)? } else { rt::k(K + 1 /*  */).clone() };
                if (rt::contains(&rt::g(n::G_DISH_BEFORE), &v_before)? || rt::contains(&rt::g(n::G_DISH_AFTER), &v_after)?) {
                    continue 'l94;
                }
                if (!rt::contains(rt::k(K + 41), &v_name)? && (rt::contains(&v_said, rt::k(K + 42 /* sauce */))? || rt::contains(&v_said, rt::k(K + 43 /* saucy */))?)) {
                    continue 'l94;
                }
                v_rest = rt::add(&rt::slice(&v_said, &V::None, &v_start, &V::None)?, &rt::slice(&v_said, &rt::add(&v_start, &v_size)?, &V::None, &V::None)?)?;
                v_guards = rt::method(&rt::g(n::G_NOT_WANTED), "get", &[rt::index(&v_names, &V::Int(0))?, rt::k(K + 19).clone()], &[])?;
                if !rt::eq(&v_name, &rt::index(&v_names, &V::Int(0))?) {
                    v_guards = rt::add(&v_guards, &rt::method(&rt::g(n::G_NOT_WANTED), "get", &[v_name.clone(), rt::k(K + 19).clone()], &[])?)?;
                }
                v_own = if rt::isa(&v_reply, &[B::str]) { self::_fold(&[rt::lower(&v_reply)?])? } else { rt::k(K + 1 /*  */).clone() };
                if rt::truthy(&self::_a_guard_said(&[v_rest.clone(), v_joined.clone(), v_guards.clone(), v_own.clone()])?) {
                    continue 'l94;
                }
                return Ok(if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) { rt::call(&v_reply.clone(), &[v_understood.clone()], &[])? } else { v_reply.clone() });
            }
        }
    }
    return Ok(V::None);
}
static SIG__staple: rt::Sig = rt::Sig { name: "_staple", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when an appliance and a cut are both named, so the cut row has to answer.
pub fn _an_appliance_has_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let r95: Result<(), rt::Exc> = 't95: {
        let _ = rt::tr!('t95, rt::import_from(crate::knowledge::ID, "dishes"));
        Ok(())
    };
    if let Err(e95) = r95 {
        {
            return Ok(V::Bool(false));
        }
    }
    return Ok(crate::knowledge::dishes::_names_an_appliance_and_a_cut(&[v_text.clone()])?);
}
static SIG__an_appliance_has_the_line: rt::Sig = rt::Sig { name: "_an_appliance_has_the_line", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line carries one of a row's guard words, or one of its guard phrases.
///
/// A single word is read either side of the staple's name ("onions smell in the fridge", "the
/// smell of onions"), because it belongs to the staple. A phrase is read across the whole line,
/// because its words can sit on both sides of the name: "how many lamb chops per person" has
/// "how many" before the name and nothing of it in `rest`. Every phrase in these tables was
/// checked one word at a time, so none of them ever fired, and the rows they were written for
/// answered lines they were meant to stand down for.
pub fn _a_guard_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_joined = a[1].clone();
    let mut v_guards = a[2].clone();
    let mut v_own = a[3].clone();
    let mut v_guard = V::Undef;
    let mut v_phrase = V::Undef;
    'l97: for x96 in rt::iter(&v_guards)? {
        v_guard = x96;
        if rt::contains(&v_guard, rt::k(K + 10 /*   */))? {
            v_phrase = self::_fold(&[v_guard.clone()])?;
            if (rt::contains(&v_joined, &v_phrase)? && !rt::contains(&v_own, &v_phrase)?) {
                if (!rt::contains(&rt::g(n::G__AN_APPLIANCE), &v_guard)? || !rt::truthy(&self::_an_appliance_has_the_line(&[v_joined.clone()])?)) {
                    return Ok(V::Bool(true));
                }
            }
        } else {
            if rt::contains(&v_rest, &v_guard)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_guard_said: rt::Sig = rt::Sig { name: "_a_guard_said", params: &["rest", "joined", "guards", "own"], positional: 4, vararg: false, kwarg: false };

/// Pancakes, leading with the kind the line asks for.
///
/// "how do i make american pancakes" used to get twelve thin pancakes and the American variant
/// as an afterthought, which is the wrong first sentence for that line.
pub fn _pancakes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o98 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o98) { o98 } else { V::list(vec![]) } }], &[])?;
    if (rt::contains(&v_words, rt::k(K + 44 /* mix */))? && !rt::meets(&v_words, &rt::const_set(rt::k(K + 45), true))?) {
        return Ok(V::None);
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 46), true))? {
        return Ok(rt::k(K + 47).clone());
    }
    return Ok(rt::k(K + 48).clone());
}
static SIG__pancakes: rt::Sig = rt::Sig { name: "_pancakes", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Pancake amounts for the number of people the line names.
///
/// The four-person batter is 200g flour, 3 eggs and 600ml milk, so the rule is 50g of flour, three
/// quarters of an egg and 150ml of milk each. "How many pancakes for 10 people" was answered with
/// the four-person numbers, which is the wrong amount for the question the person asked.
pub fn _pancake_batch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_people = V::Undef;
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_flour = V::Undef;
    let mut v_eggs = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_egg_words = V::Undef;
    let mut v_millilitres = V::Undef;
    let mut v_milk = V::Undef;
    v_people = V::None;
    'l101: for x99 in rt::iter(&{ let o100 = rt::get(&v_understood, rt::k(K + 49 /* numbers */))?; if rt::truthy(&o100) { o100 } else { V::list(vec![]) } })? {
        v_number = x99;
        let p102_0 = rt::get(&v_number, rt::k(K + 50 /* value */))?;
        let p102_1 = rt::get(&v_number, rt::k(K + 51 /* unit */))?;
        v_value = p102_0;
        v_unit = p102_1;
        if (!rt::isa(&v_value, &[B::int, B::float]) || !{ let c103_0 = V::Int(2); let c103_1 = v_value.clone(); rt::le(&c103_0, &c103_1)? && { let c103_2 = V::Int(40); rt::le(&c103_1, &c103_2)? } }) {
            continue 'l101;
        }
        if rt::contains(rt::k(K + 52), &v_unit)? {
            v_people = rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?;
            break 'l101;
        }
    }
    if rt::is_none(&v_people) {
        return Ok(rt::k(K + 53).clone());
    }
    v_grams = rt::mul(&V::Int(50), &v_people)?;
    v_flour = if rt::eq(&rt::rem(&v_grams, &V::Int(1000))?, &V::Int(0)) { rt::rem(rt::k(K + 54 /* %dkg */), &rt::floor_div(&v_grams, &V::Int(1000))?)? } else { if (rt::gt(&v_grams, &V::Int(1000))? && rt::eq(&rt::rem(&v_grams, &V::Int(500))?, &V::Int(0))) { rt::rem(rt::k(K + 55 /* %d and a half kg */), &rt::floor_div(&v_grams, &V::Int(1000))?)? } else { rt::rem(rt::k(K + 56 /* %dg */), &v_grams)? } };
    v_eggs = rt::mul(&V::Float(0.75), &v_people)?;
    v_whole = rt::b(B::int, &[v_eggs.clone()], &[])?;
    v_egg_words = if { let c104_0 = V::Float(0.4); let c104_1 = rt::sub(&v_eggs, &v_whole)?; rt::le(&c104_0, &c104_1)? && { let c104_2 = V::Float(0.6); rt::le(&c104_1, &c104_2)? } } { rt::rem(rt::k(K + 57 /* %d or %d eggs */), &V::tuple(vec![v_whole.clone(), rt::add(&v_whole, &V::Int(1))?]))? } else { rt::rem(rt::k(K + 58 /* %d eggs */), &rt::b(B::int, &[rt::b(B::round, &[v_eggs.clone()], &[])?], &[])?)? };
    v_millilitres = rt::mul(&V::Int(150), &v_people)?;
    if rt::lt(&v_millilitres, &V::Int(1000))? {
        v_milk = rt::rem(rt::k(K + 59 /* %dml of milk */), &v_millilitres)?;
    } else {
        if rt::eq(&rt::rem(&v_millilitres, &V::Int(1000))?, &V::Int(0)) {
            v_milk = rt::rem(rt::k(K + 60 /* %d litres of milk */), &rt::floor_div(&v_millilitres, &V::Int(1000))?)?;
        } else {
            v_milk = rt::method(&rt::rem(rt::k(K + 61 /* %.1f litres of milk */), &rt::div(&v_millilitres, &V::Float(1000.0))?)?, "replace", &[rt::k(K + 62 /* .0 litres */).clone(), rt::k(K + 63 /*  litres */).clone()], &[])?;
        }
    }
    return Ok(rt::rem(rt::k(K + 64), &V::tuple(vec![v_people.clone(), v_flour.clone(), v_egg_words.clone(), v_milk.clone(), rt::mul(&V::Int(4), &v_people)?]))?);
}
static SIG__pancake_batch: rt::Sig = rt::Sig { name: "_pancake_batch", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Sweet potato, leading with the method the line asks for.
///
/// The wedges method is the answer to "how do i cook sweet potato", but "how long do i boil sweet
/// potato" and "sweet potato mash" want the boiling time first: pointing a boil question at a
/// 25-minute oven method is a wrong answer, not just a different one.
pub fn _sweet_potato(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o105 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o105) { o105 } else { V::list(vec![]) } }], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 65), true))? {
        return Ok(rt::k(K + 66).clone());
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 67), true))? {
        return Ok(rt::k(K + 68).clone());
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 69), true))? {
        return Ok(rt::k(K + 70).clone());
    }
    return Ok(rt::k(K + 71).clone());
}
static SIG__sweet_potato: rt::Sig = rt::Sig { name: "_sweet_potato", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Chicken thighs, with the lemon-and-potato traybake if that's what they have.
pub fn _thighs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::method(rt::k(K + 10 /*   */), "join", &[{ let o106 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o106) { o106 } else { V::list(vec![]) } }], &[])?;
    if (rt::contains(&v_words, rt::k(K + 72 /* lemon */))? || rt::contains(&v_words, rt::k(K + 73 /* potato */))? || rt::contains(&v_words, rt::k(K + 74 /* potatoes */))?) {
        return Ok(rt::k(K + 75).clone());
    }
    return Ok(rt::k(K + 76).clone());
}
static SIG__thighs: rt::Sig = rt::Sig { name: "_thighs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// "0.5" -> "500g", "1.5" -> "1.5kg": how a weight is said out loud.
pub fn _weight_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_kilos = a[0].clone();
    if rt::lt(&v_kilos, &V::Int(1))? {
        return Ok({ let mut s107 = String::new(); rt::push_str(&mut s107, &rt::b(B::int, &[rt::b(B::round, &[rt::mul(&v_kilos, &V::Int(1000))?], &[])?], &[])?); s107.push_str("g"); V::from(s107) });
    }
    return Ok({ let mut s108 = String::new(); rt::push_format(&mut s108, &v_kilos, &{ let mut s109 = String::new(); s109.push_str("g"); V::from(s109) })?; s108.push_str("kg"); V::from(s108) });
}
static SIG__weight_words: rt::Sig = rt::Sig { name: "_weight_words", params: &["kilos"], positional: 1, vararg: false, kwarg: false };

/// A chicken leg is a piece, not a bird: a drumstick and a whole leg take different times, and
/// the whole-bird rule (20 minutes per 500g plus 20) is wrong for both.
///
/// The oven time is only right for the oven: a line that names another way of cooking it gets
/// that method's time, because "how long to boil chicken legs" was being told to roast them.
/// Cooked from frozen takes longer whatever the method, and the follow-up after a method answer
/// ("does that change if theyre from frozen") is the same question with one word added.
pub fn _legs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_words = V::Undef;
    v_reply = self::_legs_method(&[v_understood.clone()])?;
    v_words = rt::method(rt::k(K + 10 /*   */), "join", &[{ let o110 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o110) { o110 } else { V::list(vec![]) } }], &[])?;
    if (rt::contains(&v_words, rt::k(K + 77 /* frozen */))? || rt::contains(&v_words, rt::k(K + 78 /* freezer */))?) {
        let z111 = rt::k(K + 79).clone();
        rt::iadd(&mut v_reply, &z111)?;
    }
    return Ok(v_reply.clone());
}
static SIG__legs: rt::Sig = rt::Sig { name: "_legs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The time for the way of cooking the line names, the oven when it names none.
pub fn _legs_method(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_small = V::Undef;
    let mut v_done = V::Undef;
    v_words = rt::method(rt::k(K + 10 /*   */), "join", &[{ let o112 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o112) { o112 } else { V::list(vec![]) } }], &[])?;
    v_small = V::Bool((rt::contains(&v_words, rt::k(K + 81 /* drumstick */))? || rt::contains(&v_words, rt::k(K + 80 /* drumsticks */))?));
    v_done = rt::k(K + 82).clone();
    if (rt::contains(&v_words, rt::k(K + 83 /* boil */))? || rt::contains(&v_words, rt::k(K + 84 /* boiling */))? || rt::contains(&v_words, rt::k(K + 85 /* poach */))? || rt::contains(&v_words, rt::k(K + 86 /* poached */))? || rt::contains(&v_words, rt::k(K + 87 /* simmer */))? || rt::contains(&v_words, rt::k(K + 88 /* simmering */))?) {
        return Ok({ let mut s113 = String::new(); s113.push_str("Simmer "); rt::push_str(&mut s113, &if rt::truthy(&v_small) { rt::k(K + 80 /* drumsticks */).clone() } else { rt::k(K + 89 /* the legs */).clone() }); s113.push_str(" in salted water for "); rt::push_str(&mut s113, &if rt::truthy(&v_small) { rt::k(K + 90 /* 20 to 25 */).clone() } else { rt::k(K + 91 /* 25 to 30 */).clone() }); s113.push_str(" minutes. "); rt::push_str(&mut s113, &v_done); V::from(s113) });
    }
    if (rt::contains(&v_words, rt::k(K + 92 /* grill */))? || rt::contains(&v_words, rt::k(K + 93 /* grilled */))? || rt::contains(&v_words, rt::k(K + 94 /* grilling */))? || rt::contains(&v_words, rt::k(K + 95 /* barbecue */))? || rt::contains(&v_words, rt::k(K + 96 /* barbeque */))? || rt::contains(&v_words, rt::k(K + 97 /* bbq */))?) {
        return Ok({ let mut s114 = String::new(); s114.push_str("Over medium heat, a "); rt::push_str(&mut s114, &if rt::truthy(&v_small) { rt::k(K + 81 /* drumstick */).clone() } else { rt::k(K + 98 /* leg */).clone() }); s114.push_str(" takes about "); rt::push_str(&mut s114, &if !rt::truthy(&v_small) { rt::k(K + 99 /* 8 to 10 minutes a side */).clone() } else { rt::k(K + 100 /* 10 minutes a side */).clone() }); s114.push_str(", turning once and moving it off the hottest spot if it colours too fast. "); rt::push_str(&mut s114, &v_done); V::from(s114) });
    }
    if (rt::contains(&v_words, rt::k(K + 101 /* slow */))? || rt::contains(&v_words, rt::k(K + 102 /* crockpot */))? || rt::contains(&v_words, rt::k(K + 103 /* crock */))?) {
        return Ok({ let mut s115 = String::new(); s115.push_str("In a slow cooker, legs take 3 to 4 hours on low with a splash of stock or a tin of tomatoes; drumsticks are done nearer 2 to 3. "); rt::push_str(&mut s115, &v_done); V::from(s115) });
    }
    if rt::contains(&v_words, rt::k(K + 104 /* air */))? {
        return Ok({ let mut s116 = String::new(); s116.push_str("In an air fryer, "); rt::push_str(&mut s116, &if rt::truthy(&v_small) { rt::k(K + 80 /* drumsticks */).clone() } else { rt::k(K + 105 /* legs */).clone() }); s116.push_str(" take "); rt::push_str(&mut s116, &if rt::truthy(&v_small) { rt::k(K + 90 /* 20 to 25 */).clone() } else { rt::k(K + 91 /* 25 to 30 */).clone() }); s116.push_str(" minutes at 190C, turned once, until the skin is crisp. "); rt::push_str(&mut s116, &v_done); V::from(s116) });
    }
    if rt::truthy(&v_small) {
        return Ok(rt::k(K + 106).clone());
    }
    return Ok(rt::k(K + 107).clone());
}
static SIG__legs_method: rt::Sig = rt::Sig { name: "_legs_method", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about the piece, false when it says tender as a texture.
pub fn _tenders_are_a_piece(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    v_words = V::list({ let mut l117: Vec<V> = Vec::new();
    for x118 in rt::iter(&{ let o119 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o119) { o119 } else { V::list(vec![]) } })? {
    let v_w = x118;
    if !rt::isa(&v_w, &[B::str]) { continue; }
    l117.push(rt::lower(&v_w)?);
    }
l117 });
    if (rt::contains(&v_words, rt::k(K + 108 /* tenders */))? || rt::contains(&v_words, rt::k(K + 109 /* strips */))? || rt::contains(&v_words, rt::k(K + 110 /* goujons */))?) {
        return Ok(V::Bool(true));
    }
    'l121: for x120 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w122 = x120;
        let u122 = rt::unpack(&w122, 2)?;
        v_i = u122[0].clone();
        v_word = u122[1].clone();
        if (rt::eq_str(&v_word, "chicken") && rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_words)?))? && rt::contains(rt::k(K + 112), &rt::index(&v_words, &rt::add(&v_i, &V::Int(1))?)?)?) {
            v_before = if rt::truthy(&v_i) { rt::index(&v_words, &rt::sub(&v_i, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() };
            return Ok(V::Bool(!rt::contains(&rt::g(n::G_TENDER_ADJECTIVE_BEFORE), &v_before)?));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__tenders_are_a_piece: rt::Sig = rt::Sig { name: "_tenders_are_a_piece", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The time for the way of cooking the line names, the oven when it names none.
pub fn _tenders_method(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_done = V::Undef;
    v_words = rt::method(rt::k(K + 10 /*   */), "join", &[{ let o123 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o123) { o123 } else { V::list(vec![]) } }], &[])?;
    v_done = rt::k(K + 113).clone();
    if (rt::contains(&v_words, rt::k(K + 104 /* air */))? || rt::contains(&v_words, rt::k(K + 114 /* airfryer */))? || rt::contains(&v_words, rt::k(K + 115 /* airfryers */))?) {
        return Ok(rt::add(rt::k(K + 116), &v_done)?);
    }
    if (rt::contains(&v_words, rt::k(K + 92 /* grill */))? || rt::contains(&v_words, rt::k(K + 93 /* grilled */))? || rt::contains(&v_words, rt::k(K + 94 /* grilling */))?) {
        return Ok(rt::add(rt::k(K + 117), &v_done)?);
    }
    if (rt::contains(&v_words, rt::k(K + 118 /* fry */))? || rt::contains(&v_words, rt::k(K + 119 /* fried */))? || rt::contains(&v_words, rt::k(K + 120 /* frying */))? || rt::contains(&v_words, rt::k(K + 121 /* pan */))? || rt::contains(&v_words, rt::k(K + 122 /* shallow */))?) {
        return Ok(rt::add(rt::k(K + 123), &v_done)?);
    }
    return Ok(rt::add(rt::k(K + 124), &v_done)?);
}
static SIG__tenders_method: rt::Sig = rt::Sig { name: "_tenders_method", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The weight of the bird, in kilos, when the line gives one: "a 1.5kg chicken".
pub fn _bird_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_said = V::Undef;
    let mut v_ours = V::Undef;
    'l126: for x124 in rt::iter(&{ let o125 = rt::get(&v_understood, rt::k(K + 49 /* numbers */))?; if rt::truthy(&o125) { o125 } else { V::list(vec![]) } })? {
        v_number = x124;
        let p127_0 = rt::get(&v_number, rt::k(K + 50 /* value */))?;
        let p127_1 = rt::get(&v_number, rt::k(K + 51 /* unit */))?;
        v_value = p127_0;
        v_unit = p127_1;
        if (!rt::isa(&v_value, &[B::int, B::float]) || rt::le(&v_value, &V::Int(0))?) {
            continue 'l126;
        }
        v_kilos = rt::get(&{ let mut d128 = rt::Dict::default();
rt::dict_put(&mut d128, rt::k(K + 125 /* kg */).clone(), v_value.clone())?;
rt::dict_put(&mut d128, rt::k(K + 126 /* g */).clone(), rt::div(&v_value, &V::Float(1000.0))?)?;
rt::dict_put(&mut d128, rt::k(K + 127 /* lb */).clone(), rt::mul(&v_value, &V::Float(0.4536))?)?;
rt::dict_put(&mut d128, rt::k(K + 128 /* oz */).clone(), rt::mul(&v_value, &V::Float(0.02835))?)?;
V::dict(d128) }, &v_unit)?;
        if (rt::truthy(&v_kilos) && { let c129_0 = V::Float(0.4); let c129_1 = v_kilos.clone(); rt::le(&c129_0, &c129_1)? && { let c129_2 = V::Int(12); rt::le(&c129_1, &c129_2)? } }) {
            v_said = rt::str(&{ let o130 = rt::get(&v_number, rt::k(K + 7 /* text */))?; if rt::truthy(&o130) { o130 } else { rt::k(K + 1 /*  */).clone() } });
            if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 129 /* \\d|\\b(?:kilo\\w*|kg|g|lb|lbs|pound|pounds|oz|ounce|ounces)\\b */).clone(), rt::lower(&v_said)?], &[])?) {
                v_said = self::_weight_words(&[v_kilos.clone()])?;
            }
            v_ours = rt::b(B::re_match, &[rt::k(K + 130 /* (?:a|an)\\s+(.+)$ */).clone(), rt::lower(&v_said)?], &[])?;
            if rt::truthy(&v_ours) {
                v_said = rt::method(&v_ours, "group", &[V::Int(1)], &[])?;
            }
            return Ok(V::tuple(vec![v_kilos.clone(), v_said.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__bird_weight: rt::Sig = rt::Sig { name: "_bird_weight", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// 18 -> "18 hours", 36 -> "a day and a half", 60 -> "two and a half days".
pub fn _hours_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_hours = a[0].clone();
    let mut v_days = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_half = V::Undef;
    v_hours = rt::mul(&rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_hours, &V::Float(3.0))?], &[])?], &[])?, &V::Int(3))?;
    if rt::lt(&v_hours, &V::Int(24))? {
        return Ok({ let mut s131 = String::new(); rt::push_str(&mut s131, &v_hours); s131.push_str(" hours"); V::from(s131) });
    }
    let w132 = rt::b(B::divmod, &[v_hours.clone(), V::Int(24)], &[])?;
    let u132 = rt::unpack(&w132, 2)?;
    v_days = u132[0].clone();
    v_rest = u132[1].clone();
    v_whole = { let mut d133 = rt::Dict::default();
rt::dict_put(&mut d133, V::Int(1), rt::k(K + 131 /* a day */).clone())?;
rt::dict_put(&mut d133, V::Int(2), rt::k(K + 132 /* two days */).clone())?;
rt::dict_put(&mut d133, V::Int(3), rt::k(K + 133 /* three days */).clone())?;
rt::dict_put(&mut d133, V::Int(4), rt::k(K + 134 /* four days */).clone())?;
rt::dict_put(&mut d133, V::Int(5), rt::k(K + 135 /* five days */).clone())?;
V::dict(d133) };
    v_half = { let mut d134 = rt::Dict::default();
rt::dict_put(&mut d134, V::Int(1), rt::k(K + 136 /* a day and a half */).clone())?;
rt::dict_put(&mut d134, V::Int(2), rt::k(K + 137 /* two and a half days */).clone())?;
rt::dict_put(&mut d134, V::Int(3), rt::k(K + 138 /* three and a half days */).clone())?;
V::dict(d134) };
    if (rt::eq(&v_rest, &V::Int(0)) && rt::contains(&v_whole, &v_days)?) {
        return Ok(rt::index(&v_whole, &v_days)?);
    }
    if (rt::eq(&v_rest, &V::Int(12)) && rt::contains(&v_half, &v_days)?) {
        return Ok(rt::index(&v_half, &v_days)?);
    }
    return Ok({ let mut s135 = String::new(); rt::push_str(&mut s135, &v_hours); s135.push_str(" hours"); V::from(s135) });
}
static SIG__hours_words: rt::Sig = rt::Sig { name: "_hours_words", params: &["hours"], positional: 1, vararg: false, kwarg: false };

/// 80 -> "1 hour 20 minutes", 100 -> "1 hour 40 minutes", 45 -> "45 minutes".
pub fn _in_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_minutes = a[0].clone();
    let mut v_hours = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_hours_text = V::Undef;
    v_minutes = rt::mul(&rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_minutes, &V::Float(5.0))?], &[])?], &[])?, &V::Int(5))?;
    let w136 = rt::b(B::divmod, &[v_minutes.clone(), V::Int(60)], &[])?;
    let u136 = rt::unpack(&w136, 2)?;
    v_hours = u136[0].clone();
    v_rest = u136[1].clone();
    if !rt::truthy(&v_hours) {
        return Ok({ let mut s137 = String::new(); rt::push_str(&mut s137, &v_rest); s137.push_str(" minutes"); V::from(s137) });
    }
    v_hours_text = rt::add(&{ let mut s138 = String::new(); rt::push_str(&mut s138, &v_hours); s138.push_str(" hour"); V::from(s138) }, &if rt::eq(&v_hours, &V::Int(1)) { rt::k(K + 1 /*  */).clone() } else { rt::k(K + 3 /* s */).clone() })?;
    return Ok(if rt::truthy(&v_rest) { { let mut s139 = String::new(); rt::push_str(&mut s139, &v_hours_text); s139.push_str(" "); rt::push_str(&mut s139, &v_rest); s139.push_str(" minutes"); V::from(s139) } } else { v_hours_text.clone() });
}
static SIG__in_words: rt::Sig = rt::Sig { name: "_in_words", params: &["minutes"], positional: 1, vararg: false, kwarg: false };

/// A whole chicken: 20 minutes per 500g plus 20, at 190C, for the weight they gave.
///
/// "Is 4 pounds a lot for a chicken" carries a figure in pounds and asks whether it is dear, so
/// the four pounds is money and not the bird: the minutes in the oven answer a question nobody
/// asked, and the price row answers this one.
pub fn _chicken_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said_line = V::Undef;
    let mut v_check = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_said = V::Undef;
    v_said_line = rt::str(&{ let o143 = rt::get(&{ let o145 = v_understood.clone(); if rt::truthy(&o145) { o145 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o143) { o143 } else { { let o140 = rt::get(&{ let o142 = v_understood.clone(); if rt::truthy(&o142) { o142 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o140) { o140 } else { rt::k(K + 1 /*  */).clone() } } } });
    if rt::truthy(&crate::knowledge::prices::a_price_is_judged(&[v_said_line.clone()])?) {
        return Ok(V::None);
    }
    v_check = rt::k(K + 139).clone();
    let w147 = { let o146 = self::_bird_weight(&[v_understood.clone()])?; if rt::truthy(&o146) { o146 } else { rt::k(K + 140).clone() } };
    let u147 = rt::unpack(&w147, 2)?;
    v_kilos = u147[0].clone();
    v_said = u147[1].clone();
    return Ok(rt::add(&{ let mut s148 = String::new(); s148.push_str("About 20 minutes per 500g plus 20 minutes at 190C (170C fan), so a "); rt::push_str(&mut s148, &v_said); s148.push_str(" bird takes roughly "); rt::push_str(&mut s148, &self::_in_words(&[rt::add(&rt::mul(&V::Int(20), &rt::div(&v_kilos, &V::Float(0.5))?)?, &V::Int(20))?])?); s148.push_str(". "); V::from(s148) }, &v_check)?);
}
static SIG__chicken_time: rt::Sig = rt::Sig { name: "_chicken_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The seasoning answer for the food this line names, or None when it names none I know.
pub fn _a_seasoning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    v_best = V::None;
    'l150: for x149 in rt::iter(&rt::g(n::G_SEASONINGS))? {
        let w151 = x149;
        let u151 = rt::unpack(&w151, 2)?;
        v_names = u151[0].clone();
        v_reply = u151[1].clone();
        'l153: for x152 in rt::iter(&v_names)? {
            v_name = x152;
            if (rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 141 /* \\b */))?, v_text.clone()], &[])?) && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &rt::index(&v_best, &V::Int(0))?)?)) {
                v_best = V::tuple(vec![V::int(rt::len(&v_name)?), v_reply.clone()]);
            }
        }
    }
    if rt::truthy(&v_best) {
        return Ok(rt::index(&v_best, &V::Int(1))?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 142).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G__A_RUB));
    }
    return Ok(V::None);
}
static SIG__a_seasoning: rt::Sig = rt::Sig { name: "_a_seasoning", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every count a person spells out, from two up to a hundred.
///
/// The written-out numbers used to stop at twenty, so "dinner for thirty people" was not a count
/// at all and got the answer for one plate: it is the same question as "for twenty", read the
/// way a typed number is read.
pub fn _spelled_counts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_counts = V::Undef;
    let mut v_tens = V::Undef;
    let mut v_tens_word = V::Undef;
    let mut v_one = V::Undef;
    let mut v_one_word = V::Undef;
    v_counts = { let mut d154 = rt::Dict::default();
    for x155 in rt::iter(&V::tuple(vec![rt::g(n::G__ONES), rt::g(n::G__TEENS), rt::g(n::G__TENS)]))? {
    let v_words = x155;
    for x156 in rt::iter(&rt::method(&v_words, "items", &[], &[])?)? {
    let u157 = rt::unpack(&x156, 2)?;
    let v_value = u157[0].clone();
    let v_word = u157[1].clone();
    if !rt::ge(&v_value, &V::Int(2))? { continue; }
    let (a154, b154) = (v_word.clone(), v_value.clone());
    rt::dict_put(&mut d154, a154, b154)?;
    }
    }
V::dict(d154) };
    'l159: for x158 in rt::iter(&rt::method(&rt::g(n::G__TENS), "items", &[], &[])?)? {
        let w160 = x158;
        let u160 = rt::unpack(&w160, 2)?;
        v_tens = u160[0].clone();
        v_tens_word = u160[1].clone();
        'l162: for x161 in rt::iter(&rt::method(&rt::g(n::G__ONES), "items", &[], &[])?)? {
            let w163 = x161;
            let u163 = rt::unpack(&w163, 2)?;
            v_one = u163[0].clone();
            v_one_word = u163[1].clone();
            let w164 = rt::add(&v_tens, &v_one)?;
            rt::set_index(&v_counts, &rt::add(&rt::add(&v_tens_word, rt::k(K + 10 /*   */))?, &v_one_word)?, w164)?;
        }
    }
    let w165 = V::Int(100);
    rt::set_index(&v_counts, rt::k(K + 143 /* hundred */), w165)?;
    let w166 = V::Int(100);
    rt::set_index(&v_counts, rt::k(K + 144 /* a hundred */), w166)?;
    return Ok(v_counts.clone());
}
static SIG__spelled_counts: rt::Sig = rt::Sig { name: "_spelled_counts", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when what follows the count at `end` is not a unit, so the number is people.
///
/// "Dinner for 8" is a table and "cook it for 20 minutes" is a time, and both say "for <number>":
/// the word after the number is what tells them apart. Without this, "what can i eat for 500
/// calories" was five hundred people to feed and got the one-big-oven-dish answer, and every
/// "fry it for 5 minutes" line carried a table of five.
pub fn _people_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_after = V::Undef;
    v_rest = rt::split(&rt::strip(&rt::slice(&v_text, &v_end, &V::None, &V::None)?)?)?;
    v_after = if rt::truthy(&v_rest) { rt::lower(&rt::method(&rt::index(&v_rest, &V::Int(0))?, "strip", &[rt::k(K + 145 /* .,!?;: */).clone()], &[])?)? } else { rt::k(K + 1 /*  */).clone() };
    return Ok(V::Bool(!rt::contains(&rt::g(n::G__NOT_A_TABLE), &v_after)?));
}
static SIG__people_after: rt::Sig = rt::Sig { name: "_people_after", params: &["text", "end"], positional: 2, vararg: false, kwarg: false };

/// How many people the line is cooking for, or 0 when it is an ordinary dinner.
pub fn _crowd(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_numbers = V::Undef;
    let mut v_count = V::Undef;
    let mut v_grouped = V::Undef;
    v_text = rt::method(&rt::lower(&rt::str(&{ let o167 = v_text.clone(); if rt::truthy(&o167) { o167 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 146 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?;
    v_numbers = V::list({ let mut l168: Vec<V> = Vec::new();
    for x169 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 147 /* \\bfor\\s+(\\d{1,3})\\b */).clone(), v_text.clone()], &[])?)? {
    let v_match = x169;
    if !rt::truthy(&self::_people_after(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?) { continue; }
    l168.push(rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?);
    }
l168 });
    let z170 = V::list({ let mut l171: Vec<V> = Vec::new();
    for x172 in rt::iter(&rt::method(&rt::g(n::G__CROWD_FOR), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x172;
    if !rt::truthy(&self::_people_after(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?) { continue; }
    l171.push(rt::index(&rt::g(n::G__CROWD_NUMBERS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
    }
l171 });
    rt::iadd(&mut v_numbers, &z170)?;
    let z173 = V::list({ let mut l174: Vec<V> = Vec::new();
    for x175 in rt::iter(&rt::method(&rt::g(n::G__CROWD_WITHIN), "findall", &[v_text.clone()], &[])?)? {
    let v_word = x175;
    l174.push(rt::index(&rt::g(n::G__CROWD_NUMBERS), &v_word)?);
    }
l174 });
    rt::iadd(&mut v_numbers, &z173)?;
    'l177: for x176 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 148 /* \\b(\\d{1,3})\\s+(?:people|of us|adults|guests|coming)\\b */).clone(), v_text.clone()], &[])?)? {
        v_count = x176;
        let _ = rt::method(&v_numbers, "append", &[rt::b(B::int, &[v_count.clone()], &[])?], &[])?;
    }
    v_grouped = crate::knowledge::units::people_in_groups(&[v_text.clone()])?;
    if rt::truthy(&v_grouped) {
        let _ = rt::method(&v_numbers, "append", &[v_grouped.clone()], &[])?;
    }
    if rt::truthy(&v_numbers) {
        return Ok(rt::b(B::max, &[v_numbers.clone()], &[])?);
    }
    if { let mut r178 = false;
    'g178: for x179 in rt::iter(&rt::g(n::G__CROWD_PHRASES))? {
    let v_phrase = x179;
    if rt::contains(&v_text, &v_phrase)? { r178 = true; break 'g178; }
    }
r178 } {
        return Ok(V::Int(6));
    }
    return Ok(V::Int(0));
}
static SIG__crowd: rt::Sig = rt::Sig { name: "_crowd", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line names the people it is cooking for, instead of a number.
pub fn _named_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__NAMED_TABLE), "search", &[rt::str(&{ let o180 = v_text.clone(); if rt::truthy(&o180) { o180 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)));
}
static SIG__named_table: rt::Sig = rt::Sig { name: "_named_table", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about feeding a table rather than one plate.
///
/// Eight or more is a crowd on the number alone. Four or five is a table only when the line says
/// people are coming and asks what to cook - "i have 4 people coming for dinner what should i
/// cook" wants the one-dish answer, while "dinner for four" is an ordinary dinner.
pub fn _table_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_count = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o181 = v_text.clone(); if rt::truthy(&o181) { o181 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_count = self::_crowd(&[v_text.clone()])?;
    if rt::ge(&v_count, &V::Int(6))? {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&v_count) {
        return Ok(self::_named_table(&[v_text.clone()])?);
    }
    if (rt::ge(&v_count, &V::Int(3))? && { let mut r182 = false;
    'g182: for x183 in rt::iter(&rt::add(&rt::g(n::G__CROWD_PHRASES), rt::k(K + 149))?)? {
    let v_phrase = x183;
    if rt::contains(&v_text, &v_phrase)? { r182 = true; break 'g182; }
    }
r182 }) {
        return Ok(V::Bool(true));
    }
    if ({ let mut r184 = false;
    'g184: for x185 in rt::iter(&rt::g(n::G__TABLE_PHRASES))? {
    let v_phrase = x185;
    if rt::contains(&v_text, &v_phrase)? { r184 = true; break 'g184; }
    }
r184 } && { let mut r186 = false;
    'g186: for x187 in rt::iter(rt::k(K + 150))? {
    let v_word = x187;
    if rt::contains(&v_text, &v_word)? { r186 = true; break 'g186; }
    }
r186 }) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::ge(&v_count, &V::Int(3))? && { let mut r190 = false;
    'g190: for x191 in rt::iter(&rt::g(n::G__TABLE_PHRASES))? {
    let v_phrase = x191;
    if rt::contains(&v_text, &v_phrase)? { r190 = true; break 'g190; }
    }
r190 } && { let mut r192 = false;
    'g192: for x193 in rt::iter(rt::k(K + 151))? {
    let v_word = x193;
    if rt::contains(&v_text, &v_word)? { r192 = true; break 'g192; }
    }
r192 })));
}
static SIG__table_text: rt::Sig = rt::Sig { name: "_table_text", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a how-to line that is really a dinner for a table.
///
/// "how do i cook for a crowd" is a how-to in form and a dinner question in substance: at a
/// table of eight the question is what to cook, not which pan to use. A line that only states
/// the table ("i have 12 people over for dinner") asks it too, so dinner and tea count here.
pub fn _crowd_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o194 = v_clean.clone(); if rt::truthy(&o194) { o194 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&self::_table_text(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r195 = false;
    'g195: for x196 in rt::iter(&rt::g(n::G__CROWD_VERBS))? {
    let v_word = x196;
    if rt::contains(&v_text, &v_word)? { r195 = true; break 'g195; }
    }
r195 } {
        return Ok(V::Bool(true));
    }
    if { let mut r197 = false;
    'g197: for x198 in rt::iter(&rt::g(n::G__CROWD_NOT_A_MEAL))? {
    let v_phrase = x198;
    if rt::contains(&v_text, &v_phrase)? { r197 = true; break 'g197; }
    }
r197 } {
        return Ok(V::Bool(false));
    }
    if { let mut r199 = false;
    'g199: for x200 in rt::iter(&rt::g(n::G__CROWD_FOOD))? {
    let v_word = x200;
    if rt::contains(&v_text, &v_word)? { r199 = true; break 'g199; }
    }
r199 } {
        return Ok(V::Bool(!{ let mut r201 = false;
        'g201: for x202 in rt::iter(&rt::g(n::G__CROWD_QUANTITY))? {
        let v_phrase = x202;
        if rt::contains(&v_text, &v_phrase)? { r201 = true; break 'g201; }
        }
r201 }));
    }
    return Ok(V::Bool(false));
}
static SIG__crowd_ask: rt::Sig = rt::Sig { name: "_crowd_ask", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// How many trays the table needs, so a table of twelve is not told about eight.
pub fn _trays(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_count = a[0].clone();
    if rt::ge(&v_count, &V::Int(13))? {
        return Ok(rt::k(K + 152).clone());
    }
    if rt::ge(&v_count, &V::Int(9))? {
        return Ok(rt::add(rt::k(K + 153), &rt::method(&rt::g(n::G__CROWD_WORDS), "get", &[v_count.clone(), rt::str(&v_count)], &[])?)?);
    }
    if (rt::truthy(&v_count) && rt::le(&v_count, &V::Int(5))?) {
        return Ok(rt::add(rt::k(K + 154 /* one tray of it is plenty for  */), &rt::method(&rt::g(n::G__CROWD_WORDS), "get", &[v_count.clone(), rt::str(&v_count)], &[])?)?);
    }
    if !rt::truthy(&v_count) {
        return Ok(rt::k(K + 155 /* which does four to six, so count the potatoes yourself */).clone());
    }
    return Ok(rt::k(K + 156 /* which feeds eight from one oven */).clone());
}
static SIG__trays: rt::Sig = rt::Sig { name: "_trays", params: &["count"], positional: 1, vararg: false, kwarg: false };

/// One dish that scales, for a birthday or a table of eight, instead of a ten-minute dinner.
pub fn _crowd_meal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    let mut v_occasion = a[1].clone();
    let mut v_count = a[2].clone();
    let mut v_vegetarian = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_reply = V::Undef;
    v_vegetarian = V::Bool(rt::meets(&rt::const_set(rt::k(K + 157), true), &v_banned)?);
    if rt::truthy(&v_vegetarian) {
        v_dish = rt::k(K + 158).clone();
        v_amount = rt::k(K + 159 /* about 300g of the dish per person */).clone();
    } else {
        v_dish = rt::k(K + 160).clone();
        v_amount = rt::k(K + 161 /* about 200g of meat and a big potato each */).clone();
    }
    v_reply = rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 162 /* Cook one big oven dish rather than several pans:  */), &v_dish)?, rt::k(K + 163 /* ,  */))?, &self::_trays(&[v_count.clone()])?)?, rt::k(K + 164 /* . Allow  */))?, &v_amount)?, rt::k(K + 165))?;
    if rt::truthy(&v_occasion) {
        let z203 = rt::k(K + 166).clone();
        rt::iadd(&mut v_reply, &z203)?;
    }
    return Ok(v_reply.clone());
}
static SIG__crowd_meal: rt::Sig = rt::Sig { name: "_crowd_meal", params: &["banned", "occasion", "count"], positional: 3, vararg: false, kwarg: false };

/// True when the line is a day that matters: a birthday, a wake, or a "70th".
pub fn _occasion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if { let mut r204 = false;
    'g204: for x205 in rt::iter(&rt::g(n::G__OCCASIONS))? {
    let v_word = x205;
    if rt::contains(&v_text, &v_word)? { r204 = true; break 'g204; }
    }
r204 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 167 /* \\b\\d{1,3}(?:st|nd|rd|th)\\b */).clone(), v_text.clone()], &[])?)));
}
static SIG__occasion: rt::Sig = rt::Sig { name: "_occasion", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The fallback list, unless the line is a meal for a table or an occasion.
pub fn _crowd_or_any(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_banned = a[1].clone();
    if rt::truthy(&self::_table_text(&[v_text.clone()])?) {
        return Ok(self::_crowd_meal(&[v_banned.clone(), rt::call(&rt::g(n::G__occasion), &[v_text.clone()], &[])?, self::_crowd(&[v_text.clone()])?])?);
    }
    if (rt::truthy(&rt::call(&rt::g(n::G__occasion), &[v_text.clone()], &[])?) && { let mut r206 = false;
    'g206: for x207 in rt::iter(rt::k(K + 168))? {
    let v_phrase = x207;
    if rt::contains(&v_text, &v_phrase)? { r206 = true; break 'g206; }
    }
r206 }) {
        return Ok(self::_crowd_meal(&[v_banned.clone(), V::Bool(true), self::_crowd(&[v_text.clone()])?])?);
    }
    return Ok(self::_any_meal(&[v_banned.clone()])?);
}
static SIG__crowd_or_any: rt::Sig = rt::Sig { name: "_crowd_or_any", params: &["text", "banned"], positional: 2, vararg: false, kwarg: false };

/// What to put beside the dish a line names, or None when it names none I know.
pub fn _sides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_seasoned = V::Undef;
    let mut v_table = V::Undef;
    let mut v_plan = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o209 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o209) { o209 } else { rt::method(rt::k(K + 10 /*   */), "join", &[{ let o208 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o208) { o208 } else { V::list(vec![]) } }], &[])? } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 169).clone(), v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_TIME_OR_HEAT_ASK), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SEASONING_ASKS), "search", &[v_text.clone()], &[])?) {
        v_seasoned = self::_a_seasoning(&[v_text.clone()])?;
        if rt::truthy(&v_seasoned) {
            return Ok(v_seasoned.clone());
        }
    }
    v_table = self::_table_side(&[v_text.clone()])?;
    v_plan = self::_plan_side(&[v_memory.clone(), v_text.clone()])?;
    if rt::truthy(&v_plan) {
        return Ok(rt::index(&v_plan, &V::Int(1))?);
    }
    if rt::truthy(&v_table) {
        return Ok(rt::index(&v_table, &V::Int(1))?);
    }
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    if rt::truthy(&crate::knowledge::dishes::asks_for_a_side_of_a_food(&[v_text.clone()])?) {
        return Ok(crate::knowledge::dishes::general_sides(&[v_text.clone()])?);
    }
    return Ok(V::None);
}
static SIG__sides: rt::Sig = rt::Sig { name: "_sides", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The side the conversation's own dish has, or None: the public face of _plan_side.
pub fn plan_side(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_found = V::Undef;
    v_found = self::_plan_side(&[v_memory.clone(), rt::lower(&rt::str(&{ let o210 = v_text.clone(); if rt::truthy(&o210) { o210 } else { rt::k(K + 1 /*  */).clone() } }))?])?;
    return Ok(if rt::truthy(&v_found) { rt::index(&v_found, &V::Int(1))? } else { V::None });
}
static SIG_plan_side: rt::Sig = rt::Sig { name: "plan_side", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// What to put beside the dish this conversation is cooking, or None.
///
/// A plan's own side comes first. The plans do not all carry one (steak's does not), so the
/// sides table is asked about the conversation's own lines as well: a follow-up that says only
/// "what can i have with it" has no dish of its own for the table to read.
pub fn side_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_side = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    v_side = self::plan_side(&[v_memory.clone(), v_text.clone()])?;
    if rt::truthy(&v_side) {
        return Ok(v_side.clone());
    }
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    'l213: for x211 in rt::iter(&rt::add(&V::list(vec![rt::str(&{ let o212 = v_text.clone(); if rt::truthy(&o212) { o212 } else { rt::k(K + 1 /*  */).clone() } })]), &rt::slice(&rt::b(B::list, &[crate::knowledge::dishes::recent_texts(&[v_memory.clone()])?], &[])?, &V::None, &V::Int(3), &V::None)?)?)? {
        v_line = x211;
        v_found = self::_table_side(&[rt::lower(&v_line)?])?;
        if rt::truthy(&v_found) {
            return Ok(rt::index(&v_found, &V::Int(1))?);
        }
    }
    return Ok(V::None);
}
static SIG_side_for: rt::Sig = rt::Sig { name: "side_for", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The longest name in the sides table this line uses, and its reply.
pub fn _table_side(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_name = V::Undef;
    v_best = V::None;
    'l215: for x214 in rt::iter(&rt::g(n::G_SIDES))? {
        let w216 = x214;
        let u216 = rt::unpack(&w216, 2)?;
        v_names = u216[0].clone();
        v_reply = u216[1].clone();
        'l218: for x217 in rt::iter(&v_names)? {
            v_name = x217;
            if (rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 141 /* \\b */))?, v_text.clone()], &[])?) && (rt::is_none(&v_best) || rt::gt(&V::int(rt::len(&v_name)?), &rt::index(&v_best, &V::Int(0))?)?)) {
                v_best = V::tuple(vec![V::int(rt::len(&v_name)?), v_reply.clone()]);
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__table_side: rt::Sig = rt::Sig { name: "_table_side", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The side for the one dish this line names, with that plan's own name for it.
///
/// One dish, read the way the rest of the kitchen reads a dish (dishes.dish_in), and only that
/// dish's plan: walking the plans for the first name found in the line let a bare "chicken" hand
/// "what goes with a chicken curry" the roast chicken's potatoes. A dish whose plan has no side
/// of its own passes, so the sides table can answer for it instead of another plan's side.
pub fn _plan_side(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_lines = V::Undef;
    let mut v_line = V::Undef;
    let mut v_name = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_names = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    v_lines = V::list(vec![v_text.clone()]);
    if rt::isa(&v_memory, &[B::dict]) {
        let z219 = rt::slice(&rt::b(B::list, &[crate::knowledge::dishes::recent_texts(&[v_memory.clone()])?], &[])?, &V::None, &V::Int(2), &V::None)?;
        rt::iadd(&mut v_lines, &z219)?;
    }
    'l221: for x220 in rt::iter(&v_lines)? {
        v_line = x220;
        v_name = crate::knowledge::dishes::dish_in(&[v_line.clone()])?;
        v_plan = rt::get(&rt::g(crate::knowledge::dishes::n::G_PLANS), &{ let o222 = v_name.clone(); if rt::truthy(&o222) { o222 } else { rt::k(K + 1 /*  */).clone() } })?;
        if !rt::truthy(&v_plan) {
            continue 'l221;
        }
        if !rt::truthy(&rt::get(&v_plan, rt::k(K + 170 /* sides */))?) {
            return Ok(V::None);
        }
        v_names = V::list({ let mut l223: Vec<V> = Vec::new();
        for x224 in rt::iter(&rt::method(&v_plan, "get", &[rt::k(K + 171 /* names */).clone(), rt::k(K + 19).clone()], &[])?)? {
        let v_group = x224;
        for x225 in rt::iter(&v_group)? {
        let v_wanted = x225;
        l223.push(v_wanted.clone());
        }
        }
l223 });
        return Ok(V::tuple(vec![V::int(rt::len(&v_name)?), rt::index(&v_plan, rt::k(K + 170 /* sides */))?]));
    }
    return Ok(V::None);
}
static SIG__plan_side: rt::Sig = rt::Sig { name: "_plan_side", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when this line, or the conversation before it, named diabetes.
///
/// Coeliac and a nut allergy hold on a follow-up because the ban they spell out is read from
/// the last few turns; diabetes spells out no ban, so the words that say it are read the same
/// way. "What should i cook for her" after "my sister is diabetic" is the same question.
pub fn _says_diabetes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_folded = V::Undef;
    v_folded = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::strip(&rt::b(B::re_sub, &[rt::k(K + 172 /* [^a-z0-9]+ */).clone(), rt::k(K + 10 /*   */).clone(), rt::lower(&rt::str(&{ let o226 = v_text.clone(); if rt::truthy(&o226) { o226 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?)?, rt::k(K + 10 /*   */))?;
    return Ok(V::Bool({ let mut r227 = false;
    'g227: for x228 in rt::iter(&rt::g(n::G_DIABETES_WORDS))? {
    let v_word = x228;
    if rt::contains(&v_folded, &rt::rem(rt::k(K + 40 /*  %s  */), &v_word)?)? { r227 = true; break 'g227; }
    }
r227 }));
}
static SIG__says_diabetes: rt::Sig = rt::Sig { name: "_says_diabetes", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// How many minutes the line gives itself, or None when it names no time at all.
pub fn _minutes_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_minutes = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 173 /* \\b(\\d{1,3})\\s*(?:minutes?|mins?)\\b */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        return Ok(rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?);
    }
    'l230: for x229 in rt::iter(&rt::g(n::G_TIME_PHRASES))? {
        let w231 = x229;
        let u231 = rt::unpack(&w231, 2)?;
        v_phrase = u231[0].clone();
        v_minutes = u231[1].clone();
        if rt::contains(&v_said, &v_phrase)? {
            return Ok(v_minutes.clone());
        }
    }
    'l233: for x232 in rt::iter(&rt::g(n::G_TIME_WORDS))? {
        let w234 = x232;
        let u234 = rt::unpack(&w234, 2)?;
        v_phrase = u234[0].clone();
        v_minutes = u234[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &v_phrase)?, rt::k(K + 141 /* \\b */))?, v_said.clone()], &[])?) {
            return Ok(v_minutes.clone());
        }
    }
    return Ok(V::None);
}
static SIG__minutes_named: rt::Sig = rt::Sig { name: "_minutes_named", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// What fits in the minutes the line gives itself, or None when it names no hurry.
pub fn _time_budget(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_minutes = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list, B::tuple]) {
        v_words = rt::split(&rt::str(&{ let o235 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o235) { o235 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    v_said = rt::join(rt::k(K + 10 /*   */), { let mut l236: Vec<V> = Vec::new();
    for x237 in rt::iter(&v_words)? {
    let v_word = x237;
    l236.push(self::_fold(&[v_word.clone()])?);
    }
l236 })?;
    v_minutes = self::_minutes_named(&[v_said.clone()])?;
    if rt::is_none(&v_minutes) {
        return Ok(V::None);
    }
    if rt::le(&v_minutes, &V::Int(15))? {
        return Ok(rt::g(n::G_ANY_MEAL));
    }
    if rt::le(&v_minutes, &V::Int(22))? {
        return Ok(rt::g(n::G_TIME_TWENTY));
    }
    if rt::le(&v_minutes, &V::Int(28))? {
        return Ok(rt::g(n::G_TIME_SOON));
    }
    if rt::le(&v_minutes, &V::Int(90))? {
        return Ok(rt::g(n::G_TIME_MIDDLING));
    }
    return Ok(V::None);
}
static SIG__time_budget: rt::Sig = rt::Sig { name: "_time_budget", params: &["memory", "understood", "text"], positional: 3, vararg: false, kwarg: false };

/// The cheap dinners, without the ones that name a food the line or the diet ruled out.
pub fn _cheap_dinners(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    let mut v_dishes = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_listed = V::Undef;
    v_dishes = V::list({ let mut l238: Vec<V> = Vec::new();
    for x239 in rt::iter(&rt::g(n::G_CHEAP_DISHES))? {
    let v_one = x239;
    if !(!rt::truthy(&self::_mentions(&[v_one.clone(), v_banned.clone()])?) && !rt::truthy(&self::_bans(&[rt::b(B::tuple, &[rt::split(&v_one)?], &[])?, v_one.clone(), v_banned.clone()])?)) { continue; }
    l238.push(v_one.clone());
    }
l238 });
    if !rt::truthy(&v_dishes) {
        v_dishes = rt::b(B::list, &[rt::g(n::G_CHEAP_DISHES)], &[])?;
    }
    if (rt::truthy(&self::_mentions(&[rt::g(n::G_CHEAP_TAIL), v_banned.clone()])?) || rt::truthy(&self::_bans(&[rt::k(K + 174).clone(), rt::g(n::G_CHEAP_TAIL), v_banned.clone()])?)) {
        v_tail = rt::g(n::G_CHEAP_TAIL_MEATFREE);
    } else {
        v_tail = rt::g(n::G_CHEAP_TAIL);
    }
    v_listed = rt::add(&rt::add(&rt::method(rt::k(K + 163 /* ,  */), "join", &[rt::slice(&v_dishes, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 175 /*  or  */))?, &rt::index(&v_dishes, &V::Int(-1))?)?;
    return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 176 /* Cheap dinners that feed four for about a fiver:  */), &v_listed)?, rt::k(K + 34 /* .  */))?, &v_tail)?);
}
static SIG__cheap_dinners: rt::Sig = rt::Sig { name: "_cheap_dinners", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// Enough protein without meat, or whether a named pair of plant foods is a complete one.
pub fn _protein(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o240 = rt::get(&{ let o242 = v_understood.clone(); if rt::truthy(&o242) { o242 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o240) { o240 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 177 /* \\bcomplete\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_PROTEIN_COMPLETE));
    }
    return Ok(rt::g(n::G_PROTEIN_SOURCES));
}
static SIG__protein: rt::Sig = rt::Sig { name: "_protein", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False for a soft fruit asked about keeping, true once the line names a way of cooking it.
pub fn _a_soft_fruit_is_still_a_cooking_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o243 = rt::get(&{ let o245 = v_understood.clone(); if rt::truthy(&o245) { o245 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o243) { o243 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__SOFT_FRUIT_WANTS_THE_OVEN), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__SOFT_FRUIT), "search", &[v_text.clone()], &[])?))));
}
static SIG__a_soft_fruit_is_still_a_cooking_question: rt::Sig = rt::Sig { name: "_a_soft_fruit_is_still_a_cooking_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Which fruit the line names, reading the ones this row knows before the garden's quince.
pub fn _the_baked_fruit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_fruit = V::Undef;
    'l247: for x246 in rt::iter(rt::k(K + 178))? {
        let w248 = x246;
        let u248 = rt::unpack(&w248, 2)?;
        v_name = u248[0].clone();
        v_fruit = u248[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &v_name)?, rt::k(K + 179 /* (?:es|s)?\\b */))?, v_text.clone()], &[])?) {
            return Ok(v_fruit.clone());
        }
    }
    return Ok(rt::k(K + 180 /* apple */).clone());
}
static SIG__the_baked_fruit: rt::Sig = rt::Sig { name: "_the_baked_fruit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The oven time for the fruit named, the pan time for stewed, the minutes in a microwave.
pub fn _bake_fruit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_fruit = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o249 = rt::get(&{ let o251 = v_understood.clone(); if rt::truthy(&o251) { o251 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o249) { o249 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_fruit = self::_the_baked_fruit(&[v_text.clone()])?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 181).clone(), v_text.clone()], &[])?) {
        return Ok(rt::index(&rt::g(n::G_STEWED_FRUIT), &v_fruit)?);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 182 /* \\bmicrowave\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::index(&rt::g(n::G_MICROWAVED_FRUIT), &v_fruit)?);
    }
    return Ok(rt::method(&rt::g(n::G_BAKED_FRUIT), "get", &[v_fruit.clone(), rt::g(n::G_BAKED_APPLES)], &[])?);
}
static SIG__bake_fruit: rt::Sig = rt::Sig { name: "_bake_fruit", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The bake is one question and what goes in it is another, and they share an entry.
pub fn _jacket(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o252 = rt::get(&{ let o254 = v_understood.clone(); if rt::truthy(&o254) { o254 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o252) { o252 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 183).clone(), v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_JACKET_FILL));
    }
    return Ok(rt::g(n::G_JACKET_BAKE));
}
static SIG__jacket: rt::Sig = rt::Sig { name: "_jacket", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Jam and chutney are the same pan of fruit and sugar with different amounts of vinegar.
pub fn _jam_make(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o255 = rt::get(&{ let o257 = v_understood.clone(); if rt::truthy(&o257) { o257 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o255) { o255 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::contains(&v_said, rt::k(K + 184 /* chutney */))? || rt::contains(&v_said, rt::k(K + 185 /* preserve */))?) {
        return Ok(rt::g(n::G_CHUTNEY_RECIPE));
    }
    return Ok(rt::g(n::G_JAM_RECIPE));
}
static SIG__jam_make: rt::Sig = rt::Sig { name: "_jam_make", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// "haddock poached in milk" is the same method and a different fish, so name the one said.
pub fn _poach_fish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o258 = rt::get(&{ let o260 = v_understood.clone(); if rt::truthy(&o260) { o260 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o258) { o258 } else { rt::k(K + 1 /*  */).clone() } }))?;
    'l262: for x261 in rt::iter(rt::k(K + 186))? {
        v_name = x261;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &v_name)?, rt::k(K + 141 /* \\b */))?, v_text.clone()], &[])?) {
            return Ok(rt::method(&rt::g(n::G_POACH_FISH), "format", &[], &[("fish", v_name.clone())])?);
        }
    }
    return Ok(rt::method(&rt::g(n::G_POACH_FISH), "format", &[], &[("fish", rt::k(K + 187 /* salmon */).clone())])?);
}
static SIG__poach_fish: rt::Sig = rt::Sig { name: "_poach_fish", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether to peel is a different question from whether to wash, and they share an entry.
pub fn _mushroom_wash(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o263 = rt::get(&{ let o265 = v_understood.clone(); if rt::truthy(&o265) { o265 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o263) { o263 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::truthy(&rt::b(B::re_search, &[rt::k(K + 188 /* \\bpeel */).clone(), v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 189 /* \\bskin\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G_MUSHROOM_PEEL));
    }
    return Ok(rt::g(n::G_MUSHROOM_WASH));
}
static SIG__mushroom_wash: rt::Sig = rt::Sig { name: "_mushroom_wash", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A week of dinners, a cheap week, or a batch cook, from the same three replies.
///
/// "meal plan for the week" names nothing in the kitchen, so the pantry has nothing to build
/// from; what the line wants is the shape of the week. The words that say which shape it wants
/// are cheapness and the freezer, and both are read with the turns before this one, because
/// "im skint this week" then "what should i plan for dinners" is still a cheap week.
pub fn _meal_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l266: Vec<V> = Vec::new();
    for x267 in rt::iter(&{ let o268 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o268) { o268 } else { V::list(vec![]) } })? {
    let v_word = x267;
    l266.push(rt::lower(&rt::str(&v_word))?);
    }
l266 });
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list(vec![rt::lower(&rt::str(&{ let o269 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o269) { o269 } else { rt::k(K + 1 /*  */).clone() } }))?]), &self::_recent_user_turns(&[v_memory.clone(), V::Int(4)])?)?], &[])?;
    v_folded = V::list({ let mut l270: Vec<V> = Vec::new();
    for x271 in rt::iter(&v_words)? {
    let v_word = x271;
    l270.push(self::_fold(&[v_word.clone()])?);
    }
l270 });
    v_said = rt::add(&v_folded, &V::list({ let mut l272: Vec<V> = Vec::new();
    for x273 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), v_text.clone()], &[])?)? {
    let v_word = x273;
    l272.push(self::_fold(&[v_word.clone()])?);
    }
l272 }))?;
    if ((rt::truthy(&rt::method(&rt::g(n::G_MONTHS_SAID), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GOING_SAID), "search", &[v_text.clone()], &[])?)) && !rt::truthy(&rt::method(&rt::b(B::set, &[v_said.clone()], &[])?, "intersection", &[rt::g(n::G_EATING_WORDS)], &[])?)) {
        return Ok(V::None);
    }
    if ({ let mut r274 = false;
    'g274: for x275 in rt::iter(&v_said)? {
    let v_word = x275;
    if rt::contains(&rt::g(n::G_PLAN_WORDS), &v_word)? { r274 = true; break 'g274; }
    }
r274 } || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 191 /* \\bfreez|\\bbatch */).clone(), v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_PLAN_BATCH));
    }
    if { let mut r276 = false;
    'g276: for x277 in rt::iter(&v_said)? {
    let v_word = x277;
    if rt::contains(&rt::g(n::G_CHEAP_PLAN_WORDS), &v_word)? { r276 = true; break 'g276; }
    }
r276 } {
        return Ok(rt::g(n::G_PLAN_CHEAP));
    }
    return Ok(rt::g(n::G_PLAN_WEEK));
}
static SIG__meal_plan: rt::Sig = rt::Sig { name: "_meal_plan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// One word matches another loosely: eggs/egg, potatoes/potato, minced/mince.
pub fn _same(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_wanted = a[1].clone();
    return Ok({ let o280 = V::Bool(rt::truthy(&v_word)); if !rt::truthy(&o280) { o280 } else { { let o279 = V::Bool(rt::truthy(&v_wanted)); if !rt::truthy(&o279) { o279 } else { { let o278 = V::Bool(rt::eq(&v_word, &v_wanted)); if rt::truthy(&o278) { o278 } else { rt::method(&v_word, "startswith", &[v_wanted.clone()], &[])? } } } } } });
}
static SIG__same: rt::Sig = rt::Sig { name: "_same", params: &["word", "wanted"], positional: 2, vararg: false, kwarg: false };

/// (the bake's name, whether it takes "are"), or ("", False) when the line names none.
///
/// The name is the plural one, because "Dry muffin is usually" is not English and "Dry muffins
/// are" answers a person holding one just as well. Bread and pastry are mass nouns and keep "is".
pub fn _the_bake_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_mass = V::Undef;
    let mut v_one = V::Undef;
    let mut v_many = V::Undef;
    v_mass = rt::k(K + 192).clone();
    'l282: for x281 in rt::iter(&rt::g(n::G__BAKE_NAMES))? {
        let w283 = x281;
        let u283 = rt::unpack(&w283, 2)?;
        v_one = u283[0].clone();
        v_many = u283[1].clone();
        if { let mut r284 = false;
        'g284: for x285 in rt::iter(&v_words)? {
        let v_word = x285;
        if (rt::truthy(&self::_same(&[v_word.clone(), v_many.clone()])?) || rt::truthy(&self::_same(&[v_word.clone(), v_one.clone()])?)) { r284 = true; break 'g284; }
        }
r284 } {
            return Ok(if rt::contains(&v_mass, &v_one)? { V::tuple(vec![v_one.clone(), V::Bool(false)]) } else { V::tuple(vec![v_many.clone(), V::Bool(true)]) });
        }
    }
    return Ok(rt::k(K + 193).clone());
}
static SIG__the_bake_named: rt::Sig = rt::Sig { name: "_the_bake_named", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks the reason: "why", "how come", or "what did i do wrong".
pub fn _asks_why(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    return Ok(V::Bool((rt::contains(&v_words, rt::k(K + 30 /* why */))? || rt::contains(&v_words, rt::k(K + 195 /* howcome */))? || rt::contains(&v_said, rt::k(K + 196 /* what did i do wrong */))? || rt::contains(&v_said, rt::k(K + 197 /* what went wrong */))? || rt::contains(&v_said, rt::k(K + 194 /* what am i doing wrong */))?)));
}
static SIG__asks_why: rt::Sig = rt::Sig { name: "_asks_why", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Dry is a texture fault, and what is dry changes the answer: cake, rice, pastry or meat.
pub fn _dry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_rescue = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_head = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o286 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o286) { o286 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_words = V::list({ let mut l287: Vec<V> = Vec::new();
    for x288 in rt::iter(&{ let o289 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o289) { o289 } else { V::list(vec![]) } })? {
    let v_word = x288;
    l287.push(rt::lower(&rt::str(&v_word))?);
    }
l287 });
    if { let mut r290 = false;
    'g290: for x291 in rt::iter(&v_words)? {
    let v_word = x291;
    for x292 in rt::iter(rt::k(K + 198))? {
    let v_wanted = x292;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r290 = true; break 'g290; }
    }
    }
r290 } {
        return Ok(V::None);
    }
    v_rescue = rt::k(K + 199).clone();
    if rt::truthy(&self::_asks_why(&[v_words.clone()])?) {
        v_rescue = rt::k(K + 200).clone();
    }
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    if ({ let mut r293 = false;
    'g293: for x294 in rt::iter(&v_words)? {
    let v_word = x294;
    if rt::contains(rt::k(K + 201), &v_word)? { r293 = true; break 'g293; }
    }
r293 } && { let mut r295 = false;
    'g295: for x296 in rt::iter(&v_words)? {
    let v_word = x296;
    if rt::contains(rt::k(K + 202), &v_word)? { r295 = true; break 'g295; }
    }
r295 }) {
        return Ok(rt::k(K + 203).clone());
    }
    v_named = V::Bool(({ let mut r299 = false;
    'g299: for x300 in rt::iter(&v_words)? {
    let v_word = x300;
    for x301 in rt::iter(&rt::g(n::G__BAKE_DISH))? {
    let v_wanted = x301;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r299 = true; break 'g299; }
    }
    }
r299 } || { let mut r302 = false;
    'g302: for x303 in rt::iter(&rt::g(n::G__BAKE_DISH))? {
    let v_wanted = x303;
    if (rt::contains(&v_wanted, rt::k(K + 10 /*   */))? && rt::contains(&v_said, &v_wanted)?) { r302 = true; break 'g302; }
    }
r302 }));
    if (rt::truthy(&v_named) && { let mut r304 = false;
    'g304: for x305 in rt::iter(&v_words)? {
    let v_word = x305;
    if rt::contains(rt::k(K + 204), &v_word)? { r304 = true; break 'g304; }
    }
r304 }) {
        return Ok(rt::k(K + 205).clone());
    }
    if { let mut r306 = false;
    'g306: for x307 in rt::iter(&v_words)? {
    let v_word = x307;
    for x308 in rt::iter(&rt::g(n::G__BAKED))? {
    let v_wanted = x308;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r306 = true; break 'g306; }
    }
    }
r306 } {
        let w309 = self::_the_bake_named(&[v_words.clone()])?;
        let u309 = rt::unpack(&w309, 2)?;
        v_thing = u309[0].clone();
        v_plural = u309[1].clone();
        v_head = if rt::truthy(&v_thing) { rt::add(&rt::add(rt::k(K + 206 /* Dry  */), &v_thing)?, &if rt::truthy(&v_plural) { rt::k(K + 207 /*  are */).clone() } else { rt::k(K + 208 /*  is */).clone() })? } else { rt::k(K + 209 /* A dry bake is */).clone() };
        return Ok(rt::add(&v_head, rt::k(K + 210))?);
    }
    if ({ let mut r310 = false;
    'g310: for x311 in rt::iter(&v_words)? {
    let v_word = x311;
    if rt::contains(rt::k(K + 211), &v_word)? { r310 = true; break 'g310; }
    }
r310 } || { let mut r312 = false;
    'g312: for x313 in rt::iter(&v_words)? {
    let v_word = x313;
    for x314 in rt::iter(&rt::g(n::G__RICE_DISH))? {
    let v_wanted = x314;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r312 = true; break 'g312; }
    }
    }
r312 }) {
        return Ok(rt::k(K + 212).clone());
    }
    if { let mut r315 = false;
    'g315: for x316 in rt::iter(&v_words)? {
    let v_word = x316;
    if rt::contains(&rt::g(n::G__DIP_DISH), &v_word)? { r315 = true; break 'g315; }
    }
r315 } {
        return Ok(rt::k(K + 213).clone());
    }
    if { let mut r317 = false;
    'g317: for x318 in rt::iter(&v_words)? {
    let v_word = x318;
    for x319 in rt::iter(&rt::g(n::G__SAUCE_DISH))? {
    let v_wanted = x319;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r317 = true; break 'g317; }
    }
    }
r317 } {
        return Ok(rt::k(K + 214).clone());
    }
    if { let mut r320 = false;
    'g320: for x321 in rt::iter(&v_words)? {
    let v_word = x321;
    if rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 215 /* pastry */).clone()])?) { r320 = true; break 'g320; }
    }
r320 } {
        return Ok(rt::k(K + 216).clone());
    }
    if (rt::contains(&v_text, rt::k(K + 217 /* safe to eat */))? || rt::contains(&v_text, rt::k(K + 218 /* ok to eat */))? || { let mut r322 = false;
    'g322: for x323 in rt::iter(&v_words)? {
    let v_word = x323;
    if rt::contains(rt::k(K + 219), &v_word)? { r322 = true; break 'g322; }
    }
r322 }) {
        return Ok(rt::add(rt::k(K + 220), &v_rescue)?);
    }
    return Ok(v_rescue.clone());
}
static SIG__dry: rt::Sig = rt::Sig { name: "_dry", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// One bread method, with the flour the line named: a wholemeal loaf drinks more and rises less.
pub fn _bread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_wholemeal = V::Undef;
    let mut v_brown = V::Undef;
    v_words = V::list({ let mut l324: Vec<V> = Vec::new();
    for x325 in rt::iter(&{ let o326 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o326) { o326 } else { V::list(vec![]) } })? {
    let v_word = x325;
    l324.push(rt::lower(&rt::str(&v_word))?);
    }
l324 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    v_wholemeal = V::Bool(({ let mut r329 = false;
    'g329: for x330 in rt::iter(&v_words)? {
    let v_word = x330;
    if rt::contains(rt::k(K + 222), &v_word)? { r329 = true; break 'g329; }
    }
r329 } || { let mut r331 = false;
    'g331: for x332 in rt::iter(rt::k(K + 221))? {
    let v_phrase = x332;
    if rt::contains(&v_said, &v_phrase)? { r331 = true; break 'g331; }
    }
r331 }));
    v_brown = V::Bool({ let mut r333 = false;
    'g333: for x334 in rt::iter(&v_words)? {
    let v_word = x334;
    if rt::contains(rt::k(K + 223), &v_word)? { r333 = true; break 'g333; }
    }
r333 });
    if (rt::truthy(&v_wholemeal) || rt::truthy(&v_brown)) {
        return Ok(rt::k(K + 224).clone());
    }
    return Ok(rt::k(K + 225).clone());
}
static SIG__bread: rt::Sig = rt::Sig { name: "_bread", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A dish that comes apart, answered by the food that came apart.
///
/// The fault is the same few words in every kitchen - falls apart, breaks up, crumbles, will not
/// hold together - but the fix is not: fish is dried and left alone in a hot pan, a meatball needs
/// something to bind it, tofu needs the water pressed out, a joint coming apart is a joint that is
/// done, and a stew is doing what it was asked to. So the entry below is keyed on the fault words
/// and on food, and this reads which food the line named.
pub fn _falls_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_why = V::Undef;
    let mut v_names = V::Undef;
    v_words = V::list({ let mut l335: Vec<V> = Vec::new();
    for x336 in rt::iter(&{ let o337 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o337) { o337 } else { V::list(vec![]) } })? {
    let v_word = x336;
    l335.push(rt::lower(&rt::str(&v_word))?);
    }
l335 });
    v_said = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 10 /*   */))?;
    v_text = rt::lower(&rt::str(&{ let o338 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o338) { o338 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_whole = rt::add(&rt::add(&rt::add(&v_said, rt::k(K + 10 /*   */))?, &v_text)?, rt::k(K + 10 /*   */))?;
    v_why = self::_asks_why(&[v_words.clone()])?;
    v_names = { static SIG: rt::Sig = rt::Sig { name: "names", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    return Ok(V::Bool({ let mut r339 = false;
    'g339: for x340 in rt::iter(&v_words)? {
    let v_word = x340;
    for x341 in rt::iter(&v_wanted)? {
    let v_one = x341;
    if rt::truthy(&self::_same(&[v_word.clone(), v_one.clone()])?) { r339 = true; break 'g339; }
    }
    }
r339 }));
}) };
    if rt::truthy(&rt::call(&v_names.clone(), &{ let mut i342: Vec<V> = Vec::new();
i342.extend(rt::collect(&rt::g(n::G__FISH_NAMES))?); i342 }, &[])?) {
        if rt::truthy(&rt::call(&v_names.clone(), &[rt::k(K + 226 /* pie */).clone(), rt::k(K + 227 /* pies */).clone(), rt::k(K + 228 /* fish pie */).clone()], &[])?) {
            return Ok(rt::k(K + 229).clone());
        }
        if rt::truthy(&v_why) {
            return Ok(rt::k(K + 230).clone());
        }
        return Ok(rt::k(K + 231).clone());
    }
    if rt::truthy(&rt::call(&v_names.clone(), &[rt::k(K + 232 /* meatballs */).clone(), rt::k(K + 233 /* meatball */).clone(), rt::k(K + 234 /* kofta */).clone(), rt::k(K + 235 /* koftas */).clone(), rt::k(K + 236 /* rissoles */).clone(), rt::k(K + 237 /* falafel */).clone(), rt::k(K + 238 /* sausage meat */).clone(), rt::k(K + 239 /* meatloaf */).clone(), rt::k(K + 240 /* patties */).clone(), rt::k(K + 241 /* patty */).clone()], &[])?) {
        return Ok(rt::k(K + 242).clone());
    }
    if rt::truthy(&rt::call(&v_names.clone(), &[rt::k(K + 243 /* tofu */).clone(), rt::k(K + 244 /* paneer */).clone(), rt::k(K + 245 /* halloumi */).clone(), rt::k(K + 246 /* tempeh */).clone()], &[])?) {
        return Ok(rt::k(K + 247).clone());
    }
    if rt::truthy(&rt::call(&v_names.clone(), &[rt::k(K + 74 /* potatoes */).clone(), rt::k(K + 73 /* potato */).clone(), rt::k(K + 248 /* mash */).clone()], &[])?) {
        return Ok(rt::k(K + 249).clone());
    }
    if rt::truthy(&rt::call(&v_names.clone(), &[rt::k(K + 250 /* dumplings */).clone(), rt::k(K + 251 /* dumpling */).clone(), rt::k(K + 252 /* gnocchi */).clone()], &[])?) {
        return Ok(rt::k(K + 253).clone());
    }
    if rt::truthy(&rt::call(&v_names.clone(), &[rt::k(K + 254 /* cake */).clone(), rt::k(K + 255 /* cakes */).clone(), rt::k(K + 256 /* sponge */).clone(), rt::k(K + 257 /* bread */).clone(), rt::k(K + 258 /* loaf */).clone(), rt::k(K + 259 /* loaves */).clone(), rt::k(K + 215 /* pastry */).clone(), rt::k(K + 260 /* scone */).clone(), rt::k(K + 261 /* scones */).clone(), rt::k(K + 262 /* biscuit */).clone(), rt::k(K + 263 /* biscuits */).clone(), rt::k(K + 264 /* cookie */).clone(), rt::k(K + 265 /* cookies */).clone(), rt::k(K + 266 /* brownie */).clone(), rt::k(K + 267 /* brownies */).clone(), rt::k(K + 268 /* muffin */).clone(), rt::k(K + 269 /* muffins */).clone(), rt::k(K + 270 /* traybake */).clone(), rt::k(K + 271 /* yorkshire pudding */).clone(), rt::k(K + 272 /* yorkshires */).clone(), rt::k(K + 273 /* burger */).clone(), rt::k(K + 274 /* burgers */).clone(), rt::k(K + 275 /* rice */).clone(), rt::k(K + 276 /* peas */).clone(), rt::k(K + 277 /* pasta */).clone(), rt::k(K + 278 /* noodles */).clone(), rt::k(K + 279 /* omelette */).clone(), rt::k(K + 280 /* pancake */).clone(), rt::k(K + 281 /* pancakes */).clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::call(&v_names.clone(), &[rt::k(K + 111 /* chicken */).clone(), rt::k(K + 282 /* turkey */).clone(), rt::k(K + 283 /* lamb */).clone(), rt::k(K + 284 /* beef */).clone(), rt::k(K + 285 /* pork */).clone(), rt::k(K + 286 /* roast */).clone(), rt::k(K + 287 /* joint */).clone(), rt::k(K + 288 /* shoulder */).clone(), rt::k(K + 289 /* brisket */).clone(), rt::k(K + 290 /* ham */).clone(), rt::k(K + 291 /* gammon */).clone()], &[])?) {
        return Ok(rt::k(K + 292).clone());
    }
    if rt::truthy(&rt::call(&v_names.clone(), &[rt::k(K + 293 /* stew */).clone(), rt::k(K + 294 /* casserole */).clone(), rt::k(K + 295 /* tagine */).clone(), rt::k(K + 296 /* goulash */).clone(), rt::k(K + 297 /* braise */).clone(), rt::k(K + 298 /* pulled */).clone()], &[])?) {
        return Ok(rt::k(K + 299).clone());
    }
    if { let mut r343 = false;
    'g343: for x344 in rt::iter(&rt::g(n::G__COMING_APART_ON_PURPOSE))? {
    let v_cue = x344;
    if rt::contains(&v_whole, &v_cue)? { r343 = true; break 'g343; }
    }
r343 } {
        return Ok(rt::k(K + 300).clone());
    }
    if rt::truthy(&rt::call(&v_names.clone(), &{ let mut i345: Vec<V> = Vec::new();
i345.extend(rt::collect(&rt::g(n::G__MUSHY_OWN_ROW))?); i345 }, &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&v_why) {
        return Ok(rt::k(K + 301).clone());
    }
    return Ok(rt::k(K + 302).clone());
}
static SIG__falls_apart: rt::Sig = rt::Sig { name: "_falls_apart", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A dough's fault has a direction, and too stiff and too wet are fixed opposite ways.
///
/// The last fault named wins, and a `not` in front of it turns it round: "not sticky enough" and
/// "isn't wet enough" both want water, and "not dry enough" wants flour.
pub fn _dough(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_direction = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_negated = V::Undef;
    v_words = V::list({ let mut l346: Vec<V> = Vec::new();
    for x347 in rt::iter(&{ let o348 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o348) { o348 } else { V::list(vec![]) } })? {
    let v_word = x347;
    l346.push(rt::lower(&rt::str(&v_word))?);
    }
l346 });
    v_direction = rt::k(K + 1 /*  */).clone();
    'l350: for x349 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w351 = x349;
        let u351 = rt::unpack(&w351, 2)?;
        v_index = u351[0].clone();
        v_word = u351[1].clone();
        v_negated = V::Bool({ let mut r352 = false;
        'g352: for x353 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(2))?], &[])?, &v_index, &V::None)?)? {
        let v_earlier = x353;
        if (rt::contains(&rt::g(n::G__DOUGH_NOT), &v_earlier)? || rt::truthy(&rt::method(&v_earlier, "endswith", &[rt::k(K + 303 /* n't */).clone()], &[])?)) { r352 = true; break 'g352; }
        }
r352 });
        if rt::contains(&rt::g(n::G__DOUGH_WET), &v_word)? {
            v_direction = if !rt::truthy(&v_negated) { rt::k(K + 304 /* more flour */).clone() } else { rt::k(K + 305 /* more water */).clone() };
        } else {
            if rt::contains(&rt::g(n::G__DOUGH_DRY), &v_word)? {
                v_direction = if !rt::truthy(&v_negated) { rt::k(K + 305 /* more water */).clone() } else { rt::k(K + 304 /* more flour */).clone() };
            }
        }
    }
    if rt::eq_str(&v_direction, "more flour") {
        return Ok(rt::k(K + 306).clone());
    }
    return Ok(rt::k(K + 307).clone());
}
static SIG__dough: rt::Sig = rt::Sig { name: "_dough", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Watery is a texture fault, and what is watery changes the answer: mash, dip, pastry or rice.
pub fn _watery(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_pot = V::Undef;
    let mut v_dip = V::Undef;
    let mut v_pan_food = V::Undef;
    let mut v_thin = V::Undef;
    v_words = V::list({ let mut l354: Vec<V> = Vec::new();
    for x355 in rt::iter(&{ let o356 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o356) { o356 } else { V::list(vec![]) } })? {
    let v_word = x355;
    l354.push(rt::lower(&rt::str(&v_word))?);
    }
l354 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    v_words = V::list({ let mut l357: Vec<V> = Vec::new();
    for x358 in rt::iter(&v_words)? {
    let v_word = x358;
    if !!rt::contains(&v_said, &rt::add(&v_word, rt::k(K + 308 /*  milk */))?)? { continue; }
    l357.push(v_word.clone());
    }
l357 });
    if ({ let mut r359 = false;
    'g359: for x360 in rt::iter(&rt::g(n::G__PLANT_MILK))? {
    let v_name = x360;
    if rt::contains(&v_said, &v_name)? { r359 = true; break 'g359; }
    }
r359 } && !{ let mut r361 = false;
    'g361: for x362 in rt::iter(&rt::g(n::G__PLANT_MILK_DISH))? {
    let v_word = x362;
    if rt::contains(&v_said, &v_word)? { r361 = true; break 'g361; }
    }
r361 }) {
        return Ok(rt::k(K + 309).clone());
    }
    v_named = V::list({ let mut l363: Vec<V> = Vec::new();
    for x364 in rt::iter(&V::tuple(vec![rt::g(n::G__MASH_DISH), rt::g(n::G__CHICKPEA_WET), rt::g(n::G__GREEN_DIP_WET), rt::g(n::G__OLIVE_DIP_WET), rt::g(n::G__DIP_DISH_WET), rt::g(n::G__AVOCADO_WET), rt::g(n::G__BAKE_WET), rt::g(n::G__FRY_MIX_WET), rt::g(n::G__BREAD_DOUGH_WET), rt::g(n::G__BATTER_WET), rt::g(n::G__PORRIDGE_WET), rt::g(n::G__PASTRY_WET), rt::g(n::G__PASTRY_DOUGH_WET), rt::g(n::G__RICE_WET), rt::g(n::G__RISOTTO_WET), rt::g(n::G__COUSCOUS_WET), rt::g(n::G__WET_CUSTARD), rt::g(n::G__WET_ICING), rt::g(n::G__WET_DRINK), rt::g(n::G__WET_YOGHURT), rt::g(n::G__WET_DAL), rt::g(n::G__WET_SLAW), rt::g(n::G__DUMPLING_WET)]))? {
    let v_names = x364;
    if !({ let mut r365 = false;
    'g365: for x366 in rt::iter(&v_words)? {
    let v_word = x366;
    for x367 in rt::iter(&v_names)? {
    let v_wanted = x367;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r365 = true; break 'g365; }
    }
    }
r365 } || { let mut r368 = false;
    'g368: for x369 in rt::iter(&v_names)? {
    let v_wanted = x369;
    if (rt::contains(&v_wanted, rt::k(K + 10 /*   */))? && rt::contains(&v_said, &v_wanted)?) { r368 = true; break 'g368; }
    }
r368 }) { continue; }
    l363.push(v_names.clone());
    }
l363 });
    if { let mut r370 = false;
    'g370: for x371 in rt::iter(&v_named)? {
    let v_names = x371;
    if rt::is(&v_names, &rt::g(n::G__MASH_DISH)) { r370 = true; break 'g370; }
    }
r370 } {
        return Ok(rt::k(K + 310).clone());
    }
    if { let mut r372 = false;
    'g372: for x373 in rt::iter(&v_named)? {
    let v_names = x373;
    if rt::is(&v_names, &rt::g(n::G__CHICKPEA_WET)) { r372 = true; break 'g372; }
    }
r372 } {
        return Ok(rt::k(K + 311).clone());
    }
    if { let mut r374 = false;
    'g374: for x375 in rt::iter(&v_named)? {
    let v_names = x375;
    if rt::is(&v_names, &rt::g(n::G__OLIVE_DIP_WET)) { r374 = true; break 'g374; }
    }
r374 } {
        return Ok(rt::k(K + 312).clone());
    }
    if { let mut r376 = false;
    'g376: for x377 in rt::iter(&v_named)? {
    let v_names = x377;
    if rt::is(&v_names, &rt::g(n::G__GREEN_DIP_WET)) { r376 = true; break 'g376; }
    }
r376 } {
        return Ok(rt::k(K + 313).clone());
    }
    if { let mut r378 = false;
    'g378: for x379 in rt::iter(&v_named)? {
    let v_names = x379;
    if rt::is(&v_names, &rt::g(n::G__DIP_DISH_WET)) { r378 = true; break 'g378; }
    }
r378 } {
        return Ok(rt::k(K + 314).clone());
    }
    if { let mut r380 = false;
    'g380: for x381 in rt::iter(&v_named)? {
    let v_names = x381;
    if rt::is(&v_names, &rt::g(n::G__AVOCADO_WET)) { r380 = true; break 'g380; }
    }
r380 } {
        return Ok(rt::k(K + 315).clone());
    }
    if { let mut r382 = false;
    'g382: for x383 in rt::iter(&v_named)? {
    let v_names = x383;
    if rt::is(&v_names, &rt::g(n::G__BAKE_WET)) { r382 = true; break 'g382; }
    }
r382 } {
        return Ok(rt::k(K + 316).clone());
    }
    if { let mut r384 = false;
    'g384: for x385 in rt::iter(&v_named)? {
    let v_names = x385;
    if rt::is(&v_names, &rt::g(n::G__DUMPLING_WET)) { r384 = true; break 'g384; }
    }
r384 } {
        return Ok(rt::k(K + 317).clone());
    }
    if { let mut r386 = false;
    'g386: for x387 in rt::iter(&v_named)? {
    let v_names = x387;
    if rt::is(&v_names, &rt::g(n::G__FRY_MIX_WET)) { r386 = true; break 'g386; }
    }
r386 } {
        return Ok(rt::k(K + 318).clone());
    }
    if { let mut r388 = false;
    'g388: for x389 in rt::iter(&v_named)? {
    let v_names = x389;
    if rt::is(&v_names, &rt::g(n::G__BREAD_DOUGH_WET)) { r388 = true; break 'g388; }
    }
r388 } {
        return Ok(self::_dough(&[v_memory.clone(), v_understood.clone()])?);
    }
    if { let mut r390 = false;
    'g390: for x391 in rt::iter(&v_named)? {
    let v_names = x391;
    if rt::is(&v_names, &rt::g(n::G__BATTER_WET)) { r390 = true; break 'g390; }
    }
r390 } {
        return Ok(rt::k(K + 319).clone());
    }
    if { let mut r392 = false;
    'g392: for x393 in rt::iter(&v_named)? {
    let v_names = x393;
    if rt::is(&v_names, &rt::g(n::G__PORRIDGE_WET)) { r392 = true; break 'g392; }
    }
r392 } {
        return Ok(rt::k(K + 320).clone());
    }
    if { let mut r394 = false;
    'g394: for x395 in rt::iter(&v_named)? {
    let v_names = x395;
    if rt::is(&v_names, &rt::g(n::G__RISOTTO_WET)) { r394 = true; break 'g394; }
    }
r394 } {
        return Ok(rt::k(K + 321).clone());
    }
    if { let mut r396 = false;
    'g396: for x397 in rt::iter(&v_named)? {
    let v_names = x397;
    if rt::is(&v_names, &rt::g(n::G__COUSCOUS_WET)) { r396 = true; break 'g396; }
    }
r396 } {
        return Ok(rt::k(K + 322).clone());
    }
    if { let mut r398 = false;
    'g398: for x399 in rt::iter(&v_named)? {
    let v_names = x399;
    if rt::is(&v_names, &rt::g(n::G__PASTRY_WET)) { r398 = true; break 'g398; }
    }
r398 } {
        return Ok(rt::k(K + 323).clone());
    }
    if { let mut r400 = false;
    'g400: for x401 in rt::iter(&v_named)? {
    let v_names = x401;
    if rt::is(&v_names, &rt::g(n::G__PASTRY_DOUGH_WET)) { r400 = true; break 'g400; }
    }
r400 } {
        return Ok(rt::k(K + 324).clone());
    }
    if { let mut r402 = false;
    'g402: for x403 in rt::iter(&v_named)? {
    let v_names = x403;
    if rt::is(&v_names, &rt::g(n::G__RICE_WET)) { r402 = true; break 'g402; }
    }
r402 } {
        return Ok(rt::k(K + 325).clone());
    }
    if { let mut r404 = false;
    'g404: for x405 in rt::iter(&v_named)? {
    let v_names = x405;
    if rt::is(&v_names, &rt::g(n::G__WET_CUSTARD)) { r404 = true; break 'g404; }
    }
r404 } {
        return Ok(rt::k(K + 326).clone());
    }
    if { let mut r406 = false;
    'g406: for x407 in rt::iter(&v_named)? {
    let v_names = x407;
    if rt::is(&v_names, &rt::g(n::G__WET_ICING)) { r406 = true; break 'g406; }
    }
r406 } {
        return Ok(rt::k(K + 327).clone());
    }
    if { let mut r408 = false;
    'g408: for x409 in rt::iter(&v_named)? {
    let v_names = x409;
    if rt::is(&v_names, &rt::g(n::G__WET_DRINK)) { r408 = true; break 'g408; }
    }
r408 } {
        return Ok(rt::k(K + 328).clone());
    }
    if { let mut r410 = false;
    'g410: for x411 in rt::iter(&v_named)? {
    let v_names = x411;
    if rt::is(&v_names, &rt::g(n::G__WET_YOGHURT)) { r410 = true; break 'g410; }
    }
r410 } {
        v_pot = rt::k(K + 329).clone();
        v_dip = rt::k(K + 330).clone();
        if { let mut r412 = false;
        'g412: for x413 in rt::iter(&rt::g(n::G__WET_DIP_WORDS))? {
        let v_word = x413;
        if rt::contains(&v_said, &v_word)? { r412 = true; break 'g412; }
        }
r412 } {
            return Ok(rt::add(&rt::add(&v_dip, rt::k(K + 10 /*   */))?, &v_pot)?);
        }
        return Ok(rt::add(&rt::add(&v_pot, rt::k(K + 10 /*   */))?, &v_dip)?);
    }
    if { let mut r414 = false;
    'g414: for x415 in rt::iter(&v_named)? {
    let v_names = x415;
    if rt::is(&v_names, &rt::g(n::G__WET_DAL)) { r414 = true; break 'g414; }
    }
r414 } {
        return Ok(rt::k(K + 331).clone());
    }
    if { let mut r416 = false;
    'g416: for x417 in rt::iter(&v_named)? {
    let v_names = x417;
    if rt::is(&v_names, &rt::g(n::G__WET_SLAW)) { r416 = true; break 'g416; }
    }
r416 } {
        return Ok(rt::k(K + 332).clone());
    }
    v_pan_food = V::Bool({ let mut r418 = false;
    'g418: for x419 in rt::iter(&v_words)? {
    let v_word = x419;
    if rt::contains(rt::k(K + 333), &v_word)? { r418 = true; break 'g418; }
    }
r418 });
    v_thin = { let o425 = v_pan_food.clone(); if rt::truthy(&o425) { o425 } else { { let o422 = V::Bool({ let mut r423 = false;
    'g423: for x424 in rt::iter(&v_words)? {
    let v_word = x424;
    if rt::contains(rt::k(K + 335), &v_word)? { r423 = true; break 'g423; }
    }
r423 }); if rt::truthy(&o422) { o422 } else { V::Bool({ let mut r420 = false;
    'g420: for x421 in rt::iter(rt::k(K + 334))? {
    let v_phrase = x421;
    if rt::contains(&v_said, &v_phrase)? { r420 = true; break 'g420; }
    }
r420 }) } } } };
    if (!rt::truthy(&v_thin) && { let mut r426 = false;
    'g426: for x427 in rt::iter(rt::k(K + 336))? {
    let v_phrase = x427;
    if rt::contains(&v_said, &v_phrase)? { r426 = true; break 'g426; }
    }
r426 }) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::k(K + 337).clone());
}
static SIG__watery: rt::Sig = rt::Sig { name: "_watery", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Lumps depend on what they're in: mash, custard, porridge and sauce all lump differently.
pub fn _lumpy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l428: Vec<V> = Vec::new();
    for x429 in rt::iter(&{ let o430 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o430) { o430 } else { V::list(vec![]) } })? {
    let v_word = x429;
    l428.push(rt::lower(&rt::str(&v_word))?);
    }
l428 });
    if { let mut r431 = false;
    'g431: for x432 in rt::iter(&v_words)? {
    let v_word = x432;
    if (rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 248 /* mash */).clone()])?) || rt::contains(rt::k(K + 338), &v_word)?) { r431 = true; break 'g431; }
    }
r431 } {
        return Ok(rt::k(K + 339).clone());
    }
    if { let mut r433 = false;
    'g433: for x434 in rt::iter(&v_words)? {
    let v_word = x434;
    if rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 340 /* custard */).clone()])?) { r433 = true; break 'g433; }
    }
r433 } {
        return Ok(rt::k(K + 341).clone());
    }
    if { let mut r435 = false;
    'g435: for x436 in rt::iter(&v_words)? {
    let v_word = x436;
    if (rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 342 /* porridge */).clone()])?) || rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 343 /* oats */).clone()])?)) { r435 = true; break 'g435; }
    }
r435 } {
        return Ok(rt::k(K + 344).clone());
    }
    return Ok(rt::k(K + 345).clone());
}
static SIG__lumpy: rt::Sig = rt::Sig { name: "_lumpy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to store eggs, or how to test one: whichever the line asked about comes first.
pub fn _eggs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l437: Vec<V> = Vec::new();
    for x438 in rt::iter(&{ let o439 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o439) { o439 } else { V::list(vec![]) } })? {
    let v_word = x438;
    l437.push(rt::lower(&rt::str(&v_word))?);
    }
l437 });
    if ({ let mut r440 = false;
    'g440: for x441 in rt::iter(&v_words)? {
    let v_word = x441;
    if rt::contains(rt::k(K + 346), &v_word)? { r440 = true; break 'g440; }
    }
r440 } && !{ let mut r442 = false;
    'g442: for x443 in rt::iter(&v_words)? {
    let v_word = x443;
    if rt::contains(&rt::g(n::G__EGG_STORE), &v_word)? { r442 = true; break 'g442; }
    }
r442 }) {
        return Ok(rt::add(&rt::g(n::G__EGG_TEST_TEXT), &rt::strip(&rt::g(n::G__EGG_STORE_TEXT))?)?);
    }
    return Ok(rt::add(&rt::g(n::G__EGG_STORE_TEXT), &rt::strip(&rt::g(n::G__EGG_TEST_TEXT))?)?);
}
static SIG__eggs: rt::Sig = rt::Sig { name: "_eggs", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How to cook pasta, plus the clumping answer when that is what went wrong.
pub fn _pasta_cook(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = V::list({ let mut l444: Vec<V> = Vec::new();
    for x445 in rt::iter(&{ let o446 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o446) { o446 } else { V::list(vec![]) } })? {
    let v_word = x445;
    l444.push(rt::lower(&rt::str(&v_word))?);
    }
l444 });
    v_text = rt::k(K + 347).clone();
    if { let mut r447 = false;
    'g447: for x448 in rt::iter(&v_words)? {
    let v_word = x448;
    if rt::contains(&rt::g(n::G__CLUMP_WORDS), &v_word)? { r447 = true; break 'g447; }
    }
r447 } {
        let z449 = rt::k(K + 348).clone();
        rt::iadd(&mut v_text, &z449)?;
    }
    return Ok(v_text.clone());
}
static SIG__pasta_cook: rt::Sig = rt::Sig { name: "_pasta_cook", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The pan, the microwave and no oil are three ways to make the same bowl.
///
/// The card carries all three, so the one the line names goes first: "how do i make popcorn in
/// the microwave" wanting the pan method first reads as the wrong answer.
pub fn _popcorn_make(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_pan = V::Undef;
    let mut v_microwave = V::Undef;
    let mut v_dry = V::Undef;
    v_words = V::list({ let mut l450: Vec<V> = Vec::new();
    for x451 in rt::iter(&{ let o452 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o452) { o452 } else { V::list(vec![]) } })? {
    let v_word = x451;
    l450.push(rt::lower(&rt::str(&v_word))?);
    }
l450 });
    v_pan = rt::k(K + 349).clone();
    v_microwave = rt::k(K + 350).clone();
    v_dry = rt::k(K + 351).clone();
    if { let mut r453 = false;
    'g453: for x454 in rt::iter(&v_words)? {
    let v_word = x454;
    for x455 in rt::iter(rt::k(K + 352))? {
    let v_way = x455;
    if rt::truthy(&self::_same(&[v_word.clone(), v_way.clone()])?) { r453 = true; break 'g453; }
    }
    }
r453 } {
        return Ok(if (rt::contains(&v_words, rt::k(K + 353 /* hob */))? || rt::contains(&v_words, rt::k(K + 121 /* pan */))?) { rt::add(&rt::add(&v_microwave, rt::k(K + 10 /*   */))?, &v_pan)? } else { v_microwave.clone() });
    }
    if { let mut r456 = false;
    'g456: for x457 in rt::iter(&v_words)? {
    let v_word = x457;
    for x458 in rt::iter(rt::k(K + 354))? {
    let v_way = x458;
    if rt::truthy(&self::_same(&[v_word.clone(), v_way.clone()])?) { r456 = true; break 'g456; }
    }
    }
r456 } {
        return Ok(v_dry.clone());
    }
    return Ok(v_pan.clone());
}
static SIG__popcorn_make: rt::Sig = rt::Sig { name: "_popcorn_make", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Keeping popcorn is a cupboard question; chewy popcorn is a fault with this batch.
///
/// The card answers both, so the cause goes first when the line is about how the batch came
/// out: "my popcorn came out chewy" wants the reason, and "how long does popcorn keep" wants
/// the tin.
pub fn _popcorn_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l459: Vec<V> = Vec::new();
    for x460 in rt::iter(&{ let o461 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o461) { o461 } else { V::list(vec![]) } })? {
    let v_word = x460;
    l459.push(rt::lower(&rt::str(&v_word))?);
    }
l459 });
    if { let mut r462 = false;
    'g462: for x463 in rt::iter(&v_words)? {
    let v_word = x463;
    for x464 in rt::iter(rt::k(K + 355))? {
    let v_fault = x464;
    if rt::truthy(&self::_same(&[v_word.clone(), v_fault.clone()])?) { r462 = true; break 'g462; }
    }
    }
r462 } {
        return Ok(rt::k(K + 356).clone());
    }
    return Ok(rt::k(K + 357).clone());
}
static SIG__popcorn_keep: rt::Sig = rt::Sig { name: "_popcorn_keep", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _stewed_fruit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_why = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_name = V::Undef;
    let mut v_reason = V::Undef;
    let p465_0 = rt::k(K + 358 /* fruit */).clone();
    let p465_1 = rt::k(K + 359).clone();
    v_named = p465_0;
    v_why = p465_1;
    'l467: for x466 in rt::iter(&rt::g(n::G__STEWED_WHY))? {
        let w468 = x466;
        let u468 = rt::unpack(&w468, 3)?;
        v_forms = u468[0].clone();
        v_name = u468[1].clone();
        v_reason = u468[2].clone();
        if { let mut r469 = false;
        'g469: for x470 in rt::iter(&v_words)? {
        let v_word = x470;
        for x471 in rt::iter(&v_forms)? {
        let v_form = x471;
        if rt::truthy(&self::_same(&[v_word.clone(), v_form.clone()])?) { r469 = true; break 'g469; }
        }
        }
r469 } {
            let p472_0 = v_name.clone();
            let p472_1 = v_reason.clone();
            v_named = p472_0;
            v_why = p472_1;
            break 'l467;
        }
    }
    return Ok(rt::rem(rt::k(K + 360), &V::tuple(vec![v_named.clone(), v_why.clone()]))?);
}
static SIG__stewed_fruit: rt::Sig = rt::Sig { name: "_stewed_fruit", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Chewy food that is meat, squid or a batter each wants a different answer.
pub fn _tough(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_plural = V::Undef;
    v_words = V::list({ let mut l473: Vec<V> = Vec::new();
    for x474 in rt::iter(&{ let o475 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o475) { o475 } else { V::list(vec![]) } })? {
    let v_word = x474;
    l473.push(rt::lower(&rt::str(&v_word))?);
    }
l473 });
    if { let mut r476 = false;
    'g476: for x477 in rt::iter(&v_words)? {
    let v_word = x477;
    if rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 361 /* squid */).clone()])?) { r476 = true; break 'g476; }
    }
r476 } {
        return Ok(rt::k(K + 362).clone());
    }
    if ({ let mut r478 = false;
    'g478: for x479 in rt::iter(&v_words)? {
    let v_word = x479;
    for x480 in rt::iter(&rt::g(n::G__STEWED_FRUIT))? {
    let v_fruit = x480;
    if rt::truthy(&self::_same(&[v_word.clone(), v_fruit.clone()])?) { r478 = true; break 'g478; }
    }
    }
r478 } && { let mut r481 = false;
    'g481: for x482 in rt::iter(&v_words)? {
    let v_word = x482;
    for x483 in rt::iter(rt::k(K + 363))? {
    let v_way = x483;
    if rt::truthy(&self::_same(&[v_word.clone(), v_way.clone()])?) { r481 = true; break 'g481; }
    }
    }
r481 }) {
        return Ok(self::_stewed_fruit(&[v_words.clone()])?);
    }
    if ({ let mut r484 = false;
    'g484: for x485 in rt::iter(&v_words)? {
    let v_word = x485;
    for x486 in rt::iter(rt::k(K + 364))? {
    let v_pot = x486;
    if rt::truthy(&self::_same(&[v_word.clone(), v_pot.clone()])?) { r484 = true; break 'g484; }
    }
    }
r484 } && !{ let mut r487 = false;
    'g487: for x488 in rt::iter(&v_words)? {
    let v_word = x488;
    for x489 in rt::iter(&rt::g(n::G__STEWED_FRUIT))? {
    let v_fruit = x489;
    if rt::truthy(&self::_same(&[v_word.clone(), v_fruit.clone()])?) { r487 = true; break 'g487; }
    }
    }
r487 }) {
        return Ok(rt::k(K + 365).clone());
    }
    if { let mut r490 = false;
    'g490: for x491 in rt::iter(&v_words)? {
    let v_word = x491;
    for x492 in rt::iter(rt::k(K + 366))? {
    let v_meat = x492;
    if rt::truthy(&self::_same(&[v_word.clone(), v_meat.clone()])?) { r490 = true; break 'g490; }
    }
    }
r490 } {
        if rt::truthy(&self::_asks_why(&[v_words.clone()])?) {
            return Ok(rt::k(K + 367).clone());
        }
        return Ok(rt::k(K + 368).clone());
    }
    if { let mut r493 = false;
    'g493: for x494 in rt::iter(&v_words)? {
    let v_word = x494;
    for x495 in rt::iter(rt::k(K + 369))? {
    let v_starch = x495;
    if rt::truthy(&self::_same(&[v_word.clone(), v_starch.clone()])?) { r493 = true; break 'g493; }
    }
    }
r493 } {
        return Ok(rt::k(K + 370).clone());
    }
    if { let mut r496 = false;
    'g496: for x497 in rt::iter(&v_words)? {
    let v_word = x497;
    for x498 in rt::iter(rt::k(K + 371))? {
    let v_bake = x498;
    if rt::truthy(&self::_same(&[v_word.clone(), v_bake.clone()])?) { r496 = true; break 'g496; }
    }
    }
r496 } {
        let w499 = self::_the_bake_named(&[v_words.clone()])?;
        let u499 = rt::unpack(&w499, 2)?;
        v_thing = u499[0].clone();
        v_plural = u499[1].clone();
        return Ok(rt::add(&if rt::truthy(&v_thing) { rt::add(&rt::add(rt::k(K + 372 /* Tough  */), &v_thing)?, &if rt::truthy(&v_plural) { rt::k(K + 207 /*  are */).clone() } else { rt::k(K + 208 /*  is */).clone() })? } else { rt::k(K + 373 /* A tough bake is */).clone() }, rt::k(K + 374))?);
    }
    if { let mut r500 = false;
    'g500: for x501 in rt::iter(&v_words)? {
    let v_word = x501;
    for x502 in rt::iter(rt::k(K + 375))? {
    let v_pastry = x502;
    if rt::truthy(&self::_same(&[v_word.clone(), v_pastry.clone()])?) { r500 = true; break 'g500; }
    }
    }
r500 } {
        return Ok(rt::k(K + 376).clone());
    }
    if { let mut r503 = false;
    'g503: for x504 in rt::iter(&v_words)? {
    let v_word = x504;
    for x505 in rt::iter(rt::k(K + 377))? {
    let v_bread = x505;
    if rt::truthy(&self::_same(&[v_word.clone(), v_bread.clone()])?) { r503 = true; break 'g503; }
    }
    }
r503 } {
        return Ok(rt::k(K + 378).clone());
    }
    if { let mut r506 = false;
    'g506: for x507 in rt::iter(&v_words)? {
    let v_word = x507;
    for x508 in rt::iter(rt::k(K + 379))? {
    let v_egg = x508;
    if rt::truthy(&self::_same(&[v_word.clone(), v_egg.clone()])?) { r506 = true; break 'g506; }
    }
    }
r506 } {
        return Ok(rt::k(K + 380).clone());
    }
    return Ok(rt::k(K + 381).clone());
}
static SIG__tough: rt::Sig = rt::Sig { name: "_tough", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A cake that is salty cannot be bulked out with potatoes, so baking has its own answer.
pub fn _salty(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l509: Vec<V> = Vec::new();
    for x510 in rt::iter(&{ let o511 = rt::get(&{ let o513 = v_understood.clone(); if rt::truthy(&o513) { o513 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o511) { o511 } else { V::list(vec![]) } })? {
    let v_word = x510;
    l509.push(rt::lower(&rt::str(&v_word))?);
    }
l509 });
    if { let mut r514 = false;
    'g514: for x515 in rt::iter(&v_words)? {
    let v_word = x515;
    for x516 in rt::iter(&rt::g(n::G__BAKE))? {
    let v_bake = x516;
    if rt::truthy(&self::_same(&[v_word.clone(), v_bake.clone()])?) { r514 = true; break 'g514; }
    }
    }
r514 } {
        return Ok(rt::k(K + 382).clone());
    }
    return Ok(rt::k(K + 383).clone());
}
static SIG__salty: rt::Sig = rt::Sig { name: "_salty", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Scrambled eggs that went watery and scrambled eggs that went rubbery are two faults.
///
/// "How do I make scrambled eggs" is neither: with no fault word in the line it is the method.
pub fn _scramble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_asks_how = V::Undef;
    v_words = V::list({ let mut l517: Vec<V> = Vec::new();
    for x518 in rt::iter(&{ let o519 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o519) { o519 } else { V::list(vec![]) } })? {
    let v_word = x518;
    l517.push(rt::lower(&rt::str(&v_word))?);
    }
l517 });
    v_asks_how = V::Bool((rt::eq_str(&rt::get(&v_understood, rt::k(K + 386 /* kind */))?, "question") || { let mut r522 = false;
    'g522: for x523 in rt::iter(&v_words)? {
    let v_word = x523;
    if rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 384 /* how */).clone()])?) { r522 = true; break 'g522; }
    }
r522 }));
    if (rt::truthy(&v_asks_how) && !{ let mut r524 = false;
    'g524: for x525 in rt::iter(&v_words)? {
    let v_word = x525;
    for x526 in rt::iter(rt::k(K + 387))? {
    let v_fault = x526;
    if rt::truthy(&self::_same(&[v_word.clone(), v_fault.clone()])?) { r524 = true; break 'g524; }
    }
    }
r524 }) {
        return Ok(rt::k(K + 388).clone());
    }
    if { let mut r527 = false;
    'g527: for x528 in rt::iter(&v_words)? {
    let v_word = x528;
    for x529 in rt::iter(rt::k(K + 389))? {
    let v_wet = x529;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wet.clone()])?) { r527 = true; break 'g527; }
    }
    }
r527 } {
        return Ok(rt::k(K + 390).clone());
    }
    return Ok(rt::k(K + 391).clone());
}
static SIG__scramble: rt::Sig = rt::Sig { name: "_scramble", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A fault in an egg dish, answered by the dish: the pan, the oven or the jug.
///
/// "My omelette fell apart" is not overcooking at all, so the fold has its own answer, and a
/// curdled sauce is a temperature problem while a rubbery quiche is simply a minute too long.
pub fn _egg_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_fault = V::Undef;
    v_words = V::list({ let mut l530: Vec<V> = Vec::new();
    for x531 in rt::iter(&{ let o532 = rt::get(&{ let o534 = v_understood.clone(); if rt::truthy(&o534) { o534 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o532) { o532 } else { V::list(vec![]) } })? {
    let v_word = x531;
    l530.push(rt::lower(&rt::str(&v_word))?);
    }
l530 });
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    v_named = { static SIG: rt::Sig = rt::Sig { name: "named", params: &["names"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    return Ok(V::Bool({ let mut r535 = false;
    'g535: for x536 in rt::iter(&v_names)? {
    let v_name = x536;
    if rt::contains(&v_said, &v_name)? { r535 = true; break 'g535; }
    }
r535 }));
}) };
    v_fault = { static SIG: rt::Sig = rt::Sig { name: "fault", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    return Ok(V::Bool(({ let mut r539 = false;
    'g539: for x540 in rt::iter(&v_words)? {
    let v_word = x540;
    for x541 in rt::iter(&v_names)? {
    let v_name = x541;
    if rt::truthy(&self::_same(&[v_word.clone(), v_name.clone()])?) { r539 = true; break 'g539; }
    }
    }
r539 } || { let mut r542 = false;
    'g542: for x543 in rt::iter(&v_names)? {
    let v_name = x543;
    if rt::contains(&v_said, &v_name)? { r542 = true; break 'g542; }
    }
r542 })));
}) };
    if (rt::truthy(&rt::call(&v_named.clone(), &[rt::g(n::G__EGG_SAUCE)], &[])?) && rt::truthy(&rt::call(&v_fault.clone(), &[rt::k(K + 392 /* grainy */).clone(), rt::k(K + 393 /* gritty */).clone(), rt::k(K + 394 /* split */).clone(), rt::k(K + 395 /* splits */).clone(), rt::k(K + 396 /* curdled */).clone(), rt::k(K + 397 /* curdles */).clone(), rt::k(K + 398 /* lumpy */).clone(), rt::k(K + 399 /* scrambled */).clone()], &[])?)) {
        return Ok(rt::k(K + 400).clone());
    }
    if rt::truthy(&rt::call(&v_named.clone(), &[rt::g(n::G__EGG_SAUCE)], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::call(&v_named.clone(), &[rt::g(n::G__EGG_QUICHE)], &[])?) {
        if rt::truthy(&rt::call(&v_fault.clone(), &[rt::k(K + 401 /* rubbery */).clone(), rt::k(K + 402 /* rubber */).clone(), rt::k(K + 403 /* tough */).clone(), rt::k(K + 404 /* dense */).clone(), rt::k(K + 405 /* overcooked */).clone(), rt::k(K + 406 /* over cooked */).clone()], &[])?) {
            return Ok(rt::k(K + 407).clone());
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::call(&v_named.clone(), &[rt::g(n::G__EGG_FRIED)], &[])?) {
        return Ok(rt::k(K + 408).clone());
    }
    if (rt::truthy(&rt::call(&v_named.clone(), &[rt::g(n::G__EGG_FRITTATA)], &[])?) || rt::truthy(&rt::call(&v_named.clone(), &[rt::g(n::G__EGG_PAN)], &[])?)) {
        if rt::truthy(&rt::call(&v_fault.clone(), &[rt::k(K + 409 /* fell apart */).clone(), rt::k(K + 410 /* falls apart */).clone(), rt::k(K + 411 /* falling apart */).clone(), rt::k(K + 412 /* wouldnt fold */).clone(), rt::k(K + 413 /* wont fold */).clone(), rt::k(K + 414 /* broke */).clone(), rt::k(K + 415 /* tears */).clone(), rt::k(K + 416 /* tore */).clone()], &[])?) {
            return Ok(rt::k(K + 417).clone());
        }
        if rt::truthy(&rt::call(&v_fault.clone(), &[rt::k(K + 418 /* soggy */).clone(), rt::k(K + 419 /* watery */).clone(), rt::k(K + 420 /* wet */).clone()], &[])?) {
            return Ok(rt::k(K + 421).clone());
        }
        if rt::truthy(&rt::call(&v_fault.clone(), &[rt::k(K + 401 /* rubbery */).clone(), rt::k(K + 402 /* rubber */).clone(), rt::k(K + 403 /* tough */).clone(), rt::k(K + 422 /* leathery */).clone(), rt::k(K + 405 /* overcooked */).clone(), rt::k(K + 406 /* over cooked */).clone(), rt::k(K + 423 /* chewy */).clone()], &[])?) {
            return Ok(rt::k(K + 424).clone());
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__egg_fault: rt::Sig = rt::Sig { name: "_egg_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Cookies that spread too far, and the opposite fault, cookies that never spread at all.
pub fn _cookies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l544: Vec<V> = Vec::new();
    for x545 in rt::iter(&{ let o546 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o546) { o546 } else { V::list(vec![]) } })? {
    let v_word = x545;
    l544.push(rt::lower(&rt::str(&v_word))?);
    }
l544 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    if { let mut r547 = false;
    'g547: for x548 in rt::iter(rt::k(K + 425))? {
    let v_phrase = x548;
    if rt::contains(&v_said, &v_phrase)? { r547 = true; break 'g547; }
    }
r547 } {
        return Ok(rt::k(K + 426).clone());
    }
    return Ok(rt::k(K + 427).clone());
}
static SIG__cookies: rt::Sig = rt::Sig { name: "_cookies", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Melting chocolate in the first place, and rescuing a bowl that has seized.
pub fn _chocolate(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_told_apart = V::Undef;
    v_words = V::list({ let mut l549: Vec<V> = Vec::new();
    for x550 in rt::iter(&{ let o551 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o551) { o551 } else { V::list(vec![]) } })? {
    let v_word = x550;
    l549.push(rt::lower(&rt::str(&v_word))?);
    }
l549 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    v_told_apart = rt::split(&rt::b(B::re_sub, &[rt::k(K + 428 /* \\bwhite\\s+(?=chocolate\\b) */).clone(), rt::k(K + 1 /*  */).clone(), v_said.clone()], &[])?)?;
    if { let mut r552 = false;
    'g552: for x553 in rt::iter(&v_told_apart)? {
    let v_word = x553;
    for x554 in rt::iter(rt::k(K + 429))? {
    let v_fault = x554;
    if rt::truthy(&self::_same(&[v_word.clone(), v_fault.clone()])?) { r552 = true; break 'g552; }
    }
    }
r552 } {
        return Ok(rt::k(K + 430).clone());
    }
    if { let mut r555 = false;
    'g555: for x556 in rt::iter(rt::k(K + 431))? {
    let v_phrase = x556;
    if rt::contains(&v_said, &v_phrase)? { r555 = true; break 'g555; }
    }
r555 } {
        return Ok(rt::k(K + 432).clone());
    }
    if { let mut r557 = false;
    'g557: for x558 in rt::iter(rt::k(K + 433))? {
    let v_phrase = x558;
    if rt::contains(&v_said, &v_phrase)? { r557 = true; break 'g557; }
    }
r557 } {
        if rt::contains(&v_words, rt::k(K + 434 /* white */))? {
            return Ok(rt::k(K + 435).clone());
        }
        return Ok(rt::k(K + 436).clone());
    }
    if { let mut r559 = false;
    'g559: for x560 in rt::iter(&v_words)? {
    let v_word = x560;
    if rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 437 /* temper */).clone()])?) { r559 = true; break 'g559; }
    }
r559 } {
        return Ok(rt::k(K + 438).clone());
    }
    if ({ let mut r561 = false;
    'g561: for x562 in rt::iter(&v_words)? {
    let v_word = x562;
    for x563 in rt::iter(rt::k(K + 439))? {
    let v_want = x563;
    if rt::truthy(&self::_same(&[v_word.clone(), v_want.clone()])?) { r561 = true; break 'g561; }
    }
    }
r561 } && !{ let mut r564 = false;
    'g564: for x565 in rt::iter(&v_words)? {
    let v_word = x565;
    for x566 in rt::iter(rt::k(K + 440))? {
    let v_want = x566;
    if rt::truthy(&self::_same(&[v_word.clone(), v_want.clone()])?) { r564 = true; break 'g564; }
    }
    }
r564 }) {
        return Ok(rt::k(K + 441).clone());
    }
    if { let mut r567 = false;
    'g567: for x568 in rt::iter(&v_words)? {
    let v_word = x568;
    for x569 in rt::iter(rt::k(K + 442))? {
    let v_fault = x569;
    if rt::truthy(&self::_same(&[v_word.clone(), v_fault.clone()])?) { r567 = true; break 'g567; }
    }
    }
r567 } {
        return Ok(rt::k(K + 443).clone());
    }
    return Ok(rt::k(K + 444).clone());
}
static SIG__chocolate: rt::Sig = rt::Sig { name: "_chocolate", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Sugar that has set with crystals in it: a fudge, a toffee, a caramel or an icing.
///
/// The cause is the same in every one - sugar stirred once it is boiling, or a single crystal
/// from the side of the pan getting back in - but the rescue is not, so it goes by the sweet in
/// the line: an icing is sifted and beaten, a fudge is warmed with milk and beaten, and a caramel
/// is melted back with a spoonful of water.
pub fn _grainy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_has = V::Undef;
    v_words = V::list({ let mut l570: Vec<V> = Vec::new();
    for x571 in rt::iter(&{ let o572 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o572) { o572 } else { V::list(vec![]) } })? {
    let v_word = x571;
    l570.push(rt::lower(&rt::str(&v_word))?);
    }
l570 });
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    return Ok(V::Bool({ let mut r573 = false;
    'g573: for x574 in rt::iter(&v_words)? {
    let v_word = x574;
    for x575 in rt::iter(&v_names)? {
    let v_name = x575;
    if rt::truthy(&self::_same(&[v_word.clone(), v_name.clone()])?) { r573 = true; break 'g573; }
    }
    }
r573 }));
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 445 /* icing */).clone(), rt::k(K + 446 /* frosting */).clone(), rt::k(K + 447 /* buttercream */).clone(), rt::k(K + 448 /* glaze */).clone(), rt::k(K + 449 /* fondant */).clone(), rt::k(K + 450 /* drizzle */).clone()], &[])?) {
        return Ok(rt::k(K + 451).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 452 /* fudge */).clone(), rt::k(K + 453 /* tablet */).clone(), rt::k(K + 454 /* praline */).clone(), rt::k(K + 455 /* brittle */).clone(), rt::k(K + 456 /* candy */).clone()], &[])?) {
        return Ok(rt::k(K + 457).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 340 /* custard */).clone(), rt::k(K + 458 /* creme */).clone(), rt::k(K + 459 /* anglaise */).clone()], &[])?) {
        return Ok(rt::k(K + 460).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 461 /* toffee */).clone(), rt::k(K + 462 /* caramel */).clone()], &[])?) {
        return Ok(rt::k(K + 463).clone());
    }
    return Ok(rt::k(K + 464).clone());
}
static SIG__grainy: rt::Sig = rt::Sig { name: "_grainy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Sugar as a thing you work with: dissolving it, boiling it to caramel, keeping it clear.
///
/// Three questions arrive with the same words. A syrup that will not go clear wants warm water
/// and a stir; sugar that has gone grainy wants the crystals melted back and the pan side wiped;
/// and "how do i make caramel" is not a fault at all but the cooking itself. The diet answer used
/// to take all three, because "how do i" plus "sugar" was enough for it.
pub fn _sugar_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_has = V::Undef;
    v_words = V::list({ let mut l576: Vec<V> = Vec::new();
    for x577 in rt::iter(&{ let o578 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o578) { o578 } else { V::list(vec![]) } })? {
    let v_word = x577;
    l576.push(rt::lower(&rt::str(&v_word))?);
    }
l576 });
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    return Ok(V::Bool({ let mut r579 = false;
    'g579: for x580 in rt::iter(&v_words)? {
    let v_word = x580;
    for x581 in rt::iter(&v_names)? {
    let v_name = x581;
    if rt::truthy(&self::_same(&[v_word.clone(), v_name.clone()])?) { r579 = true; break 'g579; }
    }
    }
r579 }));
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 465 /* bitter */).clone(), rt::k(K + 466 /* burnt */).clone(), rt::k(K + 467 /* burned */).clone(), rt::k(K + 468 /* burning */).clone(), rt::k(K + 469 /* smoky */).clone(), rt::k(K + 470 /* smells */).clone()], &[])?) {
        if rt::truthy(&self::_burnt_on_the_pan(&[rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?])?) {
            return Ok(rt::k(K + 1 /*  */).clone());
        }
        return Ok(rt::k(K + 471).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 472 /* hard */).clone(), rt::k(K + 473 /* hardened */).clone(), rt::k(K + 474 /* hardens */).clone(), rt::k(K + 475 /* block */).clone(), rt::k(K + 476 /* solid */).clone(), rt::k(K + 477 /* lumps */).clone(), rt::k(K + 398 /* lumpy */).clone(), rt::k(K + 478 /* stuck */).clone(), rt::k(K + 479 /* soften */).clone(), rt::k(K + 480 /* softens */).clone(), rt::k(K + 481 /* softening */).clone()], &[])?) {
        return Ok(rt::k(K + 482).clone());
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &{ let mut i582: Vec<V> = Vec::new();
i582.extend(rt::collect(&rt::g(n::G__SUGAR_TROUBLE))?); i582 }, &[])?) && !rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 483 /* dissolve */).clone(), rt::k(K + 484 /* dissolves */).clone(), rt::k(K + 485 /* dissolving */).clone(), rt::k(K + 486 /* dissolved */).clone(), rt::k(K + 487 /* melt */).clone(), rt::k(K + 488 /* melts */).clone(), rt::k(K + 489 /* melting */).clone(), rt::k(K + 490 /* melted */).clone()], &[])?)) {
        return Ok(rt::k(K + 491).clone());
    }
    if (rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 492 /* syrup */).clone(), rt::k(K + 493 /* coffee */).clone(), rt::k(K + 494 /* cocktail */).clone(), rt::k(K + 495 /* cocktails */).clone(), rt::k(K + 496 /* tea */).clone(), rt::k(K + 483 /* dissolve */).clone(), rt::k(K + 484 /* dissolves */).clone(), rt::k(K + 485 /* dissolving */).clone(), rt::k(K + 486 /* dissolved */).clone(), rt::k(K + 487 /* melt */).clone(), rt::k(K + 488 /* melts */).clone(), rt::k(K + 489 /* melting */).clone(), rt::k(K + 490 /* melted */).clone()], &[])?) || !rt::truthy(&rt::call(&v_has.clone(), &{ let mut i583: Vec<V> = Vec::new();
i583.extend(rt::collect(&rt::g(n::G__SUGAR_MAKING))?); i583 }, &[])?)) {
        return Ok(rt::k(K + 497).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 461 /* toffee */).clone(), rt::k(K + 498 /* toffees */).clone(), rt::k(K + 452 /* fudge */).clone(), rt::k(K + 454 /* praline */).clone(), rt::k(K + 455 /* brittle */).clone(), rt::k(K + 456 /* candy */).clone()], &[])?) {
        return Ok(rt::k(K + 499).clone());
    }
    return Ok(rt::k(K + 500).clone());
}
static SIG__sugar_work: rt::Sig = rt::Sig { name: "_sugar_work", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Making soup, or making a soup that is already made taste of something.
pub fn _soup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l584: Vec<V> = Vec::new();
    for x585 in rt::iter(&{ let o586 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o586) { o586 } else { V::list(vec![]) } })? {
    let v_word = x585;
    l584.push(rt::lower(&rt::str(&v_word))?);
    }
l584 });
    if { let mut r587 = false;
    'g587: for x588 in rt::iter(&v_words)? {
    let v_word = x588;
    for x589 in rt::iter(rt::k(K + 501))? {
    let v_want = x589;
    if rt::truthy(&self::_same(&[v_word.clone(), v_want.clone()])?) { r587 = true; break 'g587; }
    }
    }
r587 } {
        return Ok(rt::k(K + 502).clone());
    }
    return Ok(rt::k(K + 503).clone());
}
static SIG__soup: rt::Sig = rt::Sig { name: "_soup", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A bake that stayed flat: pancakes, Yorkshire pudding, scones and muffins fail differently.
pub fn _flat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_has = V::Undef;
    v_words = V::list({ let mut l590: Vec<V> = Vec::new();
    for x591 in rt::iter(&{ let o592 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o592) { o592 } else { V::list(vec![]) } })? {
    let v_word = x591;
    l590.push(rt::lower(&rt::str(&v_word))?);
    }
l590 });
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_wanted = a[0].clone();
    return Ok(V::Bool({ let mut r593 = false;
    'g593: for x594 in rt::iter(&v_words)? {
    let v_word = x594;
    for x595 in rt::iter(&v_wanted)? {
    let v_want = x595;
    if rt::truthy(&self::_same(&[v_word.clone(), v_want.clone()])?) { r593 = true; break 'g593; }
    }
    }
r593 }));
}) };
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 280 /* pancake */).clone(), rt::k(K + 281 /* pancakes */).clone(), rt::k(K + 504 /* batter */).clone(), rt::k(K + 505 /* crepe */).clone(), rt::k(K + 506 /* crepes */).clone()], &[])?) {
        return Ok(rt::k(K + 507).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 508 /* yorkshire */).clone(), rt::k(K + 509 /* puddings */).clone()], &[])?) {
        return Ok(rt::k(K + 510).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 511 /* scon */).clone(), rt::k(K + 261 /* scones */).clone()], &[])?) {
        return Ok(rt::k(K + 512).clone());
    }
    return Ok(rt::k(K + 513).clone());
}
static SIG__flat: rt::Sig = rt::Sig { name: "_flat", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is "can I cook it from frozen", which is not a question about thaw times.
///
/// The meat is often named in the turn before ("i forgot to defrost the mince") rather than in
/// this line, so the freezer words are a key part of the entry and the reply names the cuts that
/// are safe and the ones that are not.
pub fn _frozen_from_the_bag(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o596 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o596) { o596 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if { let mut r597 = false;
    'g597: for x598 in rt::iter(rt::k(K + 514))? {
    let v_word = x598;
    if rt::contains(&v_text, &v_word)? { r597 = true; break 'g597; }
    }
r597 } {
        return Ok(V::Bool(false));
    }
    if !{ let mut r599 = false;
    'g599: for x600 in rt::iter(&rt::g(n::G__FROM_FROZEN))? {
    let v_word = x600;
    if rt::contains(&v_text, &v_word)? { r599 = true; break 'g599; }
    }
r599 } {
        return Ok(V::Bool(false));
    }
    if { let mut r601 = false;
    'g601: for x602 in rt::iter(&rt::g(n::G__FROZEN_WHAT))? {
    let v_word = x602;
    if rt::contains(&v_text, &v_word)? { r601 = true; break 'g601; }
    }
r601 } {
        return Ok(V::Bool(false));
    }
    if { let mut r603 = false;
    'g603: for x604 in rt::iter(&rt::g(n::G__FROZEN_TIME))? {
    let v_word = x604;
    if rt::contains(&v_text, &v_word)? { r603 = true; break 'g603; }
    }
r603 } {
        return Ok(V::Bool(false));
    }
    if { let mut r605 = false;
    'g605: for x606 in rt::iter(&rt::g(n::G__FROZEN_ASK))? {
    let v_word = x606;
    if rt::contains(&v_text, &v_word)? { r605 = true; break 'g605; }
    }
r605 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r607 = false;
    'g607: for x608 in rt::iter(rt::k(K + 515))? {
    let v_word = x608;
    if rt::contains(&v_text, &v_word)? { r607 = true; break 'g607; }
    }
r607 }));
}
static SIG__frozen_from_the_bag: rt::Sig = rt::Sig { name: "_frozen_from_the_bag", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _frozen_cook_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_lean = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_led = V::Undef;
    let mut v_said = V::Undef;
    let mut v_one = V::Undef;
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o609 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o609) { o609 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_words = rt::split(&v_text)?;
    if !{ let mut r610 = false;
    'g610: for x611 in rt::iter(&rt::g(n::G__FROZEN_CUT_WORDS))? {
    let v_cut = x611;
    if rt::contains(&v_words, &v_cut)? { r610 = true; break 'g610; }
    }
r610 } {
        v_lean = rt::get(&v_understood, rt::k(K + 516 /* leans_on */))?;
        if rt::isa(&v_lean, &[B::dict]) {
            v_subject = rt::split(&rt::lower(&rt::str(&{ let o612 = rt::get(&v_lean, rt::k(K + 517 /* subject */))?; if rt::truthy(&o612) { o612 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
            v_words = rt::add(&v_words, &V::list({ let mut l613: Vec<V> = Vec::new();
            for x614 in rt::iter(&v_subject)? {
            let v_word = x614;
            if !rt::contains(&rt::g(n::G__FROZEN_CUT_WORDS), &v_word)? { continue; }
            l613.push(v_word.clone());
            }
l613 }))?;
        }
    }
    if { let mut r615 = false;
    'g615: for x616 in rt::iter(&rt::index(&rt::g(n::G__FROZEN_CUTS), &V::Int(0))?)? {
    let v_cut = x616;
    if rt::contains(&v_words, &v_cut)? { r615 = true; break 'g615; }
    }
r615 } {
        v_led = rt::k(K + 518).clone();
    } else {
        let w620 = 'n617: {         for x618 in rt::iter(&rt::g(n::G__FROZEN_WHOLE))? {
        let u619 = rt::unpack(&x618, 3)?;
        let v_word = u619[0].clone();
        let v_said = u619[1].clone();
        let v_one = u619[2].clone();
        if !rt::contains(&v_words, &v_word)? { continue; }
        break 'n617 V::tuple(vec![v_said.clone(), v_one.clone()]);
        }
rt::k(K + 193).clone() };
        let u620 = rt::unpack(&w620, 2)?;
        v_said = u620[0].clone();
        v_one = u620[1].clone();
        if rt::truthy(&v_said) {
            v_led = rt::method(&if rt::truthy(&v_one) { rt::g(n::G__FROZEN_ONE) } else { rt::g(n::G__FROZEN_MANY) }, "format", &[v_said.clone()], &[])?;
        } else {
            v_led = rt::k(K + 519).clone();
        }
    }
    return Ok(rt::add(&v_led, rt::k(K + 520))?);
}
static SIG__frozen_cook_reply: rt::Sig = rt::Sig { name: "_frozen_cook_reply", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A whole bird or a big joint needs a day or two; mince and sausages need overnight.
pub fn _meat_defrost(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_small = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_said = V::Undef;
    let mut v_time = V::Undef;
    let mut v_hours = V::Undef;
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o621 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o621) { o621 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if ({ let mut r622 = false;
    'g622: for x623 in rt::iter(&rt::g(n::G__FROZEN_WHAT))? {
    let v_word = x623;
    if rt::contains(&v_text, &v_word)? { r622 = true; break 'g622; }
    }
r622 } && { let mut r624 = false;
    'g624: for x625 in rt::iter(rt::k(K + 521))? {
    let v_word = x625;
    if rt::contains(&v_text, &v_word)? { r624 = true; break 'g624; }
    }
r624 }) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_frozen_from_the_bag(&[v_understood.clone()])?) {
        return Ok(self::_frozen_cook_reply(&[v_understood.clone()])?);
    }
    v_small = rt::k(K + 522).clone();
    if (!{ let mut r626 = false;
    'g626: for x627 in rt::iter(&v_small)? {
    let v_word = x627;
    if rt::contains(&v_text, &v_word)? { r626 = true; break 'g626; }
    }
r626 } && (rt::contains(&v_text, rt::k(K + 282 /* turkey */))? || rt::contains(&v_text, rt::k(K + 523 /* bird */))?)) {
        let w629 = { let o628 = self::_bird_weight(&[v_understood.clone()])?; if rt::truthy(&o628) { o628 } else { rt::k(K + 524).clone() } };
        let u629 = rt::unpack(&w629, 2)?;
        v_kilos = u629[0].clone();
        v_said = u629[1].clone();
        v_time = if rt::truthy(&v_kilos) { { let mut s630 = String::new(); rt::push_str(&mut s630, &self::_hours_words(&[rt::div(&rt::mul(&V::Int(24), &v_kilos)?, &V::Int(2))?])?); V::from(s630) } } else { rt::k(K + 137 /* two and a half days */).clone() };
        return Ok({ let mut s631 = String::new(); s631.push_str("A turkey wants "); rt::push_str(&mut s631, &v_time); s631.push_str(" in the fridge. That is 24 hours for every 2kg: leave it in its wrapper in a tray on the bottom shelf and never on the worktop, and once it is thawed cook it within 2 days. A crown thaws in 24 hours."); V::from(s631) });
    }
    if (!{ let mut r632 = false;
    'g632: for x633 in rt::iter(&v_small)? {
    let v_word = x633;
    if rt::contains(&v_text, &v_word)? { r632 = true; break 'g632; }
    }
r632 } && rt::contains(&v_text, rt::k(K + 287 /* joint */))?) {
        let w635 = { let o634 = self::_bird_weight(&[v_understood.clone()])?; if rt::truthy(&o634) { o634 } else { rt::k(K + 524).clone() } };
        let u635 = rt::unpack(&w635, 2)?;
        v_kilos = u635[0].clone();
        v_said = u635[1].clone();
        v_hours = if rt::truthy(&v_kilos) { { let mut s636 = String::new(); s636.push_str("about "); rt::push_str(&mut s636, &self::_hours_words(&[rt::div(&rt::mul(&V::Int(24), &v_kilos)?, &V::Int(2))?])?); V::from(s636) } } else { rt::k(K + 525 /* a day for every 2kg */).clone() };
        return Ok({ let mut s637 = String::new(); s637.push_str("Give it "); rt::push_str(&mut s637, &v_hours); s637.push_str(" in the fridge. A "); rt::push_str(&mut s637, &{ let o638 = v_said.clone(); if rt::truthy(&o638) { o638 } else { rt::k(K + 526 /* 2kg */).clone() } }); s637.push_str(" one goes in the night before: leave it in its wrapper in a tray on the bottom shelf, never on the worktop, and cook it within 2 days of thawing. A rolled or boned one is quicker than one on the bone."); V::from(s637) });
    }
    if !{ let mut r639 = false;
    'g639: for x640 in rt::iter(&v_small)? {
    let v_word = x640;
    if rt::contains(&v_text, &v_word)? { r639 = true; break 'g639; }
    }
r639 } {
        return Ok(rt::k(K + 527).clone());
    }
    return Ok(rt::k(K + 528).clone());
}
static SIG__meat_defrost: rt::Sig = rt::Sig { name: "_meat_defrost", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A turkey crown and a whole bird take different times, so they get different numbers.
///
/// The weight in the line is the weight the timetable is worked out on: "how long do you cook
/// a 4kg turkey" was given the example's figure - "a 5kg bird takes about 3 hours 10" - for a
/// bird two pounds lighter, and the two numbers in one answer did not agree.
pub fn _turkey(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_weight_said = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list({ let mut l641: Vec<V> = Vec::new();
    for x642 in rt::iter(&{ let o643 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o643) { o643 } else { V::list(vec![]) } })? {
    let v_word = x642;
    l641.push(rt::lower(&rt::str(&v_word))?);
    }
l641 }), &V::list(vec![rt::lower(&rt::str(&{ let o644 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o644) { o644 } else { rt::k(K + 1 /*  */).clone() } }))?]))?], &[])?;
    if !rt::contains(&v_said, rt::k(K + 529 /* crown */))? {
        let w646 = { let o645 = self::_bird_weight(&[v_understood.clone()])?; if rt::truthy(&o645) { o645 } else { rt::k(K + 530).clone() } };
        let u646 = rt::unpack(&w646, 2)?;
        v_kilos = u646[0].clone();
        v_weight_said = u646[1].clone();
        return Ok({ let mut s647 = String::new(); s647.push_str("A whole turkey roasts at 180C (160C fan) for 20 minutes per kg plus 70 minutes: a "); rt::push_str(&mut s647, &v_weight_said); s647.push_str(" bird takes about "); rt::push_str(&mut s647, &self::_in_words(&[rt::add(&rt::mul(&V::Int(20), &v_kilos)?, &V::Int(70))?])?); s647.push_str(". Cook the stuffing in a separate tray, because a stuffed bird needs longer and the middle of the stuffing is the last thing to get hot. Check the thigh at the deepest point, not the breast, for 74C, and rest it 30 to 45 minutes under foil before carving."); V::from(s647) });
    }
    return Ok(rt::k(K + 531).clone());
}
static SIG__turkey: rt::Sig = rt::Sig { name: "_turkey", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The time for the weight the line names, or the worked example when it names none.
///
/// People nearly always say the size - "how long do i cook a 3kg turkey breast" - so the
/// timetable is worked out on their own weight rather than the example's.
pub fn _cut_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_per_kilo = a[1].clone();
    let mut v_extra = a[2].clone();
    let mut v_example = a[3].clone();
    let mut v_weight = V::Undef;
    let mut v_kilos = V::Undef;
    let mut v_said = V::Undef;
    v_weight = self::_bird_weight(&[v_understood.clone()])?;
    if !rt::truthy(&v_weight) {
        return Ok(v_example.clone());
    }
    let w648 = v_weight.clone();
    let u648 = rt::unpack(&w648, 2)?;
    v_kilos = u648[0].clone();
    v_said = u648[1].clone();
    return Ok(rt::rem(rt::k(K + 532 /* so a %s one is about %s. */), &V::tuple(vec![v_said.clone(), self::_in_words(&[rt::add(&rt::mul(&v_kilos, &v_per_kilo)?, &v_extra)?])?]))?);
}
static SIG__cut_time: rt::Sig = rt::Sig { name: "_cut_time", params: &["understood", "per_kilo", "extra", "example"], positional: 4, vararg: false, kwarg: false };

/// A turkey cut is not a whole bird: a breast is minutes, not the three hours a bird takes.
pub fn _turkey_cut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_has = V::Undef;
    let mut v_done = V::Undef;
    let mut v_dark = V::Undef;
    let mut v_boneless = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list({ let mut l649: Vec<V> = Vec::new();
    for x650 in rt::iter(&{ let o651 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o651) { o651 } else { V::list(vec![]) } })? {
    let v_word = x650;
    l649.push(rt::lower(&rt::str(&v_word))?);
    }
l649 }), &V::list(vec![rt::lower(&rt::str(&{ let o652 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o652) { o652 } else { rt::k(K + 1 /*  */).clone() } }))?]))?], &[])?;
    v_has = { static SIG: rt::Sig = rt::Sig { name: "has", params: &[], positional: 0, vararg: true, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool({ let mut r653 = false;
    'g653: for x654 in rt::iter(&v_words)? {
    let v_word = x654;
    if rt::contains(&v_said, &v_word)? { r653 = true; break 'g653; }
    }
r653 }));
}) };
    v_done = rt::k(K + 533).clone();
    v_dark = rt::k(K + 534).clone();
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 535 /* spatchcock */).clone()], &[])?) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 536), &self::_cut_time(&[v_understood.clone(), V::Int(20), V::Int(0), rt::k(K + 537 /* so a 4kg one is about 1 hour 20 minutes. */).clone()])?)?, rt::k(K + 10 /*   */))?, &v_done)?);
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 538 /* wing */).clone(), rt::k(K + 539 /* wings */).clone()], &[])?) {
        return Ok(rt::k(K + 540).clone());
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 81 /* drumstick */).clone(), rt::k(K + 80 /* drumsticks */).clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 541), &v_dark)?);
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 98 /* leg */).clone(), rt::k(K + 105 /* legs */).clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 542), &v_dark)?);
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 543 /* thigh */).clone(), rt::k(K + 544 /* thighs */).clone()], &[])?) {
        return Ok(rt::add(rt::k(K + 545), &v_dark)?);
    }
    if rt::truthy(&rt::call(&v_has.clone(), &[rt::k(K + 546 /* fillet */).clone(), rt::k(K + 547 /* fillets */).clone(), rt::k(K + 548 /* steak */).clone(), rt::k(K + 549 /* steaks */).clone(), rt::k(K + 550 /* scallop */).clone(), rt::k(K + 551 /* scallops */).clone()], &[])?) {
        return Ok(rt::k(K + 552).clone());
    }
    v_boneless = rt::call(&v_has.clone(), &[rt::k(K + 553 /* boneless */).clone(), rt::k(K + 554 /* rolled */).clone(), rt::k(K + 555 /* butterflied */).clone(), rt::k(K + 556 /* flat */).clone()], &[])?;
    if rt::truthy(&v_boneless) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 557), &self::_cut_time(&[v_understood.clone(), V::Int(60), V::Int(0), rt::k(K + 558 /* so a 1.5kg one takes about 1 hour 30 minutes. */).clone()])?)?, rt::k(K + 10 /*   */))?, &v_done)?);
    }
    return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 559), &self::_cut_time(&[v_understood.clone(), V::Int(40), V::Int(20), rt::k(K + 560 /* so a 2kg one is about 1 hour 40 minutes. */).clone()])?)?, rt::k(K + 10 /*   */))?, &v_done)?);
}
static SIG__turkey_cut: rt::Sig = rt::Sig { name: "_turkey_cut", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Hummus, and hummus when there is no tahini in the house.
pub fn _hummus(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_no_tahini = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list({ let mut l655: Vec<V> = Vec::new();
    for x656 in rt::iter(&{ let o657 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o657) { o657 } else { V::list(vec![]) } })? {
    let v_word = x656;
    l655.push(rt::lower(&rt::str(&v_word))?);
    }
l655 }), &V::list(vec![rt::lower(&rt::str(&{ let o658 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o658) { o658 } else { rt::k(K + 1 /*  */).clone() } }))?]))?], &[])?;
    v_no_tahini = { let o665 = V::Bool(rt::contains(&v_said, rt::k(K + 565 /* no tahini */))?); if rt::truthy(&o665) { o665 } else { { let o664 = V::Bool(rt::contains(&v_said, rt::k(K + 564 /* without tahini */))?); if rt::truthy(&o664) { o664 } else { { let o663 = V::Bool(rt::contains(&v_said, rt::k(K + 563 /* tahini free */))?); if rt::truthy(&o663) { o663 } else { V::Bool((rt::contains(&v_said, rt::k(K + 562 /* tahini */))? && { let mut r661 = false;
    'g661: for x662 in rt::iter(rt::k(K + 561))? {
    let v_phrase = x662;
    if rt::contains(&v_said, &v_phrase)? { r661 = true; break 'g661; }
    }
r661 })) } } } } } };
    if rt::truthy(&v_no_tahini) {
        return Ok(rt::k(K + 566).clone());
    }
    return Ok(rt::k(K + 567).clone());
}
static SIG__hummus: rt::Sig = rt::Sig { name: "_hummus", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The joint the line names gets its own timetable first.
pub fn _roast_joint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    let mut v_pork = V::Undef;
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o666 = rt::get(&{ let o668 = v_understood.clone(); if rt::truthy(&o668) { o668 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o666) { o666 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if { let mut r669 = false;
    'g669: for x670 in rt::iter(&rt::g(n::G_GOING_OFF_ASK))? {
    let v_phrase = x670;
    if rt::contains(&v_line, &v_phrase)? { r669 = true; break 'g669; }
    }
r669 } {
        return Ok(V::None);
    }
    if ({ let mut r671 = false;
    'g671: for x672 in rt::iter(&rt::g(n::G_KEEPING_VERB))? {
    let v_phrase = x672;
    if rt::contains(&v_line, &v_phrase)? { r671 = true; break 'g671; }
    }
r671 } && !{ let mut r673 = false;
    'g673: for x674 in rt::iter(&rt::g(n::G_IN_THE_OVEN))? {
    let v_word = x674;
    if rt::contains(&v_line, &v_word)? { r673 = true; break 'g673; }
    }
r673 }) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l675: Vec<V> = Vec::new();
    for x676 in rt::iter(&{ let o677 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o677) { o677 } else { V::list(vec![]) } })? {
    let v_word = x676;
    l675.push(rt::lower(&rt::str(&v_word))?);
    }
l675 });
    v_pork = rt::k(K + 568).clone();
    if { let mut r678 = false;
    'g678: for x679 in rt::iter(&v_words)? {
    let v_word = x679;
    for x680 in rt::iter(rt::k(K + 569))? {
    let v_wanted = x680;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r678 = true; break 'g678; }
    }
    }
r678 } {
        return Ok(rt::g(n::G_JOINT_PORK));
    }
    if { let mut r681 = false;
    'g681: for x682 in rt::iter(&v_words)? {
    let v_word = x682;
    for x683 in rt::iter(rt::k(K + 570))? {
    let v_wanted = x683;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r681 = true; break 'g681; }
    }
    }
r681 } {
        return Ok(rt::g(n::G_JOINT_BEEF));
    }
    return Ok(rt::add(&rt::add(&rt::g(n::G_JOINT_BEEF), rt::k(K + 10 /*   */))?, &rt::g(n::G_JOINT_PORK))?);
}
static SIG__roast_joint: rt::Sig = rt::Sig { name: "_roast_joint", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Mince that has gone grainy: the pan was not hot enough, so it boiled instead of browning.
///
/// The cause is the same for a bolognese, a ragu, a chilli and a lasagne, so the answer is one
/// and the rescue is in the pot already on the stove.
pub fn _mince_grainy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l684: Vec<V> = Vec::new();
    for x685 in rt::iter(&{ let o686 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o686) { o686 } else { V::list(vec![]) } })? {
    let v_word = x685;
    l684.push(rt::lower(&rt::str(&v_word))?);
    }
l684 });
    if { let mut r687 = false;
    'g687: for x688 in rt::iter(&v_words)? {
    let v_word = x688;
    for x689 in rt::iter(&rt::g(n::G_KEEPING_SENSE))? {
    let v_sense = x689;
    if rt::truthy(&self::_same(&[v_word.clone(), v_sense.clone()])?) { r687 = true; break 'g687; }
    }
    }
r687 } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__MINCE_PIE_PHRASE), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?], &[])?) {
        return Ok(V::None);
    }
    if ({ let mut r690 = false;
    'g690: for x691 in rt::iter(&v_words)? {
    let v_word = x691;
    for x692 in rt::iter(&rt::g(n::G__BOLOGNESE_WORDS))? {
    let v_name = x692;
    if rt::truthy(&self::_same(&[v_word.clone(), v_name.clone()])?) { r690 = true; break 'g690; }
    }
    }
r690 } && !{ let mut r693 = false;
    'g693: for x694 in rt::iter(&v_words)? {
    let v_word = x694;
    if rt::truthy(&self::_same(&[v_word.clone(), rt::k(K + 42 /* sauce */).clone()])?) { r693 = true; break 'g693; }
    }
r693 }) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 571).clone());
}
static SIG__mince_grainy: rt::Sig = rt::Sig { name: "_mince_grainy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Browning mince, and why mince comes out tough, want different answers.
pub fn _mince(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l695: Vec<V> = Vec::new();
    for x696 in rt::iter(&{ let o697 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o697) { o697 } else { V::list(vec![]) } })? {
    let v_word = x696;
    l695.push(rt::lower(&rt::str(&v_word))?);
    }
l695 });
    if { let mut r698 = false;
    'g698: for x699 in rt::iter(&v_words)? {
    let v_word = x699;
    for x700 in rt::iter(&rt::g(n::G_KEEPING_SENSE))? {
    let v_sense = x700;
    if rt::truthy(&self::_same(&[v_word.clone(), v_sense.clone()])?) { r698 = true; break 'g698; }
    }
    }
r698 } {
        return Ok(V::None);
    }
    if { let mut r701 = false;
    'g701: for x702 in rt::iter(&v_words)? {
    let v_word = x702;
    for x703 in rt::iter(rt::k(K + 572))? {
    let v_tough = x703;
    if rt::truthy(&self::_same(&[v_word.clone(), v_tough.clone()])?) { r701 = true; break 'g701; }
    }
    }
r701 } {
        return Ok(rt::k(K + 573).clone());
    }
    return Ok(rt::k(K + 574).clone());
}
static SIG__mince: rt::Sig = rt::Sig { name: "_mince", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line with the last few turns in front of it, oldest first.
///
/// An exclusion given a turn or two ago still holds ("i'm vegetarian" then "what can I cook"),
/// and the order matters: "im coeliac" then "im not coeliac" is a person taking it back, and only
/// the later mention should count.
pub fn _said_so_far(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_turns = V::Undef;
    v_line = crate::understanding::line_as_read(&[v_understood.clone()])?;
    v_earlier = V::list(vec![]);
    v_turns = rt::get(&v_memory, rt::k(K + 0 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        v_earlier = V::list({ let mut l704: Vec<V> = Vec::new();
        for x705 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
        let v_turn = x705;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l704.push(rt::str(&{ let o706 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o706) { o706 } else { rt::k(K + 1 /*  */).clone() } }));
        }
l704 });
    }
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&v_earlier, &V::list(vec![v_line.clone()]))?], &[])?);
}
static SIG__said_so_far: rt::Sig = rt::Sig { name: "_said_so_far", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The number of people a roast line says, or None when it only has a time in it.
///
/// "my roast chicken needs 10 more minutes" is a timing line: reading its 10 as people is how a
/// shopping list once told someone to buy 2.5kg of meat. A number only counts people when people
/// are named beside it, or when it closes a "for N" phrase.
pub fn _head_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_when = V::Undef;
    let mut v_shapes = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_found = V::Undef;
    let mut v_value = V::Undef;
    let mut v_number = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o707 = v_text.clone(); if rt::truthy(&o707) { o707 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_when = rt::k(K + 575).clone();
    v_shapes = V::tuple(vec![{ let mut s708 = String::new(); s708.push_str("\\bfor\\s+(\\d{1,2})\\s*"); rt::push_str(&mut s708, &rt::g(n::G__PEOPLE_AFTER)); V::from(s708) }, { let mut s709 = String::new(); s709.push_str("\\bfor\\s+("); rt::push_str(&mut s709, &rt::g(n::G__COUNT_WORD_SHAPES)); s709.push_str(")\\s*"); rt::push_str(&mut s709, &rt::g(n::G__PEOPLE_AFTER)); V::from(s709) }, { let mut s710 = String::new(); s710.push_str("\\b(\\d{1,2})\\s*"); rt::push_str(&mut s710, &rt::g(n::G__PEOPLE_AFTER)); V::from(s710) }, { let mut s711 = String::new(); s711.push_str("\\b("); rt::push_str(&mut s711, &rt::g(n::G__COUNT_WORD_SHAPES)); s711.push_str(")\\s*"); rt::push_str(&mut s711, &rt::g(n::G__PEOPLE_AFTER)); V::from(s711) }, { let mut s712 = String::new(); s712.push_str("\\bfor\\s+(\\d{1,2})\\s*"); rt::push_str(&mut s712, &v_when); V::from(s712) }, { let mut s713 = String::new(); s713.push_str("\\bfor\\s+("); rt::push_str(&mut s713, &rt::g(n::G__COUNT_WORD_SHAPES)); s713.push_str(")\\s*"); rt::push_str(&mut s713, &v_when); V::from(s713) }, { let mut s714 = String::new(); s714.push_str("\\bfor\\s+(\\d{1,2})\\s*(?=[,.!?]|$)"); V::from(s714) }, { let mut s715 = String::new(); s715.push_str("\\bfor\\s+("); rt::push_str(&mut s715, &rt::g(n::G__COUNT_WORD_SHAPES)); s715.push_str(")\\s*(?=[,.!?]|$)"); V::from(s715) }, { let mut s716 = String::new(); s716.push_str("\\bwe(?:'re| are)\\s+(\\d{1,2})\\b"); V::from(s716) }, { let mut s717 = String::new(); s717.push_str("\\bwe(?:'re| are)\\s+("); rt::push_str(&mut s717, &rt::g(n::G__COUNT_WORD_SHAPES)); s717.push_str(")\\b"); V::from(s717) }]);
    'l719: for x718 in rt::iter(&v_shapes)? {
        v_shape = x718;
        v_found = rt::b(B::re_search, &[v_shape.clone(), v_text.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l719;
        }
        v_value = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
        v_number = if rt::truthy(&rt::method(&v_value, "isdigit", &[], &[])?) { rt::b(B::int, &[v_value.clone()], &[])? } else { rt::get(&rt::g(n::G__COUNT_VALUE), &v_value)? };
        if (rt::truthy(&v_number) && { let c720_0 = V::Int(2); let c720_1 = v_number.clone(); rt::le(&c720_0, &c720_1)? && { let c720_2 = V::Int(20); rt::le(&c720_1, &c720_2)? } }) {
            return Ok(v_number.clone());
        }
    }
    return Ok(V::None);
}
static SIG__head_count: rt::Sig = rt::Sig { name: "_head_count", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A shopping list for a roast dinner, sized by the people in the line.
///
/// "what do i need to buy for a sunday roast" was a shrug: the dish words were there and the
/// buying word was there, but nothing joined them. The amount is the useful half, and it depends
/// on what is being roasted, so a bird gets a bird's amount and never the word "joint".
pub fn _roast_shopping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_people = V::Undef;
    let mut v_trimmings = V::Undef;
    let mut v_per = V::Undef;
    let mut v_bird = V::Undef;
    let mut v_timing = V::Undef;
    let mut v_body = V::Undef;
    let mut v_text_out = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o722 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o722) { o722 } else { { let o721 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o721) { o721 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_people = self::_head_count(&[v_text.clone()])?;
    v_trimmings = rt::k(K + 576).clone();
    if (rt::contains(&v_text, rt::k(K + 282 /* turkey */))? || rt::contains(&v_text, rt::k(K + 577 /* christmas dinner */))? || rt::contains(&v_text, rt::k(K + 578 /* xmas dinner */))?) {
        let p723_0 = rt::g(n::G_BIRD_GRAMS);
        let p723_1 = rt::k(K + 282 /* turkey */).clone();
        let p723_2 = rt::k(K + 579 /* 20 minutes per 500g plus 90 */).clone();
        v_per = p723_0;
        v_bird = p723_1;
        v_timing = p723_2;
        if rt::truthy(&v_people) {
            v_body = { let mut s724 = String::new(); s724.push_str("About "); rt::push_format(&mut s724, &rt::div(&rt::mul(&v_people, &v_per)?, &V::Int(1000))?, &{ let mut s725 = String::new(); s725.push_str("g"); V::from(s725) })?; s724.push_str("kg of turkey for "); rt::push_str(&mut s724, &v_people); s724.push_str(", at "); rt::push_str(&mut s724, &v_per); s724.push_str("g a person on the bone"); V::from(s724) };
        } else {
            v_body = rt::k(K + 580).clone();
        }
    } else {
        if rt::contains(&v_text, rt::k(K + 111 /* chicken */))? {
            let p726_0 = rt::g(n::G_BIRD_GRAMS);
            let p726_1 = rt::k(K + 111 /* chicken */).clone();
            let p726_2 = rt::k(K + 581 /* 20 minutes per 500g plus 20 */).clone();
            v_per = p726_0;
            v_bird = p726_1;
            v_timing = p726_2;
            if rt::truthy(&v_people) {
                v_body = { let mut s727 = String::new(); s727.push_str("About "); rt::push_format(&mut s727, &rt::div(&rt::mul(&v_people, &v_per)?, &V::Int(1000))?, &{ let mut s728 = String::new(); s728.push_str("g"); V::from(s728) })?; s727.push_str("kg of chicken for "); rt::push_str(&mut s727, &v_people); s727.push_str(", at "); rt::push_str(&mut s727, &v_per); s727.push_str("g a person on the bone"); V::from(s727) };
            } else {
                v_body = { let mut s729 = String::new(); s729.push_str("About "); rt::push_str(&mut s729, &v_per); s729.push_str("g of chicken a person on the bone, so a 3kg bird feeds six and a 1.5kg one feeds three"); V::from(s729) };
            }
        } else {
            let p730_0 = V::Int(250);
            let p730_1 = rt::k(K + 1 /*  */).clone();
            v_per = p730_0;
            v_bird = p730_1;
            v_timing = rt::k(K + 581 /* 20 minutes per 500g plus 20 */).clone();
            if rt::truthy(&v_people) {
                v_body = { let mut s731 = String::new(); s731.push_str("About "); rt::push_format(&mut s731, &rt::div(&rt::mul(&v_people, &v_per)?, &V::Int(1000))?, &{ let mut s732 = String::new(); s732.push_str("g"); V::from(s732) })?; s731.push_str("kg of raw joint for "); rt::push_str(&mut s731, &v_people); s731.push_str(", which is 250g a person"); V::from(s731) };
            } else {
                v_body = rt::k(K + 582).clone();
            }
        }
    }
    v_text_out = { let mut s733 = String::new(); rt::push_str(&mut s733, &v_body); s733.push_str(". Then "); rt::push_str(&mut s733, &v_trimmings); s733.push_str(". For timing, work on "); rt::push_str(&mut s733, &v_timing); s733.push_str(" at 200C (180C fan), and rest it 15 minutes before carving."); V::from(s733) };
    if !rt::truthy(&v_bird) {
        let z734 = rt::k(K + 583).clone();
        rt::iadd(&mut v_text_out, &z734)?;
    }
    return Ok(v_text_out.clone());
}
static SIG__roast_shopping: rt::Sig = rt::Sig { name: "_roast_shopping", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the diet word at this position is a question about a food, not a diet.
pub fn _ask_about_the_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_match = V::Undef;
    'l736: for x735 in rt::iter(&rt::method(&rt::g(n::G__DIET_ASKED), "finditer", &[rt::slice(&v_text, &V::None, &v_at, &V::None)?], &[])?)? {
        v_match = x735;
        if (rt::le(&rt::method(&v_match, "end", &[], &[])?, &v_at)? && !rt::meets(&rt::g(n::G__DIET_ASK_NOT_A_FOOD), &rt::b(B::set, &[rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?], &[])?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__ask_about_the_food: rt::Sig = rt::Sig { name: "_ask_about_the_food", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// The food words a line says to leave out, with group words expanded to their family.
///
/// Any mention of the diet counts, not only "i'm a vegan": "lunch for a vegetarian", "something
/// for someone who is vegan" and "a veggie guest" are the same diet, and the food words a person
/// states elsewhere in the line still have to be left out. The mentions are then read in the
/// order they were said, because the last thing said about a food is the one that holds: "im
/// allergic to nuts" and then "im not allergic to nuts" is a person taking it back, not both at
/// once. That is also how a condition is read, so a denied allergy and a denied coeliac are the
/// same question and get the same answer.
pub fn _excluded(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_events = V::Undef;
    let mut v_note = V::Undef;
    let mut v_match = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_word = V::Undef;
    let mut v_families = V::Undef;
    let mut v_denied = V::Undef;
    let mut v_condition = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_state = V::Undef;
    let mut v__position = V::Undef;
    let mut v_positive = V::Undef;
    let mut v_banned = V::Undef;
    v_text = rt::method(&rt::method(&rt::lower(&rt::str(&{ let o737 = v_text.clone(); if rt::truthy(&o737) { o737 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 584 /* ’ */).clone(), rt::k(K + 585 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 146 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?;
    v_events = V::list(vec![]);
    v_note = { static SIG: rt::Sig = rt::Sig { name: "note", params: &["position", "families", "positive"], positional: 3, vararg: false, kwarg: false }; let defaults = vec![V::Undef, V::Undef, V::Bool(true)]; let v_events = v_events.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_position = a[0].clone();
    let mut v_families = a[1].clone();
    let mut v_positive = a[2].clone();
    let _ = rt::method(&v_events, "append", &[V::tuple(vec![v_position.clone(), v_families.clone(), v_positive.clone()])], &[])?;
    Ok(V::None)
}) };
    'l739: for x738 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 586 /* \\b(?:vegetarian|veggie|vego)\\b */).clone(), v_text.clone()], &[])?)? {
        v_match = x738;
        if rt::truthy(&self::_ask_about_the_food(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
            continue 'l739;
        }
        let _ = rt::call(&v_note.clone(), &[rt::method(&v_match, "start", &[], &[])?, rt::g(n::G_NO_MEAT_DIET), V::Bool(!rt::truthy(&self::_denied_at(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?))], &[])?;
    }
    'l741: for x740 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 587 /* \\b(?:vegan|plant based|plantbased)\\b */).clone(), v_text.clone()], &[])?)? {
        v_match = x740;
        if rt::truthy(&self::_ask_about_the_food(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
            continue 'l741;
        }
        let _ = rt::call(&v_note.clone(), &[rt::method(&v_match, "start", &[], &[])?, rt::bit_or(&rt::bit_or(&rt::g(n::G_NO_MEAT_DIET), &rt::g(n::G_DAIRY))?, &rt::g(n::G_EGGS))?, V::Bool(!rt::truthy(&self::_denied_at(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?))], &[])?;
    }
    'l743: for x742 in rt::iter(&V::tuple(vec![rt::g(n::G_AVOIDED), rt::g(n::G_FREEFROM), rt::g(n::G_TROUBLE)]))? {
        v_pattern = x742;
        'l745: for x744 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x744;
            v_word = 'n746: {             for x747 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
            let v_part = x747;
            if !rt::truthy(&v_part) { continue; }
            break 'n746 v_part.clone();
            }
rt::k(K + 1 /*  */).clone() };
            if !rt::truthy(&v_word) {
                continue 'l745;
            }
            v_families = self::_families_of(&[v_word.clone()])?;
            v_denied = self::_denied_at(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?;
            let _ = rt::call(&v_note.clone(), &[rt::method(&v_match, "start", &[], &[])?, v_families.clone(), V::Bool(!rt::truthy(&v_denied))], &[])?;
            let _ = rt::call(&v_note.clone(), &[rt::method(&v_match, "start", &[], &[])?, self::_foods_in_list(&[self::_list_words(&[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(80))?, &V::None)?, V::Bool(false)])?])?, V::Bool(!rt::truthy(&v_denied))], &[])?;
            if rt::is(&v_pattern, &rt::g(n::G_FREEFROM)) {
                let _ = rt::call(&v_note.clone(), &[rt::method(&v_match, "start", &[], &[])?, self::_foods_in_list(&[self::_list_words(&[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(80))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, V::Bool(true)])?])?, V::Bool(!rt::truthy(&v_denied))], &[])?;
            }
        }
    }
    'l749: for x748 in rt::iter(&rt::method(&rt::g(n::G_CONDITION_BANS), "items", &[], &[])?)? {
        let w750 = x748;
        let u750 = rt::unpack(&w750, 2)?;
        v_condition = u750[0].clone();
        v_foods = u750[1].clone();
        'l752: for x751 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::method(&v_condition, "replace", &[rt::k(K + 10 /*   */).clone(), rt::k(K + 588 /* \\s+ */).clone()], &[])?)?, rt::k(K + 141 /* \\b */))?, v_text.clone()], &[])?)? {
            v_match = x751;
            let _ = rt::call(&v_note.clone(), &[rt::method(&v_match, "start", &[], &[])?, v_foods.clone(), V::Bool(!rt::truthy(&self::_denied_at(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?))], &[])?;
        }
    }
    v_state = V::dict(rt::Dict::default());
    'l755: for x754 in rt::iter(&rt::b(B::sorted, &[v_events.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["event"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_event = a[0].clone();
    Ok(rt::index(&v_event, &V::Int(0))?)
}) })])?)? {
        let w756 = x754;
        let u756 = rt::unpack(&w756, 3)?;
        v__position = u756[0].clone();
        v_families = u756[1].clone();
        v_positive = u756[2].clone();
        'l758: for x757 in rt::iter(&v_families)? {
            v_word = x757;
            let w759 = v_positive.clone();
            rt::set_index(&v_state, &v_word, w759)?;
        }
    }
    v_banned = V::set({ let mut t760 = rt::Set::default();
    for x761 in rt::iter(&rt::method(&v_state, "items", &[], &[])?)? {
    let u762 = rt::unpack(&x761, 2)?;
    let v_word = u762[0].clone();
    let v_on = u762[1].clone();
    if !rt::truthy(&v_on) { continue; }
    let y760 = v_word.clone();
    rt::set_put(&mut t760, y760)?;
    }
t760 });
    if (rt::contains(&v_banned, rt::k(K + 589 /* cheese */))? || rt::meets(&rt::g(n::G_DAIRY), &v_banned)?) {
        let _ = rt::method(&v_banned, "update", &[rt::g(n::G_CHEESES)], &[])?;
    }
    return Ok(v_banned.clone());
}
static SIG__excluded: rt::Sig = rt::Sig { name: "_excluded", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words say a lactose intolerance and nothing that is a dairy allergy.
pub fn _a_lactose_intolerance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_plain = V::Undef;
    if !{ let mut r763 = false;
    'g763: for x764 in rt::iter(&rt::g(n::G__LACTOSE_WORDS))? {
    let v_word = x764;
    if rt::contains(&v_said, &v_word)? { r763 = true; break 'g763; }
    }
r763 } {
        return Ok(V::Bool(false));
    }
    v_plain = rt::method(&v_said, "replace", &[rt::k(K + 584 /* ’ */).clone(), rt::k(K + 585 /* ' */).clone()], &[])?;
    return Ok(V::Bool(!{ let mut r765 = false;
    'g765: for x766 in rt::iter(&rt::g(n::G__NOT_LACTOSE_WORDS))? {
    let v_word = x766;
    if rt::contains(&v_plain, &v_word)? { r765 = true; break 'g765; }
    }
r765 }));
}
static SIG__a_lactose_intolerance: rt::Sig = rt::Sig { name: "_a_lactose_intolerance", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// True when one person's record says a lactose intolerance and nothing stronger.
pub fn _record_says_lactose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_known = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    if !rt::isa(&v_known, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = V::list(vec![]);
    'l768: for x767 in rt::iter(rt::k(K + 590))? {
        v_key = x767;
        v_value = rt::get(&v_known, &v_key)?;
        if rt::isa(&v_value, &[B::str]) {
            let _ = rt::method(&v_said, "append", &[v_value.clone()], &[])?;
        } else {
            if rt::isa(&v_value, &[B::list, B::tuple, B::set]) {
                let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l769: Vec<V> = Vec::new();
                for x770 in rt::iter(&v_value)? {
                let v_one = x770;
                l769.push(rt::str(&v_one));
                }
l769 })], &[])?;
            }
        }
    }
    return Ok(self::_a_lactose_intolerance(&[rt::method(&rt::lower(&rt::method(rt::k(K + 10 /*   */), "join", &[v_said.clone()], &[])?)?, "replace", &[rt::k(K + 146 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?])?);
}
static SIG__record_says_lactose: rt::Sig = rt::Sig { name: "_record_says_lactose", params: &["known"], positional: 1, vararg: false, kwarg: false };

/// True when what the store keeps about this person says a lactose intolerance.
///
/// "my husband is lactose intolerant" then "what can he have" is the same question a turn later,
/// and the line itself no longer says the words.
pub fn _their_diet_is_a_lactose_intolerance(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_known = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_known = V::None;
    let r771: Result<(), rt::Exc> = 't771: {
        let _ = rt::tr!('t771, rt::import(crate::modules::memory_store::ID));
        v_known = { let o773 = rt::tr!('t771, rt::call(&rt::g(crate::modules::memory_store::n::G_user), &[v_memory.clone()], &[])); if rt::truthy(&o773) { o773 } else { V::dict(rt::Dict::default()) } };
        Ok(())
    };
    if let Err(e771) = r771 {
        {
            v_known = if rt::isa(&rt::get(&v_memory, rt::k(K + 2 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* user */))? } else { V::dict(rt::Dict::default()) };
        }
    }
    return Ok(self::_record_says_lactose(&[v_known.clone()])?);
}
static SIG__their_diet_is_a_lactose_intolerance: rt::Sig = rt::Sig { name: "_their_diet_is_a_lactose_intolerance", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What one food word rules out: the family it names, or the word itself.
pub fn _families_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::eq_str(&v_word, "lactose") {
        return Ok(rt::g(n::G_DAIRY));
    }
    if rt::eq_str(&v_word, "wheat") {
        return Ok(rt::g(n::G_GLUTEN));
    }
    return Ok(rt::method(&rt::g(n::G_FAMILIES), "get", &[v_word.clone(), rt::set(vec![v_word.clone()])?], &[])?);
}
static SIG__families_of: rt::Sig = rt::Sig { name: "_families_of", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The foods a list names, read until something that is not one.
///
/// "allergic to peanuts and cheese" named two foods and only the first was read, and the same
/// with "gluten and dairy free" - a coeliac who cannot have milk got one of the two.
pub fn _foods_in_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l776: for x775 in rt::iter(&v_words)? {
        v_word = x775;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 593 /* .,!?;:' */).clone()], &[])?;
        if !rt::truthy(&v_word) {
            continue 'l776;
        }
        if rt::contains(&rt::g(n::G_LIST_JOINERS), &v_word)? {
            continue 'l776;
        }
        if !rt::contains(&rt::g(n::G_LIST_FOODS), &v_word)? {
            break 'l776;
        }
        let z777 = self::_families_of(&[v_word.clone()])?;
        rt::ior(&mut v_found, &z777)?;
    }
    return Ok(v_found.clone());
}
static SIG__foods_in_list: rt::Sig = rt::Sig { name: "_foods_in_list", params: &["words"], positional: 1, vararg: false, kwarg: false };

pub fn _list_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_backwards = a[1].clone();
    if rt::truthy(&v_backwards) {
        return Ok(rt::b(B::list, &[rt::b(B::reversed, &[rt::b(B::re_findall, &[rt::k(K + 594 /* [a-z']+|[&+,] */).clone(), rt::lower(&rt::str(&{ let o778 = v_text.clone(); if rt::truthy(&o778) { o778 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?], &[])?], &[])?);
    }
    return Ok(rt::b(B::re_findall, &[rt::k(K + 594 /* [a-z']+|[&+,] */).clone(), rt::lower(&rt::str(&{ let o779 = v_text.clone(); if rt::truthy(&o779) { o779 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__list_words: rt::Sig = rt::Sig { name: "_list_words", params: &["text", "backwards"], positional: 2, vararg: false, kwarg: false };

/// True when the words just before `start` deny what is said at it ("im not ...").
pub fn _denied_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NOT_THIS), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(30))?], &[])?, &v_start, &V::None)?], &[])?)));
}
static SIG__denied_at: rt::Sig = rt::Sig { name: "_denied_at", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The dish or food a line names that we can answer about, longest phrase first, or None.
pub fn _food_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_size = V::Undef;
    let mut v_start = V::Undef;
    let mut v_phrase = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o780 = v_text.clone(); if rt::truthy(&o780) { o780 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l782: for x781 in rt::iter(rt::k(K + 595))? {
        v_size = x781;
        'l784: for x783 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &v_size)?, &V::Int(1))?], &[])?)? {
            v_start = x783;
            v_phrase = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_words, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?], &[])?;
            if rt::contains(&rt::g(n::G_MADE_OF), &v_phrase)? {
                return Ok(v_phrase.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__food_named: rt::Sig = rt::Sig { name: "_food_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every food the line names that we can answer about, longest phrase first.
///
/// A two-word dish wins over the word inside it ("peanut butter" is not "butter"), so a line
/// naming both that dish and another food says so with two entries.
pub fn _foods_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_found = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_size = V::Undef;
    let mut v_start = V::Undef;
    let mut v_phrase = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o785 = v_text.clone(); if rt::truthy(&o785) { o785 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    let p786_0 = V::list(vec![]);
    let p786_1 = rt::b(B::set, &[], &[])?;
    v_found = p786_0;
    v_taken = p786_1;
    'l788: for x787 in rt::iter(rt::k(K + 595))? {
        v_size = x787;
        'l790: for x789 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &v_size)?, &V::Int(1))?], &[])?)? {
            v_start = x789;
            if { let mut r791 = false;
            'g791: for x792 in rt::iter(&rt::b(B::range, &[v_start.clone(), rt::add(&v_start, &v_size)?], &[])?)? {
            let v_at = x792;
            if rt::contains(&v_taken, &v_at)? { r791 = true; break 'g791; }
            }
r791 } {
                continue 'l790;
            }
            v_phrase = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_words, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?], &[])?;
            if rt::contains(&rt::g(n::G_MADE_OF), &v_phrase)? {
                let _ = rt::method(&v_found, "append", &[v_phrase.clone()], &[])?;
                let _ = rt::method(&v_taken, "update", &[rt::b(B::range, &[v_start.clone(), rt::add(&v_start, &v_size)?], &[])?], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__foods_named: rt::Sig = rt::Sig { name: "_foods_named", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _is_plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    let mut v_word = V::Undef;
    v_word = rt::index(&rt::split(&v_food)?, &V::Int(-1))?;
    if (rt::contains(&rt::g(n::G_SINGULAR_IN_S), &v_word)? || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 596 /* ss */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?);
}
static SIG__is_plural: rt::Sig = rt::Sig { name: "_is_plural", params: &["food"], positional: 1, vararg: false, kwarg: false };

/// The food the way the line named it: "a croissant" keeps its article, "croissant" alone
/// stays bare, because the answer is about the thing they pointed at.
pub fn _named_as(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_food = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_before = V::Undef;
    let mut v_free = V::Undef;
    let mut v_qualifier = V::Undef;
    let mut v_article = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o793 = v_text.clone(); if rt::truthy(&o793) { o793 } else { rt::k(K + 1 /*  */).clone() } }))?;
    'l797: for x794 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::join(rt::k(K + 588 /* \\s+ */), { let mut l795: Vec<V> = Vec::new();
    for x796 in rt::iter(&rt::split(&v_food)?)? {
    let v_part = x796;
    l795.push(rt::b(B::re_escape, &[v_part.clone()], &[])?);
    }
l795 })?)?, rt::k(K + 141 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x794;
        v_after = rt::b(B::re_match, &[rt::k(K + 597 /* [\\s-]+([a-z']+) */).clone(), rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
        if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G_MADE_OF), &rt::method(&v_after, "group", &[V::Int(1)], &[])?)?) {
            continue 'l797;
        }
        v_before = rt::method(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, "rstrip", &[], &[])?;
        v_free = rt::b(B::re_search, &[rt::k(K + 598 /* ([a-z]+)\\s+free$ */).clone(), v_before.clone()], &[])?;
        v_qualifier = rt::k(K + 1 /*  */).clone();
        if (rt::truthy(&v_free) && rt::contains(&rt::g(n::G_FREE_OF), &rt::method(&v_free, "group", &[V::Int(1)], &[])?)?) {
            v_qualifier = rt::add(&rt::method(&v_free, "group", &[V::Int(1)], &[])?, rt::k(K + 599 /*  free  */))?;
            v_before = rt::method(&rt::slice(&v_before, &V::None, &rt::method(&v_free, "start", &[], &[])?, &V::None)?, "rstrip", &[], &[])?;
        }
        v_article = rt::b(B::re_search, &[rt::k(K + 600 /* ([a-z']+)$ */).clone(), v_before.clone()], &[])?;
        if (rt::truthy(&v_article) && rt::contains(rt::k(K + 601), &rt::method(&v_article, "group", &[V::Int(1)], &[])?)?) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::method(&v_article, "group", &[V::Int(1)], &[])?, rt::k(K + 10 /*   */))?, &v_qualifier)?, &v_food)?);
        }
        return Ok(rt::add(&v_qualifier, &v_food)?);
    }
    return Ok(v_food.clone());
}
static SIG__named_as: rt::Sig = rt::Sig { name: "_named_as", params: &["text", "food"], positional: 2, vararg: false, kwarg: false };

/// What this person avoids: the store's own record, plus what the turns said in the first
/// person. A guest's allergy is not theirs, so "can i eat satay" after "my son is allergic to
/// peanuts" is not a no about the person, and the store keeps the two apart already (the text
/// is read here only for what the store has no key for, like "no cheese please").
pub fn _bans_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_banned = V::Undef;
    let mut v_line = V::Undef;
    v_banned = rt::bit_or(&self::_bans_from_store(&[v_memory.clone()])?, &self::_excluded(&[self::_mine_only(&[self::_said_so_far(&[v_understood.clone(), v_memory.clone()])?])?])?)?;
    v_line = rt::lower(&rt::str(&{ let o801 = rt::get(&{ let o803 = v_understood.clone(); if rt::truthy(&o803) { o803 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o801) { o801 } else { { let o798 = rt::get(&{ let o800 = v_understood.clone(); if rt::truthy(&o800) { o800 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o798) { o798 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if { let mut r804 = false;
    'g804: for x805 in rt::iter(&rt::g(n::G__NOT_LACTOSE_WORDS))? {
    let v_word = x805;
    if rt::contains(&v_line, &v_word)? { r804 = true; break 'g804; }
    }
r804 } {
    } else {
        if (rt::truthy(&self::_a_lactose_intolerance(&[v_line.clone()])?) || rt::truthy(&self::_their_diet_is_a_lactose_intolerance(&[v_memory.clone()])?)) {
            v_banned = rt::bit_or(&rt::b(B::set, &[v_banned.clone()], &[])?, &rt::const_set(rt::k(K + 602), false))?;
        }
    }
    return Ok(v_banned.clone());
}
static SIG__bans_for: rt::Sig = rt::Sig { name: "_bans_for", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The parts of a line that are about the person themselves, joined back up.
///
/// "im coeliac and my wife is coeliac" is both of them; "my wife is coeliac" is only her, and
/// reading her condition as theirs would answer a question about their own dinner with hers.
pub fn _mine_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list({ let mut l806: Vec<V> = Vec::new();
    for x807 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 603 /* (?<=[.!?;])\\s+|\\s*,\\s*|\\s+and\\s+|\\s+but\\s+ */).clone(), rt::str(&{ let o808 = v_text.clone(); if rt::truthy(&o808) { o808 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
    let v_part = x807;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l806.push(rt::strip(&v_part)?);
    }
l806 });
    return Ok(rt::join(rt::k(K + 10 /*   */), { let mut l809: Vec<V> = Vec::new();
    for x810 in rt::iter(&v_parts)? {
    let v_part = x810;
    if !!rt::truthy(&rt::method(&rt::g(n::G_THIRD_PERSON), "match", &[v_part.clone()], &[])?) { continue; }
    l809.push(v_part.clone());
    }
l809 })?);
}
static SIG__mine_only: rt::Sig = rt::Sig { name: "_mine_only", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the person themselves avoids, as the store has it, or an empty set.
///
/// The store keeps a person's own allergy, condition and diet apart from a guest's, and a line
/// read for food words cannot: "my son is allergic to peanuts" is his allergy, so what he cannot
/// eat is not an answer about whether the person can.
pub fn _bans_from_store(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user = V::Undef;
    v_user = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 2 /* user */))? } else { V::None };
    if !rt::isa(&v_user, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(self::_bans_of(&[v_user.clone()])?);
}
static SIG__bans_from_store: rt::Sig = rt::Sig { name: "_bans_from_store", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// What one person avoids, from their own record of allergies, condition and diet.
pub fn _bans_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_facts = a[0].clone();
    let mut v_banned = V::Undef;
    let mut v_item = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_condition = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_diet = V::Undef;
    v_banned = rt::b(B::set, &[], &[])?;
    if !rt::isa(&v_facts, &[B::dict]) {
        return Ok(v_banned.clone());
    }
    'l813: for x811 in rt::iter(&{ let o812 = rt::get(&v_facts, rt::k(K + 604 /* allergies */))?; if rt::truthy(&o812) { o812 } else { rt::k(K + 19).clone() } })? {
        v_item = x811;
        v_word = rt::lower(&rt::str(&v_item))?;
        let _ = rt::method(&v_banned, "update", &[{ let o814 = rt::get(&rt::g(n::G_FAMILIES), &v_word)?; if rt::truthy(&o814) { o814 } else { rt::set(vec![v_word.clone()])? } }], &[])?;
    }
    'l817: for x815 in rt::iter(&{ let o816 = rt::get(&v_facts, rt::k(K + 605 /* condition */))?; if rt::truthy(&o816) { o816 } else { rt::k(K + 19).clone() } })? {
        v_item = x815;
        v_said = rt::lower(&rt::str(&v_item))?;
        'l819: for x818 in rt::iter(&rt::method(&rt::g(n::G_CONDITION_BANS), "items", &[], &[])?)? {
            let w820 = x818;
            let u820 = rt::unpack(&w820, 2)?;
            v_condition = u820[0].clone();
            v_foods = u820[1].clone();
            if rt::contains(&v_said, &v_condition)? {
                let _ = rt::method(&v_banned, "update", &[v_foods.clone()], &[])?;
            }
        }
    }
    v_diet = rt::lower(&rt::str(&{ let o821 = rt::get(&v_facts, rt::k(K + 606 /* diet */))?; if rt::truthy(&o821) { o821 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::contains(rt::k(K + 607), &v_diet)? {
        let _ = rt::method(&v_banned, "update", &[rt::g(n::G_NO_MEAT_DIET)], &[])?;
    } else {
        if rt::contains(rt::k(K + 608), &v_diet)? {
            let _ = rt::method(&v_banned, "update", &[rt::bit_or(&rt::bit_or(&rt::g(n::G_NO_MEAT_DIET), &rt::g(n::G_DAIRY))?, &rt::g(n::G_EGGS))?], &[])?;
        } else {
            if rt::truthy(&rt::method(&v_diet, "startswith", &[rt::k(K + 609 /* no  */).clone()], &[])?) {
                v_word = rt::strip(&rt::slice(&v_diet, &V::Int(3), &V::None, &V::None)?)?;
                let _ = rt::method(&v_banned, "update", &[{ let o822 = rt::get(&rt::g(n::G_FAMILIES), &v_word)?; if rt::truthy(&o822) { o822 } else { rt::set(vec![v_word.clone()])? } }], &[])?;
            }
        }
    }
    return Ok(v_banned.clone());
}
static SIG__bans_of: rt::Sig = rt::Sig { name: "_bans_of", params: &["facts"], positional: 1, vararg: false, kwarg: false };

/// The families the person named outright, which is not every family they touch.
///
/// A ban on shellfish reaches the word "prawn", and the word "prawn" is also in the meat family,
/// so intersecting the families alone would say a shellfish allergy is a meat one. The name the
/// person used is the one that decides.
pub fn _named_families(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    return Ok(V::set({ let mut t823 = rt::Set::default();
    for x824 in rt::iter(&rt::g(n::G_BAN_SAY))? {
    let u825 = rt::unpack(&x824, 2)?;
    let v_family = u825[0].clone();
    let v_name = u825[1].clone();
    if !rt::contains(&v_banned, &v_name)? { continue; }
    let y823 = v_family.clone();
    rt::set_put(&mut t823, y823)?;
    }
t823 }));
}
static SIG__named_families: rt::Sig = rt::Sig { name: "_named_families", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// The names of what they avoid, in the order the families are listed.
///
/// A ban on meat already covers the shellfish in it, so a person who avoids meat is not also
/// told they avoid shellfish: that lists the same food twice and reads like a machine.
pub fn _bans_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_names = V::Undef;
    v_named = self::_named_families(&[v_banned.clone()])?;
    v_names = V::list({ let mut l826: Vec<V> = Vec::new();
    for x827 in rt::iter(&rt::g(n::G_BAN_SAY))? {
    let u828 = rt::unpack(&x827, 2)?;
    let v_family = u828[0].clone();
    let v_name = u828[1].clone();
    if !rt::contains(&v_named, &v_family)? { continue; }
    l826.push(v_name.clone());
    }
l826 });
    if !rt::truthy(&v_names) {
        v_names = V::list({ let mut l829: Vec<V> = Vec::new();
        for x830 in rt::iter(&rt::g(n::G_BAN_SAY))? {
        let u831 = rt::unpack(&x830, 2)?;
        let v_family = u831[0].clone();
        let v_name = u831[1].clone();
        if !rt::meets(&v_family, &v_banned)? { continue; }
        l829.push(v_name.clone());
        }
l829 });
    }
    if (rt::contains(&v_names, rt::k(K + 610 /* meat */))? && rt::contains(&v_names, rt::k(K + 611 /* shellfish */))?) {
        let _ = rt::method(&v_names, "remove", &[rt::k(K + 611 /* shellfish */).clone()], &[])?;
    }
    if (rt::contains(&v_names, rt::k(K + 610 /* meat */))? && rt::contains(&v_names, rt::k(K + 612 /* fish */))?) {
        let _ = rt::method(&v_names, "remove", &[rt::k(K + 612 /* fish */).clone()], &[])?;
    }
    return Ok(v_names.clone());
}
static SIG__bans_said: rt::Sig = rt::Sig { name: "_bans_said", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// The record of the person the line is about, when the store keeps one, or None.
///
/// A named relation is the guest it names ("can my wife eat pesto" is the wife's record). A line
/// that only points with a pronoun means the one guest on record: with two of them there is no
/// way to tell which one is meant, and a guess about an allergy is the one guess not worth
/// making.
pub fn _the_guest(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_others = V::Undef;
    let mut v_low = V::Undef;
    let mut v_named = V::Undef;
    v_others = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 613 /* others */))? } else { V::None };
    if (!rt::isa(&v_others, &[B::list]) || !rt::truthy(&v_others)) {
        return Ok(V::None);
    }
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o832 = v_text.clone(); if rt::truthy(&o832) { o832 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_named = V::list({ let mut l833: Vec<V> = Vec::new();
    for x834 in rt::iter(&v_others)? {
    let v_other = x834;
    if !(rt::isa(&v_other, &[B::dict]) && rt::truthy(&rt::get(&v_other, rt::k(K + 614 /* who */))?) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::b(B::re_escape, &[rt::lower(&rt::str(&rt::index(&v_other, rt::k(K + 614 /* who */))?))?], &[])?)?, rt::k(K + 141 /* \\b */))?, v_low.clone()], &[])?)) { continue; }
    l833.push(v_other.clone());
    }
l833 });
    if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        return Ok(rt::index(&v_named, &V::Int(0))?);
    }
    if rt::truthy(&v_named) {
        return Ok(V::None);
    }
    return Ok(if (rt::eq(&V::int(rt::len(&v_others)?), &V::Int(1)) && rt::isa(&rt::index(&v_others, &V::Int(0))?, &[B::dict])) { rt::index(&v_others, &V::Int(0))? } else { V::None });
}
static SIG__the_guest: rt::Sig = rt::Sig { name: "_the_guest", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// A food we know the bought version of, longest phrase first, or None.
///
/// Chocolate is not something you make at home, so it is not in the recipe table, and "can she
/// eat chocolate" is still a label question for a nut allergy.
pub fn _food_may(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_size = V::Undef;
    let mut v_start = V::Undef;
    let mut v_phrase = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o835 = v_text.clone(); if rt::truthy(&o835) { o835 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    'l837: for x836 in rt::iter(rt::k(K + 595))? {
        v_size = x836;
        'l839: for x838 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &v_size)?, &V::Int(1))?], &[])?)? {
            v_start = x838;
            v_phrase = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_words, &v_start, &rt::add(&v_start, &v_size)?, &V::None)?], &[])?;
            if rt::contains(&rt::g(n::G_MAY_HAVE), &v_phrase)? {
                return Ok(v_phrase.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__food_may: rt::Sig = rt::Sig { name: "_food_may", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "Can she eat pesto" answered from her record, or None so the entries answer it.
pub fn _someones_else_can_eat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_guest = V::Undef;
    let mut v_said = V::Undef;
    let mut v_food = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_answer = V::Undef;
    v_guest = self::_the_guest(&[v_memory.clone(), v_line.clone()])?;
    if !rt::truthy(&v_guest) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::get(&v_guest, rt::k(K + 604 /* allergies */))?) || rt::truthy(&rt::get(&v_guest, rt::k(K + 605 /* condition */))?)) {
        return Ok(V::None);
    }
    v_said = rt::join(rt::k(K + 10 /*   */), { let mut l840: Vec<V> = Vec::new();
    for x841 in rt::iter(&rt::method(&v_match, "groups", &[], &[])?)? {
    let v_part = x841;
    if !rt::truthy(&v_part) { continue; }
    l840.push(rt::str(&{ let o842 = v_part.clone(); if rt::truthy(&o842) { o842 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l840 })?;
    v_food = { let o843 = self::_food_named(&[v_said.clone()])?; if rt::truthy(&o843) { o843 } else { self::_food_may(&[v_said.clone()])? } };
    if !rt::truthy(&v_food) {
        return Ok(V::None);
    }
    v_banned = self::_bans_of(&[v_guest.clone()])?;
    if !rt::truthy(&v_banned) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_record_says_lactose(&[v_guest.clone()])?) && !{ let mut r844 = false;
    'g844: for x845 in rt::iter(&rt::g(n::G__NOT_LACTOSE_WORDS))? {
    let v_word = x845;
    if rt::contains(&rt::lower(&v_said)?, &v_word)? { r844 = true; break 'g844; }
    }
r844 }) {
        v_answer = self::_lactose_answer(&[v_food.clone(), v_said.clone()])?;
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    return Ok(self::_not_for_them(&[v_food.clone(), v_banned.clone(), v_guest.clone(), v_said.clone()])?);
}
static SIG__someones_else_can_eat: rt::Sig = rt::Sig { name: "_someones_else_can_eat", params: &["match", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// The answer to "can my wife eat pesto" from her own record.
///
/// Two answers: a plain no when the dish's own recipe has what they avoid, and the label check
/// when the bought one often does. A food that is neither keeps the answer the entries give it,
/// because "can he eat cake" gets the icing and the decorations from the allergy entry and a
/// one-line yes would be the thinner reply.
pub fn _not_for_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    let mut v_banned = a[1].clone();
    let mut v_guest = a[2].clone();
    let mut v_text = a[3].clone();
    let mut v_named = V::Undef;
    let mut v_who = V::Undef;
    let mut v_them = V::Undef;
    let mut v_named_here = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_said = V::Undef;
    let mut v_may = V::Undef;
    let mut v_family = V::Undef;
    let mut v_what = V::Undef;
    v_named = self::_named_as(&[v_text.clone(), v_food.clone()])?;
    v_who = rt::lower(&rt::strip(&rt::str(&{ let o846 = rt::get(&{ let o848 = v_guest.clone(); if rt::truthy(&o848) { o848 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 614 /* who */))?; if rt::truthy(&o846) { o846 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    v_them = if rt::truthy(&v_who) { rt::add(rt::k(K + 615 /* your  */), &v_who)? } else { rt::k(K + 616 /* them */).clone() };
    v_named_here = self::_named_families(&[v_banned.clone()])?;
    v_hits = V::list({ let mut l849: Vec<V> = Vec::new();
    for x850 in rt::iter(&rt::g(n::G_ANY_FAMILY))? {
    let v_family = x850;
    if !(rt::meets(&v_family, &rt::method(&rt::g(n::G_MADE_OF), "get", &[v_food.clone(), rt::b(B::frozenset, &[], &[])?], &[])?)? && rt::meets(&v_family, &v_banned)?) { continue; }
    l849.push(v_family.clone());
    }
l849 });
    let _ = rt::method(&v_hits, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["family"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_named_here = v_named_here.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_family = a[0].clone();
    Ok(if rt::contains(&v_named_here, &v_family)? { V::Int(0) } else { V::Int(1) })
}) })])?;
    if rt::truthy(&v_hits) {
        v_said = rt::index(&rt::index(&rt::g(n::G_FAMILY_SAY), &rt::b(B::id, &[rt::index(&v_hits, &V::Int(0))?], &[])?)?, &V::Int(0))?;
        if rt::truthy(&self::_is_plural(&[v_food.clone()])?) {
            v_said = rt::b(B::re_sub, &[rt::k(K + 617 /* \\bis\\b */).clone(), rt::k(K + 618 /* are */).clone(), v_said.clone()], &[])?;
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 619 /* No:  */), &v_named)?, rt::k(K + 10 /*   */))?, &v_said)?, rt::k(K + 620 /* , so it is off the table for  */))?, &v_them)?, rt::k(K + 621 /* . A pack or a menu that says  */))?, &rt::method(&rt::g(n::G_FREE_OF), "get", &[rt::b(B::id, &[rt::index(&v_hits, &V::Int(0))?], &[])?, rt::k(K + 622 /* free from it */).clone()], &[])?)?, rt::k(K + 623 /*  is the only check that settles it. */))?);
    }
    v_may = V::list({ let mut l851: Vec<V> = Vec::new();
    for x852 in rt::iter(&rt::g(n::G_ANY_FAMILY))? {
    let v_family = x852;
    if !(rt::meets(&v_family, &rt::method(&rt::g(n::G_MAY_HAVE), "get", &[v_food.clone(), rt::b(B::frozenset, &[], &[])?], &[])?)? && rt::meets(&v_family, &v_banned)?) { continue; }
    l851.push(v_family.clone());
    }
l851 });
    if !rt::truthy(&v_may) {
        return Ok(V::None);
    }
    v_family = rt::index(&v_may, &V::Int(0))?;
    v_what = if rt::is(&v_family, &rt::g(n::G_NUTS)) { rt::k(K + 624 /* nuts */).clone() } else { rt::method(&rt::g(n::G_BAN_SAY_NAME), "get", &[rt::b(B::id, &[v_family.clone()], &[])?, rt::k(K + 625 /* it */).clone()], &[])? };
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&v_named, "capitalize", &[], &[])?, rt::k(K + 626 /*  can be made without  */))?, &v_what)?, rt::k(K + 627 /* , but the bought or restaurant version often has  */))?, &if rt::eq_str(&v_what, "nuts") { rt::k(K + 616 /* them */).clone() } else { rt::k(K + 625 /* it */).clone() })?, rt::k(K + 628 /*  in, so for  */))?, &v_them)?, rt::k(K + 629 /*  the pack or the menu has to say  */))?, &rt::method(&rt::g(n::G_FREE_OF), "get", &[rt::b(B::id, &[v_family.clone()], &[])?, rt::k(K + 622 /* free from it */).clone()], &[])?)?, rt::k(K + 630 /* . */))?);
}
static SIG__not_for_them: rt::Sig = rt::Sig { name: "_not_for_them", params: &["food", "banned", "guest", "text"], positional: 4, vararg: false, kwarg: false };

/// The foods a line is made of, when it is made of nothing else, or none.
///
/// A line of more than seven words is a sentence about something, and a word of its own beyond
/// the pointing ("what about **using** pesto") is that sentence, so neither is claimed here.
pub fn _foods_a_line_points_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_may = V::Undef;
    let mut v_spare = V::Undef;
    let mut v_left = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o853 = v_line.clone(); if rt::truthy(&o853) { o853 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(7))?) {
        return Ok(V::list(vec![]));
    }
    v_foods = self::_foods_named(&[v_line.clone()])?;
    if !rt::truthy(&v_foods) {
        v_may = self::_food_may(&[v_line.clone()])?;
        return Ok(if rt::truthy(&v_may) { V::list(vec![v_may.clone()]) } else { V::list(vec![]) });
    }
    v_spare = rt::b(B::set, &[rt::split(&rt::method(rt::k(K + 10 /*   */), "join", &[v_foods.clone()], &[])?)?], &[])?;
    v_left = V::list({ let mut l854: Vec<V> = Vec::new();
    for x855 in rt::iter(&v_words)? {
    let v_word = x855;
    if !(!rt::contains(&v_spare, &v_word)? && !rt::contains(&rt::g(n::G__POINTING), &v_word)?) { continue; }
    l854.push(v_word.clone());
    }
l854 });
    if rt::truthy(&v_left) {
        return Ok(V::list(vec![]));
    }
    if { let mut r856 = false;
    'g856: for x857 in rt::iter(&v_words)? {
    let v_word = x857;
    if rt::contains(&rt::g(n::G__LEAVE_IT_OUT), &v_word)? { r856 = true; break 'g856; }
    }
r856 } {
        return Ok(V::list(vec![]));
    }
    return Ok(v_foods.clone());
}
static SIG__foods_a_line_points_at: rt::Sig = rt::Sig { name: "_foods_a_line_points_at", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A follow-up that names only a food, answered from the condition on file, or None.
///
/// "My son is allergic to nuts" then "what about pesto" is one question, and the answer is the
/// no that "can he eat pesto" already gets: the recipe for a pesto is the one thing this line
/// must not be answered with. The store keeps the guest and what they cannot have, so the same
/// record answers both shapes.
///
/// Only a food whose own recipe is made of what they avoid is claimed here: that is the line
/// where the recipe would put the ingredient they cannot have on the plate. A food that is
/// merely one a shop often adds it to ("what about cake" for a nut allergy) keeps the entry on
/// labels and icing, because a one-line check says less than that does. A line naming two foods
/// is a dish ("a peanut butter sandwich") unless exactly one of them is one they cannot have.
pub fn pointed_at_a_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_guest = V::Undef;
    let mut v_guest_bans = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_banned = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_line = rt::str(&{ let o859 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o859) { o859 } else { { let o858 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o858) { o858 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_foods = self::_foods_a_line_points_at(&[v_line.clone()])?;
    if !rt::truthy(&v_foods) {
        return Ok(V::None);
    }
    v_guest = self::_the_guest(&[v_memory.clone(), v_line.clone()])?;
    v_guest_bans = if rt::truthy(&v_guest) { self::_bans_of(&[v_guest.clone()])? } else { rt::b(B::frozenset, &[], &[])? };
    if rt::truthy(&v_guest_bans) {
        v_hits = V::list({ let mut l860: Vec<V> = Vec::new();
        for x861 in rt::iter(&v_foods)? {
        let v_food = x861;
        if !(rt::contains(&rt::g(n::G_MADE_OF), &v_food)? && rt::truthy(&self::_bans_it(&[v_food.clone(), v_guest_bans.clone()])?)) { continue; }
        l860.push(v_food.clone());
        }
l860 });
        return Ok(if rt::eq(&V::int(rt::len(&v_hits)?), &V::Int(1)) { self::_not_for_them(&[rt::index(&v_hits, &V::Int(0))?, v_guest_bans.clone(), v_guest.clone(), v_line.clone()])? } else { V::None });
    }
    v_banned = self::_bans_for(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::truthy(&self::_bans_said(&[v_banned.clone()])?) {
        return Ok(V::None);
    }
    v_hits = V::list({ let mut l862: Vec<V> = Vec::new();
    for x863 in rt::iter(&v_foods)? {
    let v_food = x863;
    if !(rt::contains(&rt::g(n::G_MADE_OF), &v_food)? && rt::truthy(&self::_bans_it(&[v_food.clone(), v_banned.clone()])?)) { continue; }
    l862.push(v_food.clone());
    }
l862 });
    return Ok(if rt::eq(&V::int(rt::len(&v_hits)?), &V::Int(1)) { self::_one_food_answer(&[rt::index(&v_hits, &V::Int(0))?, v_banned.clone(), v_line.clone(), V::Bool(false)])? } else { V::None });
}
static SIG_pointed_at_a_food: rt::Sig = rt::Sig { name: "pointed_at_a_food", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// A yes or no about one food, from what the person has said they avoid, or None.
///
/// "Can I eat satay?" a turn after a peanut allergy is a question about peanuts, and the store
/// holds that, so the reply says no and what to have instead. Only a line that asks in the first
/// person, only a food whose recipe is known, and only once they have said what they avoid: an
/// ordinary "can i eat raw eggs" is the food entry's question, not this one.
pub fn suits_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said_here = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_about_them = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_named_foods = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_line = rt::str(&{ let o865 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o865) { o865 } else { { let o864 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o864) { o864 } else { rt::k(K + 1 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G_EAT_ANY), "search", &[v_line.clone()], &[])?) {
        v_said_here = V::list({ let mut l866: Vec<V> = Vec::new();
        for x867 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::lower(&v_line)?], &[])?)? {
        let v_word = x867;
        if !!rt::contains(&rt::g(n::G_EAT_ANY_WORDS), &v_word)? { continue; }
        l866.push(v_word.clone());
        }
l866 });
        if rt::truthy(&v_said_here) {
            return Ok(V::None);
        }
        v_banned = self::_bans_for(&[v_understood.clone(), v_memory.clone()])?;
        if !rt::truthy(&self::_bans_said(&[v_banned.clone()])?) {
            return Ok(V::None);
        }
        return Ok(self::_any_meal(&[v_banned.clone()])?);
    }
    v_about_them = rt::method(&rt::g(n::G_EAT_ASK_THEM), "search", &[v_line.clone()], &[])?;
    if rt::truthy(&v_about_them) {
        return Ok(self::_someones_else_can_eat(&[v_about_them.clone(), v_line.clone(), v_memory.clone()])?);
    }
    v_pointed = self::pointed_at_a_food(&[v_understood.clone(), v_memory.clone()])?;
    if rt::truthy(&v_pointed) {
        return Ok(v_pointed.clone());
    }
    v_banned = self::_bans_for(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::truthy(&self::_bans_said(&[v_banned.clone()])?) {
        return Ok(V::None);
    }
    v_asked = { let o868 = rt::method(&rt::g(n::G_EAT_ASK), "search", &[v_line.clone()], &[])?; if rt::truthy(&o868) { o868 } else { rt::method(&rt::g(n::G_EAT_ASK_IF), "search", &[v_line.clone()], &[])? } };
    v_bare = V::Bool(false);
    if !rt::truthy(&v_asked) {
        if (!rt::truthy(&rt::method(&rt::g(n::G_EAT_ASK_BARE), "search", &[v_line.clone()], &[])?) || rt::contains(&rt::lower(&v_line)?, rt::k(K + 631 /* still */))?) {
            return Ok(V::None);
        }
        v_asked = rt::method(&rt::g(n::G_EAT_ASK_BARE), "search", &[v_line.clone()], &[])?;
        v_bare = V::Bool(true);
    }
    if rt::truthy(&v_asked) {
        v_named_foods = self::_foods_named(&[rt::method(&v_asked, "group", &[V::Int(0)], &[])?])?;
        if !rt::truthy(&v_named_foods) {
            return Ok(V::None);
        }
        if rt::gt(&V::int(rt::len(&rt::b(B::set, &[v_named_foods.clone()], &[])?)?), &V::Int(1))? {
            v_named_foods = V::list({ let mut l869: Vec<V> = Vec::new();
            for x870 in rt::iter(&v_named_foods)? {
            let v_food = x870;
            if !rt::truthy(&self::_bans_it(&[v_food.clone(), v_banned.clone()])?) { continue; }
            l869.push(v_food.clone());
            }
l869 });
            if !rt::truthy(&v_named_foods) {
                return Ok(V::None);
            }
        }
        return Ok(self::_one_food_answer(&[rt::index(&v_named_foods, &V::Int(0))?, v_banned.clone(), rt::method(&v_asked, "group", &[V::Int(0)], &[])?, v_bare.clone()])?);
    }
    return Ok(V::None);
}
static SIG_suits_them: rt::Sig = rt::Sig { name: "suits_them", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// A dish the person is only thinking of, checked against what they avoid, or None.
///
/// "i was thinking of a satay" is the same question as "can i eat satay" said as a plan, and a
/// no is the answer they need. Only a no: a dish they can have is the plan's own answer, and a
/// concrete suggestion that respects their ban ("i fancy a chicken curry" -> chickpea curry) is
/// a better answer than a check, so this is asked only where no entry answered the line.
pub fn considered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_considering = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_food = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_line = rt::str(&{ let o872 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o872) { o872 } else { { let o871 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o871) { o871 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_considering = rt::method(&rt::g(n::G_FANCY_ASK), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_considering) {
        return Ok(V::None);
    }
    v_banned = self::_bans_for(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::truthy(&self::_bans_said(&[v_banned.clone()])?) {
        return Ok(V::None);
    }
    v_food = self::_food_they_avoid(&[self::_foods_named(&[rt::slice(&v_line, &rt::method(&v_considering, "end", &[], &[])?, &V::None, &V::None)?])?, v_banned.clone()])?;
    if rt::is_none(&v_food) {
        return Ok(V::None);
    }
    return Ok(self::_one_food_answer(&[v_food.clone(), v_banned.clone(), v_line.clone(), V::Bool(false)])?);
}
static SIG_considered: rt::Sig = rt::Sig { name: "considered", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The families the line itself says this food is free of, or nothing.
///
/// "is lactose free milk ok" was a no about dairy for somebody who is lactose intolerant, and
/// "is gluten free bread ok" is the same shape: the words in front of the food say what is not in
/// it, and an answer that reads only the food's own recipe takes away the one thing they can
/// have. Only the word in front counts, because "milk from a lactose free farm" says nothing.
pub fn _free_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_food = a[1].clone();
    let mut v_phrase = V::Undef;
    let mut v_match = V::Undef;
    v_text = rt::method(&rt::method(&rt::lower(&rt::str(&{ let o873 = v_text.clone(); if rt::truthy(&o873) { o873 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 584 /* ’ */).clone(), rt::k(K + 585 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 146 /* - */).clone(), rt::k(K + 10 /*   */).clone()], &[])?;
    v_phrase = rt::join(rt::k(K + 588 /* \\s+ */), { let mut l874: Vec<V> = Vec::new();
    for x875 in rt::iter(&rt::split(&v_food)?)? {
    let v_part = x875;
    l874.push(rt::b(B::re_escape, &[v_part.clone()], &[])?);
    }
l874 })?;
    'l877: for x876 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 632 /* \\b([a-z]+)\\s+free\\s+ */), &v_phrase)?, rt::k(K + 141 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x876;
        if rt::contains(&rt::g(n::G_FREE_OF), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)? {
            return Ok(rt::index(&rt::g(n::G_FREE_OF), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
        }
    }
    'l879: for x878 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&v_phrase, rt::k(K + 633 /* \\s+(?:is\\s+|are\\s+)?([a-z]+)\\s+free\\b */))?, v_text.clone()], &[])?)? {
        v_match = x878;
        if rt::contains(&rt::g(n::G_FREE_OF), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)? {
            return Ok(rt::index(&rt::g(n::G_FREE_OF), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
        }
    }
    return Ok(rt::b(B::frozenset, &[], &[])?);
}
static SIG__free_of: rt::Sig = rt::Sig { name: "_free_of", params: &["text", "food"], positional: 2, vararg: false, kwarg: false };

/// True when a food's usual recipe is made of something the person avoids.
pub fn _bans_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    let mut v_banned = a[1].clone();
    return Ok(V::Bool({ let mut r880 = false;
    'g880: for x881 in rt::iter(&rt::g(n::G_ANY_FAMILY))? {
    let v_family = x881;
    if (rt::meets(&v_family, &rt::index(&rt::g(n::G_MADE_OF), &v_food)?)? && rt::meets(&v_family, &v_banned)?) { r880 = true; break 'g880; }
    }
r880 }));
}
static SIG__bans_it: rt::Sig = rt::Sig { name: "_bans_it", params: &["food", "banned"], positional: 2, vararg: false, kwarg: false };

/// The food in the line the ban actually reaches, or None.
///
/// A line can name a safe food beside the one that is not ("a salad with cheese"), and the
/// answer is about the food they cannot have.
pub fn _food_they_avoid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named_foods = a[0].clone();
    let mut v_banned = a[1].clone();
    let mut v_food = V::Undef;
    'l883: for x882 in rt::iter(&v_named_foods)? {
        v_food = x882;
        if rt::truthy(&self::_bans_it(&[v_food.clone(), v_banned.clone()])?) {
            return Ok(v_food.clone());
        }
    }
    return Ok(V::None);
}
static SIG__food_they_avoid: rt::Sig = rt::Sig { name: "_food_they_avoid", params: &["named_foods", "banned"], positional: 2, vararg: false, kwarg: false };

/// What a lactose intolerance can have of this food, or None for a food with no milk in it.
pub fn _lactose_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    let mut v_text = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__LACTOSE_FREE_ASK), "search", &[rt::str(&{ let o884 = v_text.clone(); if rt::truthy(&o884) { o884 } else { rt::k(K + 1 /*  */).clone() } })], &[])?) {
        return Ok(rt::k(K + 634).clone());
    }
    if rt::contains(&rt::g(n::G__LACTOSE_SAYS), &v_food)? {
        return Ok(rt::index(&rt::g(n::G__LACTOSE_SAYS), &v_food)?);
    }
    if rt::meets(&rt::g(n::G_DAIRY), &rt::method(&rt::g(n::G_MADE_OF), "get", &[v_food.clone(), rt::b(B::frozenset, &[], &[])?], &[])?)? {
        return Ok(rt::k(K + 635).clone());
    }
    return Ok(V::None);
}
static SIG__lactose_answer: rt::Sig = rt::Sig { name: "_lactose_answer", params: &["food", "text"], positional: 2, vararg: false, kwarg: false };

/// The yes or no about one food, from the families its usual recipe is made of.
pub fn _one_food_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_food = a[0].clone();
    let mut v_banned = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_bare = a[3].clone();
    let mut v_avoid = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_made_of = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_named_here = V::Undef;
    let mut v_what = V::Undef;
    let mut v_named = V::Undef;
    let mut v_them = V::Undef;
    let mut v_said = V::Undef;
    let mut v_swap = V::Undef;
    v_avoid = self::_bans_said(&[v_banned.clone()])?;
    if rt::contains(&v_banned, rt::k(K + 591 /* lactose */))? {
        v_answer = self::_lactose_answer(&[v_food.clone(), v_text.clone()])?;
        if rt::truthy(&v_answer) {
            return Ok(v_answer.clone());
        }
    }
    v_made_of = rt::sub(&rt::index(&rt::g(n::G_MADE_OF), &v_food)?, &self::_free_of(&[v_text.clone(), v_food.clone()])?)?;
    v_hits = V::list({ let mut l885: Vec<V> = Vec::new();
    for x886 in rt::iter(&rt::g(n::G_ANY_FAMILY))? {
    let v_family = x886;
    if !(rt::meets(&v_family, &v_made_of)? && rt::meets(&v_family, &v_banned)?) { continue; }
    l885.push(v_family.clone());
    }
l885 });
    v_named_here = self::_named_families(&[v_banned.clone()])?;
    let _ = rt::method(&v_hits, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["family"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_named_here = v_named_here.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_family = a[0].clone();
    Ok(if rt::contains(&v_named_here, &v_family)? { V::Int(0) } else { V::Int(1) })
}) })])?;
    if (rt::truthy(&v_bare) && !rt::truthy(&v_hits)) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_hits) {
        if (rt::contains(&rt::g(n::G_FISH), &v_food)? && rt::contains(&v_named_here, &rt::g(n::G_MEAT))? && !rt::contains(&v_named_here, &rt::g(n::G_FISH))?) {
            return Ok(rt::g(n::G_FISH_SPLIT));
        }
        if rt::eq(&V::int(rt::len(&v_avoid)?), &V::Int(1)) {
            v_what = rt::index(&v_avoid, &V::Int(0))?;
        } else {
            v_what = rt::add(&rt::add(&rt::method(rt::k(K + 163 /* ,  */), "join", &[rt::slice(&v_avoid, &V::None, &V::Int(-1), &V::None)?], &[])?, rt::k(K + 175 /*  or  */))?, &rt::index(&v_avoid, &V::Int(-1))?)?;
        }
        v_named = self::_named_as(&[v_text.clone(), v_food.clone()])?;
        if (rt::eq_str(&v_food, "honey") && rt::le(&rt::const_set(rt::k(K + 637), true), &v_banned)?) {
            return Ok(rt::k(K + 638).clone());
        }
        if rt::truthy(&v_made_of) {
            v_them = if rt::contains(rt::k(K + 639), &v_what)? { rt::k(K + 616 /* them */).clone() } else { rt::k(K + 625 /* it */).clone() };
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 640 /* Nothing in  */), &v_named)?, rt::k(K + 641 /*  needs  */))?, &v_what)?, rt::k(K + 642 /* , but a bought one can have  */))?, &v_them)?, rt::k(K + 643 /*  in - check the label. */))?);
        }
        if (rt::contains(&v_avoid, rt::k(K + 644 /* gluten */))? && rt::contains(&rt::g(n::G_NOT_SETTLED_BY_THE_RECIPE), &v_food)?) {
            return Ok(rt::index(&rt::g(n::G_NOT_SETTLED_BY_THE_RECIPE), &v_food)?);
        }
        if rt::truthy(&self::_is_plural(&[v_food.clone()])?) {
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 645 /* Yes:  */), &v_named)?, rt::k(K + 646 /*  have no  */))?, &v_what)?, rt::k(K + 647 /*  in them, so they are fine for you. */))?);
        }
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 645 /* Yes:  */), &v_named)?, rt::k(K + 648 /*  has no  */))?, &v_what)?, rt::k(K + 649 /*  in it, so it is fine for you. */))?);
    }
    let w887 = rt::index(&rt::g(n::G_FAMILY_SAY), &rt::b(B::id, &[rt::index(&v_hits, &V::Int(0))?], &[])?)?;
    let u887 = rt::unpack(&w887, 2)?;
    v_said = u887[0].clone();
    v_swap = u887[1].clone();
    v_named = self::_named_as(&[v_text.clone(), v_food.clone()])?;
    if (rt::contains(&rt::index(&v_hits, &V::Int(0))?, &v_food)? && rt::contains(&rt::g(n::G_SELF_SAY), &rt::b(B::id, &[rt::index(&v_hits, &V::Int(0))?], &[])?)?) {
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 619 /* No:  */), &rt::index(&rt::g(n::G_SELF_SAY), &rt::b(B::id, &[rt::index(&v_hits, &V::Int(0))?], &[])?)?)?, rt::k(K + 650 /* , and it is off the table for you.  */))?, &rt::method(&rt::index(&v_swap, &V::Int(0))?, "upper", &[], &[])?)?, &rt::slice(&v_swap, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 630 /* . */))?);
    }
    if rt::truthy(&self::_is_plural(&[v_food.clone()])?) {
        v_said = rt::b(B::re_sub, &[rt::k(K + 617 /* \\bis\\b */).clone(), rt::k(K + 618 /* are */).clone(), v_said.clone()], &[])?;
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 619 /* No:  */), &v_named)?, rt::k(K + 10 /*   */))?, &v_said)?, rt::k(K + 651 /* , and that is off the table for you.  */))?, &rt::method(&rt::index(&v_swap, &V::Int(0))?, "upper", &[], &[])?)?, &rt::slice(&v_swap, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 630 /* . */))?);
}
static SIG__one_food_answer: rt::Sig = rt::Sig { name: "_one_food_answer", params: &["food", "banned", "text", "bare"], positional: 4, vararg: false, kwarg: false };

/// What a meal idea leaves out when a bare "no meat" is all the person has said.
///
/// The split in suits_them is for a yes/no question about fish. A suggestion is not that: an
/// idea that offers tuna to someone who has just said they do not eat meat is worse than the
/// idea the split protects, so a meal leaves both families out.
pub fn _no_meat_also_means_fish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    return Ok(if rt::meets(&rt::g(n::G_MEAT), &v_banned)? { rt::bit_or(&v_banned, &rt::g(n::G_FISH))? } else { v_banned.clone() });
}
static SIG__no_meat_also_means_fish: rt::Sig = rt::Sig { name: "_no_meat_also_means_fish", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// True when an idea needs, or tells them to add, a food the eater avoids.
pub fn _bans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    let mut v_idea = a[1].clone();
    let mut v_banned = a[2].clone();
    let mut v_name = V::Undef;
    let mut v_text = V::Undef;
    'l889: for x888 in rt::iter(&v_names)? {
        v_name = x888;
        if rt::contains(&v_banned, &v_name)? {
            return Ok(V::Bool(true));
        }
        if { let mut r890 = false;
        'g890: for x891 in rt::iter(&rt::split(&v_name)?)? {
        let v_part = x891;
        if rt::contains(&v_banned, &v_part)? { r890 = true; break 'g890; }
        }
r890 } {
            return Ok(V::Bool(true));
        }
    }
    v_text = rt::lower(&v_idea)?;
    return Ok(V::Bool({ let mut r892 = false;
    'g892: for x893 in rt::iter(&v_banned)? {
    let v_word = x893;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 141 /* \\b */))?, v_text.clone()], &[])?) { r892 = true; break 'g892; }
    }
r892 }));
}
static SIG__bans: rt::Sig = rt::Sig { name: "_bans", params: &["names", "idea", "banned"], positional: 3, vararg: false, kwarg: false };

/// Whether the food at a position in `text` is named to say what replaces it.
pub fn _a_swap_not_a_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_word = a[2].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_before = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &rt::g(n::G_SWAP_WINDOW))?], &[])?, &v_at, &V::None)?;
    v_after = rt::slice(&v_text, &rt::add(&v_at, &V::int(rt::len(&v_word)?))?, &rt::add(&rt::add(&v_at, &V::int(rt::len(&v_word)?))?, &rt::g(n::G_SWAP_WINDOW))?, &V::None)?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_SWAP_BEFORE), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SWAP_AFTER), "match", &[v_after.clone()], &[])?))));
}
static SIG__a_swap_not_a_dish: rt::Sig = rt::Sig { name: "_a_swap_not_a_dish", params: &["text", "at", "word"], positional: 3, vararg: false, kwarg: false };

/// The foods from `words` a piece of text names, as the words it used.
///
/// A dairy word counts only when it is the dairy: `NOT_THE_DAIRY` steps over "oat milk" and
/// "peanut butter", and "butter beans" is a bean.
pub fn _says_a_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_match = V::Undef;
    v_found = V::list(vec![]);
    'l895: for x894 in rt::iter(&v_words)? {
        v_word = x894;
        'l897: for x896 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 652 /* (?:s|es)?\\b */))?, v_text.clone(), V::Int(2)], &[])?)? {
            v_match = x896;
            if (rt::contains(&rt::g(n::G_DAIRY_SAYS), &v_word)? && rt::truthy(&rt::method(&rt::g(n::G_NOT_THE_DAIRY), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?)) {
                continue 'l897;
            }
            if (rt::eq_str(&v_word, "butter") && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 654 /* \\s+beans?\\b */).clone(), rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, V::Int(2)], &[])?)) {
                continue 'l897;
            }
            if rt::truthy(&self::_a_swap_not_a_dish(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "group", &[V::Int(0)], &[])?])?) {
                continue 'l897;
            }
            let _ = rt::method(&v_found, "append", &[v_word.clone()], &[])?;
            break 'l897;
        }
    }
    return Ok(v_found.clone());
}
static SIG__says_a_food: rt::Sig = rt::Sig { name: "_says_a_food", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// What the person themselves does not eat, from the store and from the turns.
///
/// A module outside this one answers with a row written for everyone, so it needs the same
/// reading of a diet that the meal tables use. Everything here is optional: a memory with no
/// store and no line is a person with no bans, which is the answer for every line that is not
/// about food.
pub fn avoids(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_read = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { rt::get(&v_memory, rt::k(K + 655 /* understood */))? };
    if !rt::isa(&v_read, &[B::dict]) {
        v_read = V::dict(rt::Dict::default());
    }
    let r899: Result<(), rt::Exc> = 't899: {
        return Ok(rt::tr!('t899, rt::b(B::frozenset, &[rt::tr!('t899, self::_bans_for(&[v_read.clone(), v_memory.clone()]))], &[])));
        Ok(())
    };
    if let Err(e899) = r899 {
        {
            return Ok(rt::b(B::frozenset, &[], &[])?);
        }
    }
    unreachable!();
}
static SIG_avoids: rt::Sig = rt::Sig { name: "avoids", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The family a word names, singular or plural: "nuts" is NUTS, "peanuts" is NUTS.
pub fn _family_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_key = V::Undef;
    v_word = rt::lower(&rt::strip(&rt::str(&{ let o900 = v_word.clone(); if rt::truthy(&o900) { o900 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_word) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    'l902: for x901 in rt::iter(&V::tuple(vec![v_word.clone(), if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() }]))? {
        v_key = x901;
        if rt::contains(&rt::g(n::G_FAMILIES), &v_key)? {
            return Ok(rt::b(B::set, &[rt::index(&rt::g(n::G_FAMILIES), &v_key)?], &[])?);
        }
    }
    return Ok(rt::set(vec![v_word.clone()])?);
}
static SIG__family_of: rt::Sig = rt::Sig { name: "_family_of", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// What the person the chat is *about* cannot eat, when that is somebody else.
///
/// avoids() is the person in front of us on purpose: "can i eat satay" after "my son is allergic
/// to peanuts" is not a no about them. But a long chat about packing a daughter's lunch is about
/// her, and the store keeps her allergies apart (memory["others"]) with the person the chat is
/// about already named (memory["person"]). Without this the card for her lunch was checked
/// against nobody, and a snack list headed "nuts, fruit, yoghurt" came back to a family who had
/// just said nuts are off the table.
///
/// Only allergies: a diet or a condition said about somebody else is theirs to be asked about,
/// and a card rewritten free of meat because a guest is vegetarian is answering about the guest.
pub fn avoids_for_the_one_talked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_person = V::Undef;
    let mut v_who = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_record = V::Undef;
    let mut v_item = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_person = rt::get(&v_memory, rt::k(K + 656 /* person */))?;
    if !rt::isa(&v_person, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_who = rt::lower(&rt::strip(&rt::str(&{ let o903 = rt::get(&v_person, rt::k(K + 614 /* who */))?; if rt::truthy(&o903) { o903 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_who) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_banned = rt::b(B::set, &[], &[])?;
    'l906: for x904 in rt::iter(&{ let o905 = rt::get(&v_memory, rt::k(K + 613 /* others */))?; if rt::truthy(&o905) { o905 } else { rt::k(K + 19).clone() } })? {
        v_record = x904;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l906;
        }
        if !rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o907 = rt::get(&v_record, rt::k(K + 614 /* who */))?; if rt::truthy(&o907) { o907 } else { rt::k(K + 1 /*  */).clone() } }))?)?, &v_who) {
            continue 'l906;
        }
        'l910: for x908 in rt::iter(&{ let o909 = rt::get(&v_record, rt::k(K + 604 /* allergies */))?; if rt::truthy(&o909) { o909 } else { rt::k(K + 19).clone() } })? {
            v_item = x908;
            let z911 = self::_family_of(&[v_item.clone()])?;
            rt::ior(&mut v_banned, &z911)?;
        }
        break 'l906;
    }
    return Ok(rt::b(B::frozenset, &[v_banned.clone()], &[])?);
}
static SIG_avoids_for_the_one_talked_about: rt::Sig = rt::Sig { name: "avoids_for_the_one_talked_about", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The recipe words to check a reply against, for what this person avoids.
pub fn _the_banned_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    if (rt::meets(&rt::g(n::G_MEAT), &v_banned)? || rt::meets(&rt::g(n::G_FISH), &v_banned)?) {
        let z912 = rt::g(n::G_MEAT_SAYS);
        rt::ior(&mut v_words, &z912)?;
    }
    if rt::meets(&rt::g(n::G_FISH), &v_banned)? {
        let z913 = rt::g(n::G_FISH_SAYS);
        rt::ior(&mut v_words, &z913)?;
    }
    if (rt::meets(&rt::g(n::G_DAIRY), &v_banned)? && !rt::contains(&v_banned, rt::k(K + 591 /* lactose */))?) {
        let z914 = rt::g(n::G_DAIRY_SAYS);
        rt::ior(&mut v_words, &z914)?;
    }
    if rt::meets(&rt::g(n::G_EGGS), &v_banned)? {
        let z915 = rt::g(n::G_EGG_SAYS);
        rt::ior(&mut v_words, &z915)?;
    }
    if rt::meets(&rt::g(n::G_NUTS), &v_banned)? {
        let z916 = rt::g(n::G_NUT_SAYS);
        rt::ior(&mut v_words, &z916)?;
    }
    if rt::meets(&rt::g(n::G_SHELLFISH), &v_banned)? {
        let z917 = rt::g(n::G_SHELLFISH_SAYS);
        rt::ior(&mut v_words, &z917)?;
    }
    return Ok(rt::b(B::frozenset, &[v_words.clone()], &[])?);
}
static SIG__the_banned_words: rt::Sig = rt::Sig { name: "_the_banned_words", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// `pattern.sub`, on the clauses of `text` that are not already saying the swap.
pub fn _rewritten_outside_swaps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = a[1].clone();
    let mut v_swap = a[2].clone();
    let mut v_leave = a[3].clone();
    let mut v_parts = V::Undef;
    let mut v_i = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 657 /* ([.!?:]\\s+|,\\s+) */).clone(), v_text.clone()], &[])?;
    'l919: for x918 in rt::iter(&rt::b(B::range, &[V::Int(0), V::int(rt::len(&v_parts)?), V::Int(2)], &[])?)? {
        v_i = x918;
        if (!rt::truthy(&rt::method(&rt::g(n::G_SWAP_CLAUSE), "search", &[rt::index(&v_parts, &v_i)?], &[])?) && !(rt::truthy(&v_leave) && rt::truthy(&rt::method(&v_leave, "search", &[rt::index(&v_parts, &v_i)?], &[])?))) {
            let w920 = rt::method(&v_pattern, "sub", &[v_swap.clone(), rt::index(&v_parts, &v_i)?], &[])?;
            rt::set_index(&v_parts, &v_i, w920)?;
        }
    }
    return Ok(rt::method(rt::k(K + 1 /*  */), "join", &[v_parts.clone()], &[])?);
}
static SIG__rewritten_outside_swaps: rt::Sig = rt::Sig { name: "_rewritten_outside_swaps", params: &["text", "pattern", "swap", "leave"], positional: 4, vararg: false, kwarg: false };

/// The banned words a reply offers, not the ones it warns about.
///
/// An answer about an allergen has to name it: "nothing in the satay needs shellfish, but a
/// bought one can have it in - check the label" is the most careful thing the bot says, and
/// reading the word "shellfish" as the food served threw it away. A sentence that names the food
/// and also tells the person to look at the label, ask, or avoid it is doing the job; a sentence
/// that just lists it is not.
pub fn _uncautioned(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_fresh = V::Undef;
    let mut v_sentence = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_CAUTION_SAID), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::b(B::set, &[self::_says_a_food(&[v_text.clone(), v_words.clone()])?], &[])?);
    }
    v_fresh = rt::b(B::set, &[], &[])?;
    'l922: for x921 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 658 /* (?<=[.!?])\\s+ */).clone(), v_text.clone()], &[])?)? {
        v_sentence = x921;
        if rt::truthy(&rt::method(&rt::g(n::G_CAUTION_SAID), "search", &[v_sentence.clone()], &[])?) {
            continue 'l922;
        }
        let z923 = rt::b(B::set, &[self::_says_a_food(&[v_sentence.clone(), v_words.clone()])?], &[])?;
        rt::ior(&mut v_fresh, &z923)?;
    }
    return Ok(v_fresh.clone());
}
static SIG__uncautioned: rt::Sig = rt::Sig { name: "_uncautioned", params: &["text", "words"], positional: 2, vararg: false, kwarg: false };

/// The reply with a nut substitution swapped out, when that settles the whole reply.
///
/// A card that explains what to use instead ("oat, soya or almond milk") is one word away from
/// being usable. A card that is *about* the nut ("peanut butter is a decent everyday food ... buy
/// one whose only ingredients are peanuts") is not: swapping its first words gave a reply that
/// recommended sunflower seed butter and told a peanut-allergic person to buy a jar of peanuts.
/// So a swap is kept only when nothing nutty is left afterwards.
pub fn _nut_swapped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_banned = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_swapped = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_swap = V::Undef;
    if (!rt::meets(&rt::g(n::G_NUTS), &v_banned)? || !rt::truthy(&self::_a_nut_swap_is_safe(&[v_text.clone(), v_line.clone()])?)) {
        return Ok(v_text.clone());
    }
    v_swapped = v_text.clone();
    'l925: for x924 in rt::iter(&rt::g(n::G_NUT_SWAPS))? {
        let w926 = x924;
        let u926 = rt::unpack(&w926, 2)?;
        v_pattern = u926[0].clone();
        v_swap = u926[1].clone();
        v_swapped = self::_rewritten_outside_swaps(&[v_swapped.clone(), v_pattern.clone(), v_swap.clone(), V::None])?;
    }
    if (rt::eq(&v_swapped, &v_text) || rt::truthy(&self::names_a_banned_food(&[v_swapped.clone(), v_banned.clone(), v_line.clone()])?)) {
        return Ok(v_text.clone());
    }
    return Ok(v_swapped.clone());
}
static SIG__nut_swapped: rt::Sig = rt::Sig { name: "_nut_swapped", params: &["text", "banned", "line"], positional: 3, vararg: false, kwarg: false };

/// A nut named to rule it out, or asked about by name, is not a substitution to rewrite.
///
/// "No: peanut butter is made with nuts, so it is off the table for your son" is the answer, and
/// swapping the words inside it gave "sunflower seed butter is made with nuts". A card that
/// explains what to use instead ("oat, soya or almond milk") is the one place the word is a
/// substitution rather than the subject.
pub fn _a_nut_swap_is_safe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = a[1].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_SAYS_THE_FOOD_IS_OUT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_says_a_food(&[rt::str(&{ let o927 = v_line.clone(); if rt::truthy(&o927) { o927 } else { rt::k(K + 1 /*  */).clone() } }), rt::g(n::G_NUT_SAYS)])?)));
}
static SIG__a_nut_swap_is_safe: rt::Sig = rt::Sig { name: "_a_nut_swap_is_safe", params: &["text", "line"], positional: 2, vararg: false, kwarg: false };

/// The reply with somebody else's allergen taken out, or None when that cannot be done.
///
/// The bans of a person who is not the one talking only ever *rule a reply out*: nobody asked for
/// a card rewritten around a guest's diet, and rewriting one around a guest's allergy turned "ice
/// cream is made with milk, so it is off the table for your daughter" into "made with plant
/// milk". The one swap that is safe is the nut that sits in a substitution ("oat, soya or almond
/// milk"), which is the word the card would have said differently anyway.
pub fn fitted_for_the_one_talked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_banned = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_text = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?) || !rt::truthy(&v_banned)) {
        return Ok(v_reply.clone());
    }
    v_text = v_reply.clone();
    v_text = self::_nut_swapped(&[rt::method(&rt::g(n::G_DIET_VARIANTS), "get", &[rt::strip(&v_text)?, v_text.clone()], &[])?, v_banned.clone(), v_line.clone()])?;
    if rt::truthy(&self::names_a_banned_food(&[v_text.clone(), v_banned.clone(), v_line.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_text.clone());
}
static SIG_fitted_for_the_one_talked_about: rt::Sig = rt::Sig { name: "fitted_for_the_one_talked_about", params: &["reply", "banned", "line"], positional: 3, vararg: false, kwarg: false };

/// Whether the reply serves a food somebody in this chat cannot eat.
pub fn names_a_banned_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_banned = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_said_already = V::Undef;
    let mut v_left = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?) || !rt::truthy(&v_banned)) {
        return Ok(V::Bool(false));
    }
    v_words = self::_the_banned_words(&[v_banned.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_said_already = rt::b(B::set, &[self::_says_a_food(&[rt::str(&{ let o928 = v_line.clone(); if rt::truthy(&o928) { o928 } else { rt::k(K + 1 /*  */).clone() } }), v_words.clone()])?], &[])?;
    let z929 = V::set({ let mut t930 = rt::Set::default();
    for x931 in rt::iter(&v_said_already)? {
    let v_word = x931;
    if !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) { continue; }
    let y930 = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    rt::set_put(&mut t930, y930)?;
    }
t930 });
    rt::ior(&mut v_said_already, &z929)?;
    v_left = V::list({ let mut l932: Vec<V> = Vec::new();
    for x933 in rt::iter(&self::_uncautioned(&[v_reply.clone(), v_words.clone()])?)? {
    let v_word = x933;
    if !(!rt::contains(&v_said_already, &v_word)? && !rt::contains(&v_said_already, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) { continue; }
    l932.push(v_word.clone());
    }
l932 });
    return Ok(V::Bool(rt::truthy(&v_left)));
}
static SIG_names_a_banned_food: rt::Sig = rt::Sig { name: "names_a_banned_food", params: &["reply", "banned", "line"], positional: 3, vararg: false, kwarg: false };

/// The reply, fitted to what this person eats, or None when it cannot be fitted.
///
/// A reply that names a food the person avoids is not an answer to them however good the rest
/// of it is: "im vegan" then "what can i do with a cabbage" was answered "fry it in butter", and
/// a vegetarian's cabbage was "fried with chopped bacon or smoked sausage". The choosing above
/// only reads the rows it picks from, and the rows are written for everyone.
///
/// Three things, in order. A dairy word that has an everyday swap is swapped, because "softened
/// in butter" and "softened in oil" are the same instruction - except where the word is not the
/// dairy at all ("peanut butter", "butter beans", "coconut milk"). What is left that the person
/// cannot eat is then looked for again, and the reply is handed back as unusable - the caller
/// tries the row below it rather than serving a food they said no to.
///
/// A food the line itself named is not a fault: a vegetarian asking how to cook bacon for other
/// people is asking about bacon, and the answer has to say it. Gluten is not checked here at
/// all: its words are the names of the food ("bread", "flour"), so the line and the answer share
/// them, and the gluten-free readers already answer that family.
pub fn fits_the_diet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_banned = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_line_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_swap = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said_already = V::Undef;
    let mut v_left = V::Undef;
    let mut v_nuts_only = V::Undef;
    let mut v_said = V::Undef;
    let mut v_without = V::Undef;
    let mut v_first = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?) || !rt::truthy(&v_banned)) {
        return Ok(v_reply.clone());
    }
    v_text = v_reply.clone();
    v_line_words = rt::b(B::set, &[self::_says_a_food(&[rt::str(&{ let o934 = v_line.clone(); if rt::truthy(&o934) { o934 } else { rt::k(K + 1 /*  */).clone() } }), rt::bit_or(&rt::b(B::set, &[self::_the_banned_words(&[v_banned.clone()])?], &[])?, &rt::b(B::set, &[rt::g(n::G_GLUTEN_WORDS)], &[])?)?])?], &[])?;
    if rt::meets(&rt::g(n::G_GLUTEN), &v_banned)? {
        'l936: for x935 in rt::iter(&rt::g(n::G_GLUTEN_SWAPS))? {
            let w937 = x935;
            let u937 = rt::unpack(&w937, 3)?;
            v_word = u937[0].clone();
            v_pattern = u937[1].clone();
            v_swap = u937[2].clone();
            if !rt::contains(&v_line_words, &v_word)? {
                v_text = self::_rewritten_outside_swaps(&[v_text.clone(), v_pattern.clone(), v_swap.clone(), rt::g(n::G_GLUTEN_FREE_ALREADY)])?;
            }
        }
    }
    v_words = self::_the_banned_words(&[v_banned.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(v_text.clone());
    }
    if rt::truthy(&self::_ask_about_the_food(&[rt::lower(&rt::str(&{ let o938 = v_line.clone(); if rt::truthy(&o938) { o938 } else { rt::k(K + 1 /*  */).clone() } }))?, V::int(rt::len(&rt::str(&{ let o939 = v_line.clone(); if rt::truthy(&o939) { o939 } else { rt::k(K + 1 /*  */).clone() } }))?)])?) {
        return Ok(v_text.clone());
    }
    v_said_already = rt::b(B::set, &[self::_says_a_food(&[rt::str(&{ let o940 = v_line.clone(); if rt::truthy(&o940) { o940 } else { rt::k(K + 1 /*  */).clone() } }), v_words.clone()])?], &[])?;
    let z941 = V::set({ let mut t942 = rt::Set::default();
    for x943 in rt::iter(&v_said_already)? {
    let v_word = x943;
    if !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) { continue; }
    let y942 = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    rt::set_put(&mut t942, y942)?;
    }
t942 });
    rt::ior(&mut v_said_already, &z941)?;
    v_left = V::list({ let mut l944: Vec<V> = Vec::new();
    for x945 in rt::iter(&self::_uncautioned(&[v_text.clone(), v_words.clone()])?)? {
    let v_word = x945;
    if !(!rt::contains(&v_said_already, &v_word)? && !rt::contains(&v_said_already, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) { continue; }
    l944.push(v_word.clone());
    }
l944 });
    if !rt::truthy(&v_left) {
        return Ok(v_text.clone());
    }
    v_nuts_only = { let o946 = rt::bit_and(&rt::g(n::G_NUTS), &v_banned)?; if !rt::truthy(&o946) { o946 } else { V::Bool(!rt::truthy(&rt::sub(&v_banned, &rt::g(n::G_NUTS))?)) } };
    if (rt::meets(&rt::g(n::G_MEAT), &v_banned)? || rt::meets(&rt::g(n::G_FISH), &v_banned)? || rt::truthy(&v_nuts_only)) {
        v_text = rt::method(&rt::g(n::G_DIET_VARIANTS), "get", &[rt::strip(&v_text)?, v_text.clone()], &[])?;
    }
    if (rt::meets(&rt::g(n::G_DAIRY), &v_banned)? && !rt::contains(&v_banned, rt::k(K + 591 /* lactose */))? && !rt::truthy(&rt::method(&rt::g(n::G_PLANT_SAID), "search", &[v_text.clone()], &[])?)) {
        'l948: for x947 in rt::iter(&rt::g(n::G_DAIRY_SWAPS))? {
            let w949 = x947;
            let u949 = rt::unpack(&w949, 2)?;
            v_pattern = u949[0].clone();
            v_swap = u949[1].clone();
            v_text = self::_rewritten_outside_swaps(&[v_text.clone(), v_pattern.clone(), v_swap.clone(), V::None])?;
        }
    }
    v_text = self::_nut_swapped(&[v_text.clone(), v_banned.clone(), v_line.clone()])?;
    v_said = self::_says_a_food(&[v_text.clone(), v_words.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_PLANT_SAID), "search", &[v_text.clone()], &[])?) {
        v_said = V::list({ let mut l950: Vec<V> = Vec::new();
        for x951 in rt::iter(&v_said)? {
        let v_word = x951;
        if !(!rt::contains(&rt::g(n::G_DAIRY_SAYS), &v_word)? && !rt::contains(&rt::g(n::G_EGG_SAYS), &v_word)? && !rt::contains(&rt::g(n::G_MEAT_SAYS), &v_word)? && !rt::contains(&rt::g(n::G_FISH_SAYS), &v_word)?) { continue; }
        l950.push(v_word.clone());
        }
l950 });
    }
    v_left = V::list({ let mut l952: Vec<V> = Vec::new();
    for x953 in rt::iter(&v_said)? {
    let v_word = x953;
    if !!rt::contains(&v_said_already, &v_word)? { continue; }
    l952.push(v_word.clone());
    }
l952 });
    if !rt::truthy(&v_left) {
        return Ok(v_text.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SUBSTITUTE_ASK), "search", &[rt::lower(&rt::str(&{ let o954 = v_line.clone(); if rt::truthy(&o954) { o954 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?) {
        return Ok(v_text.clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SAYS_THE_FOOD_IS_OUT), "search", &[v_text.clone()], &[])?) {
        return Ok(v_text.clone());
    }
    v_without = self::_the_card_without_that_sentence(&[v_text.clone(), v_left.clone(), v_words.clone()])?;
    if rt::truthy(&v_without) {
        return Ok(v_without.clone());
    }
    v_first = rt::index(&rt::b(B::re_split, &[rt::k(K + 658 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_text)?], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    if !rt::truthy(&V::list({ let mut l955: Vec<V> = Vec::new();
    for x956 in rt::iter(&self::_says_a_food(&[v_first.clone(), v_words.clone()])?)? {
    let v_word = x956;
    if !(rt::contains(&v_left, &v_word)? || rt::contains(&v_left, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) { continue; }
    l955.push(v_word.clone());
    }
l955 })) {
        return Ok(v_text.clone());
    }
    return Ok(V::None);
}
static SIG_fits_the_diet: rt::Sig = rt::Sig { name: "fits_the_diet", params: &["reply", "banned", "line"], positional: 3, vararg: false, kwarg: false };

/// `text` with the parts that name a food they cannot eat taken out, or None.
///
/// A recipe is one long sentence, so the unit is the clause rather than the sentence: fried rice
/// is "heat a little oil, add the cold rice and fry it hard, **then** push it aside and scramble
/// an egg in the gap". Taking the egg's clause out leaves the dish, and the person who said they
/// are vegan gets the rice instead of "that's beyond what I know well".
///
/// Only when there is a card left: something has to have been dropped, and what stays has to be
/// most of the text, or the answer is a fragment rather than a dish.
pub fn _the_card_without_that_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_left = a[1].clone();
    let mut v_words = a[2].clone();
    let mut v_bits = V::Undef;
    let mut v_keep = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_index = V::Undef;
    let mut v_part = V::Undef;
    let mut v_names = V::Undef;
    let mut v_said = V::Undef;
    v_bits = rt::b(B::re_split, &[rt::k(K + 659 /* ([.!?]+\\s+|;\\s+|,\\s+(?:then|and)\\s+) */).clone(), rt::strip(&rt::str(&v_text))?], &[])?;
    v_keep = V::list(vec![]);
    v_dropped = V::Int(0);
    'l958: for x957 in rt::iter(&rt::b(B::range, &[V::Int(0), V::int(rt::len(&v_bits)?), V::Int(2)], &[])?)? {
        v_index = x957;
        v_part = rt::index(&v_bits, &v_index)?;
        v_names = self::_says_a_food(&[v_part.clone(), v_words.clone()])?;
        if rt::truthy(&V::list({ let mut l959: Vec<V> = Vec::new();
        for x960 in rt::iter(&v_names)? {
        let v_word = x960;
        if !(rt::contains(&v_left, &v_word)? || rt::contains(&v_left, &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) { continue; }
        l959.push(v_word.clone());
        }
l959 })) {
            let z961 = V::Int(1);
            rt::iadd(&mut v_dropped, &z961)?;
            continue 'l958;
        }
        let _ = rt::method(&v_keep, "append", &[v_part.clone()], &[])?;
    }
    if (!rt::truthy(&v_dropped) || !rt::truthy(&v_keep)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::index(&v_keep, &V::Int(0))?, "strip", &[rt::k(K + 660 /*  ,.;: */).clone()], &[])?) || !rt::is(&rt::index(&v_keep, &V::Int(0))?, &rt::index(&v_bits, &V::Int(0))?)) {
        return Ok(V::None);
    }
    v_said = rt::join(rt::k(K + 163 /* ,  */), { let mut l962: Vec<V> = Vec::new();
    for x963 in rt::iter(&rt::b(B::enumerate, &[v_keep.clone()], &[])?)? {
    let u964 = rt::unpack(&x963, 2)?;
    let v_index = u964[0].clone();
    let v_part = u964[1].clone();
    if !rt::truthy(&rt::method(&v_part, "strip", &[rt::k(K + 660 /*  ,.;: */).clone()], &[])?) { continue; }
    l962.push(if rt::truthy(&v_index) { rt::lower(&rt::method(&v_part, "strip", &[rt::k(K + 660 /*  ,.;: */).clone()], &[])?)? } else { rt::method(&v_part, "strip", &[rt::k(K + 661 /*  ,; */).clone()], &[])? });
    }
l962 })?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if (rt::lt(&V::int(rt::len(&v_said)?), &V::Int(40))? || rt::lt(&V::int(rt::len(&v_said)?), &rt::mul(&V::Float(0.55), &V::int(rt::len(&rt::strip(&rt::str(&v_text))?)?))?)?) {
        return Ok(V::None);
    }
    v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
    return Ok(if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 662).clone()], &[])?) { v_said.clone() } else { rt::add(&v_said, rt::k(K + 630 /* . */))? });
}
static SIG__the_card_without_that_sentence: rt::Sig = rt::Sig { name: "_the_card_without_that_sentence", params: &["text", "left", "words"], positional: 3, vararg: false, kwarg: false };

/// The default list, changed only when the line has ruled an everyday dinner out.
pub fn _any_meal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    let mut v_egg = V::Undef;
    let mut v_cheese = V::Undef;
    if rt::meets(&rt::g(n::G_GLUTEN), &v_banned)? {
        v_egg = if rt::meets(&rt::const_set(rt::k(K + 663), false), &v_banned)? { rt::k(K + 1 /*  */).clone() } else { rt::k(K + 664 /*  and an egg */).clone() };
        v_cheese = if rt::meets(&rt::g(n::G_DAIRY), &v_banned)? { rt::k(K + 665 /* hummus */).clone() } else { rt::k(K + 589 /* cheese */).clone() };
        return Ok(rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 666), &v_egg)?, rt::k(K + 667 /* ; a jacket potato with beans and  */))?, &v_cheese)?, rt::k(K + 668))?);
    }
    if rt::meets(&rt::const_set(rt::k(K + 663), false), &v_banned)? {
        if rt::meets(&rt::g(n::G_DAIRY), &v_banned)? {
            return Ok(rt::k(K + 669).clone());
        }
        return Ok(rt::k(K + 670).clone());
    }
    if rt::le(&rt::g(n::G_MEAT), &v_banned)? {
        return Ok(rt::k(K + 671).clone());
    }
    return Ok(rt::g(n::G_ANY_MEAL));
}
static SIG__any_meal: rt::Sig = rt::Sig { name: "_any_meal", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// Cauliflower rice, and the low-carb reason people ask for it in the same sentence.
pub fn _cauliflower_rice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_method = V::Undef;
    v_words = V::set({ let mut t965 = rt::Set::default();
    for x966 in rt::iter(&{ let o967 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o967) { o967 } else { V::list(vec![]) } })? {
    let v_word = x966;
    let y965 = self::_fold(&[rt::str(&v_word)])?;
    rt::set_put(&mut t965, y965)?;
    }
t965 });
    v_method = rt::k(K + 672).clone();
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 673), true))? {
        return Ok(rt::add(rt::k(K + 674), &v_method)?);
    }
    return Ok(v_method.clone());
}
static SIG__cauliflower_rice: rt::Sig = rt::Sig { name: "_cauliflower_rice", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True for "a recipe for <dish>" where the dish is not food the kitchen knows.
///
/// The meal entry's key admits `recipe`, because "need a cheap recipe with chickpeas" is a
/// meal question. It also admits "need a recipe for shortbread", which is a question about
/// shortbread and nothing the table can make, so that one gets the honest hedge. An
/// ingredient the pantry knows stays a meal question ("recipe with mince", "recipe for beans").
pub fn _recipe_for_unknown_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_lowered = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_food_words = V::Undef;
    v_match = rt::b(B::re_search, &[rt::k(K + 675 /* \\brecipe\\b(?:\\s+(?:for|of|to make))?\\s+(.*)$ */).clone(), v_lowered.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_tail = rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    if !rt::truthy(&v_tail) {
        return Ok(V::Bool(false));
    }
    if { let mut r968 = false;
    'g968: for x969 in rt::iter(&v_tail)? {
    let v_word = x969;
    if rt::contains(rt::k(K + 676), &v_word)? { r968 = true; break 'g968; }
    }
r968 } {
        return Ok(V::Bool(false));
    }
    v_food_words = rt::slice(&V::list({ let mut l970: Vec<V> = Vec::new();
    for x971 in rt::iter(&v_tail)? {
    let v_word = x971;
    if !!rt::contains(&rt::g(n::G__NOT_A_DISH), &v_word)? { continue; }
    l970.push(v_word.clone());
    }
l970 }), &V::None, &V::Int(3), &V::None)?;
    if !rt::truthy(&v_food_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r972 = true;
    'g972: for x973 in rt::iter(&v_food_words)? {
    let v_word = x973;
    if !(!rt::contains(&rt::g(n::G__INGREDIENT_WORDS), &v_word)? && !rt::contains(&rt::g(n::G__FOOD), &v_word)?) { r972 = false; break 'g972; }
    }
r972 }));
}
static SIG__recipe_for_unknown_dish: rt::Sig = rt::Sig { name: "_recipe_for_unknown_dish", params: &["lowered"], positional: 1, vararg: false, kwarg: false };

/// One idea cut to its opening sentence.
///
/// Two ideas side by side have to stay a short answer: "got mince and rice" is two lines of
/// cooking, not two paragraphs. The whole idea is still there when it answers on its own.
pub fn _first_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_idea = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 658 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_idea)?], &[("maxsplit", V::Int(1))])?;
    return Ok(if rt::truthy(&v_parts) { rt::index(&v_parts, &V::Int(0))? } else { v_idea.clone() });
}
static SIG__first_sentence: rt::Sig = rt::Sig { name: "_first_sentence", params: &["idea"], positional: 1, vararg: false, kwarg: false };

/// True when the food named has already been cooked: a leftover question, not a recipe.
pub fn _leftover(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_clean = a[1].clone();
    return Ok(V::Bool(({ let mut r976 = false;
    'g976: for x977 in rt::iter(&v_folded)? {
    let v_word = x977;
    if rt::contains(&rt::g(n::G_LEFTOVER_WORDS), &v_word)? { r976 = true; break 'g976; }
    }
r976 } || { let mut r978 = false;
    'g978: for x979 in rt::iter(&rt::g(n::G_LEFTOVER_PHRASES))? {
    let v_phrase = x979;
    if rt::contains(&v_clean, &v_phrase)? { r978 = true; break 'g978; }
    }
r978 })));
}
static SIG__leftover: rt::Sig = rt::Sig { name: "_leftover", params: &["folded", "clean"], positional: 2, vararg: false, kwarg: false };

/// A bag of dried beans wants the soak and the time; a pan that will not soften wants why.
///
/// Old beans and early acid are the two reasons a bean stays hard however long it cooks, and
/// "can I skip the soaking" is a different answer again (the two-minute boil and the hour in
/// the water), so this reads the line instead of putting all three in one card.
pub fn _pulses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = self::_words_and_text(&[v_understood.clone()])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__PULSES_FRESH), "search", &[v_said.clone()], &[])?) && !rt::contains(&v_said, rt::k(K + 677 /* split peas */))? && !rt::truthy(&rt::method(&rt::g(n::G__PULSES_DRIED), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PULSES_TIN), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__PULSES_HARD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PULSES_APPLIANCE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__PULSES_KIDNEY), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PULSES_HARD), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 678).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PULSES_NO_SOAK), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 679).clone());
    }
    return Ok(rt::k(K + 680).clone());
}
static SIG__pulses: rt::Sig = rt::Sig { name: "_pulses", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Lentils by colour, because the times and the texture are the whole question.
pub fn _lentils(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(rt::k(K + 681).clone());
}
static SIG__lentils: rt::Sig = rt::Sig { name: "_lentils", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether the line names a food the pantry has a row for under that very word, and the
/// dish about to be sent never says it.
///
/// The dish table files the charcuterie together, so "what can I make with chorizo" was
/// answered "do a bacon and egg hash" - a dish with no chorizo in it, about a food the person
/// had not mentioned - while the pantry held a chorizo idea all along. Ham, kale, hummus and
/// bean sprouts went the same way (bacon hash, a spinach frittata, a chickpea curry, beans on
/// toast). A food is answered under its own name when the pantry has one for it: the idea for
/// the food beats the idea for the group it was filed with.
///
/// Only for a line that names one food, and only when the reply does not say the word: "what
/// can I make with chicken breast" is answered about chicken and that is the same food.
pub fn _keeps_its_own_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_idea = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "meals")?;
    v_words = V::list({ let mut l980: Vec<V> = Vec::new();
    for x981 in rt::iter(&{ let o982 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o982) { o982 } else { rt::k(K + 19).clone() } })? {
    let v_word = x981;
    l980.push(self::_fold(&[v_word.clone()])?);
    }
l980 });
    v_named = V::list(vec![]);
    'l984: for x983 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w985 = x983;
        let u985 = rt::unpack(&w985, 2)?;
        v_place = u985[0].clone();
        v_word = u985[1].clone();
        if !rt::eq(&rt::get(&rt::g(n::G__INGREDIENT_WORDS), &v_word)?, &rt::method(&rt::g(n::G__INGREDIENT_WORDS), "get", &[v_word.clone(), v_word.clone()], &[])?) {
            continue 'l984;
        }
        v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &v_word)?;
        if (rt::truthy(&v_name) && rt::eq(&self::_fold(&[v_name.clone()])?, &v_word) && !rt::contains(&v_named, &v_word)?) {
            let _ = rt::method(&v_named, "append", &[v_word.clone()], &[])?;
        }
        if rt::lt(&rt::add(&v_place, &V::Int(1))?, &V::int(rt::len(&v_words)?))? {
            v_pair = rt::add(&rt::add(&v_word, rt::k(K + 10 /*   */))?, &rt::index(&v_words, &rt::add(&v_place, &V::Int(1))?)?)?;
            if (rt::truthy(&rt::get(&rt::g(n::G__INGREDIENT_WORDS), &v_pair)?) && rt::eq(&self::_fold(&[rt::index(&rt::g(n::G__INGREDIENT_WORDS), &v_pair)?])?, &v_pair)) {
                let _ = rt::method(&v_named, "append", &[v_pair.clone()], &[])?;
            }
        }
    }
    if !rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        return Ok(V::Bool(false));
    }
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    if ({ let mut r986 = false;
    'g986: for x987 in rt::iter(&v_words)? {
    let v_word = x987;
    if rt::contains(&rt::g(n::G_LEFTOVER_WORDS), &v_word)? { r986 = true; break 'g986; }
    }
r986 } || { let mut r988 = false;
    'g988: for x989 in rt::iter(&rt::g(n::G_LEFTOVER_PHRASES))? {
    let v_phrase = x989;
    if rt::contains(&v_text, &v_phrase)? { r988 = true; break 'g988; }
    }
r988 }) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::knowledge::meals::_diet_said(&[v_memory.clone(), V::None])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r990 = false;
    'g990: for x991 in rt::iter(rt::k(K + 682))? {
    let v_marker = x991;
    if rt::contains(&v_text, &{ let mut s992 = String::new(); rt::push_str(&mut s992, &v_marker); s992.push_str(" "); rt::push_str(&mut s992, &rt::index(&v_named, &V::Int(0))?); V::from(s992) })? { r990 = true; break 'g990; }
    }
r990 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&crate::knowledge::meals::_is_the_ruled_out_food(&[rt::index(&v_named, &V::Int(0))?, rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?])?) {
        return Ok(V::Bool(false));
    }
    v_said = V::list({ let mut l993: Vec<V> = Vec::new();
    for x994 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::lower(&v_idea)?], &[])?)? {
    let v_word = x994;
    l993.push(self::_fold(&[v_word.clone()])?);
    }
l993 });
    return Ok(V::Bool(!rt::contains(&v_said, &rt::index(&v_named, &V::Int(0))?)?));
}
static SIG__keeps_its_own_name: rt::Sig = rt::Sig { name: "_keeps_its_own_name", params: &["memory", "understood", "idea"], positional: 3, vararg: false, kwarg: false };

/// True when the line is about the order or the milk of a brew rather than what to cook.
pub fn _a_brew_not_a_dinner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o995 = v_line.clone(); if rt::truthy(&o995) { o995 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 10 /*   */))?;
    if { let mut r996 = false;
    'g996: for x997 in rt::iter(&rt::g(n::G__ORDER_NOT_A_MEAL))? {
    let v_phrase = x997;
    if rt::contains(&v_low, &{ let mut s998 = String::new(); s998.push_str(" "); rt::push_str(&mut s998, &v_phrase); s998.push_str(" "); V::from(s998) })? { r996 = true; break 'g996; }
    }
r996 } {
        return Ok(V::Bool(true));
    }
    if (!rt::contains(&v_low, rt::k(K + 683 /*  milk  */))? && !rt::truthy(&rt::method(&v_low, "startswith", &[rt::k(K + 308 /*  milk */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r999 = false;
    'g999: for x1000 in rt::iter(&rt::g(n::G__MILK_IN_TEA_NOT_A_MEAL))? {
    let v_phrase = x1000;
    if (rt::contains(&v_low, &{ let mut s1001 = String::new(); s1001.push_str(" "); rt::push_str(&mut s1001, &v_phrase); s1001.push_str(" "); V::from(s1001) })? || rt::contains(&v_low, &{ let mut s1002 = String::new(); s1002.push_str(" "); rt::push_str(&mut s1002, &v_phrase); s1002.push_str("."); V::from(s1002) })?) { r999 = true; break 'g999; }
    }
r999 }));
}
static SIG__a_brew_not_a_dinner: rt::Sig = rt::Sig { name: "_a_brew_not_a_dinner", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks which thing goes in first rather than what to cook.
pub fn _an_order_not_a_dinner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o1003 = v_line.clone(); if rt::truthy(&o1003) { o1003 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 10 /*   */))?;
    return Ok(V::Bool({ let mut r1004 = false;
    'g1004: for x1005 in rt::iter(&rt::g(n::G__ORDER_NOT_A_MEAL))? {
    let v_phrase = x1005;
    if rt::contains(&v_low, &{ let mut s1006 = String::new(); s1006.push_str(" "); rt::push_str(&mut s1006, &v_phrase); s1006.push_str(" "); V::from(s1006) })? { r1004 = true; break 'g1004; }
    }
r1004 }));
}
static SIG__an_order_not_a_dinner: rt::Sig = rt::Sig { name: "_an_order_not_a_dinner", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether a garden row takes this line, so the pantry may stand aside for it.
///
/// Asked of the garden's own entries rather than guessed from the words: the plant table stood
/// down on any plant word, and where the garden had no row the turn landed on an echo. The
/// reading is built here because only the clean line is in hand, which is all the keys need.
pub fn _the_garden_has_this_plant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_reading = V::Undef;
    let _ = rt::import_from(crate::knowledge::garden::ID, "ENTRIES")?;
    v_text = rt::str(&{ let o1007 = v_line.clone(); if rt::truthy(&o1007) { o1007 } else { rt::k(K + 1 /*  */).clone() } });
    v_words = V::tuple({ let mut l1008: Vec<V> = Vec::new();
    for x1009 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 684 /* [^a-z0-9']+ */).clone(), rt::lower(&v_text)?], &[])?)? {
    let v_word = x1009;
    if !rt::truthy(&v_word) { continue; }
    l1008.push(v_word.clone());
    }
l1008 });
    v_reading = { let mut d1010 = rt::Dict::default();
rt::dict_put(&mut d1010, rt::k(K + 6 /* clean */).clone(), v_text.clone())?;
rt::dict_put(&mut d1010, rt::k(K + 7 /* text */).clone(), v_text.clone())?;
rt::dict_put(&mut d1010, rt::k(K + 11 /* words */).clone(), v_words.clone())?;
rt::dict_put(&mut d1010, rt::k(K + 386 /* kind */).clone(), rt::k(K + 685 /* ask */).clone())?;
V::dict(d1010) };
    return Ok(V::Bool(!rt::is_none(&crate::knowledge::lookup::find(&[v_reading.clone(), rt::g(crate::knowledge::garden::n::G_ENTRIES), V::None, V::Bool(false)])?)));
}
static SIG__the_garden_has_this_plant: rt::Sig = rt::Sig { name: "_the_garden_has_this_plant", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// A woody plant that has just been bought: the garden's, even when no row answers yet.
pub fn _a_plant_from_the_shop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(&rt::lower(&rt::str(&{ let o1011 = v_line.clone(); if rt::truthy(&o1011) { o1011 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 585 /* ' */).clone(), rt::k(K + 10 /*   */).clone()], &[])?)?, rt::k(K + 10 /*   */))?;
    return Ok(V::Bool(({ let mut r1015 = false;
    'g1015: for x1016 in rt::iter(&rt::g(n::G__PLANT_WOODY))? {
    let v_word = x1016;
    if rt::contains(&v_low, &{ let mut s1017 = String::new(); s1017.push_str(" "); rt::push_str(&mut s1017, &v_word); s1017.push_str(" "); V::from(s1017) })? { r1015 = true; break 'g1015; }
    }
r1015 } && { let mut r1018 = false;
    'g1018: for x1019 in rt::iter(&rt::g(n::G__PLANT_PURCHASE))? {
    let v_word = x1019;
    if rt::contains(&v_low, &{ let mut s1020 = String::new(); s1020.push_str(" "); rt::push_str(&mut s1020, &v_word); s1020.push_str(" "); V::from(s1020) })? { r1018 = true; break 'g1018; }
    }
r1018 })));
}
static SIG__a_plant_from_the_shop: rt::Sig = rt::Sig { name: "_a_plant_from_the_shop", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about the plant rather than the fruit or the leaf on the plate.
pub fn _a_plant_not_a_dinner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_named = V::Undef;
    let mut v_asked = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(&rt::lower(&rt::str(&{ let o1021 = v_line.clone(); if rt::truthy(&o1021) { o1021 } else { rt::k(K + 1 /*  */).clone() } }))?, "replace", &[rt::k(K + 585 /* ' */).clone(), rt::k(K + 10 /*   */).clone()], &[])?)?, rt::k(K + 10 /*   */))?;
    if !{ let mut r1022 = false;
    'g1022: for x1023 in rt::iter(&rt::g(n::G__PLANT_NOT_A_DINNER))? {
    let v_word = x1023;
    if rt::contains(&v_low, &{ let mut s1024 = String::new(); s1024.push_str(" "); rt::push_str(&mut s1024, &v_word); s1024.push_str(" "); V::from(s1024) })? { r1022 = true; break 'g1022; }
    }
r1022 } {
        return Ok(V::Bool(false));
    }
    if ({ let mut r1025 = false;
    'g1025: for x1026 in rt::iter(&rt::g(n::G__PLANT_KITCHEN_PLANT))? {
    let v_word = x1026;
    if rt::contains(&v_low, &{ let mut s1027 = String::new(); s1027.push_str(" "); rt::push_str(&mut s1027, &v_word); s1027.push_str(" "); V::from(s1027) })? { r1025 = true; break 'g1025; }
    }
r1025 } && { let mut r1028 = false;
    'g1028: for x1029 in rt::iter(rt::k(K + 686))? {
    let v_word = x1029;
    if rt::contains(&v_low, &{ let mut s1030 = String::new(); s1030.push_str(" "); rt::push_str(&mut s1030, &v_word); s1030.push_str(" "); V::from(s1030) })? { r1028 = true; break 'g1028; }
    }
r1028 }) {
        return Ok(V::Bool(false));
    }
    if { let mut r1031 = false;
    'g1031: for x1032 in rt::iter(&rt::g(n::G__PLANT_GARDEN_VERB))? {
    let v_word = x1032;
    if rt::contains(&v_low, &{ let mut s1033 = String::new(); s1033.push_str(" "); rt::push_str(&mut s1033, &v_word); s1033.push_str(" "); V::from(s1033) })? { r1031 = true; break 'g1031; }
    }
r1031 } {
        return Ok({ let o1034 = self::_the_garden_has_this_plant(&[v_line.clone()])?; if rt::truthy(&o1034) { o1034 } else { self::_a_plant_from_the_shop(&[v_line.clone()])? } });
    }
    if { let mut r1035 = false;
    'g1035: for x1036 in rt::iter(&rt::g(n::G__PLANT_BEARS))? {
    let v_phrase = x1036;
    if rt::contains(&v_low, &{ let mut s1037 = String::new(); s1037.push_str(" "); rt::push_str(&mut s1037, &v_phrase); s1037.push_str(" "); V::from(s1037) })? { r1035 = true; break 'g1035; }
    }
r1035 } {
        return Ok(V::Bool(false));
    }
    v_named = rt::b(B::sum, &[rt::generator({ let mut l1038: Vec<V> = Vec::new();
    for x1039 in rt::iter(&rt::g(n::G__PLANT_NOT_A_DINNER))? {
    let v_word = x1039;
    l1038.push(rt::method(&v_low, "count", &[{ let mut s1040 = String::new(); s1040.push_str(" "); rt::push_str(&mut s1040, &v_word); s1040.push_str(" "); V::from(s1040) }], &[])?);
    }
l1038 })], &[])?;
    v_asked = V::Bool(({ let mut r1044 = false;
    'g1044: for x1045 in rt::iter(&rt::g(n::G__PLANT_COOK_ASK))? {
    let v_word = x1045;
    if rt::contains(&v_low, &{ let mut s1046 = String::new(); s1046.push_str(" "); rt::push_str(&mut s1046, &v_word); s1046.push_str(" "); V::from(s1046) })? { r1044 = true; break 'g1044; }
    }
r1044 } || { let mut r1047 = false;
    'g1047: for x1048 in rt::iter(&rt::g(n::G__PLANT_DO_WITH))? {
    let v_word = x1048;
    if rt::contains(&v_low, &{ let mut s1049 = String::new(); s1049.push_str(" "); rt::push_str(&mut s1049, &v_word); s1049.push_str(" "); V::from(s1049) })? { r1047 = true; break 'g1047; }
    }
r1047 }));
    if (rt::truthy(&v_named) && rt::truthy(&v_asked) && rt::ge(&V::int(rt::len(&rt::method(&rt::g(n::G__PLANT_SOURCE), "findall", &[rt::method(&v_low, "replace", &[rt::k(K + 687 /*    */).clone(), rt::k(K + 10 /*   */).clone()], &[])?], &[])?)?), &v_named)?) {
        return Ok(V::Bool(false));
    }
    if { let mut r1050 = false;
    'g1050: for x1051 in rt::iter(&rt::g(n::G__PLANT_COOK_ASK))? {
    let v_word = x1051;
    if rt::contains(&v_low, &{ let mut s1052 = String::new(); s1052.push_str(" "); rt::push_str(&mut s1052, &v_word); s1052.push_str(" "); V::from(s1052) })? { r1050 = true; break 'g1050; }
    }
r1050 } {
        return Ok(V::Bool(false));
    }
    return Ok({ let o1053 = self::_the_garden_has_this_plant(&[v_line.clone()])?; if rt::truthy(&o1053) { o1053 } else { self::_a_plant_from_the_shop(&[v_line.clone()])? } });
}
static SIG__a_plant_not_a_dinner: rt::Sig = rt::Sig { name: "_a_plant_not_a_dinner", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what an animal may eat, rather than what to cook with it.
pub fn _feeding_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o1054 = v_line.clone(); if rt::truthy(&o1054) { o1054 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 10 /*   */))?;
    if { let mut r1055 = false;
    'g1055: for x1056 in rt::iter(&rt::g(n::G_FEEDING_NOT_FOOD))? {
    let v_word = x1056;
    if rt::contains(&v_low, &v_word)? { r1055 = true; break 'g1055; }
    }
r1055 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_FEEDING_EATS), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEEDING_GIVEN), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FEEDING_SAFE_FOR), "search", &[v_low.clone()], &[])?))));
}
static SIG__feeding_ask: rt::Sig = rt::Sig { name: "_feeding_ask", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about somebody's pet rather than about what to cook.
pub fn _pet_not_dinner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_animals = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o1057 = v_line.clone(); if rt::truthy(&o1057) { o1057 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 10 /*   */))?;
    v_animals = V::list({ let mut l1058: Vec<V> = Vec::new();
    for x1059 in rt::iter(&rt::g(n::G_PET_ANIMALS))? {
    let v_animal = x1059;
    if !rt::contains(&v_low, &{ let mut s1060 = String::new(); s1060.push_str(" "); rt::push_str(&mut s1060, &v_animal); s1060.push_str(" "); V::from(s1060) })? { continue; }
    l1058.push(v_animal.clone());
    }
l1058 });
    if !rt::truthy(&v_animals) {
        return Ok(V::Bool(false));
    }
    if { let mut r1061 = false;
    'g1061: for x1062 in rt::iter(&v_animals)? {
    let v_animal = x1062;
    for x1063 in rt::iter(&rt::g(n::G__PET_OWNED))? {
    let v_owner = x1063;
    if rt::contains(&v_low, &{ let mut s1064 = String::new(); s1064.push_str(" "); rt::push_str(&mut s1064, &v_owner); rt::push_str(&mut s1064, &v_animal); s1064.push_str(" "); V::from(s1064) })? { r1061 = true; break 'g1061; }
    }
    }
r1061 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r1065 = false;
    'g1065: for x1066 in rt::iter(&rt::g(n::G__PET_EATING))? {
    let v_verb = x1066;
    if rt::contains(&v_low, &{ let mut s1067 = String::new(); s1067.push_str(" "); rt::push_str(&mut s1067, &v_verb); s1067.push_str(" "); V::from(s1067) })? { r1065 = true; break 'g1065; }
    }
r1065 }));
}
static SIG__pet_not_dinner: rt::Sig = rt::Sig { name: "_pet_not_dinner", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the animal a line names is somebody's own, not the meat on the counter.
pub fn _reads_as_a_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_owned = V::Undef;
    v_low = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&{ let o1068 = v_line.clone(); if rt::truthy(&o1068) { o1068 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 10 /*   */))?;
    if { let mut r1069 = false;
    'g1069: for x1070 in rt::iter(&rt::g(n::G_PET_NOT_FOOD))? {
    let v_marker = x1070;
    if rt::contains(&v_low, &v_marker)? { r1069 = true; break 'g1069; }
    }
r1069 } {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_pet_not_dinner(&[v_line.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_owned = V::Bool({ let mut r1071 = false;
    'g1071: for x1072 in rt::iter(&rt::g(n::G_PET_MEAT_ANIMALS))? {
    let v_animal = x1072;
    if (rt::contains(&v_low, &{ let mut s1073 = String::new(); s1073.push_str("my "); rt::push_str(&mut s1073, &v_animal); s1073.push_str(" "); V::from(s1073) })? || rt::contains(&v_low, &{ let mut s1074 = String::new(); s1074.push_str("our "); rt::push_str(&mut s1074, &v_animal); s1074.push_str(" "); V::from(s1074) })?) { r1071 = true; break 'g1071; }
    }
r1071 });
    return Ok({ let o1075 = v_owned.clone(); if !rt::truthy(&o1075) { o1075 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PET_HOME), "search", &[v_low.clone()], &[])?)) } });
}
static SIG__reads_as_a_pet: rt::Sig = rt::Sig { name: "_reads_as_a_pet", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The answer for a line that names an animal it may own: a pet is not dinner, the meat is.
///
/// "What can i cook with my rabbit in the room" was a braise on main before the pet gate, and a
/// shrug after it. The line can mean either, so the reply says which reading it took and then
/// gives the pantry's cooking for the meat. None when the line is a care question, an animal that
/// has eaten something, or not a line about cooking at all: those have their own answers.
pub fn _pet_or_meat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    let mut v_aliases = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_meat = V::Undef;
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o1076 = v_line.clone(); if rt::truthy(&o1076) { o1076 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !{ let mut r1077 = false;
    'g1077: for x1078 in rt::iter(&rt::g(n::G_PET_COOKING_ASK))? {
    let v_word = x1078;
    if rt::contains(&v_low, &v_word)? { r1077 = true; break 'g1077; }
    }
r1077 } {
        return Ok(V::None);
    }
    if { let mut r1079 = false;
    'g1079: for x1080 in rt::iter(&rt::g(n::G_PET_CARE))? {
    let v_word = x1080;
    if rt::contains(&v_low, &v_word)? { r1079 = true; break 'g1079; }
    }
r1079 } {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_reads_as_a_pet(&[v_low.clone()])?) {
        return Ok(V::None);
    }
    'l1082: for x1081 in rt::iter(&rt::method(&rt::g(n::G_PANTRY), "items", &[], &[])?)? {
        let w1083 = x1081;
        let u1083 = rt::unpack(&w1083, 2)?;
        v_name = u1083[0].clone();
        let w1084 = u1083[1].clone();
        let u1084 = rt::unpack(&w1084, 2)?;
        v_aliases = u1084[0].clone();
        v_idea = u1084[1].clone();
        if !rt::contains(&rt::add(&rt::g(n::G_PET_ANIMALS), &rt::g(n::G_PET_MEAT_ANIMALS))?, &v_name)? {
            continue 'l1082;
        }
        if (!rt::contains(&v_low, &{ let mut s1085 = String::new(); s1085.push_str(" "); rt::push_str(&mut s1085, &v_name); s1085.push_str(" "); V::from(s1085) })? && !rt::contains(&v_low, &{ let mut s1086 = String::new(); s1086.push_str(" "); rt::push_str(&mut s1086, &v_name); s1086.push_str("s "); V::from(s1086) })?) {
            continue 'l1082;
        }
        v_meat = rt::str(&v_idea);
        let w1087 = rt::method(&v_meat, "partition", &[rt::k(K + 688 /* :  */).clone()], &[])?;
        let u1087 = rt::unpack(&w1087, 3)?;
        v_head = u1087[0].clone();
        v__ = u1087[1].clone();
        v_rest = u1087[2].clone();
        if (!rt::truthy(&v_rest) || !rt::truthy(&v_head) || !rt::contains(&v_name, &rt::index(&rt::split(&rt::lower(&v_head)?)?, &V::Int(0))?)?) {
            v_rest = v_meat.clone();
        }
        v_rest = rt::strip(&v_rest)?;
        if !rt::truthy(&v_rest) {
            return Ok(V::None);
        }
        return Ok(rt::add(&rt::add(rt::k(K + 689), &rt::lower(&rt::index(&v_rest, &V::Int(0))?)?)?, &rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(V::None);
}
static SIG__pet_or_meat: rt::Sig = rt::Sig { name: "_pet_or_meat", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Dinner ideas come from bot/knowledge/meals.py, one table of dishes by ingredient.
///
/// This entry stays because the arbiter still routes meal questions here; the crowd and
/// occasion paths answer a meal for a table when the table has no dish to offer.
pub fn _meal_ideas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_text = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_table = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_table_count = V::Undef;
    let mut v_at_table = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_own = V::Undef;
    let mut v_asks_food = V::Undef;
    let mut v_from_pantry = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "meals")?;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list]) {
        v_words = rt::split(&rt::method(rt::k(K + 10 /*   */), "join", &[{ let o1088 = v_words.clone(); if rt::truthy(&o1088) { o1088 } else { rt::k(K + 19).clone() } }], &[])?)?;
    }
    v_line = rt::str(&{ let o1091 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1091) { o1091 } else { rt::join(rt::k(K + 10 /*   */), { let mut l1089: Vec<V> = Vec::new();
    for x1090 in rt::iter(&v_words)? {
    let v_word = x1090;
    l1089.push(rt::str(&v_word));
    }
l1089 })? } });
    v_text = v_line.clone();
    v_turns = rt::get(&v_memory, rt::k(K + 0 /* turns */))?;
    if rt::isa(&v_turns, &[B::list]) {
        let z1092 = rt::add(rt::k(K + 10 /*   */), &rt::join(rt::k(K + 10 /*   */), { let mut l1093: Vec<V> = Vec::new();
        for x1094 in rt::iter(&rt::slice(&v_turns, &V::Int(-4), &V::None, &V::None)?)? {
        let v_turn = x1094;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l1093.push(rt::str(&{ let o1095 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o1095) { o1095 } else { rt::k(K + 1 /*  */).clone() } }));
        }
l1093 })?)?;
        rt::iadd(&mut v_text, &z1092)?;
    }
    if rt::truthy(&self::_pet_not_dinner(&[v_line.clone()])?) {
        return Ok(self::_pet_or_meat(&[v_line.clone()])?);
    }
    if rt::truthy(&self::_a_brew_not_a_dinner(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PLAN_ASK), "search", &[rt::lower(&v_line)?], &[])?) {
        return Ok(rt::k(K + 690).clone());
    }
    if { let mut r1096 = false;
    'g1096: for x1097 in rt::iter(rt::k(K + 691))? {
    let v_word = x1097;
    if rt::contains(&rt::lower(&v_line)?, &v_word)? { r1096 = true; break 'g1096; }
    }
r1096 } {
        return Ok(V::None);
    }
    v_banned = rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[self::_no_meat_also_means_fish(&[self::_excluded(&[v_text.clone()])?])?], &[])?, &rt::b(B::frozenset, &[self::_short_of_food(&[v_text.clone()])?], &[])?)?, &rt::b(B::frozenset, &[self::negated_ingredients(&[v_understood.clone()])?], &[])?)?;
    v_table = rt::lower(&rt::b(B::re_sub, &[rt::k(K + 692).clone(), rt::k(K + 10 /*   */).clone(), v_text.clone()], &[])?)?;
    v_asking = { let o1104 = V::Bool(!rt::eq_str(&rt::str(&{ let o1105 = rt::get(&v_understood, rt::k(K + 695 /* intent */))?; if rt::truthy(&o1105) { o1105 } else { rt::k(K + 1 /*  */).clone() } }), "news")); if !rt::truthy(&o1104) { o1104 } else { V::Bool((rt::eq_str(&rt::str(&{ let o1100 = rt::get(&v_understood, rt::k(K + 386 /* kind */))?; if rt::truthy(&o1100) { o1100 } else { rt::k(K + 1 /*  */).clone() } }), "question") || rt::contains(rt::k(K + 694), &rt::str(&{ let o1101 = rt::get(&v_understood, rt::k(K + 695 /* intent */))?; if rt::truthy(&o1101) { o1101 } else { rt::k(K + 1 /*  */).clone() } }))? || { let mut r1102 = false;
    'g1102: for x1103 in rt::iter(rt::k(K + 693))? {
    let v_word = x1103;
    if rt::contains(&rt::lower(&v_line)?, &v_word)? { r1102 = true; break 'g1102; }
    }
r1102 })) } };
    v_table_count = self::_crowd(&[v_table.clone()])?;
    v_at_table = { let o1116 = v_asking.clone(); if !rt::truthy(&o1116) { o1116 } else { { let o1115 = V::Bool(!rt::truthy(&crate::knowledge::meals::says_a_diet(&[v_line.clone()])?)); if !rt::truthy(&o1115) { o1115 } else { { let o1114 = V::Bool(rt::ge(&v_table_count, &V::Int(6))?); if rt::truthy(&o1114) { o1114 } else { { let o1109 = V::Bool((rt::ge(&v_table_count, &V::Int(3))? && { let mut r1112 = false;
    'g1112: for x1113 in rt::iter(&rt::g(n::G__CROWD_PHRASES))? {
    let v_phrase = x1113;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1112 = true; break 'g1112; }
    }
r1112 })); if rt::truthy(&o1109) { o1109 } else { { let o1108 = rt::call(&rt::g(n::G__occasion), &[v_table.clone()], &[])?; if !rt::truthy(&o1108) { o1108 } else { V::Bool({ let mut r1106 = false;
    'g1106: for x1107 in rt::iter(rt::k(K + 168))? {
    let v_phrase = x1107;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1106 = true; break 'g1106; }
    }
r1106 }) } } } } } } } } } };
    if rt::truthy(&v_at_table) {
        return Ok(rt::call(&rt::g(n::G__crowd_or_any), &[v_table.clone(), v_banned.clone()], &[])?);
    }
    v_idea = crate::knowledge::meals::suggest(&[v_memory.clone(), v_understood.clone()])?;
    if (rt::truthy(&v_idea) && rt::truthy(&v_banned) && rt::truthy(&self::_bans(&[rt::k(K + 19).clone(), rt::str(&v_idea), v_banned.clone()])?)) {
        v_idea = V::None;
    }
    if (rt::truthy(&v_idea) && rt::truthy(&self::_keeps_its_own_name(&[v_memory.clone(), v_understood.clone(), v_idea.clone()])?)) {
        v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
        if !rt::isa(&v_words, &[B::list]) {
            v_words = rt::split(&rt::method(rt::k(K + 10 /*   */), "join", &[{ let o1117 = v_words.clone(); if rt::truthy(&o1117) { o1117 } else { rt::k(K + 19).clone() } }], &[])?)?;
        }
        v_own = self::_pantry_idea(&[rt::add(&V::list({ let mut l1118: Vec<V> = Vec::new();
        for x1119 in rt::iter(&v_words)? {
        let v_word = x1119;
        l1118.push(rt::str(&v_word));
        }
l1118 }), &rt::split(&rt::str(&{ let o1120 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1120) { o1120 } else { rt::k(K + 1 /*  */).clone() } }))?)?, v_banned.clone(), rt::lower(&v_line)?])?;
        if (rt::truthy(&v_own) && rt::isa(&rt::index(&v_own, &V::Int(1))?, &[B::str]) && rt::truthy(&rt::strip(&rt::index(&v_own, &V::Int(1))?)?)) {
            v_idea = rt::index(&v_own, &V::Int(1))?;
        }
    }
    if rt::truthy(&v_idea) {
        return Ok(v_idea.clone());
    }
    v_asks_food = V::Bool((rt::contains(rt::k(K + 697), &rt::get(&v_understood, rt::k(K + 698 /* topic */))?)? || { let mut r1123 = false;
    'g1123: for x1124 in rt::iter(&rt::g(n::G_MEAL_ASK_PHRASES))? {
    let v_phrase = x1124;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1123 = true; break 'g1123; }
    }
r1123 }));
    if rt::truthy(&v_asks_food) {
        v_from_pantry = self::meal(&[v_understood.clone(), V::Bool(false), V::None, v_banned.clone(), V::None, v_memory.clone(), rt::default(n::G_meal, 6), V::Bool(false)])?;
        if (rt::isa(&v_from_pantry, &[B::str]) && rt::truthy(&rt::strip(&v_from_pantry)?) && !rt::truthy(&self::_bans(&[rt::k(K + 19).clone(), v_from_pantry.clone(), v_banned.clone()])?)) {
            return Ok(v_from_pantry.clone());
        }
    }
    if rt::truthy(&crate::knowledge::meals::unknown_food(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_banned) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 699 /* \\bwithout\\b */).clone(), rt::lower(&v_line)?], &[])?) && !rt::truthy(&crate::knowledge::meals::says_a_diet(&[v_line.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_says_diabetes(&[v_text.clone()])?) {
        return Ok(rt::g(n::G_DIABETIC_PLATE));
    }
    return Ok(self::_any_meal(&[v_banned.clone()])?);
}
static SIG__meal_ideas: rt::Sig = rt::Sig { name: "_meal_ideas", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The pantry's own idea for one food, by name, or None.
///
/// Asked by the use-up table in bot/knowledge/meals.py, which has to know whether the idea it is
/// about to be beaten by is a dish (a use for the food) or a way of cooking it from raw.
pub fn pantry_idea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_folded = V::Undef;
    let mut v_aliases = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_alias = V::Undef;
    let mut v_key = V::Undef;
    v_folded = self::_fold(&[rt::lower(&rt::str(&{ let o1125 = v_name.clone(); if rt::truthy(&o1125) { o1125 } else { rt::k(K + 1 /*  */).clone() } }))?])?;
    if !rt::truthy(&v_folded) {
        return Ok(V::None);
    }
    'l1127: for x1126 in rt::iter(&rt::method(&rt::g(n::G_PANTRY), "values", &[], &[])?)? {
        let w1128 = x1126;
        let u1128 = rt::unpack(&w1128, 2)?;
        v_aliases = u1128[0].clone();
        v_idea = u1128[1].clone();
        'l1130: for x1129 in rt::iter(&v_aliases)? {
            v_alias = x1129;
            v_key = self::_fold(&[rt::lower(&rt::str(&v_alias))?])?;
            if (rt::eq(&v_key, &v_folded) || rt::eq(&v_key, &rt::method(&v_folded, "rstrip", &[rt::k(K + 3 /* s */).clone()], &[])?) || rt::eq(&rt::method(&v_key, "rstrip", &[rt::k(K + 3 /* s */).clone()], &[])?, &v_folded)) {
                return Ok(v_idea.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_pantry_idea: rt::Sig = rt::Sig { name: "pantry_idea", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// The pantry's idea for the first food the line names, when no meal idea covers it.
///
/// MEAL_IDEAS names forty foods and the pantry a hundred and forty, so "what can I make with
/// bananas" or "with cabbage" fell past both and got the default ten-minute list while the
/// pantry held a good answer all along. Same shape as the loop above: earliest food in the
/// line wins, and an idea the line has ruled out is skipped.
///
/// A name here has to be that name: `_same` reads a prefix as the same word, which is right for
/// eggs/egg but made "peanut butter" a pea and "bean sprouts" the beans on toast, so the match
/// is the folded word (and `NOT_THIS_FOOD` steps the name aside when a word in front makes it a
/// different food).
pub fn _pantry_idea(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_banned = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_reached = V::Undef;
    let mut v_name = V::Undef;
    let mut v_aliases = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_alias = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_start = V::Undef;
    let mut v_spot = V::Undef;
    v_found = V::None;
    v_reached = V::None;
    'l1132: for x1131 in rt::iter(&rt::method(&rt::g(n::G_PANTRY), "items", &[], &[])?)? {
        let w1133 = x1131;
        let u1133 = rt::unpack(&w1133, 2)?;
        v_name = u1133[0].clone();
        let w1134 = u1133[1].clone();
        let u1134 = rt::unpack(&w1134, 2)?;
        v_aliases = u1134[0].clone();
        v_idea = u1134[1].clone();
        if rt::truthy(&self::_bans(&[v_aliases.clone(), v_idea.clone(), v_banned.clone()])?) {
            continue 'l1132;
        }
        if { let mut r1135 = false;
        'g1135: for x1136 in rt::iter(&rt::method(&rt::g(n::G_NOT_THIS_FOOD), "get", &[v_name.clone(), rt::k(K + 19).clone()], &[])?)? {
        let v_phrase = x1136;
        if rt::contains(&v_clean, &v_phrase)? { r1135 = true; break 'g1135; }
        }
r1135 } {
            continue 'l1132;
        }
        'l1138: for x1137 in rt::iter(&v_aliases)? {
            v_alias = x1137;
            v_parts = rt::split(&v_alias)?;
            'l1140: for x1139 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_parts)?))?, &V::Int(1))?], &[])?)? {
                v_start = x1139;
                if { let mut r1141 = true;
                'g1141: for x1142 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_parts)?)], &[])?)? {
                let v_offset = x1142;
                if !rt::eq(&self::_fold(&[rt::index(&v_words, &rt::add(&v_start, &v_offset)?)?])?, &self::_fold(&[rt::index(&v_parts, &v_offset)?])?) { r1141 = false; break 'g1141; }
                }
r1141 } {
                    v_spot = V::tuple(vec![v_start.clone(), rt::neg(&V::int(rt::len(&v_parts)?))?]);
                    if (rt::is_none(&v_reached) || rt::lt(&v_spot, &v_reached)?) {
                        v_reached = v_spot.clone();
                        v_found = V::tuple(vec![v_start.clone(), v_idea.clone()]);
                    }
                    break 'l1140;
                }
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__pantry_idea: rt::Sig = rt::Sig { name: "_pantry_idea", params: &["words", "banned", "clean"], positional: 3, vararg: false, kwarg: false };

/// True when the line is a day that matters: a birthday, a wake, or a "70th".
pub fn _occasion_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if { let mut r1143 = false;
    'g1143: for x1144 in rt::iter(&rt::g(n::G__OCCASIONS))? {
    let v_word = x1144;
    if rt::contains(&v_text, &v_word)? { r1143 = true; break 'g1143; }
    }
r1143 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 167 /* \\b\\d{1,3}(?:st|nd|rd|th)\\b */).clone(), v_text.clone()], &[])?)));
}
static SIG__occasion_2: rt::Sig = rt::Sig { name: "_occasion", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The fallback list, unless the line is a meal for a table or an occasion.
pub fn _crowd_or_any_2(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_banned = a[1].clone();
    if rt::truthy(&self::_table_text(&[v_text.clone()])?) {
        return Ok(self::_crowd_meal(&[v_banned.clone(), rt::call(&rt::g(n::G__occasion), &[v_text.clone()], &[])?, self::_crowd(&[v_text.clone()])?])?);
    }
    if (rt::truthy(&rt::call(&rt::g(n::G__occasion), &[v_text.clone()], &[])?) && { let mut r1145 = false;
    'g1145: for x1146 in rt::iter(rt::k(K + 168))? {
    let v_phrase = x1146;
    if rt::contains(&v_text, &v_phrase)? { r1145 = true; break 'g1145; }
    }
r1145 }) {
        return Ok(self::_crowd_meal(&[v_banned.clone(), V::Bool(true), self::_crowd(&[v_text.clone()])?])?);
    }
    return Ok(self::_any_meal(&[v_banned.clone()])?);
}
static SIG__crowd_or_any_2: rt::Sig = rt::Sig { name: "_crowd_or_any", params: &["text", "banned"], positional: 2, vararg: false, kwarg: false };

/// Porridge, made with what the diet allows.
///
/// Ordinary oats are grown and milled alongside wheat, so a coeliac has to look for oats
/// labelled gluten free: the plain line was right for every other diet and handed the one
/// person who must not have wheat a bowl of it.
pub fn _porridge(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    let mut v_milk = V::Undef;
    if rt::meets(&rt::g(n::G_GLUTEN), &v_banned)? {
        v_milk = if rt::meets(&rt::g(n::G_DAIRY), &v_banned)? { rt::k(K + 700 /* oat milk */).clone() } else { rt::k(K + 701 /* milk */).clone() };
        return Ok(rt::add(rt::k(K + 702 /* Porridge made with gluten free oats and  */), &v_milk)?);
    }
    if rt::meets(&rt::g(n::G_DAIRY), &v_banned)? {
        return Ok(rt::k(K + 703 /* Porridge made with oat milk and a spoon of jam */).clone());
    }
    return Ok(rt::k(K + 704 /* Porridge with a banana and a spoon of jam */).clone());
}
static SIG__porridge: rt::Sig = rt::Sig { name: "_porridge", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// The foods a line says they have none of, as opposed to cannot eat.
pub fn _short_of_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l1149: for x1147 in rt::iter(&rt::method(&rt::g(n::G_SHORT_OF_ASK), "finditer", &[rt::lower(&rt::str(&{ let o1148 = v_text.clone(); if rt::truthy(&o1148) { o1148 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
        v_match = x1147;
        let z1150 = self::_foods_in_list(&[self::_list_words(&[rt::slice(&rt::lower(&rt::str(&v_text))?, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(60))?, &V::None)?, V::Bool(false)])?])?;
        rt::ior(&mut v_found, &z1150)?;
    }
    return Ok(v_found.clone());
}
static SIG__short_of_food: rt::Sig = rt::Sig { name: "_short_of_food", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The second sentence of a diet breakfast, so the answer is two sentences like the plain one.
///
/// One sentence is not only short: "and for lunch" after it was narrowed to the only clause that
/// shared a word with the line ("Keeps you going until lunch."), because the sentence-choosing
/// in `answers` reads a one-sentence answer differently from a two-sentence one. The plain text
/// ends with the egg, and that is the one thing an egg-free person cannot do.
pub fn _rushed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    if !rt::meets(&rt::g(n::G_EGGS), &v_banned)? {
        return Ok(rt::k(K + 705).clone());
    }
    return Ok(rt::k(K + 706).clone());
}
static SIG__rushed: rt::Sig = rt::Sig { name: "_rushed", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// Breakfast for someone who has just said what they cannot eat.
pub fn _breakfast_ideas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_short = V::Undef;
    let mut v_ideas = V::Undef;
    let mut v_needs = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_said = V::Undef;
    v_text = self::_said_so_far(&[v_understood.clone(), v_memory.clone()])?;
    v_banned = self::_no_meat_also_means_fish(&[self::_excluded(&[v_text.clone()])?])?;
    v_short = self::_short_of_food(&[v_text.clone()])?;
    if (!rt::truthy(&v_banned) && !rt::truthy(&v_short)) {
        return Ok(rt::g(n::G_ANY_BREAKFAST));
    }
    v_banned = rt::bit_or(&v_banned, &v_short)?;
    v_ideas = V::list(vec![]);
    'l1152: for x1151 in rt::iter(&rt::g(n::G_BREAKFAST_CHOICES))? {
        let w1153 = x1151;
        let u1153 = rt::unpack(&w1153, 2)?;
        v_needs = u1153[0].clone();
        v_idea = u1153[1].clone();
        if rt::meets(&v_needs, &v_banned)? {
            continue 'l1152;
        }
        let _ = rt::method(&v_ideas, "append", &[if rt::truthy(&rt::b(B::callable, &[v_idea.clone()], &[])?) { rt::call(&v_idea.clone(), &[v_banned.clone()], &[])? } else { v_idea.clone() }], &[])?;
        if rt::eq(&V::int(rt::len(&v_ideas)?), &V::Int(3)) {
            break 'l1152;
        }
    }
    if !rt::truthy(&v_ideas) {
        return Ok(rt::add(&rt::add(rt::k(K + 707), &rt::g(n::G_BREAKFAST_TAIL))?, &self::_rushed(&[v_banned.clone()])?)?);
    }
    if rt::eq(&V::int(rt::len(&v_ideas)?), &V::Int(1)) {
        return Ok(rt::add(&rt::add(&rt::index(&v_ideas, &V::Int(0))?, &rt::g(n::G_BREAKFAST_TAIL))?, &self::_rushed(&[v_banned.clone()])?)?);
    }
    v_said = rt::add(&rt::add(&rt::method(rt::k(K + 163 /* ,  */), "join", &[rt::slice(&v_ideas, &V::None, &V::Int(-1), &V::None)?], &[])?, &if rt::eq(&V::int(rt::len(&v_ideas)?), &V::Int(2)) { rt::k(K + 175 /*  or  */).clone() } else { rt::k(K + 708 /* , or  */).clone() })?, &rt::index(&v_ideas, &V::Int(-1))?)?;
    return Ok(rt::add(&rt::add(&v_said, &rt::g(n::G_BREAKFAST_TAIL))?, &self::_rushed(&[v_banned.clone()])?)?);
}
static SIG__breakfast_ideas: rt::Sig = rt::Sig { name: "_breakfast_ideas", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A packed lunch for someone who has just said what they cannot eat.
pub fn _lunch_ideas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_banned = V::Undef;
    let mut v_fillings = V::Undef;
    let mut v_reply = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list]) {
        v_words = rt::split(&rt::method(rt::k(K + 10 /*   */), "join", &[{ let o1154 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o1154) { o1154 } else { V::list(vec![]) } }], &[])?)?;
    }
    v_text = self::_said_so_far(&[v_understood.clone(), v_memory.clone()])?;
    v_banned = self::_no_meat_also_means_fish(&[self::_excluded(&[v_text.clone()])?])?;
    if !rt::truthy(&v_banned) {
        return Ok(rt::g(n::G_ANY_LUNCH));
    }
    v_fillings = V::list({ let mut l1155: Vec<V> = Vec::new();
    for x1156 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 589 /* cheese */).clone(), rt::g(n::G_DAIRY)]), V::tuple(vec![rt::k(K + 709 /* tuna */).clone(), rt::const_set(rt::k(K + 710), false)]), V::tuple(vec![rt::k(K + 290 /* ham */).clone(), rt::const_set(rt::k(K + 711), false)]), V::tuple(vec![rt::k(K + 712 /* egg */).clone(), rt::g(n::G_EGGS)]), V::tuple(vec![rt::k(K + 665 /* hummus */).clone(), rt::b(B::set, &[], &[])?]), V::tuple(vec![rt::k(K + 713 /* avocado */).clone(), rt::b(B::set, &[], &[])?]), V::tuple(vec![rt::k(K + 714 /* roasted vegetables */).clone(), rt::b(B::set, &[], &[])?])]))? {
    let u1157 = rt::unpack(&x1156, 2)?;
    let v_name = u1157[0].clone();
    let v_needs = u1157[1].clone();
    if !!rt::meets(&v_needs, &v_banned)? { continue; }
    l1155.push(v_name.clone());
    }
l1155 });
    if rt::contains(&v_banned, rt::k(K + 644 /* gluten */))? {
        if rt::truthy(&v_fillings) {
            return Ok(rt::add(&rt::add(rt::k(K + 715), &rt::method(rt::k(K + 163 /* ,  */), "join", &[rt::slice(&v_fillings, &V::None, &V::Int(3), &V::None)?], &[])?)?, rt::k(K + 716))?);
        }
        return Ok(rt::k(K + 717).clone());
    }
    if !rt::truthy(&v_fillings) {
        return Ok(rt::k(K + 718).clone());
    }
    v_reply = rt::add(&rt::add(rt::k(K + 719 /* A sandwich or wrap with  */), &rt::method(rt::k(K + 163 /* ,  */), "join", &[rt::slice(&v_fillings, &V::None, &V::Int(3), &V::None)?], &[])?)?, rt::k(K + 720))?;
    if rt::truthy(&v_banned) {
        return Ok(rt::add(&v_reply, rt::k(K + 721 /*  Keep it in a cool bag until lunch. */))?);
    }
    return Ok(rt::add(&v_reply, rt::k(K + 722))?);
}
static SIG__lunch_ideas: rt::Sig = rt::Sig { name: "_lunch_ideas", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The age in the line decides which side of the first birthday the answer opens on.
pub fn _honey_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = { let o1158 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1158) { o1158 } else { rt::k(K + 1 /*  */).clone() } };
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 723).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_HONEY_OLDER));
    }
    return Ok(rt::g(n::G_HONEY_BABY));
}
static SIG__honey_age: rt::Sig = rt::Sig { name: "_honey_age", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says "freeze it" rather than talking about freezing in general.
///
/// "i can read it fine but freeze when someone talks to me" is a person freezing up, and a
/// pointing word in it ("it") would otherwise reach the food answers. A pointer only counts when
/// it sits against the freezing word itself - "freeze it", "freezing this", "this freeze", "the
/// freezer for it" - and a pointer of two or three words ("the rest", "what is left", "the other
/// half") counts as a whole, because those are the words people point with.
pub fn _points_at_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_at = V::Undef;
    let mut v_size = V::Undef;
    let mut v_step = V::Undef;
    let mut v_i = V::Undef;
    v_clean = V::list({ let mut l1159: Vec<V> = Vec::new();
    for x1160 in rt::iter(&v_words)? {
    let v_word = x1160;
    l1159.push(rt::lower(&rt::method(&rt::method(&v_word, "strip", &[rt::k(K + 724 /* .,!? */).clone()], &[])?, "replace", &[rt::k(K + 585 /* ' */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?);
    }
l1159 });
    'l1162: for x1161 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_clean)?)], &[])?)? {
        v_at = x1161;
        'l1164: for x1163 in rt::iter(rt::k(K + 725))? {
            v_size = x1163;
            if !rt::contains(&rt::g(n::G__FREEZE_POINTS_AT), &rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_clean, &v_at, &rt::add(&v_at, &v_size)?, &V::None)?], &[])?)? {
                continue 'l1164;
            }
            'l1166: for x1165 in rt::iter(&V::tuple(vec![V::Int(-1), V::Int(-2), v_size.clone(), rt::add(&v_size, &V::Int(1))?]))? {
                v_step = x1165;
                v_i = rt::add(&v_at, &v_step)?;
                if ({ let c1167_0 = V::Int(0); let c1167_1 = v_i.clone(); rt::le(&c1167_0, &c1167_1)? && { let c1167_2 = V::int(rt::len(&v_clean)?); rt::lt(&c1167_1, &c1167_2)? } } && rt::contains(&rt::g(n::G__FREEZE_WORD_FORMS), &rt::index(&v_clean, &v_i)?)?) {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__points_at_something: rt::Sig = rt::Sig { name: "_points_at_something", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Every run of the line's words worth comparing with a food name, up to three words long.
pub fn _freeze_units(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_units = V::Undef;
    let mut v_size = V::Undef;
    v_units = rt::b(B::list, &[v_words.clone()], &[])?;
    'l1169: for x1168 in rt::iter(rt::k(K + 726))? {
        v_size = x1168;
        let z1170 = V::list({ let mut l1171: Vec<V> = Vec::new();
        for x1172 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &v_size)?, &V::Int(1))?], &[])?)? {
        let v_i = x1172;
        l1171.push(rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_words, &v_i, &rt::add(&v_i, &v_size)?, &V::None)?], &[])?);
        }
l1171 });
        rt::iadd(&mut v_units, &z1170)?;
    }
    return Ok(v_units.clone());
}
static SIG__freeze_units: rt::Sig = rt::Sig { name: "_freeze_units", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The most specific food freeze fact the words carry, or None.
pub fn _a_freeze_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_names = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_name = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_score = V::Undef;
    v_best = V::None;
    'l1174: for x1173 in rt::iter(&rt::g(n::G_FREEZE_FACTS))? {
        let w1175 = x1173;
        let u1175 = rt::unpack(&w1175, 2)?;
        v_names = u1175[0].clone();
        v_fact = u1175[1].clone();
        'l1177: for x1176 in rt::iter(&v_names)? {
            v_name = x1176;
            'l1179: for x1178 in rt::iter(&rt::b(B::enumerate, &[self::_freeze_units(&[v_words.clone()])?], &[])?)? {
                let w1180 = x1178;
                let u1180 = rt::unpack(&w1180, 2)?;
                v_at = u1180[0].clone();
                v_word = u1180[1].clone();
                if rt::truthy(&self::_same(&[v_word.clone(), v_name.clone()])?) {
                    v_score = V::tuple(vec![V::Bool(rt::eq(&v_word, &v_name)), V::int(rt::len(&rt::split(&v_name)?)?), v_at.clone()]);
                    if (rt::is_none(&v_best) || rt::gt(&v_score, &rt::index(&v_best, &V::Int(0))?)?) {
                        v_best = V::tuple(vec![v_score.clone(), v_fact.clone()]);
                    }
                }
            }
        }
    }
    return Ok(if rt::truthy(&v_best) { rt::index(&v_best, &V::Int(1))? } else { V::None });
}
static SIG__a_freeze_fact: rt::Sig = rt::Sig { name: "_a_freeze_fact", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The one food name a line carries, or None when it carries two or more.
///
/// "what can i cook with mince and a tin of tomatoes" names two things and is about neither of
/// them: the answer for tomatoes (freeze them whole, the skins slip off) is a bad answer to
/// "can i freeze the rest" about a ragù, and the plain three-month answer is a true one. Two
/// names is a list, so the chat does not name a dish.
pub fn _names_one_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_names = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_name = V::Undef;
    let mut v_at = V::Undef;
    let mut v_unit = V::Undef;
    v_seen = rt::b(B::set, &[], &[])?;
    'l1182: for x1181 in rt::iter(&rt::g(n::G_FREEZE_FACTS))? {
        let w1183 = x1181;
        let u1183 = rt::unpack(&w1183, 2)?;
        v_names = u1183[0].clone();
        v_fact = u1183[1].clone();
        'l1185: for x1184 in rt::iter(&v_names)? {
            v_name = x1184;
            'l1187: for x1186 in rt::iter(&rt::b(B::enumerate, &[self::_freeze_units(&[v_words.clone()])?], &[])?)? {
                let w1188 = x1186;
                let u1188 = rt::unpack(&w1188, 2)?;
                v_at = u1188[0].clone();
                v_unit = u1188[1].clone();
                if rt::truthy(&self::_same(&[v_unit.clone(), v_name.clone()])?) {
                    let _ = rt::method(&v_seen, "add", &[v_fact.clone()], &[])?;
                    break 'l1187;
                }
            }
        }
    }
    return Ok(if rt::eq(&V::int(rt::len(&v_seen)?), &V::Int(1)) { rt::b(B::next, &[rt::b(B::iter, &[v_seen.clone()], &[])?], &[])? } else { V::None });
}
static SIG__names_one_food: rt::Sig = rt::Sig { name: "_names_one_food", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The food the person's own last few lines are about, or None: the thing "it" points at.
///
/// "do i need to freeze them" after a line about green beans is a question about beans, and
/// "can i freeze it" after bread is bread's question. The line itself names nothing, so the
/// dish has to come out of the chat, nearest line first.
///
/// Only the person's lines count. The bot's own reply is where the wrong dish came from: after
/// "i have half a bag of potatoes going soft" the reply offered cheese on the mash, and the
/// next turn's "could i freeze them" was answered with how to freeze grated cheese. A reply
/// also mentions the carcass making stock and the stock answer arrived for a roast chicken.
pub fn _the_dish_the_chat_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_fact = V::Undef;
    let r1189: Result<(), rt::Exc> = 't1189: {
        let _ = rt::tr!('t1189, rt::import_from(crate::memory::ID, "recent"));
        v_turns = { let o1190 = rt::tr!('t1189, crate::memory::recent(&[v_memory.clone(), V::Int(4)])); if rt::truthy(&o1190) { o1190 } else { rt::k(K + 19).clone() } };
        Ok(())
    };
    if let Err(e1189) = r1189 {
        {
            return Ok(V::None);
        }
    }
    'l1192: for x1191 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[v_turns.clone()], &[])?], &[])?)? {
        v_turn = x1191;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l1192;
        }
        v_said = rt::get(&v_turn, rt::k(K + 2 /* user */))?;
        if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
            continue 'l1192;
        }
        v_fact = self::_names_one_food(&[rt::split(&rt::lower(&v_said)?)?])?;
        if !rt::is_none(&v_fact) {
            return Ok(v_fact.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_dish_the_chat_names: rt::Sig = rt::Sig { name: "_the_dish_the_chat_names", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The food the line names gets its own answer; a thing named earlier gets that one too.
pub fn _freeze_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_earlier = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list]) {
        v_words = rt::split(&rt::method(rt::k(K + 10 /*   */), "join", &[{ let o1193 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o1193) { o1193 } else { V::list(vec![]) } }], &[])?)?;
    }
    v_words = V::list({ let mut l1194: Vec<V> = Vec::new();
    for x1195 in rt::iter(&v_words)? {
    let v_word = x1195;
    l1194.push(rt::lower(&rt::str(&v_word))?);
    }
l1194 });
    if rt::meets(&rt::g(n::G__NOT_A_FREEZER), &V::set({ let mut t1196 = rt::Set::default();
    for x1197 in rt::iter(&v_words)? {
    let v_word = x1197;
    let y1196 = rt::method(&v_word, "strip", &[rt::k(K + 727 /* .,!?\"' */).clone()], &[])?;
    rt::set_put(&mut t1196, y1196)?;
    }
t1196 }))? {
        return Ok(V::None);
    }
    v_fact = self::_a_freeze_fact(&[v_words.clone()])?;
    if !rt::is_none(&v_fact) {
        return Ok(v_fact.clone());
    }
    if !rt::truthy(&self::_points_at_something(&[v_words.clone()])?) {
        return Ok(V::None);
    }
    v_earlier = self::_the_dish_the_chat_names(&[v_memory.clone()])?;
    if !rt::is_none(&v_earlier) {
        return Ok(v_earlier.clone());
    }
    return Ok(rt::g(n::G_FREEZE_ANY));
}
static SIG__freeze_food: rt::Sig = rt::Sig { name: "_freeze_food", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A nut allergy: food that is safe, and the cake question when that is what is cooking.
pub fn _nut_free(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_banned = V::Undef;
    let mut v_also = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_recent = V::Undef;
    v_banned = self::avoids(&[v_memory.clone(), V::None])?;
    if rt::meets(&rt::bit_or(&rt::g(n::G_GLUTEN), &rt::g(n::G_EGGS))?, &v_banned)? {
        return Ok(V::None);
    }
    v_also = V::list({ let mut l1198: Vec<V> = Vec::new();
    for x1199 in rt::iter(rt::k(K + 728))? {
    let v_name = x1199;
    if !rt::meets(&rt::index(&rt::g(n::G_FAMILIES), &v_name)?, &v_banned)? { continue; }
    l1198.push(rt::index(&rt::g(n::G_ALSO_OUT), &v_name)?);
    }
l1198 });
    if rt::meets(&rt::g(n::G_SOYA), &v_banned)? {
        let _ = rt::method(&v_also, "append", &[rt::index(&rt::g(n::G_ALSO_OUT), rt::k(K + 729 /* soya */))?], &[])?;
    }
    v_turns = rt::get(&v_memory, rt::k(K + 0 /* turns */))?;
    v_recent = rt::k(K + 1 /*  */).clone();
    if rt::isa(&v_turns, &[B::list]) {
        v_recent = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1200: Vec<V> = Vec::new();
        for x1201 in rt::iter(&rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?)? {
        let v_turn = x1201;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        l1200.push(rt::str(&{ let o1202 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o1202) { o1202 } else { rt::k(K + 1 /*  */).clone() } }));
        }
l1200 })?)?;
    }
    if (rt::contains(&v_recent, rt::k(K + 254 /* cake */))? || rt::contains(&v_recent, rt::k(K + 730 /* bake */))? || rt::contains(&v_recent, rt::k(K + 731 /* birthday */))?) {
        return Ok(rt::k(K + 732).clone());
    }
    return Ok(rt::add(rt::k(K + 733), &if rt::truthy(&v_also) { rt::add(rt::k(K + 10 /*   */), &rt::method(rt::k(K + 10 /*   */), "join", &[v_also.clone()], &[])?)? } else { rt::k(K + 1 /*  */).clone() })?);
}
static SIG__nut_free: rt::Sig = rt::Sig { name: "_nut_free", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _vegan_bake(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list, B::tuple]) {
        v_words = rt::split(&rt::str(&{ let o1203 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1203) { o1203 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    v_folded = V::set({ let mut t1204 = rt::Set::default();
    for x1205 in rt::iter(&v_words)? {
    let v_word = x1205;
    let y1204 = self::_fold(&[v_word.clone()])?;
    rt::set_put(&mut t1204, y1204)?;
    }
t1204 });
    if rt::meets(&v_folded, &V::set({ let mut t1206 = rt::Set::default();
    for x1207 in rt::iter(rt::k(K + 734))? {
    let v_one = x1207;
    let y1206 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1206, y1206)?;
    }
t1206 }))? {
        return Ok(rt::k(K + 735).clone());
    }
    if rt::meets(&v_folded, &V::set({ let mut t1208 = rt::Set::default();
    for x1209 in rt::iter(rt::k(K + 736))? {
    let v_one = x1209;
    let y1208 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1208, y1208)?;
    }
t1208 }))? {
        return Ok(rt::k(K + 737).clone());
    }
    if rt::meets(&v_folded, &V::set({ let mut t1210 = rt::Set::default();
    for x1211 in rt::iter(rt::k(K + 738))? {
    let v_one = x1211;
    let y1210 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1210, y1210)?;
    }
t1210 }))? {
        return Ok(rt::k(K + 739).clone());
    }
    if rt::meets(&v_folded, &V::set({ let mut t1212 = rt::Set::default();
    for x1213 in rt::iter(rt::k(K + 740))? {
    let v_one = x1213;
    let y1212 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1212, y1212)?;
    }
t1212 }))? {
        return Ok(rt::k(K + 741).clone());
    }
    if rt::meets(&v_folded, &V::set({ let mut t1214 = rt::Set::default();
    for x1215 in rt::iter(rt::k(K + 198))? {
    let v_one = x1215;
    let y1214 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1214, y1214)?;
    }
t1214 }))? {
        return Ok(rt::k(K + 742).clone());
    }
    if rt::meets(&v_folded, &V::set({ let mut t1216 = rt::Set::default();
    for x1217 in rt::iter(rt::k(K + 743))? {
    let v_one = x1217;
    let y1216 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1216, y1216)?;
    }
t1216 }))? {
        return Ok(rt::k(K + 744).clone());
    }
    if (rt::meets(&v_folded, &V::set({ let mut t1218 = rt::Set::default();
    for x1219 in rt::iter(rt::k(K + 745))? {
    let v_one = x1219;
    let y1218 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1218, y1218)?;
    }
t1218 }))? && !rt::meets(&v_folded, &V::set({ let mut t1220 = rt::Set::default();
    for x1221 in rt::iter(rt::k(K + 746))? {
    let v_one = x1221;
    let y1220 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1220, y1220)?;
    }
t1220 }))?) {
        return Ok(rt::k(K + 747).clone());
    }
    if rt::meets(&v_folded, &V::set({ let mut t1222 = rt::Set::default();
    for x1223 in rt::iter(rt::k(K + 748))? {
    let v_one = x1223;
    let y1222 = self::_fold(&[v_one.clone()])?;
    rt::set_put(&mut t1222, y1222)?;
    }
t1222 }))? {
        return Ok(rt::k(K + 749).clone());
    }
    return Ok(rt::k(K + 750).clone());
}
static SIG__vegan_bake: rt::Sig = rt::Sig { name: "_vegan_bake", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for a bake with no dairy or no egg in it.
pub fn _asks_vegan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_folded.clone()], &[])?;
    return Ok(V::Bool({ let mut r1224 = false;
    'g1224: for x1225 in rt::iter(&rt::g(n::G__VEGAN_ASK))? {
    let v_phrase = x1225;
    if rt::contains(&v_said, &v_phrase)? { r1224 = true; break 'g1224; }
    }
r1224 }));
}
static SIG__asks_vegan: rt::Sig = rt::Sig { name: "_asks_vegan", params: &["folded"], positional: 1, vararg: false, kwarg: false };

/// A food word with an s on the end, near enough for "two eggs" and "two slices".
pub fn _plurals(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (!rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?)) {
        return Ok(v_word.clone());
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 751).clone()], &[])?) {
        return Ok(rt::add(&v_word, rt::k(K + 752 /* es */))?);
    }
    if rt::contains(rt::k(K + 753), &v_word)? {
        return Ok(rt::add(&v_word, rt::k(K + 752 /* es */))?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 754 /* y */).clone()], &[])?) && !rt::contains(rt::k(K + 755 /* aeiou */), &rt::slice(&v_word, &V::Int(-2), &V::Int(-1), &V::None)?)?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 756 /* ies */))?);
    }
    return Ok(rt::add(&v_word, rt::k(K + 3 /* s */))?);
}
static SIG__plurals: rt::Sig = rt::Sig { name: "_plurals", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// How many of them the line names, from the words just before the food.
pub fn _portion_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_back = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    v_back = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(4))?], &[])?, &v_index, &V::None)?;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_back.clone()], &[])?;
    if (rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 757 /* a couple of */).clone()], &[])?) || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 758 /* couple of */).clone()], &[])?)) {
        return Ok(V::Int(2));
    }
    if rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 759 /* a few */).clone()], &[])?) {
        return Ok(V::Int(3));
    }
    if (rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 760 /* half a */).clone()], &[])?) || rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 761 /* half an */).clone()], &[])?)) {
        return Ok(V::Float(0.5));
    }
    'l1227: for x1226 in rt::iter(&rt::b(B::reversed, &[v_back.clone()], &[])?)? {
        v_word = x1226;
        if rt::contains(&rt::g(n::G__COUNT_WORDS), &v_word)? {
            return Ok(rt::index(&rt::g(n::G__COUNT_WORDS), &v_word)?);
        }
    }
    return Ok(V::Int(1));
}
static SIG__portion_count: rt::Sig = rt::Sig { name: "_portion_count", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// The word with every run of one letter cut to one, so a doubled letter stops mattering.
pub fn _squashed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::b(B::re_sub, &[rt::k(K + 762 /* (.)\\1+ */).clone(), rt::k(K + 763 /* \\1 */).clone(), v_word.clone()], &[])?);
}
static SIG__squashed: rt::Sig = rt::Sig { name: "_squashed", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the shorter word is the longer one with a single letter taken out.
pub fn _one_letter_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_short = a[0].clone();
    let mut v_long = a[1].clone();
    let mut v_index = V::Undef;
    v_index = V::Int(0);
    'l1228: loop {
        if !(rt::lt(&v_index, &V::int(rt::len(&v_short)?))? && rt::eq(&rt::index(&v_short, &v_index)?, &rt::index(&v_long, &v_index)?)) { break 'l1228; }
        let z1229 = V::Int(1);
        rt::iadd(&mut v_index, &z1229)?;
    }
    return Ok(V::Bool(rt::eq(&rt::slice(&v_short, &v_index, &V::None, &V::None)?, &rt::slice(&v_long, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)));
}
static SIG__one_letter_apart: rt::Sig = rt::Sig { name: "_one_letter_apart", params: &["short", "long"], positional: 2, vararg: false, kwarg: false };

/// The one food in the table a word of the line is a slip of, with the number of portions.
///
/// A name followed by a dish word ("a bananna cake") is an ingredient of a dish, and a name
/// after a joining word ("chicken and bananna") is one of two foods: neither is this table's.
pub fn _the_food_named_by_a_slip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    'l1231: for x1230 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w1232 = x1230;
        let u1232 = rt::unpack(&w1232, 2)?;
        v_index = u1232[0].clone();
        v_word = u1232[1].clone();
        v_name = self::_a_food_word_misspelt(&[v_word.clone(), v_table.clone()])?;
        if rt::is_none(&v_name) {
            continue 'l1231;
        }
        v_before = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { V::None };
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
        if (rt::truthy(&v_after) && (rt::contains(&rt::g(n::G__NUTRIENT_DISH), &v_after)? || rt::contains(&rt::g(n::G__NUTRIENT_JOIN), &v_after)?)) {
            return Ok(V::None);
        }
        if (rt::truthy(&v_before) && rt::contains(&rt::g(n::G__NUTRIENT_JOIN), &v_before)?) {
            return Ok(V::None);
        }
        return Ok(V::tuple(vec![v_name.clone(), self::_portion_count(&[v_words.clone(), v_index.clone()])?]));
    }
    return Ok(V::None);
}
static SIG__the_food_named_by_a_slip: rt::Sig = rt::Sig { name: "_the_food_named_by_a_slip", params: &["words", "table"], positional: 2, vararg: false, kwarg: false };

/// The name this word is a slip of, or None.
///
/// Food words are the ones people mistype most, and the table is keyed on the dictionary
/// spelling: "how much protein in a bananna", "in brocolli" and "in a avacado" all reached the
/// punt on main while the same question spelled right was answered with the figure. The
/// tolerance is deliberately mean, because a wrong food is a wrong number: the word has to
/// start and end like the name, be five letters or more, and be the name with a letter doubled, a
/// letter swapped for another, or one letter too many or too few.
pub fn _a_food_word_misspelt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_squashed = V::Undef;
    let mut v_name = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v_longer = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
        return Ok(V::None);
    }
    if rt::contains(&v_names, &v_word)? {
        return Ok(V::None);
    }
    v_squashed = self::_squashed(&[v_word.clone()])?;
    'l1234: for x1233 in rt::iter(&v_names)? {
        v_name = x1233;
        if (rt::contains(&v_name, rt::k(K + 10 /*   */))? || rt::lt(&V::int(rt::len(&v_name)?), &V::Int(5))? || !rt::eq(&rt::index(&v_name, &V::Int(0))?, &rt::index(&v_word, &V::Int(0))?)) {
            continue 'l1234;
        }
        if rt::eq(&V::int(rt::len(&v_name)?), &V::int(rt::len(&v_word)?)) {
            if rt::eq(&v_squashed, &self::_squashed(&[v_name.clone()])?) {
                return Ok(v_name.clone());
            }
            if (rt::eq(&rt::index(&v_name, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-1))?) && rt::eq(&rt::b(B::sum, &[rt::generator({ let mut l1235: Vec<V> = Vec::new();
            for x1236 in rt::iter(&rt::b(B::zip, &[v_word.clone(), v_name.clone()], &[])?)? {
            let u1237 = rt::unpack(&x1236, 2)?;
            let v_one = u1237[0].clone();
            let v_other = u1237[1].clone();
            l1235.push(V::Bool(!rt::eq(&v_one, &v_other)));
            }
l1235 })], &[])?, &V::Int(1))) {
                return Ok(v_name.clone());
            }
        } else {
            if (rt::eq(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_name)?), &V::int(rt::len(&v_word)?))?], &[])?, &V::Int(1)) && rt::eq(&rt::index(&v_name, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-1))?)) {
                let w1238 = rt::b(B::sorted, &[V::tuple(vec![v_word.clone(), v_name.clone()])], &[("key", V::Builtin(B::len))])?;
                let u1238 = rt::unpack(&w1238, 2)?;
                v_shorter = u1238[0].clone();
                v_longer = u1238[1].clone();
                if rt::truthy(&self::_one_letter_apart(&[v_shorter.clone(), v_longer.clone()])?) {
                    return Ok(v_name.clone());
                }
            }
        }
    }
    return Ok(V::None);
}
static SIG__a_food_word_misspelt: rt::Sig = rt::Sig { name: "_a_food_word_misspelt", params: &["word", "names"], positional: 2, vararg: false, kwarg: false };

/// The one food from the table the line names a portion of, or None.
///
/// The longest name wins ("sweet potato" over "potato"), and a line that names two foods, or a
/// dish made from one, gets nothing: the table has no portion for a curry.
pub fn _nutrient_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_table = a[1].clone();
    let mut v_matches = V::Undef;
    let mut v_words = V::Undef;
    let mut v_best = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_index = V::Undef;
    let mut v_chunk = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_matches = V::list({ let mut l1239: Vec<V> = Vec::new();
    for x1240 in rt::iter(&v_table)? {
    let v_food = x1240;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 764 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_food.clone()], &[])?)?, rt::k(K + 765 /* s?(?![a-z0-9]) */))?, v_clean.clone()], &[])?) { continue; }
    l1239.push(v_food.clone());
    }
l1239 });
    v_words = rt::b(B::re_findall, &[rt::k(K + 766 /* [a-z0-9']+ */).clone(), v_clean.clone()], &[])?;
    if !rt::truthy(&v_matches) {
        return Ok(self::_the_food_named_by_a_slip(&[v_words.clone(), v_table.clone()])?);
    }
    v_best = rt::b(B::max, &[v_matches.clone()], &[("key", V::Builtin(B::len))])?;
    if { let mut r1241 = false;
    'g1241: for x1242 in rt::iter(&v_matches)? {
    let v_food = x1242;
    if (!rt::contains(&v_best, &v_food)? && !rt::contains(&v_best, &rt::method(&v_food, "rstrip", &[rt::k(K + 3 /* s */).clone()], &[])?)? && !rt::contains(&v_best, &self::_plurals(&[v_food.clone()])?)?) { r1241 = true; break 'g1241; }
    }
r1241 } {
        return Ok(V::None);
    }
    v_parts = rt::split(&v_best)?;
    'l1244: for x1243 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_parts)?))?, &V::Int(1))?], &[])?)? {
        v_index = x1243;
        v_chunk = rt::slice(&v_words, &v_index, &rt::add(&v_index, &V::int(rt::len(&v_parts)?))?, &V::None)?;
        if !rt::eq(&rt::slice(&v_chunk, &V::None, &V::Int(-1), &V::None)?, &rt::slice(&v_parts, &V::None, &V::Int(-1), &V::None)?) {
            continue 'l1244;
        }
        if (!rt::eq(&rt::index(&v_chunk, &V::Int(-1))?, &rt::index(&v_parts, &V::Int(-1))?) && !rt::eq(&rt::index(&v_chunk, &V::Int(-1))?, &self::_plurals(&[rt::index(&v_parts, &V::Int(-1))?])?)) {
            continue 'l1244;
        }
        v_before = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { V::None };
        v_after = if rt::lt(&rt::add(&v_index, &V::int(rt::len(&v_parts)?))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::int(rt::len(&v_parts)?))?)? } else { V::None };
        if (rt::truthy(&v_after) && (rt::contains(&rt::g(n::G__NUTRIENT_DISH), &v_after)? || rt::contains(&rt::g(n::G__NUTRIENT_JOIN), &v_after)?)) {
            return Ok(V::None);
        }
        if (rt::truthy(&v_before) && rt::contains(&rt::g(n::G__NUTRIENT_JOIN), &v_before)?) {
            return Ok(V::None);
        }
        return Ok(V::tuple(vec![v_best.clone(), self::_portion_count(&[v_words.clone(), v_index.clone()])?]));
    }
    return Ok(V::None);
}
static SIG__nutrient_food: rt::Sig = rt::Sig { name: "_nutrient_food", params: &["clean", "table"], positional: 2, vararg: false, kwarg: false };

/// The column of the table the line asks about, or None.
pub fn _nutrient_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_column = V::Undef;
    'l1246: for x1245 in rt::iter(&rt::g(n::G__NUTRIENT_WORDS))? {
        let w1247 = x1245;
        let u1247 = rt::unpack(&w1247, 2)?;
        v_word = u1247[0].clone();
        v_column = u1247[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 764 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 767 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) {
            return Ok(v_column.clone());
        }
    }
    return Ok(V::None);
}
static SIG__nutrient_asked: rt::Sig = rt::Sig { name: "_nutrient_asked", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A number of grams as a person would say it.
pub fn _grams(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::le(&v_value, &V::Int(0))? {
        return Ok(V::None);
    }
    if rt::lt(&v_value, &V::Int(1))? {
        return Ok(rt::k(K + 768 /* under a gram */).clone());
    }
    if rt::eq(&rt::b(B::float, &[v_value.clone()], &[])?, &rt::b(B::int, &[v_value.clone()], &[])?) {
        return Ok(rt::rem(rt::k(K + 769 /* %d */), &rt::b(B::int, &[v_value.clone()], &[])?)?);
    }
    return Ok(rt::method(&rt::method(&rt::rem(rt::k(K + 770 /* %.1f */), &v_value)?, "rstrip", &[rt::k(K + 771 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 630 /* . */).clone()], &[])?);
}
static SIG__grams: rt::Sig = rt::Sig { name: "_grams", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The figure a row is written for, and its unit: "a 200ml glass" -> (200.0, "ml").
pub fn _portion_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_portion = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::b(B::re_search, &[rt::k(K + 772 /* (\\d+(?:\\.\\d+)?)\\s*(g|ml)\\b */).clone(), rt::lower(&rt::str(&v_portion))?], &[])?;
    return Ok(if rt::truthy(&v_found) { V::tuple(vec![rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, rt::method(&v_found, "group", &[V::Int(2)], &[])?]) } else { V::None });
}
static SIG__portion_size: rt::Sig = rt::Sig { name: "_portion_size", params: &["portion"], positional: 1, vararg: false, kwarg: false };

/// The weight the line asks about as a multiple of the row's portion, and the words used.
pub fn _weight_in_the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_portion = a[1].clone();
    let mut v_base = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_scale = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_found = V::Undef;
    let mut v_many = V::Undef;
    v_base = self::_portion_size(&[v_portion.clone()])?;
    if rt::is_none(&v_base) {
        return Ok(V::None);
    }
    'l1249: for x1248 in rt::iter(&rt::g(n::G__WEIGHT_WORDS))? {
        let w1250 = x1248;
        let u1250 = rt::unpack(&w1250, 3)?;
        v_pattern = u1250[0].clone();
        v_scale = u1250[1].clone();
        v_unit = u1250[2].clone();
        v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 773 /* (\\d+(?:\\.\\d+)?)\\s*(?: */), &v_pattern)?, rt::k(K + 774 /* )\\b */))?, v_clean.clone()], &[])?;
        if (rt::truthy(&v_found) && rt::eq(&rt::index(&v_base, &V::Int(1))?, &v_unit)) {
            return Ok(V::tuple(vec![rt::div(&rt::mul(&rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, &v_scale)?, &rt::index(&v_base, &V::Int(0))?)?, rt::method(&v_found, "group", &[V::Int(0)], &[])?]));
        }
    }
    if rt::eq_str(&rt::index(&v_base, &V::Int(1))?, "ml") {
        v_found = rt::b(B::re_search, &[rt::k(K + 776 /* \\b(half a pint|a pint|one pint)\\b */).clone(), v_clean.clone()], &[])?;
        if rt::truthy(&v_found) {
            v_many = if rt::truthy(&rt::method(&rt::method(&v_found, "group", &[V::Int(1)], &[])?, "startswith", &[rt::k(K + 777 /* half */).clone()], &[])?) { V::Float(0.5) } else { V::Float(1.0) };
            return Ok(V::tuple(vec![rt::div(&rt::mul(&v_many, &V::Float(568.0))?, &rt::index(&v_base, &V::Int(0))?)?, rt::method(&v_found, "group", &[V::Int(1)], &[])?]));
        }
    }
    return Ok(V::None);
}
static SIG__weight_in_the_line: rt::Sig = rt::Sig { name: "_weight_in_the_line", params: &["clean", "portion"], positional: 2, vararg: false, kwarg: false };

/// A figure the way a person says it: 2.7, 30, 900.
pub fn _figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    if rt::ge(&v_value, &V::Int(10))? {
        return Ok(rt::rem(rt::k(K + 769 /* %d */), &rt::b(B::int, &[rt::b(B::round, &[v_value.clone()], &[])?], &[])?)?);
    }
    return Ok(rt::method(&rt::method(&rt::rem(rt::k(K + 770 /* %.1f */), &v_value)?, "rstrip", &[rt::k(K + 771 /* 0 */).clone()], &[])?, "rstrip", &[rt::k(K + 630 /* . */).clone()], &[])?);
}
static SIG__figure: rt::Sig = rt::Sig { name: "_figure", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// What an ordinary portion of the food the line names holds of the nutrient it asks about.
pub fn _nutrients(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_column = V::Undef;
    let mut v_read = V::Undef;
    let mut v_found = V::Undef;
    let mut v_food = V::Undef;
    let mut v_count = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_portion = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_value = V::Undef;
    let mut v_scaled = V::Undef;
    let mut v_said_amount = V::Undef;
    let mut v_weighed = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_head = V::Undef;
    let mut v_name = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_share = V::Undef;
    let mut v_hedge = V::Undef;
    v_clean = rt::lower(&{ let o1251 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1251) { o1251 } else { rt::k(K + 1 /*  */).clone() } })?;
    if !rt::truthy(&v_clean) {
        return Ok(V::None);
    }
    v_plain = rt::lower(&{ let o1252 = rt::get(&v_understood, rt::k(K + 778 /* plain */))?; if rt::truthy(&o1252) { o1252 } else { rt::k(K + 1 /*  */).clone() } })?;
    if rt::eq(&v_plain, &v_clean) {
        v_plain = rt::k(K + 1 /*  */).clone();
    }
    v_column = self::_nutrient_asked(&[v_clean.clone()])?;
    v_read = v_clean.clone();
    if (rt::is_none(&v_column) && rt::truthy(&v_plain)) {
        v_column = self::_nutrient_asked(&[v_plain.clone()])?;
        v_read = if !rt::is_none(&v_column) { v_plain.clone() } else { v_clean.clone() };
    }
    if rt::is_none(&v_column) {
        return Ok(V::None);
    }
    v_found = self::_nutrient_food(&[v_read.clone(), rt::g(n::G_FOOD_NUTRIENTS)])?;
    if (rt::is_none(&v_found) && rt::truthy(&v_plain)) {
        v_found = self::_nutrient_food(&[if rt::eq(&v_read, &v_clean) { v_plain.clone() } else { v_clean.clone() }, rt::g(n::G_FOOD_NUTRIENTS)])?;
    }
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    let w1253 = v_found.clone();
    let u1253 = rt::unpack(&w1253, 2)?;
    v_food = u1253[0].clone();
    v_count = u1253[1].clone();
    let w1254 = rt::index(&rt::g(n::G_FOOD_NUTRIENTS), &v_food)?;
    let u1254 = rt::unpack(&w1254, 3)?;
    v_subject = u1254[0].clone();
    v_portion = u1254[1].clone();
    v_numbers = u1254[2].clone();
    if !rt::contains(&v_numbers, &v_column)? {
        return Ok(V::None);
    }
    v_value = rt::mul(&rt::index(&v_numbers, &v_column)?, &v_count)?;
    let p1255_0 = V::None;
    let p1255_1 = V::None;
    v_scaled = p1255_0;
    v_said_amount = p1255_1;
    if rt::eq(&v_count, &V::Int(1)) {
        v_weighed = self::_weight_in_the_line(&[v_clean.clone(), v_portion.clone()])?;
        if !rt::is_none(&v_weighed) {
            let w1256 = v_weighed.clone();
            let u1256 = rt::unpack(&w1256, 2)?;
            v_scaled = u1256[0].clone();
            v_said_amount = u1256[1].clone();
            if rt::lt(&rt::b(B::abs, &[rt::sub(&v_scaled, &V::Float(1.0))?], &[])?, &V::Float(0.01))? {
                v_scaled = V::None;
            }
        } else {
            if rt::is_none(&self::_portion_size(&[v_portion.clone()])?) {
                'l1258: for x1257 in rt::iter(&rt::method(&rt::g(n::G__AMOUNT_ASKED), "findall", &[v_clean.clone()], &[])?)? {
                    v_word = x1257;
                    if !rt::truthy(&v_word) {
                        return Ok(V::None);
                    }
                    if (rt::contains(&rt::lower(&v_portion)?, &v_word)? || rt::contains(&rt::lower(&v_portion)?, &self::_plurals(&[v_word.clone()])?)?) {
                        continue 'l1258;
                    }
                    if (rt::contains(&rt::lower(&v_subject)?, &v_word)? || rt::contains(&rt::lower(&v_subject)?, &self::_plurals(&[v_word.clone()])?)?) {
                        continue 'l1258;
                    }
                    return Ok(V::None);
                }
            }
        }
    }
    v_said = rt::add(&rt::method(&rt::slice(&v_subject, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_subject, &V::Int(1), &V::None, &V::None)?)?;
    if rt::gt(&v_count, &V::Int(1))? {
        v_pieces = rt::split(&v_said)?;
        if rt::contains(rt::k(K + 779), &rt::index(&v_pieces, &V::Int(0))?)? {
            v_pieces = rt::slice(&v_pieces, &V::Int(1), &V::None, &V::None)?;
        }
        v_head = if rt::contains(&v_pieces, rt::k(K + 780 /* of */))? { rt::sub(&rt::method(&v_pieces, "index", &[rt::k(K + 780 /* of */).clone()], &[])?, &V::Int(1))? } else { rt::sub(&V::int(rt::len(&v_pieces)?), &V::Int(1))? };
        let w1259 = self::_plurals(&[rt::index(&v_pieces, &v_head)?])?;
        rt::set_index(&v_pieces, &v_head, w1259)?;
        v_said = rt::add(&rt::add(&if !rt::eq(&v_count, &rt::b(B::int, &[v_count.clone()], &[])?) { rt::rem(rt::k(K + 781 /* %g  */), &v_count)? } else { rt::method(&{ let mut d1260 = rt::Dict::default();
rt::dict_put(&mut d1260, V::Int(2), rt::k(K + 782 /* Two */).clone())?;
rt::dict_put(&mut d1260, V::Int(3), rt::k(K + 783 /* Three */).clone())?;
rt::dict_put(&mut d1260, V::Int(4), rt::k(K + 784 /* Four */).clone())?;
rt::dict_put(&mut d1260, V::Int(5), rt::k(K + 785 /* Five */).clone())?;
rt::dict_put(&mut d1260, V::Int(6), rt::k(K + 786 /* Six */).clone())?;
rt::dict_put(&mut d1260, V::Int(7), rt::k(K + 787 /* Seven */).clone())?;
rt::dict_put(&mut d1260, V::Int(8), rt::k(K + 788 /* Eight */).clone())?;
rt::dict_put(&mut d1260, V::Int(9), rt::k(K + 789 /* Nine */).clone())?;
rt::dict_put(&mut d1260, V::Int(10), rt::k(K + 790 /* Ten */).clone())?;
V::dict(d1260) }, "get", &[rt::b(B::int, &[v_count.clone()], &[])?, rt::str(&rt::b(B::int, &[v_count.clone()], &[])?)], &[])? }, rt::k(K + 10 /*   */))?, &rt::method(rt::k(K + 10 /*   */), "join", &[v_pieces.clone()], &[])?)?;
        v_subject = v_said.clone();
        v_portion = rt::k(K + 1 /*  */).clone();
    }
    v_name = rt::index(&rt::index(&rt::g(n::G_NUTRIENT_COLUMNS), &v_column)?, &V::Int(1))?;
    v_unit = if rt::contains(rt::k(K + 791), &v_column)? { rt::k(K + 792 /* mg */).clone() } else { rt::k(K + 126 /* g */).clone() };
    v_plural = V::Bool((rt::gt(&v_count, &V::Int(1))? || rt::contains(&rt::g(n::G__CALORIE_PLURAL), &v_food)? || !rt::contains(rt::k(K + 793), &rt::slice(&v_subject, &V::None, &V::Int(2), &V::None)?)?));
    if rt::truthy(&v_scaled) {
        v_said = rt::add(&rt::method(&rt::slice(&v_said_amount, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said_amount, &V::Int(1), &V::None, &V::None)?)?;
        if !rt::contains(&rt::lower(&v_said)?, &v_food)? {
            let z1261 = rt::add(rt::k(K + 794 /*  of  */), &v_food)?;
            rt::iadd(&mut v_said, &z1261)?;
        }
        let mut y1262 = v_value.clone();
        let z1262 = v_scaled.clone();
        y1262 = rt::mul(&y1262, &z1262)?;
        v_value = y1262;
    }
    v_amount = if rt::truthy(&v_value) { self::_figure(&[v_value.clone()])? } else { V::None };
    if rt::is_none(&v_amount) {
        v_sentence = rt::rem(rt::k(K + 795 /* %s %s no %s to speak of */), &V::tuple(vec![v_said.clone(), if rt::truthy(&v_plural) { rt::k(K + 796 /* have */).clone() } else { rt::k(K + 797 /* has */).clone() }, v_name.clone()]))?;
    } else {
        v_sentence = rt::rem(rt::k(K + 798 /* %s %s about %s%s of %s */), &V::tuple(vec![v_said.clone(), if rt::truthy(&v_plural) { rt::k(K + 796 /* have */).clone() } else { rt::k(K + 797 /* has */).clone() }, v_amount.clone(), v_unit.clone(), v_name.clone()]))?;
    }
    if (rt::truthy(&v_portion) && !rt::eq_str(&v_portion, "one") && !rt::truthy(&v_scaled) && !rt::contains(&rt::lower(&v_said)?, &rt::lower(&v_portion)?)?) {
        let z1263 = rt::rem(rt::k(K + 800 /*  (%s) */), &v_portion)?;
        rt::iadd(&mut v_sentence, &z1263)?;
    }
    let z1264 = rt::k(K + 630 /* . */).clone();
    rt::iadd(&mut v_sentence, &z1264)?;
    if (rt::eq_str(&v_column, "protein") && rt::truthy(&v_value)) {
        if rt::ge(&v_value, &V::Int(50))? {
            let z1265 = rt::k(K + 802 /*  That is more protein than an adult needs in a day. */).clone();
            rt::iadd(&mut v_sentence, &z1265)?;
        } else {
            'l1267: for x1266 in rt::iter(&rt::g(n::G__PROTEIN_SHARES))? {
                let w1268 = x1266;
                let u1268 = rt::unpack(&w1268, 2)?;
                v_share = u1268[0].clone();
                v_word = u1268[1].clone();
                if rt::ge(&rt::div(&v_value, &V::Float(50.0))?, &v_share)? {
                    v_hedge = if rt::eq_str(&v_word, "most") { rt::k(K + 1 /*  */).clone() } else { rt::k(K + 804 /* about  */).clone() };
                    let z1269 = rt::rem(rt::k(K + 805 /*  That is %s%s of a day's protein for an adult. */), &V::tuple(vec![v_hedge.clone(), v_word.clone()]))?;
                    rt::iadd(&mut v_sentence, &z1269)?;
                    break 'l1267;
                }
            }
        }
    }
    if rt::contains(&rt::g(n::G_NUTRIENT_CONTEXT), &v_column)? {
        let z1270 = rt::add(rt::k(K + 10 /*   */), &rt::index(&rt::g(n::G_NUTRIENT_CONTEXT), &v_column)?)?;
        rt::iadd(&mut v_sentence, &z1270)?;
    }
    return Ok(v_sentence.clone());
}
static SIG__nutrients: rt::Sig = rt::Sig { name: "_nutrients", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a word of the line is a food one of the calorie and nutrient tables holds.
pub fn _names_a_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_lowered = V::Undef;
    let mut v_table = V::Undef;
    let mut v_name = V::Undef;
    v_lowered = rt::lower(&v_line)?;
    'l1272: for x1271 in rt::iter(&V::tuple(vec![rt::g(n::G_FOOD_CALORIES), rt::g(n::G_FOOD_CALORIE_MEALS), rt::g(n::G_FOOD_NUTRIENTS)]))? {
        v_table = x1271;
        'l1274: for x1273 in rt::iter(&v_table)? {
            v_name = x1273;
            if (rt::truthy(&v_name) && rt::contains(&v_lowered, &v_name)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_food: rt::Sig = rt::Sig { name: "_names_a_food", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The calories in the food the line names, from FOOD_CALORIES.
pub fn _calories(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_words = V::Undef;
    let mut v__part_of_a_dish = V::Undef;
    let mut v_meal = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_portion = V::Undef;
    let mut v_count = V::Undef;
    let mut v_said = V::Undef;
    let mut v_matches = V::Undef;
    let mut v_slipped = V::Undef;
    let mut v_best = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_back = V::Undef;
    let mut v_verb = V::Undef;
    v_clean = { let o1275 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1275) { o1275 } else { rt::k(K + 1 /*  */).clone() } };
    v_plain = { let o1276 = rt::get(&v_understood, rt::k(K + 778 /* plain */))?; if rt::truthy(&o1276) { o1276 } else { rt::k(K + 1 /*  */).clone() } };
    if (rt::truthy(&v_plain) && !rt::eq(&v_plain, &v_clean) && !rt::truthy(&self::_names_a_food(&[v_clean.clone()])?)) {
        v_clean = v_plain.clone();
    }
    if !{ let mut r1277 = false;
    'g1277: for x1278 in rt::iter(&rt::g(n::G_CALORIE_ASKS))? {
    let v_word = x1278;
    if rt::contains(&v_clean, &v_word)? { r1277 = true; break 'g1277; }
    }
r1277 } {
        return Ok(V::None);
    }
    if { let mut r1279 = false;
    'g1279: for x1280 in rt::iter(&rt::g(n::G__CALORIE_OWN))? {
    let v_food = x1280;
    if rt::contains(&v_clean, &v_food)? { r1279 = true; break 'g1279; }
    }
r1279 } {
        return Ok(V::None);
    }
    if { let mut r1281 = false;
    'g1281: for x1282 in rt::iter(&rt::g(n::G__CALORIE_NOT_A_DISH))? {
    let v_word = x1282;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 764 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 767 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) { r1281 = true; break 'g1281; }
    }
r1281 } {
        return Ok(V::None);
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 766 /* [a-z0-9']+ */).clone(), v_clean.clone()], &[])?;
    v__part_of_a_dish = { static SIG: rt::Sig = rt::Sig { name: "_part_of_a_dish", params: &["name"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_tail = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    v_tail = rt::index(&rt::split(&v_name)?, &V::Int(-1))?;
    'l1284: for x1283 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w1285 = x1283;
        let u1285 = rt::unpack(&w1285, 2)?;
        v_i = u1285[0].clone();
        v_word = u1285[1].clone();
        if rt::eq(&v_word, &v_tail) {
            v_after = if rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_i, &V::Int(1))?)? } else { V::None };
            return Ok(V::Bool(rt::contains(&rt::g(n::G__CALORIE_DISH), &v_after)?));
        }
    }
    return Ok(V::Bool(false));
}) };
    v_meal = V::None;
    'l1287: for x1286 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_FOOD_CALORIE_MEALS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_dish = x1286;
        if rt::truthy(&rt::call(&v__part_of_a_dish.clone(), &[v_dish.clone()], &[])?) {
            continue 'l1287;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 764 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_dish.clone()], &[])?)?, rt::k(K + 767 /* (?![a-z0-9]) */))?, v_clean.clone()], &[])?) {
            v_meal = v_dish.clone();
            break 'l1287;
        }
    }
    if rt::truthy(&v_meal) {
        let w1288 = rt::index(&rt::g(n::G_FOOD_CALORIE_MEALS), &v_meal)?;
        let u1288 = rt::unpack(&w1288, 3)?;
        v_subject = u1288[0].clone();
        v_portion = u1288[1].clone();
        v_count = u1288[2].clone();
        v_said = rt::add(&rt::method(&rt::slice(&v_subject, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_subject, &V::Int(1), &V::None, &V::None)?)?;
        return Ok({ let mut s1289 = String::new(); rt::push_str(&mut s1289, &v_said); s1289.push_str(" is about "); rt::push_str(&mut s1289, &v_count); s1289.push_str(" calories ("); rt::push_str(&mut s1289, &v_portion); s1289.push_str(")."); V::from(s1289) });
    }
    v_matches = V::list({ let mut l1290: Vec<V> = Vec::new();
    for x1291 in rt::iter(&rt::g(n::G_FOOD_CALORIES))? {
    let v_food = x1291;
    if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 764 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_food.clone()], &[])?)?, rt::k(K + 765 /* s?(?![a-z0-9]) */))?, v_clean.clone()], &[])?) { continue; }
    l1290.push(v_food.clone());
    }
l1290 });
    if !rt::truthy(&v_matches) {
        v_slipped = self::_the_food_named_by_a_slip(&[v_words.clone(), rt::g(n::G_FOOD_CALORIES)])?;
        if rt::is_none(&v_slipped) {
            return Ok(V::None);
        }
        v_matches = V::list(vec![rt::index(&v_slipped, &V::Int(0))?]);
    }
    v_best = rt::b(B::max, &[v_matches.clone()], &[("key", V::Builtin(B::len))])?;
    if { let mut r1292 = false;
    'g1292: for x1293 in rt::iter(&v_matches)? {
    let v_food = x1293;
    if !rt::contains(&v_best, &v_food)? { r1292 = true; break 'g1292; }
    }
r1292 } {
        return Ok(V::None);
    }
    let p1294_0 = rt::index(&rt::split(&v_best)?, &V::Int(0))?;
    let p1294_1 = rt::index(&rt::split(&v_best)?, &V::Int(-1))?;
    v_head = p1294_0;
    v_tail = p1294_1;
    let q1295 = V::None;
    v_before = q1295.clone();
    v_after = q1295.clone();
    'l1297: for x1296 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w1298 = x1296;
        let u1298 = rt::unpack(&w1298, 2)?;
        v_i = u1298[0].clone();
        v_word = u1298[1].clone();
        if rt::eq(&v_word, &v_tail) {
            v_after = if rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_i, &V::Int(1))?)? } else { V::None };
            v_back = rt::add(&rt::sub(&v_i, &V::int(rt::len(&rt::split(&v_best)?)?))?, &V::Int(1))?;
            v_before = if rt::ge(&v_back, &V::Int(1))? { rt::index(&v_words, &rt::sub(&v_back, &V::Int(1))?)? } else { V::None };
        }
    }
    if (rt::truthy(&v_after) && (rt::contains(&rt::g(n::G__CALORIE_DISH), &v_after)? || rt::contains(&rt::g(n::G__CALORIE_JOIN), &v_after)?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_before) && rt::contains(&rt::g(n::G__CALORIE_JOIN), &v_before)?) {
        return Ok(V::None);
    }
    let w1299 = rt::index(&rt::g(n::G_FOOD_CALORIES), &v_best)?;
    let u1299 = rt::unpack(&w1299, 3)?;
    v_subject = u1299[0].clone();
    v_portion = u1299[1].clone();
    v_count = u1299[2].clone();
    v_said = rt::add(&rt::method(&rt::slice(&v_subject, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_subject, &V::Int(1), &V::None, &V::None)?)?;
    v_verb = if (rt::contains(&rt::g(n::G__CALORIE_PLURAL), &v_best)? && !rt::contains(rt::k(K + 806), &rt::slice(&v_subject, &V::None, &V::Int(2), &V::None)?)?) { rt::k(K + 618 /* are */).clone() } else { rt::k(K + 807 /* is */).clone() };
    return Ok({ let mut s1300 = String::new(); rt::push_str(&mut s1300, &v_said); s1300.push_str(" "); rt::push_str(&mut s1300, &v_verb); s1300.push_str(" about "); rt::push_str(&mut s1300, &v_count); s1300.push_str(" calories ("); rt::push_str(&mut s1300, &v_portion); s1300.push_str(")."); V::from(s1300) });
}
static SIG__calories: rt::Sig = rt::Sig { name: "_calories", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// How the dish changes when the gluten comes out, and the pastry and the loaf are not one job.
pub fn _gluten_free(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_said = V::Undef;
    v_clean = { let o1301 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1301) { o1301 } else { rt::k(K + 1 /*  */).clone() } };
    v_folded = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::b(B::re_sub, &[rt::k(K + 808 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 10 /*   */).clone(), rt::lower(&v_clean)?], &[])?)?, rt::k(K + 10 /*   */))?;
    if (rt::truthy(&rt::b(B::re_match, &[rt::k(K + 809 /* (is|are|does|do|can|should)\\b */).clone(), v_clean.clone()], &[])?) && !{ let mut r1302 = false;
    'g1302: for x1303 in rt::iter(&rt::g(n::G__GLUTEN_MAKING))? {
    let v_word = x1303;
    if rt::contains(&v_folded, &rt::rem(rt::k(K + 40 /*  %s  */), &v_word)?)? { r1302 = true; break 'g1302; }
    }
r1302 }) {
        return Ok(rt::k(K + 810).clone());
    }
    if { let mut r1304 = false;
    'g1304: for x1305 in rt::iter(rt::k(K + 811))? {
    let v_word = x1305;
    if rt::contains(&v_folded, &rt::rem(rt::k(K + 40 /*  %s  */), &v_word)?)? { r1304 = true; break 'g1304; }
    }
r1304 } {
        return Ok(rt::k(K + 812).clone());
    }
    if { let mut r1306 = false;
    'g1306: for x1307 in rt::iter(rt::k(K + 813))? {
    let v_word = x1307;
    if rt::contains(&v_folded, &rt::rem(rt::k(K + 40 /*  %s  */), &v_word)?)? { r1306 = true; break 'g1306; }
    }
r1306 } {
        return Ok(rt::k(K + 814).clone());
    }
    if { let mut r1308 = false;
    'g1308: for x1309 in rt::iter(rt::k(K + 815))? {
    let v_word = x1309;
    if rt::contains(&v_folded, &rt::rem(rt::k(K + 40 /*  %s  */), &v_word)?)? { r1308 = true; break 'g1308; }
    }
r1308 } {
        return Ok(rt::k(K + 816).clone());
    }
    v_said = rt::k(K + 817).clone();
    if { let mut r1310 = false;
    'g1310: for x1311 in rt::iter(rt::k(K + 818))? {
    let v_word = x1311;
    if rt::contains(&v_folded, &rt::rem(rt::k(K + 40 /*  %s  */), &v_word)?)? { r1310 = true; break 'g1310; }
    }
r1310 } {
        let z1312 = rt::k(K + 819).clone();
        rt::iadd(&mut v_said, &z1312)?;
    }
    return Ok(v_said.clone());
}
static SIG__gluten_free: rt::Sig = rt::Sig { name: "_gluten_free", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Whether this line, in its own words, asks the yes or no about one food.
///
/// The reading a line gets can carry the last few turns, so "what can i do with butter beans"
/// after "im coeliac" reaches the gluten rows on a word it does not say. This is a guard, so the
/// row is never even chosen for such a line and the card that answers it keeps its turn.
pub fn asks_a_gluten_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_food = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_clean = { let o1313 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1313) { o1313 } else { rt::k(K + 1 /*  */).clone() } };
    if !rt::truthy(&rt::method(&rt::g(n::G_GLUTEN_FACT_OPENING), "match", &[v_clean.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_lowered = rt::lower(&v_clean)?;
    if !{ let mut r1314 = false;
    'g1314: for x1315 in rt::iter(&rt::g(n::G_GLUTEN_FACT_ASKS))? {
    let v_ask = x1315;
    if rt::contains(&v_lowered, &v_ask)? { r1314 = true; break 'g1314; }
    }
r1314 } {
        return Ok(V::Bool(false));
    }
    v_food = self::_food_named(&[v_clean.clone()])?;
    if rt::is_none(&v_food) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_GLUTEN_FACT_MAKING), "search", &[rt::method(&v_lowered, "replace", &[v_food.clone(), rt::k(K + 10 /*   */).clone()], &[])?], &[])?)));
}
static SIG_asks_a_gluten_fact: rt::Sig = rt::Sig { name: "asks_a_gluten_fact", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The yes or no about one food, from the families the table says its usual recipe is made of.
pub fn _free_of_gluten_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_food = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_named = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_said = V::Undef;
    let mut v_reply = V::Undef;
    let mut v_swap = V::Undef;
    v_clean = { let o1316 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1316) { o1316 } else { rt::k(K + 1 /*  */).clone() } };
    if !rt::truthy(&rt::method(&rt::g(n::G_GLUTEN_FACT_OPENING), "match", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_food = self::_food_named(&[v_clean.clone()])?;
    if rt::is_none(&v_food) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_GLUTEN_FACT_MAKING), "search", &[rt::method(&rt::lower(&v_clean)?, "replace", &[v_food.clone(), rt::k(K + 10 /*   */).clone()], &[])?], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_GLUTEN_FACT_NOT_PLAIN), &v_food)? {
        return Ok(rt::index(&rt::g(n::G_GLUTEN_FACT_NOT_PLAIN), &v_food)?);
    }
    v_phrase = rt::join(rt::k(K + 588 /* \\s+ */), { let mut l1317: Vec<V> = Vec::new();
    for x1318 in rt::iter(&rt::split(&v_food)?)? {
    let v_part = x1318;
    l1317.push(rt::b(B::re_escape, &[v_part.clone()], &[])?);
    }
l1317 })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 820 /* \\b(?:[a-z]+)\\s+free\\s+ */), &v_phrase)?, rt::k(K + 141 /* \\b */))?, rt::lower(&v_clean)?], &[])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_named = self::_named_as(&[v_clean.clone(), v_food.clone()])?;
    v_plural = self::_is_plural(&[v_food.clone()])?;
    if rt::meets(&rt::g(n::G_GLUTEN), &rt::index(&rt::g(n::G_MADE_OF), &v_food)?)? {
        v_said = if rt::truthy(&v_plural) { rt::k(K + 821 /* are made with wheat flour */).clone() } else { rt::k(K + 822 /* is made with wheat flour */).clone() };
        v_reply = rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 619 /* No:  */), &v_named)?, rt::k(K + 10 /*   */))?, &v_said)?, rt::k(K + 823 /* , so it is not gluten free. */))?;
        if rt::contains(&rt::g(n::G_GLUTEN_FACT_NAMED_SWAP), &v_food)? {
            return Ok(rt::add(&rt::add(&v_reply, rt::k(K + 10 /*   */))?, &rt::index(&rt::g(n::G_GLUTEN_FACT_NAMED_SWAP), &v_food)?)?);
        }
        if rt::contains(&rt::g(n::G_GLUTEN_FACT_SWAPS), &v_food)? {
            v_swap = rt::index(&rt::index(&rt::g(n::G_FAMILY_SAY), &rt::b(B::id, &[rt::g(n::G_GLUTEN)], &[])?)?, &V::Int(1))?;
            return Ok(rt::add(&rt::add(&rt::add(&rt::add(&v_reply, rt::k(K + 10 /*   */))?, &rt::method(&rt::slice(&v_swap, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?)?, &rt::slice(&v_swap, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 630 /* . */))?);
        }
        return Ok(rt::add(&v_reply, rt::k(K + 824))?);
    }
    if rt::contains(&rt::g(n::G_NOT_SETTLED_BY_THE_RECIPE), &v_food)? {
        return Ok(rt::index(&rt::g(n::G_NOT_SETTLED_BY_THE_RECIPE), &v_food)?);
    }
    if rt::truthy(&v_plural) {
        return Ok(rt::add(&rt::add(rt::k(K + 645 /* Yes:  */), &v_named)?, rt::k(K + 825))?);
    }
    return Ok(rt::add(&rt::add(rt::k(K + 645 /* Yes:  */), &v_named)?, rt::k(K + 826))?);
}
static SIG__free_of_gluten_fact: rt::Sig = rt::Sig { name: "_free_of_gluten_fact", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a segment says one of these phrases, unless a word hangs off the appliance.
pub fn _says_gone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrases = a[0].clone();
    let mut v_segments = a[1].clone();
    let mut v_segment = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_found = V::Undef;
    let mut v_after = V::Undef;
    'l1320: for x1319 in rt::iter(&v_segments)? {
        v_segment = x1319;
        'l1322: for x1321 in rt::iter(&v_phrases)? {
            v_phrase = x1321;
            'l1324: for x1323 in rt::iter(&rt::b(B::re_finditer, &[rt::b(B::re_escape, &[v_phrase.clone()], &[])?, v_segment.clone()], &[])?)? {
                v_found = x1323;
                v_after = rt::method(&rt::index(&rt::method(&rt::strip(&rt::slice(&v_segment, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?, "split", &[rt::k(K + 10 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 145 /* .,!?;: */).clone()], &[])?;
                if !rt::contains(&rt::g(n::G_LACK_ATTACHED), &v_after)? {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_gone: rt::Sig = rt::Sig { name: "_says_gone", params: &["phrases", "segments"], positional: 2, vararg: false, kwarg: false };

/// The line as this module reads it: what they typed, and the words it was read into.
pub fn _line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(rt::lower(&rt::add(&rt::add(&{ let o1325 = rt::get(&{ let o1327 = v_understood.clone(); if rt::truthy(&o1327) { o1327 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1325) { o1325 } else { rt::k(K + 1 /*  */).clone() } }, rt::k(K + 10 /*   */))?, &{ let o1328 = rt::get(&{ let o1330 = v_understood.clone(); if rt::truthy(&o1330) { o1330 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 39 /* norm_text */))?; if rt::truthy(&o1328) { o1328 } else { rt::k(K + 1 /*  */).clone() } })?)?);
}
static SIG__line: rt::Sig = rt::Sig { name: "_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The appliances this line says it does not have.
pub fn missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_segments = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_name = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_phrase = V::Undef;
    v_text = self::_line(&[v_understood.clone()])?;
    v_segments = rt::method(&v_text, "split", &[rt::k(K + 827 /* | */).clone()], &[])?;
    v_gone = rt::b(B::set, &[], &[])?;
    'l1332: for x1331 in rt::iter(&rt::g(n::G_LACKS))? {
        let w1333 = x1331;
        let u1333 = rt::unpack(&w1333, 2)?;
        v_name = u1333[0].clone();
        v_phrases = u1333[1].clone();
        if rt::truthy(&self::_says_gone(&[v_phrases.clone(), v_segments.clone()])?) {
            let _ = rt::method(&v_gone, "add", &[v_name.clone()], &[])?;
        }
    }
    'l1335: for x1334 in rt::iter(&rt::g(n::G_LACK_SAID))? {
        let w1336 = x1334;
        let u1336 = rt::unpack(&w1336, 2)?;
        v_name = u1336[0].clone();
        v_phrase = u1336[1].clone();
        if (!rt::contains(&v_gone, &v_name)? && rt::truthy(&self::_says_gone(&[V::tuple(vec![v_phrase.clone()]), v_segments.clone()])?)) {
            let _ = rt::method(&v_gone, "add", &[v_name.clone()], &[])?;
        }
    }
    return Ok(v_gone.clone());
}
static SIG_missing: rt::Sig = rt::Sig { name: "missing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _sentences(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l1337: Vec<V> = Vec::new();
    for x1338 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 828 /* (?<=[.!?;:])\\s+|\\n+ */).clone(), v_text.clone()], &[])?)? {
    let v_one = x1338;
    if !rt::truthy(&rt::strip(&v_one)?) { continue; }
    l1337.push(v_one.clone());
    }
l1337 }));
}
static SIG__sentences: rt::Sig = rt::Sig { name: "_sentences", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when this answer tells you to use something the line says it has not got.
pub fn unusable(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_gone = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_name = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_word = V::Undef;
    v_gone = self::missing(&[v_understood.clone()])?;
    if (!rt::truthy(&v_gone) || !rt::isa(&v_text, &[B::str]) || !rt::truthy(&rt::strip(&v_text)?)) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::lower(&rt::str(&{ let o1339 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1339) { o1339 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if { let mut r1340 = false;
    'g1340: for x1341 in rt::iter(&rt::g(n::G_EMPTY_ASK_PHRASES))? {
    let v_phrase = x1341;
    if rt::contains(&v_clean, &v_phrase)? { r1340 = true; break 'g1340; }
    }
r1340 } {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[], &[])?;
    'l1343: for x1342 in rt::iter(&v_gone)? {
        v_name = x1342;
        let _ = rt::method(&v_words, "update", &[rt::method(&rt::g(n::G_REQUIRES), "get", &[v_name.clone(), rt::k(K + 19).clone()], &[])?], &[])?;
    }
    'l1345: for x1344 in rt::iter(&self::_sentences(&[rt::lower(&v_text)?])?)? {
        v_sentence = x1344;
        'l1347: for x1346 in rt::iter(&v_words)? {
            v_word = x1346;
            if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 141 /* \\b */))?, v_sentence.clone()], &[])?) {
                continue 'l1347;
            }
            if { let mut r1348 = false;
            'g1348: for x1349 in rt::iter(&rt::g(n::G_TURNS_DOWN))? {
            let v_one = x1349;
            if rt::contains(&rt::split(&v_sentence)?, &v_one)? { r1348 = true; break 'g1348; }
            }
r1348 } {
                continue 'l1347;
            }
            if { let mut r1350 = false;
            'g1350: for x1351 in rt::iter(&rt::g(n::G_DECIDING))? {
            let v_one = x1351;
            if rt::contains(&v_sentence, &v_one)? { r1350 = true; break 'g1350; }
            }
r1350 } {
                continue 'l1347;
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_unusable: rt::Sig = rt::Sig { name: "unusable", params: &["text", "understood"], positional: 2, vararg: false, kwarg: false };

/// The pan answer for the bake the line names, because a hob cooks it and a fridge cake is not it.
pub fn _griddle_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_batter = V::Undef;
    let mut v_dough = V::Undef;
    let mut v_name = V::Undef;
    let mut v_warm = V::Undef;
    let mut v_named = V::Undef;
    let mut v_other = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o1352 = v_said.clone(); if rt::truthy(&o1352) { o1352 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_batter = rt::method(&rt::g(n::G_GRIDDLE_BATTER), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_batter) {
        return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 829 /* A  */), &rt::method(&rt::method(&v_batter, "group", &[V::Int(0)], &[])?, "rstrip", &[rt::k(K + 3 /* s */).clone()], &[])?)?, rt::k(K + 830))?, &rt::g(n::G__GRIDDLE_TAIL))?);
    }
    v_dough = rt::method(&rt::g(n::G_GRIDDLE_DOUGH), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_dough) {
        v_name = rt::method(&v_dough, "group", &[V::Int(0)], &[])?;
        if !rt::contains(rt::k(K + 831), &rt::method(&v_name, "rstrip", &[rt::k(K + 3 /* s */).clone()], &[])?)? {
            return Ok(rt::add(&rt::add(&rt::add(rt::k(K + 829 /* A  */), &rt::method(&v_name, "rstrip", &[rt::k(K + 3 /* s */).clone()], &[])?)?, rt::k(K + 832))?, &rt::g(n::G__GRIDDLE_TAIL))?);
        }
        return Ok(rt::add(rt::k(K + 833), &rt::g(n::G__GRIDDLE_TAIL))?);
    }
    v_warm = rt::b(B::re_search, &[rt::k(K + 834).clone(), v_text.clone()], &[])?;
    v_named = if rt::truthy(&v_warm) { rt::method(&rt::method(&v_warm, "group", &[V::Int(0)], &[])?, "rstrip", &[rt::k(K + 3 /* s */).clone()], &[])? } else { rt::k(K + 835 /* wrap */).clone() };
    v_other = if rt::truthy(&rt::method(&v_named, "startswith", &[rt::k(K + 836 /* pitt */).clone()], &[])?) { rt::k(K + 837 /* and a wrap warms the same way */).clone() } else { rt::k(K + 838 /* and a pitta puffs the same way */).clone() };
    return Ok(rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 829 /* A  */), &v_named)?, rt::k(K + 839))?, &v_other)?, rt::k(K + 34 /* .  */))?, &rt::g(n::G__GRIDDLE_TAIL))?);
}
static SIG__griddle_answer: rt::Sig = rt::Sig { name: "_griddle_answer", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is asking for the sweet course rather than a meal.
pub fn _asks_for_sweet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::lower(&rt::str(&v_text))?;
    if rt::contains(&v_text, rt::k(K + 840 /* sweet potato */))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SWEET_ASK), "search", &[v_text.clone()], &[])?)));
}
static SIG__asks_for_sweet: rt::Sig = rt::Sig { name: "_asks_for_sweet", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The no-oven answer, with the quantities doubled when the line says how many are coming.
pub fn _no_baking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_base = V::Undef;
    let mut v_many = V::Undef;
    v_said = rt::str(&{ let o1353 = v_text.clone(); if rt::truthy(&o1353) { o1353 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G_GRIDDLE_BAKES), "search", &[v_said.clone()], &[])?) {
        return Ok(self::_griddle_answer(&[v_said.clone()])?);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BREAD), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_CAKEISH), "search", &[v_said.clone()], &[])?)) {
        v_base = rt::g(n::G_NO_OVEN_BREAD);
    } else {
        v_base = rt::add(&rt::g(n::G_NO_BAKING), &if rt::truthy(&rt::method(&rt::g(n::G_BREAD), "search", &[v_said.clone()], &[])?) { rt::add(rt::k(K + 10 /*   */), &rt::g(n::G_NO_OVEN_BREAD))? } else { rt::k(K + 1 /*  */).clone() })?;
    }
    v_many = rt::method(&rt::g(n::G_CROWD), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_many) {
        return Ok(v_base.clone());
    }
    return Ok(rt::add(&v_base, &rt::add(&rt::add(rt::k(K + 841 /*  For  */), &rt::method(&v_many, "group", &[], &[])?)?, rt::k(K + 842))?)?);
}
static SIG__no_baking: rt::Sig = rt::Sig { name: "_no_baking", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The pudding answer, with the quantity worked out when the line says how many are coming.
pub fn _pudding_ideas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_many = V::Undef;
    v_text = rt::lower(&rt::str(&{ let o1354 = rt::get(&{ let o1356 = v_understood.clone(); if rt::truthy(&o1356) { o1356 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1354) { o1354 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_many = rt::method(&rt::g(n::G_CROWD), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_many) {
        return Ok(rt::g(n::G_PUDDING_IDEAS));
    }
    return Ok(rt::add(&rt::g(n::G_PUDDING_IDEAS), &rt::add(&rt::add(rt::k(K + 841 /*  For  */), &rt::method(&v_many, "group", &[], &[])?)?, rt::k(K + 843))?)?);
}
static SIG__pudding_ideas: rt::Sig = rt::Sig { name: "_pudding_ideas", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// An answer for a line that says the kitchen has no oven or no microwave, or None.
pub fn without(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_gone = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_listing = V::Undef;
    let mut v_named = V::Undef;
    let mut v_baking = V::Undef;
    let mut v_how = V::Undef;
    let mut v_have = V::Undef;
    v_gone = self::missing(&[v_understood.clone()])?;
    if !rt::truthy(&v_gone) {
        return Ok(V::None);
    }
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&{ let o1358 = v_understood.clone(); if rt::truthy(&o1358) { o1358 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))? } else { V::None };
    v_text = if rt::isa(&v_words, &[B::list]) { rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])? } else { self::_line(&[v_understood.clone()])? };
    v_text = rt::lower(&rt::str(&v_text))?;
    v_asking = V::Bool({ let mut r1359 = false;
    'g1359: for x1360 in rt::iter(&rt::g(n::G_COOKING_ASKS))? {
    let v_one = x1360;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 141 /* \\b */), &rt::b(B::re_escape, &[v_one.clone()], &[])?)?, rt::k(K + 141 /* \\b */))?, v_text.clone()], &[])?) { r1359 = true; break 'g1359; }
    }
r1359 });
    v_listing = V::Bool({ let mut r1361 = false;
    'g1361: for x1362 in rt::iter(&rt::g(n::G_LISTING))? {
    let v_one = x1362;
    if rt::contains(&v_text, &v_one)? { r1361 = true; break 'g1361; }
    }
r1361 });
    if !(rt::truthy(&v_asking) || rt::truthy(&v_listing)) {
        v_named = V::Bool({ let mut r1363 = false;
        'g1363: for x1364 in rt::iter(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::index(&rt::g(n::G_HAVE_ONE), rt::k(K + 353 /* hob */))?, &rt::index(&rt::g(n::G_HAVE_ONE), rt::k(K + 844 /* microwave */))?)?, &rt::index(&rt::g(n::G_HAVE_ONE), rt::k(K + 845 /* kettle */))?)?, &rt::index(&rt::g(n::G_HAVE_ONE), rt::k(K + 846 /* oven */))?)?, &rt::index(&rt::g(n::G_ONLY_ONE), rt::k(K + 353 /* hob */))?)?, &rt::index(&rt::g(n::G_ONLY_ONE), rt::k(K + 844 /* microwave */))?)?, &rt::index(&rt::g(n::G_ONLY_ONE), rt::k(K + 845 /* kettle */))?)?)? {
        let v_one = x1364;
        if rt::contains(&v_text, &v_one)? { r1363 = true; break 'g1363; }
        }
r1363 });
        if !(rt::truthy(&v_named) && rt::le(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(8))?) {
            return Ok(V::None);
        }
    }
    v_baking = rt::k(K + 847).clone();
    v_how = if ({ let mut r1365 = false;
    'g1365: for x1366 in rt::iter(&v_baking)? {
    let v_one = x1366;
    if rt::contains(&v_text, &v_one)? { r1365 = true; break 'g1365; }
    }
r1365 } || rt::truthy(&self::_asks_for_sweet(&[v_text.clone()])?)) { rt::k(K + 730 /* bake */).clone() } else { rt::k(K + 1 /*  */).clone() };
    if (rt::contains(&v_gone, rt::k(K + 846 /* oven */))? && rt::eq_str(&v_how, "bake") && !rt::contains(&v_gone, rt::k(K + 353 /* hob */))?) {
        return Ok(self::_no_baking(&[v_text.clone()])?);
    }
    if (rt::contains(&v_gone, rt::k(K + 846 /* oven */))? && !rt::contains(&v_gone, rt::k(K + 353 /* hob */))? && rt::truthy(&rt::method(&rt::g(n::G_GRIDDLE_BAKES), "search", &[v_text.clone()], &[])?)) {
        return Ok(self::_griddle_answer(&[v_text.clone()])?);
    }
    v_have = self::available(&[v_text.clone(), v_gone.clone()])?;
    if (rt::contains(&v_gone, rt::k(K + 353 /* hob */))? || !rt::contains(&v_have, rt::k(K + 353 /* hob */))?) {
        if rt::contains(&v_have, rt::k(K + 846 /* oven */))? {
            return Ok(rt::g(n::G_NO_OVEN_ONLY));
        }
        if rt::contains(&v_have, rt::k(K + 844 /* microwave */))? {
            return Ok(rt::g(n::G_NO_HOB));
        }
        return Ok(rt::g(n::G_NO_KETTLE));
    }
    if (rt::contains(&v_gone, rt::k(K + 846 /* oven */))? || !rt::contains(&v_have, rt::k(K + 846 /* oven */))?) {
        return Ok(rt::g(n::G_NO_OVEN));
    }
    if (rt::contains(&v_gone, rt::k(K + 844 /* microwave */))? && !rt::eq_str(&v_how, "bake")) {
        return Ok(rt::g(n::G_NO_MICROWAVE));
    }
    return Ok(V::None);
}
static SIG_without: rt::Sig = rt::Sig { name: "without", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What the kitchen has, as far as the line says: what it names, else whatever is not gone.
///
/// A thing the line names as gone is not there, however it was named: "i dont have an oven"
/// and "i dont have an oven but i have a hob" both reached the oven-and-no-hob answer, because
/// the words "have an oven" sit inside "dont have an oven". Naming what is missing leaves the
/// rest of a normal kitchen, so dropping the gone one from the named ones is the whole fix.
pub fn available(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_gone = a[1].clone();
    let mut v_name = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_named = V::Undef;
    v_text = rt::lower(&rt::str(&v_text))?;
    'l1368: for x1367 in rt::iter(&rt::method(&rt::g(n::G_ONLY_ONE), "items", &[], &[])?)? {
        let w1369 = x1367;
        let u1369 = rt::unpack(&w1369, 2)?;
        v_name = u1369[0].clone();
        v_phrases = u1369[1].clone();
        if { let mut r1370 = false;
        'g1370: for x1371 in rt::iter(&v_phrases)? {
        let v_one = x1371;
        if rt::contains(&v_text, &v_one)? { r1370 = true; break 'g1370; }
        }
r1370 } {
            return Ok(rt::set(vec![v_name.clone()])?);
        }
    }
    v_named = V::set({ let mut t1372 = rt::Set::default();
    for x1373 in rt::iter(&rt::method(&rt::g(n::G_HAVE_ONE), "items", &[], &[])?)? {
    let u1374 = rt::unpack(&x1373, 2)?;
    let v_name = u1374[0].clone();
    let v_phrases = u1374[1].clone();
    if !{ let mut r1375 = false;
    'g1375: for x1376 in rt::iter(&v_phrases)? {
    let v_one = x1376;
    if rt::contains(&v_text, &v_one)? { r1375 = true; break 'g1375; }
    }
r1375 } { continue; }
    let y1372 = v_name.clone();
    rt::set_put(&mut t1372, y1372)?;
    }
t1372 });
    let z1377 = rt::b(B::set, &[{ let o1378 = v_gone.clone(); if rt::truthy(&o1378) { o1378 } else { rt::k(K + 19).clone() } }], &[])?;
    rt::isub(&mut v_named, &z1377)?;
    if rt::truthy(&v_named) {
        return Ok(v_named.clone());
    }
    return Ok(rt::sub(&rt::const_set(rt::k(K + 848), true), &rt::b(B::set, &[{ let o1379 = v_gone.clone(); if rt::truthy(&o1379) { o1379 } else { rt::k(K + 19).clone() } }], &[])?)?);
}
static SIG_available: rt::Sig = rt::Sig { name: "available", params: &["text", "gone"], positional: 2, vararg: false, kwarg: false };

/// A herb that can be saved goes in water; a slimy one is past saving and the reply says so.
pub fn _herbs_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    v_words = rt::b(B::set, &[{ let o1380 = rt::get(&{ let o1382 = v_understood.clone(); if rt::truthy(&o1382) { o1382 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o1380) { o1380 } else { rt::k(K + 19).clone() } }], &[])?;
    v_clean = rt::add(&rt::add(rt::k(K + 10 /*   */), &{ let o1383 = rt::get(&{ let o1385 = v_understood.clone(); if rt::truthy(&o1385) { o1385 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1383) { o1383 } else { rt::k(K + 1 /*  */).clone() } })?, rt::k(K + 10 /*   */))?;
    if (rt::meets(&rt::const_set(rt::k(K + 849), true), &v_words)? || rt::contains(&v_clean, rt::k(K + 850 /* gone over */))?) {
        return Ok(rt::k(K + 851).clone());
    }
    return Ok(rt::k(K + 852).clone());
}
static SIG__herbs_keep: rt::Sig = rt::Sig { name: "_herbs_keep", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line says the food this word acts on, or points at it: "sear it".
pub fn _names_a_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_said = a[1].clone();
    if { let mut r1386 = false;
    'g1386: for x1387 in rt::iter(&rt::method(&rt::g(n::G_WORD_SUBJECT), "get", &[v_word.clone(), rt::k(K + 19).clone()], &[])?)? {
    let v_subject = x1387;
    if rt::contains(&v_said, &v_subject)? { r1386 = true; break 'g1386; }
    }
r1386 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r1388 = false;
    'g1388: for x1389 in rt::iter(rt::k(K + 853))? {
    let v_pronoun = x1389;
    if rt::contains(&v_said, &rt::add(&v_word, &v_pronoun)?)? { r1388 = true; break 'g1388; }
    }
r1388 }));
}
static SIG__names_a_subject: rt::Sig = rt::Sig { name: "_names_a_subject", params: &["word", "said"], positional: 2, vararg: false, kwarg: false };

/// Where the line says this word, as (position, the table key), or None.
pub fn _cook_word_hit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_stem = V::Undef;
    if rt::contains(&v_said, &v_word)? {
        return Ok(V::tuple(vec![rt::method(&v_said, "find", &[v_word.clone()], &[])?, v_word.clone()]));
    }
    v_stem = rt::method(&v_word, "rstrip", &[rt::k(K + 854 /* e */).clone()], &[])?;
    if (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(3))? && rt::contains(&v_said, &v_stem)?) {
        return Ok(V::tuple(vec![rt::method(&v_said, "find", &[v_stem.clone()], &[])?, v_word.clone()]));
    }
    return Ok(V::None);
}
static SIG__cook_word_hit: rt::Sig = rt::Sig { name: "_cook_word_hit", params: &["word", "said"], positional: 2, vararg: false, kwarg: false };

pub fn _cook_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_named = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o1391 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1391) { o1391 } else { rt::method(rt::k(K + 10 /*   */), "join", &[{ let o1390 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o1390) { o1390 } else { V::list(vec![]) } }], &[])? } }))?;
    v_found = rt::b(B::sorted, &[rt::generator({ let mut l1392: Vec<V> = Vec::new();
    for x1393 in { let mut l1394: Vec<V> = Vec::new();
    for x1395 in rt::iter(&rt::g(n::G_COOK_WORDS))? {
    let v_word = x1395;
    l1394.push(self::_cook_word_hit(&[v_word.clone(), v_said.clone()])?);
    }
l1394 }.into_iter() {
    let v_hit = x1393;
    if !rt::truthy(&v_hit) { continue; }
    l1392.push(v_hit.clone());
    }
l1392 })], &[])?;
    v_named = V::list(vec![]);
    'l1397: for x1396 in rt::iter(&v_found)? {
        let w1398 = x1396;
        let u1398 = rt::unpack(&w1398, 2)?;
        v_pos = u1398[0].clone();
        v_word = u1398[1].clone();
        if { let mut r1399 = false;
        'g1399: for x1400 in rt::iter(&v_found)? {
        let u1401 = rt::unpack(&x1400, 2)?;
        let v_other_pos = u1401[0].clone();
        let v_other = u1401[1].clone();
        if (rt::ge(&v_pos, &v_other_pos)? && rt::le(&rt::add(&v_pos, &V::int(rt::len(&v_word)?))?, &rt::add(&v_other_pos, &V::int(rt::len(&v_other)?))?)? && !rt::eq(&v_word, &v_other)) { r1399 = true; break 'g1399; }
        }
r1399 } {
            continue 'l1397;
        }
        let _ = rt::method(&v_named, "append", &[v_word.clone()], &[])?;
    }
    if !rt::truthy(&v_named) {
        return Ok(V::None);
    }
    if !{ let mut r1402 = false;
    'g1402: for x1403 in rt::iter(&rt::g(n::G_DEFINITION_WORDS))? {
    let v_word = x1403;
    if rt::contains(&v_said, &v_word)? { r1402 = true; break 'g1402; }
    }
r1402 } {
        v_named = V::list({ let mut l1404: Vec<V> = Vec::new();
        for x1405 in rt::iter(&v_named)? {
        let v_word = x1405;
        if !(!rt::contains(&rt::g(n::G_NEEDS_DEFINITION), &v_word)? || rt::truthy(&self::_names_a_subject(&[v_word.clone(), v_said.clone()])?)) { continue; }
        l1404.push(v_word.clone());
        }
l1404 });
        if !rt::truthy(&v_named) {
            return Ok(V::None);
        }
    }
    if rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) {
        return Ok(rt::index(&rt::g(n::G_COOK_WORDS), &rt::index(&v_named, &V::Int(0))?)?);
    }
    return Ok(rt::rem(rt::k(K + 855 /* %s %s */), &V::tuple(vec![rt::index(&rt::g(n::G_COOK_WORDS), &rt::index(&v_named, &V::Int(0))?)?, rt::index(&rt::g(n::G_COOK_WORDS), &rt::index(&v_named, &V::Int(1))?)?]))?);
}
static SIG__cook_word: rt::Sig = rt::Sig { name: "_cook_word", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _bake_aliases(a: &[V]) -> R {
    let _depth = rt::enter()?;
    if rt::is_none(&rt::g(n::G__BAKE_ALIASES)) {
        rt::gset(n::G__BAKE_ALIASES, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l1406: Vec<V> = Vec::new();
        for x1407 in rt::iter(&rt::method(&rt::g(n::G_BAKES), "items", &[], &[])?)? {
        let u1408 = rt::unpack(&x1407, 2)?;
        let v_name = u1408[0].clone();
        let u1409 = rt::unpack(&u1408[1], 2)?;
        let v_aliases = u1409[0].clone();
        let v__ = u1409[1].clone();
        for x1410 in rt::iter(&v_aliases)? {
        let v_alias = x1410;
        l1406.push(V::tuple(vec![V::list({ let mut l1411: Vec<V> = Vec::new();
        for x1412 in rt::iter(&rt::split(&v_alias)?)? {
        let v_part = x1412;
        l1411.push(self::_fold(&[v_part.clone()])?);
        }
l1411 }), v_name.clone()]));
        }
        }
l1406 })], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_pair = a[0].clone();
        Ok(rt::neg(&V::int(rt::len(&rt::index(&v_pair, &V::Int(0))?)?))?)
}) })])?], &[])?);
    }
    return Ok(rt::g(n::G__BAKE_ALIASES));
}
static SIG__bake_aliases: rt::Sig = rt::Sig { name: "_bake_aliases", params: &[], positional: 0, vararg: false, kwarg: false };

pub fn _pantry_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    if rt::is_none(&rt::g(n::G__PANTRY_AS_WORDS)) {
        rt::gset(n::G__PANTRY_AS_WORDS, rt::freeze({ let mut t1413 = rt::Set::default();
        for x1414 in rt::iter(&rt::g(n::G_PANTRY))? {
        let v_name = x1414;
        let y1413 = self::_fold(&[v_name.clone()])?;
        rt::set_put(&mut t1413, y1413)?;
        }
t1413 }));
    }
    return Ok(rt::g(n::G__PANTRY_AS_WORDS));
}
static SIG__pantry_words: rt::Sig = rt::Sig { name: "_pantry_words", params: &[], positional: 0, vararg: false, kwarg: false };

/// [(parts, name), ...] for the bakes these words name, longest name first.
///
/// skip_pantry leaves out a name that is one word the pantry also cooks with, so a line naming
/// two foods ("bread and cheese") is not read as a request for the bread recipe.
pub fn _bake_hits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_skip_pantry = a[1].clone();
    let mut v_hits = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_name = V::Undef;
    let mut v_start = V::Undef;
    v_hits = V::list(vec![]);
    'l1416: for x1415 in rt::iter(&self::_bake_aliases(&[])?)? {
        let w1417 = x1415;
        let u1417 = rt::unpack(&w1417, 2)?;
        v_parts = u1417[0].clone();
        v_name = u1417[1].clone();
        if (rt::truthy(&v_skip_pantry) && rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) && rt::contains(&self::_pantry_words(&[])?, &rt::index(&v_parts, &V::Int(0))?)?) {
            continue 'l1416;
        }
        'l1419: for x1418 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_folded)?), &V::int(rt::len(&v_parts)?))?, &V::Int(1))?], &[])?)? {
            v_start = x1418;
            if rt::eq(&rt::slice(&v_folded, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_parts)?))?, &V::None)?, &v_parts) {
                let _ = rt::method(&v_hits, "append", &[V::tuple(vec![v_parts.clone(), v_name.clone()])], &[])?;
                break 'l1419;
            }
        }
    }
    return Ok(v_hits.clone());
}
static SIG__bake_hits: rt::Sig = rt::Sig { name: "_bake_hits", params: &["folded", "skip_pantry"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a bake ("banana bread", "brownies"), not a food to cook with.
pub fn _names_a_bake(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list, B::tuple]) {
        v_words = rt::split(&rt::str(&{ let o1420 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1420) { o1420 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    v_folded = V::list({ let mut l1421: Vec<V> = Vec::new();
    for x1422 in rt::iter(&v_words)? {
    let v_word = x1422;
    l1421.push(self::_fold(&[v_word.clone()])?);
    }
l1421 });
    return Ok(V::Bool({ let mut r1423 = false;
    'g1423: for x1424 in rt::iter(&self::_bake_hits(&[v_folded.clone(), V::Bool(true)])?)? {
    let u1425 = rt::unpack(&x1424, 2)?;
    let v_parts = u1425[0].clone();
    let v__name = u1425[1].clone();
    if !rt::truthy(&self::_already_baked(&[v_folded.clone(), v_parts.clone()])?) { r1423 = true; break 'g1423; }
    }
r1423 }));
}
static SIG__names_a_bake: rt::Sig = rt::Sig { name: "_names_a_bake", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a "leftover"/"stale"/"old" sits just in front of this bake's name.
pub fn _already_baked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_parts = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_window = V::Undef;
    'l1427: for x1426 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_folded)?), &V::int(rt::len(&v_parts)?))?, &V::Int(1))?], &[])?)? {
        v_start = x1426;
        if !rt::eq(&rt::slice(&v_folded, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_parts)?))?, &V::None)?, &v_parts) {
            continue 'l1427;
        }
        v_window = rt::slice(&v_folded, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(3))?], &[])?, &v_start, &V::None)?;
        if { let mut r1428 = false;
        'g1428: for x1429 in rt::iter(&v_window)? {
        let v_word = x1429;
        if rt::contains(&rt::g(n::G__ALREADY_BAKED_WORDS), &v_word)? { r1428 = true; break 'g1428; }
        }
r1428 } {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool({ let mut r1430 = false;
        'g1430: for x1431 in rt::iter(&rt::g(n::G__ALREADY_BAKED_PHRASES))? {
        let v_phrase = x1431;
        if rt::contains(&rt::method(rt::k(K + 10 /*   */), "join", &[v_window.clone()], &[])?, &v_phrase)? { r1430 = true; break 'g1430; }
        }
r1430 }));
    }
    return Ok(V::Bool(false));
}
static SIG__already_baked: rt::Sig = rt::Sig { name: "_already_baked", params: &["folded", "parts"], positional: 2, vararg: false, kwarg: false };

/// The recipe for the bake the line names and asks about, or None when it names none.
pub fn _bake(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_said = V::Undef;
    let mut v_hits = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list, B::tuple]) {
        v_words = rt::split(&rt::str(&{ let o1432 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1432) { o1432 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    v_folded = V::list({ let mut l1433: Vec<V> = Vec::new();
    for x1434 in rt::iter(&v_words)? {
    let v_word = x1434;
    l1433.push(self::_fold(&[v_word.clone()])?);
    }
l1433 });
    if rt::truthy(&v_text) {
        v_folded = rt::add(&v_folded, &V::list({ let mut l1435: Vec<V> = Vec::new();
        for x1436 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_text))?)?)? {
        let v_word = x1436;
        l1435.push(self::_fold(&[v_word.clone()])?);
        }
l1435 }))?;
    }
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_folded.clone()], &[])?;
    if { let mut r1437 = false;
    'g1437: for x1438 in rt::iter(&rt::g(n::G__TIMING_ASKS))? {
    let v_phrase = x1438;
    if rt::contains(&v_said, &v_phrase)? { r1437 = true; break 'g1437; }
    }
r1437 } {
        return Ok(V::None);
    }
    if { let mut r1439 = false;
    'g1439: for x1440 in rt::iter(&rt::g(n::G__NO_YEAST))? {
    let v_phrase = x1440;
    if rt::contains(&v_said, &v_phrase)? { r1439 = true; break 'g1439; }
    }
r1439 } {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::get(&v_understood, rt::k(K + 29 /* asks */))?) || { let mut r1441 = false;
    'g1441: for x1442 in rt::iter(&v_folded)? {
    let v_word = x1442;
    if rt::contains(rt::k(K + 856), &v_word)? { r1441 = true; break 'g1441; }
    }
r1441 }) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_vegan(&[v_folded.clone()])?) {
        return Ok(V::None);
    }
    v_hits = self::_bake_hits(&[v_folded.clone(), V::Bool(rt::gt(&V::int(rt::len(&self::ingredients(&[v_understood.clone()])?)?), &V::Int(1))?)])?;
    if (!rt::truthy(&v_hits) || rt::truthy(&self::_already_baked(&[v_folded.clone(), rt::index(&rt::index(&v_hits, &V::Int(0))?, &V::Int(0))?])?)) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::index(&rt::g(n::G_BAKES), &rt::index(&rt::index(&v_hits, &V::Int(0))?, &V::Int(1))?)?, &V::Int(1))?);
}
static SIG__bake: rt::Sig = rt::Sig { name: "_bake", params: &["memory", "understood", "text"], positional: 3, vararg: false, kwarg: false };

/// The sponge for a cleaning line, the verdict first for a "is it still safe" line.
pub fn _non_stick_pan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_wants_clean = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1443: Vec<V> = Vec::new();
    for x1444 in rt::iter(rt::k(K + 857))? {
    let v_key = x1444;
    l1443.push(rt::str(&{ let o1445 = rt::get(&{ let o1447 = v_understood.clone(); if rt::truthy(&o1447) { o1447 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o1445) { o1445 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1443 })?)?;
    v_wants_clean = V::Bool({ let mut r1448 = false;
    'g1448: for x1449 in rt::iter(&rt::g(n::G__NONSTICK_CLEAN))? {
    let v_word = x1449;
    if rt::contains(&v_said, &v_word)? { r1448 = true; break 'g1448; }
    }
r1448 });
    if (!rt::truthy(&v_wants_clean) && { let mut r1450 = false;
    'g1450: for x1451 in rt::iter(&rt::g(n::G__NONSTICK_KEEP))? {
    let v_word = x1451;
    if rt::contains(&v_said, &v_word)? { r1450 = true; break 'g1450; }
    }
r1450 }) {
        return Ok(rt::k(K + 858).clone());
    }
    return Ok(rt::k(K + 859).clone());
}
static SIG__non_stick_pan: rt::Sig = rt::Sig { name: "_non_stick_pan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The brewing answer the line asked for: a method, a pot, iced, a cloudy cup, or a fault.
pub fn _tea_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1452: Vec<V> = Vec::new();
    for x1453 in rt::iter(rt::k(K + 857))? {
    let v_key = x1453;
    l1452.push(rt::str(&{ let o1454 = rt::get(&{ let o1456 = v_understood.clone(); if rt::truthy(&o1456) { o1456 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o1454) { o1454 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1452 })?)?;
    if (rt::truthy(&rt::method(&rt::g(n::G__FOR_A_MEAL), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHAT_TO_HAVE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), v_said.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 860), false))? {
        return Ok(rt::g(n::G_TEA_ICED_TEXT));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 861), true))? {
        return Ok(rt::g(n::G_TEA_POT_TEXT));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 862), true))? {
        return Ok(rt::g(n::G_TEA_CLOUDY_TEXT));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 863), true))? {
        return Ok(rt::g(n::G_TEA_GREEN_TEXT));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 864), true))? {
        return Ok(rt::g(n::G_TEA_TWICE_TEXT));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 865), true))? {
        return Ok(rt::g(n::G_TEA_FAULT_TEXT));
    }
    return Ok(rt::g(n::G_TEA_METHOD_TEXT));
}
static SIG__tea_reply: rt::Sig = rt::Sig { name: "_tea_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The time the line asked about: brown and wholegrain rice take twice as long as white.
///
/// The same entry answers two questions - how long it takes, and how much water it wants - so the
/// answer opens on the one that was asked. "How long does rice take" used to get the ratio first
/// and the minutes in the middle of the paragraph, which is STYLE.md's miss: a good paragraph
/// about rice that is not the answer to the question. The brown answer already opened on its time
/// (`test_a_brown_rice_question_leads_with_the_brown_rice_time`), and this is the same rule for
/// the white one. A water question keeps the water first, because that is what it asked.
pub fn _rice_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_brown = V::Undef;
    v_words = rt::b(B::set, &[{ let o1457 = rt::get(&{ let o1459 = v_understood.clone(); if rt::truthy(&o1459) { o1459 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o1457) { o1457 } else { rt::k(K + 19).clone() } }], &[])?;
    v_asks = rt::b(B::set, &[{ let o1460 = rt::get(&{ let o1462 = v_understood.clone(); if rt::truthy(&o1462) { o1462 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 29 /* asks */))?; if rt::truthy(&o1460) { o1460 } else { rt::k(K + 19).clone() } }], &[])?;
    v_brown = rt::bit_and(&v_words, &rt::const_set(rt::k(K + 866), true))?;
    if rt::truthy(&v_brown) {
        return Ok(rt::k(K + 867).clone());
    }
    if rt::meets(&v_asks, &rt::const_set(rt::k(K + 868), false))? {
        return Ok(rt::k(K + 869).clone());
    }
    return Ok(rt::k(K + 870).clone());
}
static SIG__rice_time: rt::Sig = rt::Sig { name: "_rice_time", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Why a loaf or a dough is slow, worded for the prove the person is actually doing.
///
/// A night in the fridge is a deliberate slow prove - telling that person to find somewhere warm
/// undoes it - and "do I need to prove it twice" is a question about the second, shaped prove.
/// The time comes first, because that is what was asked; the reason follows it.
pub fn _bread_rise_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = V::Undef;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o1464 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1464) { o1464 } else { rt::method(rt::k(K + 10 /*   */), "join", &[{ let o1463 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o1463) { o1463 } else { V::list(vec![]) } }], &[])? } }))?;
    if { let mut r1465 = false;
    'g1465: for x1466 in rt::iter(&rt::g(n::G__NO_YEAST))? {
    let v_one = x1466;
    if rt::contains(&v_said, &v_one)? { r1465 = true; break 'g1465; }
    }
r1465 } {
        return Ok(V::None);
    }
    if (rt::contains(&v_said, rt::k(K + 871 /* sourdough */))? || rt::contains(&v_said, rt::k(K + 872 /* sour dough */))? || rt::contains(&v_said, rt::k(K + 873 /* starter */))?) {
        return Ok(rt::k(K + 874).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 875 /* fridge */))? || rt::contains(&v_said, rt::k(K + 876 /* overnight */))? || rt::contains(&v_said, rt::k(K + 877 /* in the cold */))?) {
        return Ok(rt::k(K + 878).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 879 /* twice */))? || rt::contains(&v_said, rt::k(K + 880 /* second prove */))? || rt::contains(&v_said, rt::k(K + 881 /* second rise */))? || rt::contains(&v_said, rt::k(K + 882 /* two proves */))?) {
        return Ok(rt::k(K + 883).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 884 /* wont */))? || rt::contains(&v_said, rt::k(K + 885 /* won't */))? || rt::contains(&v_said, rt::k(K + 886 /* isnt */))? || rt::contains(&v_said, rt::k(K + 887 /* isn't */))? || rt::contains(&v_said, rt::k(K + 888 /* not rising */))? || rt::contains(&v_said, rt::k(K + 889 /* didnt */))? || rt::contains(&v_said, rt::k(K + 890 /* didn't */))? || rt::contains(&v_said, rt::k(K + 891 /* hasnt risen */))? || rt::contains(&v_said, rt::k(K + 892 /* stalled */))?) {
        return Ok(rt::k(K + 893).clone());
    }
    return Ok(rt::k(K + 894).clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__bread_rise_answer: rt::Sig = rt::Sig { name: "_bread_rise_answer", params: &[], positional: 0, vararg: false, kwarg: false };

/// The fault the line named, said back to them: sour, burnt or the bitter default.
pub fn _coffee_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), { let o1467 = rt::get(&{ let o1469 = v_understood.clone(); if rt::truthy(&o1469) { o1469 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1467) { o1467 } else { rt::k(K + 1 /*  */).clone() } }], &[])?], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 895), true))? {
        return Ok(rt::g(n::G__COFFEE_SOUR));
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 896), true))? {
        return Ok(rt::g(n::G__COFFEE_BURNT));
    }
    return Ok(rt::g(n::G__COFFEE_BITTER));
}
static SIG__coffee_fault: rt::Sig = rt::Sig { name: "_coffee_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True for a pan with something burnt on it that the person wants off.
pub fn _burnt_on_the_pan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok({ let o1470 = self::_says(&[v_text.clone(), rt::g(n::G__BURNT_ON_A_PAN)])?; if !rt::truthy(&o1470) { o1470 } else { self::_says(&[v_text.clone(), rt::k(K + 897).clone()])? } });
}
static SIG__burnt_on_the_pan: rt::Sig = rt::Sig { name: "_burnt_on_the_pan", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The burnt dish's rescue, or nothing when the line is really about cleaning the pan.
///
/// A dish named as what burnt is this entry's turnover; a pan on its own, with no dish in it, is
/// the burnt-pan entry's line and this one declines so that entry can take it. A joint in a tin
/// gets the meat's own rescue, since there is nothing in a roast to lift the burnt bits out of.
pub fn _burnt_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_without_vessel = V::Undef;
    let mut v_baked = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1471: Vec<V> = Vec::new();
    for x1472 in rt::iter(rt::k(K + 857))? {
    let v_k = x1472;
    l1471.push(rt::str(&{ let o1473 = rt::get(&{ let o1475 = v_understood.clone(); if rt::truthy(&o1475) { o1475 } else { V::dict(rt::Dict::default()) } }, &v_k)?; if rt::truthy(&o1473) { o1473 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1471 })?)?;
    if rt::truthy(&self::_says(&[v_said.clone(), rt::g(n::G__BURNT_EATING_ASK)])?) {
        return Ok(rt::g(n::G__BURNT_EATING_REPLY));
    }
    if rt::truthy(&self::_says(&[v_said.clone(), rt::g(n::G__BURNT_BATTER)])?) {
        return Ok(rt::g(n::G__BURNT_BATTER_REPLY));
    }
    if (rt::truthy(&self::_says(&[v_said.clone(), rt::g(n::G__BURNT_VEG)])?) && !rt::truthy(&self::_says(&[v_said.clone(), rt::k(K + 898).clone()])?)) {
        return Ok(rt::g(n::G__BURNT_VEG_REPLY));
    }
    v_without_vessel = rt::method(&rt::g(n::G__VESSEL_PHRASES), "sub", &[rt::k(K + 10 /*   */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&self::_says(&[v_without_vessel.clone(), rt::g(n::G__ROAST_PARTS)])?) {
        return Ok(rt::g(n::G__ROAST_PART_REPLY));
    }
    if (rt::truthy(&self::_says(&[v_without_vessel.clone(), rt::g(n::G__BURNT_MEAT)])?) && !rt::truthy(&self::_says(&[v_without_vessel.clone(), rt::add(&rt::g(n::G__PAN_WORDS), rt::k(K + 899))?])?)) {
        return Ok(rt::g(n::G__BURNT_MEAT_REPLY));
    }
    v_baked = rt::method(&rt::g(n::G__VESSEL_PHRASES), "sub", &[rt::k(K + 10 /*   */).clone(), v_said.clone()], &[])?;
    if rt::truthy(&self::_says(&[v_baked.clone(), rt::g(n::G__PAN_DISH)])?) {
        return Ok(rt::g(n::G__BURNT_DISH_REPLY));
    }
    if (rt::truthy(&self::_says(&[v_said.clone(), rt::g(n::G__PAN_WORDS)])?) || rt::truthy(&self::_says(&[v_baked.clone(), rt::g(n::G__TIN_OR_OVEN)])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::g(n::G__BURNT_DISH_REPLY));
}
static SIG__burnt_dish: rt::Sig = rt::Sig { name: "_burnt_dish", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line as one lower-case string, with the word list unquoted and joined by spaces.
///
/// `norm` holds a list, and dropping it in with str() writes the brackets and quotes into the
/// text, so "cake tin" came out as "cake', 'tin" and no phrase in it could be read.
pub fn _words_and_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_key = V::Undef;
    let mut v_words = V::Undef;
    v_parts = V::list(vec![]);
    'l1477: for x1476 in rt::iter(rt::k(K + 900))? {
        v_key = x1476;
        let _ = rt::method(&v_parts, "append", &[rt::str(&{ let o1478 = rt::get(&{ let o1480 = v_understood.clone(); if rt::truthy(&o1480) { o1480 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o1478) { o1478 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    }
    v_words = rt::get(&{ let o1482 = v_understood.clone(); if rt::truthy(&o1482) { o1482 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 901 /* norm */))?;
    if rt::isa(&v_words, &[B::list, B::tuple]) {
        let _ = rt::method(&v_parts, "append", &[rt::join(rt::k(K + 10 /*   */), { let mut l1483: Vec<V> = Vec::new();
        for x1484 in rt::iter(&v_words)? {
        let v_word = x1484;
        l1483.push(rt::str(&v_word));
        }
l1483 })?], &[])?;
    } else {
        let _ = rt::method(&v_parts, "append", &[rt::str(&{ let o1485 = v_words.clone(); if rt::truthy(&o1485) { o1485 } else { rt::k(K + 1 /*  */).clone() } })], &[])?;
    }
    return Ok(rt::lower(&rt::method(rt::k(K + 10 /*   */), "join", &[v_parts.clone()], &[])?)?);
}
static SIG__words_and_text: rt::Sig = rt::Sig { name: "_words_and_text", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when one of these phrases is in the line as whole words.
///
/// Whole words, because "sauce" is not in "saucepan": a saucepan burnt inside was read as a dish
/// of sauce and this entry passed the line to fix-burnt, which had nothing for it.
pub fn _says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_phrases = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&rt::b(B::re_search, &[rt::rem(rt::k(K + 902 /* \\b(?:%s)\\b */), &rt::join(rt::k(K + 827 /* | */), { let mut l1486: Vec<V> = Vec::new();
    for x1487 in rt::iter(&v_phrases)? {
    let v_one = x1487;
    l1486.push(rt::b(B::re_escape, &[v_one.clone()], &[])?);
    }
l1486 })?)?, v_said.clone()], &[])?)));
}
static SIG__says: rt::Sig = rt::Sig { name: "_says", params: &["said", "phrases"], positional: 2, vararg: false, kwarg: false };

/// The pan's answer for a pan line, and nothing for a line whose dish is what burnt.
pub fn _burnt_pan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1488: Vec<V> = Vec::new();
    for x1489 in rt::iter(rt::k(K + 857))? {
    let v_key = x1489;
    l1488.push(rt::str(&{ let o1490 = rt::get(&{ let o1492 = v_understood.clone(); if rt::truthy(&o1492) { o1492 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o1490) { o1490 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1488 })?)?;
    if rt::truthy(&self::_says(&[v_said.clone(), rt::g(n::G__PAN_CLEAN)])?) {
        return Ok(rt::g(n::G__BURNT_PAN_REPLY));
    }
    if rt::truthy(&self::_says(&[v_said.clone(), rt::g(n::G__PAN_DISH)])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::g(n::G__BURNT_PAN_REPLY));
}
static SIG__burnt_pan: rt::Sig = rt::Sig { name: "_burnt_pan", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Lead with the question the tin was named in: its size, its lining, or a fruit cake's tin.
pub fn _tin_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1493: Vec<V> = Vec::new();
    for x1494 in rt::iter(rt::k(K + 857))? {
    let v_key = x1494;
    l1493.push(rt::str(&{ let o1495 = rt::get(&{ let o1497 = v_understood.clone(); if rt::truthy(&o1497) { o1497 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o1495) { o1495 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1493 })?)?;
    if { let mut r1498 = false;
    'g1498: for x1499 in rt::iter(&rt::g(n::G__TIN_FRUIT_WORDS))? {
    let v_word = x1499;
    if rt::contains(&v_said, &v_word)? { r1498 = true; break 'g1498; }
    }
r1498 } {
        return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[V::tuple(vec![rt::g(n::G__TIN_FRUIT), rt::g(n::G__TIN_SIZE)])], &[])?);
    }
    if { let mut r1500 = false;
    'g1500: for x1501 in rt::iter(&rt::g(n::G__TIN_LINE_WORDS))? {
    let v_word = x1501;
    if rt::contains(&v_said, &v_word)? { r1500 = true; break 'g1500; }
    }
r1500 } {
        return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[V::tuple(vec![rt::g(n::G__TIN_LINE), rt::g(n::G__TIN_SIZE), rt::g(n::G__TIN_FILL)])], &[])?);
    }
    if { let mut r1502 = false;
    'g1502: for x1503 in rt::iter(&rt::g(n::G__TIN_GREASE_WORDS))? {
    let v_word = x1503;
    if rt::contains(&v_said, &v_word)? { r1502 = true; break 'g1502; }
    }
r1502 } {
        return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[V::tuple(vec![rt::g(n::G__TIN_GREASE), rt::g(n::G__TIN_SIZE)])], &[])?);
    }
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[V::tuple(vec![rt::g(n::G__TIN_SIZE), rt::g(n::G__TIN_FILL), rt::g(n::G__TIN_LINE)])], &[])?);
}
static SIG__tin_answer: rt::Sig = rt::Sig { name: "_tin_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A dome, a crack, an eggy taste and a soggy bottom are four different mistakes.
pub fn _cake_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1504: Vec<V> = Vec::new();
    for x1505 in rt::iter(rt::k(K + 857))? {
    let v_key = x1505;
    l1504.push(rt::str(&{ let o1506 = rt::get(&{ let o1508 = v_understood.clone(); if rt::truthy(&o1508) { o1508 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o1506) { o1506 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1504 })?)?;
    v_words = v_said.clone();
    if { let mut r1509 = false;
    'g1509: for x1510 in rt::iter(&rt::index(&rt::g(n::G__CAKE_FAULT_WORDS), &V::Int(0))?)? {
    let v_word = x1510;
    if rt::contains(&v_words, &v_word)? { r1509 = true; break 'g1509; }
    }
r1509 } {
        return Ok(rt::k(K + 903).clone());
    }
    if { let mut r1511 = false;
    'g1511: for x1512 in rt::iter(&rt::index(&rt::g(n::G__CAKE_FAULT_WORDS), &V::Int(1))?)? {
    let v_word = x1512;
    if rt::contains(&v_words, &v_word)? { r1511 = true; break 'g1511; }
    }
r1511 } {
        return Ok(rt::k(K + 904).clone());
    }
    if { let mut r1513 = false;
    'g1513: for x1514 in rt::iter(&rt::index(&rt::g(n::G__CAKE_FAULT_WORDS), &V::Int(2))?)? {
    let v_word = x1514;
    if rt::contains(&v_words, &v_word)? { r1513 = true; break 'g1513; }
    }
r1513 } {
        return Ok(rt::k(K + 905).clone());
    }
    if { let mut r1515 = false;
    'g1515: for x1516 in rt::iter(&rt::index(&rt::g(n::G__CAKE_FAULT_WORDS), &V::Int(3))?)? {
    let v_word = x1516;
    if rt::contains(&v_words, &v_word)? { r1515 = true; break 'g1515; }
    }
r1515 } {
        return Ok(rt::k(K + 906).clone());
    }
    return Ok(rt::k(K + 907).clone());
}
static SIG__cake_fault: rt::Sig = rt::Sig { name: "_cake_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A shrunken case and a soggy base are fixed in different places: the chill and the heat.
pub fn _pastry_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1517: Vec<V> = Vec::new();
    for x1518 in rt::iter(rt::k(K + 857))? {
    let v_key = x1518;
    l1517.push(rt::str(&{ let o1519 = rt::get(&{ let o1521 = v_understood.clone(); if rt::truthy(&o1521) { o1521 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o1519) { o1519 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1517 })?)?;
    if { let mut r1522 = false;
    'g1522: for x1523 in rt::iter(&rt::g(n::G__PASTRY_SHRINK_WORDS))? {
    let v_word = x1523;
    if rt::contains(&v_said, &v_word)? { r1522 = true; break 'g1522; }
    }
r1522 } {
        return Ok(rt::k(K + 908).clone());
    }
    return Ok(rt::k(K + 909).clone());
}
static SIG__pastry_fault: rt::Sig = rt::Sig { name: "_pastry_fault", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A bake still in the oven gets the foil; a burnt bottom gets the heat from underneath.
///
/// "My cake is burnt" is somebody holding the cake, not somebody asking how to stop it
/// catching, and the prevention answer made them read four sentences before the one that
/// helps. The tense decides: "stop", "why" and "burning" are still the oven question, and
/// "burnt", "burned" and "caught" are the rescue. Which end of the bake is burnt decides
/// between the foil over the top and the shelf up for the bottom.
///
/// A line with a bake in it is this entry's; a tin, tray, shelf or oven floor that is burnt on
/// is the cleaning job, and with no bake named the answer here is a rescue for food nobody is
/// holding - "the bottom of my oven is burnt" was told to grate the black off a fruit cake.
pub fn _bake_burning(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_baked = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 10 /*   */), { let mut l1524: Vec<V> = Vec::new();
    for x1525 in rt::iter(rt::k(K + 857))? {
    let v_key = x1525;
    l1524.push(rt::str(&{ let o1526 = rt::get(&{ let o1528 = v_understood.clone(); if rt::truthy(&o1528) { o1528 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o1526) { o1526 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1524 })?)?;
    v_text = self::_words_and_text(&[v_understood.clone()])?;
    v_baked = rt::method(&rt::g(n::G__VESSEL_PHRASES), "sub", &[rt::k(K + 10 /*   */).clone(), v_text.clone()], &[])?;
    if (!rt::truthy(&self::_says(&[v_baked.clone(), rt::g(n::G__BAKE_NOUNS)])?) && !rt::truthy(&self::_says(&[v_baked.clone(), rt::g(n::G__BAKED_BURNT)])?) && rt::truthy(&self::_says(&[v_text.clone(), rt::g(n::G__TIN_OR_OVEN)])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__BAKE_BOTTOM), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__BAKE_BOTTOM_REPLY));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__BAKE_STOP), "search", &[v_said.clone()], &[])?) || rt::contains(&v_said, rt::k(K + 468 /* burning */))?) {
        return Ok(rt::g(n::G__BAKE_PREVENTION));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__BAKE_DONE), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__BAKE_BURNT));
    }
    return Ok(rt::g(n::G__BAKE_PREVENTION));
}
static SIG__bake_burning: rt::Sig = rt::Sig { name: "_bake_burning", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What burned changes the rescue: a pan is lifted off the heat, a bake is cut and covered.
pub fn _burnt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l1529: Vec<V> = Vec::new();
    for x1530 in rt::iter(&{ let o1531 = rt::get(&{ let o1533 = v_understood.clone(); if rt::truthy(&o1533) { o1533 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o1531) { o1531 } else { V::list(vec![]) } })? {
    let v_word = x1530;
    l1529.push(rt::lower(&rt::str(&v_word))?);
    }
l1529 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    if ({ let mut r1534 = false;
    'g1534: for x1535 in rt::iter(&v_words)? {
    let v_word = x1535;
    for x1536 in rt::iter(&rt::g(n::G__BAKED_BURNT))? {
    let v_bake = x1536;
    if rt::truthy(&self::_same(&[v_word.clone(), v_bake.clone()])?) { r1534 = true; break 'g1534; }
    }
    }
r1534 } || { let mut r1537 = false;
    'g1537: for x1538 in rt::iter(&rt::g(n::G__BAKED_BURNT))? {
    let v_bake = x1538;
    if (rt::contains(&v_bake, rt::k(K + 10 /*   */))? && rt::contains(&v_said, &v_bake)?) { r1537 = true; break 'g1537; }
    }
r1537 }) {
        return Ok(rt::k(K + 910).clone());
    }
    if { let mut r1539 = false;
    'g1539: for x1540 in rt::iter(&v_words)? {
    let v_word = x1540;
    if rt::contains(rt::k(K + 911), &v_word)? { r1539 = true; break 'g1539; }
    }
r1539 } {
        return Ok(rt::k(K + 912).clone());
    }
    return Ok(rt::k(K + 913).clone());
}
static SIG__burnt: rt::Sig = rt::Sig { name: "_burnt", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Greasy food, with the cause the food actually has.
pub fn _greasy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_have = V::Undef;
    v_words = V::list({ let mut l1541: Vec<V> = Vec::new();
    for x1542 in rt::iter(&{ let o1543 = rt::get(&{ let o1545 = v_understood.clone(); if rt::truthy(&o1545) { o1545 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o1543) { o1543 } else { V::list(vec![]) } })? {
    let v_word = x1542;
    l1541.push(rt::lower(&rt::str(&v_word))?);
    }
l1541 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    v_have = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["names"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    Ok(V::Bool(({ let mut r1548 = false;
    'g1548: for x1549 in rt::iter(&v_words)? {
    let v_word = x1549;
    for x1550 in rt::iter(&v_names)? {
    let v_wanted = x1550;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r1548 = true; break 'g1548; }
    }
    }
r1548 } || { let mut r1551 = false;
    'g1551: for x1552 in rt::iter(&v_names)? {
    let v_wanted = x1552;
    if (rt::contains(&v_wanted, rt::k(K + 10 /*   */))? && rt::contains(&v_said, &v_wanted)?) { r1551 = true; break 'g1551; }
    }
r1551 })))
}) };
    if rt::truthy(&rt::call(&v_have.clone(), &[rt::g(n::G__FRIED_GREASY)], &[])?) {
        return Ok(rt::k(K + 914).clone());
    }
    if ({ let mut r1553 = false;
    'g1553: for x1554 in rt::iter(&v_words)? {
    let v_word = x1554;
    for x1555 in rt::iter(rt::k(K + 915))? {
    let v_wanted = x1555;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r1553 = true; break 'g1553; }
    }
    }
r1553 } && { let mut r1556 = false;
    'g1556: for x1557 in rt::iter(&v_words)? {
    let v_word = x1557;
    for x1558 in rt::iter(rt::k(K + 916))? {
    let v_wanted = x1558;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r1556 = true; break 'g1556; }
    }
    }
r1556 }) {
        return Ok(rt::k(K + 917).clone());
    }
    if rt::truthy(&rt::call(&v_have.clone(), &[rt::g(n::G__PASTRY_GREASY)], &[])?) {
        return Ok(rt::k(K + 918).clone());
    }
    if rt::truthy(&rt::call(&v_have.clone(), &[rt::g(n::G__MEAT_GREASY)], &[])?) {
        return Ok(rt::k(K + 919).clone());
    }
    if rt::truthy(&rt::call(&v_have.clone(), &[rt::g(n::G__POT_GREASY)], &[])?) {
        return Ok(rt::k(K + 920).clone());
    }
    return Ok(rt::k(K + 921).clone());
}
static SIG__greasy: rt::Sig = rt::Sig { name: "_greasy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A split sauce has three different causes: heat, oil added too fast, and butter too hot.
pub fn _split(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l1559: Vec<V> = Vec::new();
    for x1560 in rt::iter(&{ let o1561 = rt::get(&{ let o1563 = v_understood.clone(); if rt::truthy(&o1563) { o1563 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o1561) { o1561 } else { V::list(vec![]) } })? {
    let v_word = x1560;
    l1559.push(rt::lower(&rt::str(&v_word))?);
    }
l1559 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    if ({ let mut r1564 = false;
    'g1564: for x1565 in rt::iter(&v_words)? {
    let v_word = x1565;
    for x1566 in rt::iter(&rt::g(n::G__CUSTARD_NAMES))? {
    let v_name = x1566;
    if rt::truthy(&self::_same(&[v_word.clone(), v_name.clone()])?) { r1564 = true; break 'g1564; }
    }
    }
r1564 } || { let mut r1567 = false;
    'g1567: for x1568 in rt::iter(&rt::g(n::G__CUSTARD_NAMES))? {
    let v_name = x1568;
    if (rt::contains(&v_name, rt::k(K + 10 /*   */))? && rt::contains(&v_said, &v_name)?) { r1567 = true; break 'g1567; }
    }
r1567 }) {
        return Ok(rt::k(K + 922).clone());
    }
    if { let mut r1569 = false;
    'g1569: for x1570 in rt::iter(&v_words)? {
    let v_word = x1570;
    if rt::contains(rt::k(K + 923), &v_word)? { r1569 = true; break 'g1569; }
    }
r1569 } {
        return Ok(rt::k(K + 924).clone());
    }
    if { let mut r1571 = false;
    'g1571: for x1572 in rt::iter(&v_words)? {
    let v_word = x1572;
    if rt::contains(rt::k(K + 925), &v_word)? { r1571 = true; break 'g1571; }
    }
r1571 } {
        return Ok(rt::k(K + 926).clone());
    }
    return Ok(rt::k(K + 927).clone());
}
static SIG__split: rt::Sig = rt::Sig { name: "_split", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// What is still hard changes the next step: a bake goes back in the oven, rice wants water.
pub fn _undercooked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_have = V::Undef;
    v_words = V::list({ let mut l1573: Vec<V> = Vec::new();
    for x1574 in rt::iter(&{ let o1575 = rt::get(&{ let o1577 = v_understood.clone(); if rt::truthy(&o1577) { o1577 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o1575) { o1575 } else { V::list(vec![]) } })? {
    let v_word = x1574;
    l1573.push(rt::lower(&rt::str(&v_word))?);
    }
l1573 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    v_have = { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["names"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_names = a[0].clone();
    Ok(V::Bool(({ let mut r1580 = false;
    'g1580: for x1581 in rt::iter(&v_words)? {
    let v_word = x1581;
    for x1582 in rt::iter(&v_names)? {
    let v_wanted = x1582;
    if rt::truthy(&self::_same(&[v_word.clone(), v_wanted.clone()])?) { r1580 = true; break 'g1580; }
    }
    }
r1580 } || { let mut r1583 = false;
    'g1583: for x1584 in rt::iter(&v_names)? {
    let v_wanted = x1584;
    if (rt::contains(&v_wanted, rt::k(K + 10 /*   */))? && rt::contains(&v_said, &v_wanted)?) { r1583 = true; break 'g1583; }
    }
r1583 })))
}) };
    if rt::truthy(&rt::call(&v_have.clone(), &[rt::g(n::G__UNDER_BREAD)], &[])?) {
        return Ok(rt::k(K + 928).clone());
    }
    if rt::truthy(&rt::call(&v_have.clone(), &[rt::g(n::G__UNDER_BAKE)], &[])?) {
        return Ok(rt::k(K + 929).clone());
    }
    if rt::truthy(&rt::call(&v_have.clone(), &[rt::g(n::G__UNDER_STARCH)], &[])?) {
        return Ok(rt::k(K + 930).clone());
    }
    if rt::truthy(&rt::call(&v_have.clone(), &[rt::g(n::G__UNDER_VEG)], &[])?) {
        return Ok(rt::k(K + 931).clone());
    }
    return Ok(rt::k(K + 932).clone());
}
static SIG__undercooked: rt::Sig = rt::Sig { name: "_undercooked", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a dish the dish table has an oven heat for.
pub fn _a_dish_with_a_heat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_plan = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "dishes")?;
    v_plan = rt::get(&rt::g(crate::knowledge::dishes::n::G_PLANS), &{ let o1585 = crate::knowledge::dishes::dish_in(&[rt::str(&{ let o1586 = v_text.clone(); if rt::truthy(&o1586) { o1586 } else { rt::k(K + 1 /*  */).clone() } })])?; if rt::truthy(&o1585) { o1585 } else { rt::k(K + 1 /*  */).clone() } })?;
    return Ok(V::Bool((rt::isa(&v_plan, &[B::dict]) && rt::truthy(&rt::get(&v_plan, rt::k(K + 933 /* temp */))?))));
}
static SIG__a_dish_with_a_heat: rt::Sig = rt::Sig { name: "_a_dish_with_a_heat", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about a fat on a body, which is first aid and not the pan.
pub fn _fat_has_landed_on_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__BODY_PART), "search", &[v_text.clone()], &[])?) && { let mut r1589 = false;
    'g1589: for x1590 in rt::iter(&rt::g(n::G__ONTO_A_PERSON))? {
    let v_word = x1590;
    if rt::contains(&v_text, &v_word)? { r1589 = true; break 'g1589; }
    }
r1589 })));
}
static SIG__fat_has_landed_on_a_person: rt::Sig = rt::Sig { name: "_fat_has_landed_on_a_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Why the fat is smoking, and what to do with the pan and the bottle.
pub fn _oil_smoking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v__fat_named = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::str(&{ let o1593 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1593) { o1593 } else { { let o1592 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o1592) { o1592 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&self::_fat_has_landed_on_a_person(&[v_text.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_burnt_on_the_pan(&[v_text.clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 934).clone()])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 935 /* Every fat has a smoke point:  */), &rt::join(rt::k(K + 936 /* ;  */), { let mut l1594: Vec<V> = Vec::new();
        for x1595 in rt::iter(&rt::g(n::G_OIL_SMOKE_POINTS))? {
        let u1596 = rt::unpack(&x1595, 2)?;
        let v_name = u1596[0].clone();
        let v_temp = u1596[1].clone();
        l1594.push({ let mut s1597 = String::new(); rt::push_str(&mut s1597, &v_name); s1597.push_str(" "); rt::push_str(&mut s1597, &v_temp); V::from(s1597) });
        }
l1594 })?)?, rt::k(K + 937))?);
    }
    if rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 938).clone()])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 939).clone()])?) {
        return Ok(rt::k(K + 940).clone());
    }
    if (!rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 941).clone()])?) && rt::truthy(&self::_a_dish_with_a_heat(&[v_text.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 942).clone()])?) {
        return Ok(rt::add(&rt::add(rt::k(K + 943), &rt::join(rt::k(K + 936 /* ;  */), { let mut l1598: Vec<V> = Vec::new();
        for x1599 in rt::iter(&rt::add(&rt::slice(&rt::g(n::G_OIL_SMOKE_POINTS), &V::None, &V::Int(1), &V::None)?, &rt::slice(&rt::g(n::G_OIL_SMOKE_POINTS), &V::Int(2), &V::Int(4), &V::None)?)?)? {
        let u1600 = rt::unpack(&x1599, 2)?;
        let v_name = u1600[0].clone();
        let v_temp = u1600[1].clone();
        l1598.push({ let mut s1601 = String::new(); rt::push_str(&mut s1601, &v_name); s1601.push_str(" "); rt::push_str(&mut s1601, &v_temp); V::from(s1601) });
        }
l1598 })?)?, rt::k(K + 630 /* . */))?);
    }
    v__fat_named = self::_says(&[v_text.clone(), rt::k(K + 944).clone()])?;
    if (rt::truthy(&v__fat_named) && rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 945).clone()])?)) {
        return Ok(rt::k(K + 946).clone());
    }
    if (rt::truthy(&v__fat_named) && rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 947).clone()])?)) {
        return Ok(rt::k(K + 948).clone());
    }
    if rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 949).clone()])?) {
        return Ok(rt::k(K + 950).clone());
    }
    if rt::truthy(&self::_says(&[v_text.clone(), rt::k(K + 951).clone()])?) {
        return Ok(rt::k(K + 952).clone());
    }
    if !rt::truthy(&self::_says(&[v_text.clone(), rt::g(n::G__SOMETHING_IS_WRONG_WITH_THE_PAN)])?) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::k(K + 953).clone());
}
static SIG__oil_smoking: rt::Sig = rt::Sig { name: "_oil_smoking", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The one sentence that fixes the dip the line named.
pub fn _dip_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_names = V::Undef;
    let mut v_fix = V::Undef;
    v_text = rt::lower(&{ let o1602 = rt::get(&{ let o1604 = v_understood.clone(); if rt::truthy(&o1604) { o1604 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1602) { o1602 } else { rt::k(K + 1 /*  */).clone() } })?;
    if { let mut r1605 = false;
    'g1605: for x1606 in rt::iter(rt::k(K + 954))? {
    let v_name = x1606;
    if rt::contains(&v_text, &v_name)? { r1605 = true; break 'g1605; }
    }
r1605 } {
        if { let mut r1607 = false;
        'g1607: for x1608 in rt::iter(rt::k(K + 955))? {
        let v_word = x1608;
        if rt::contains(&v_text, &v_word)? { r1607 = true; break 'g1607; }
        }
r1607 } {
            return Ok(rt::k(K + 956).clone());
        }
    }
    'l1610: for x1609 in rt::iter(&rt::g(n::G__DIP_FIXES))? {
        let w1611 = x1609;
        let u1611 = rt::unpack(&w1611, 2)?;
        v_names = u1611[0].clone();
        v_fix = u1611[1].clone();
        if { let mut r1612 = false;
        'g1612: for x1613 in rt::iter(&v_names)? {
        let v_name = x1613;
        if rt::contains(&v_text, &v_name)? { r1612 = true; break 'g1612; }
        }
r1612 } {
            return Ok(v_fix.clone());
        }
    }
    return Ok(rt::g(n::G__DIP_PLAIN));
}
static SIG__dip_fault: rt::Sig = rt::Sig { name: "_dip_fault", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A wet sandwich and a wet salad are both water in the wrong place, but not the same fix.
pub fn _soggy_lunch(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v__names = V::Undef;
    v_words = V::list({ let mut l1614: Vec<V> = Vec::new();
    for x1615 in rt::iter(&{ let o1616 = rt::get(&{ let o1618 = v_understood.clone(); if rt::truthy(&o1618) { o1618 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 11 /* words */))?; if rt::truthy(&o1616) { o1616 } else { V::list(vec![]) } })? {
    let v_word = x1615;
    l1614.push(rt::lower(&rt::str(&v_word))?);
    }
l1614 });
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_words.clone()], &[])?;
    v__names = { static SIG: rt::Sig = rt::Sig { name: "_names", params: &["family"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_family = a[0].clone();
    return Ok(V::Bool(({ let mut r1621 = false;
    'g1621: for x1622 in rt::iter(&v_words)? {
    let v_word = x1622;
    for x1623 in rt::iter(&v_family)? {
    let v_name = x1623;
    if rt::truthy(&self::_same(&[v_word.clone(), v_name.clone()])?) { r1621 = true; break 'g1621; }
    }
    }
r1621 } || { let mut r1624 = false;
    'g1624: for x1625 in rt::iter(&v_family)? {
    let v_name = x1625;
    if (rt::contains(&v_name, rt::k(K + 10 /*   */))? && rt::contains(&v_said, &v_name)?) { r1624 = true; break 'g1624; }
    }
r1624 })));
}) };
    if rt::truthy(&rt::call(&v__names.clone(), &[rt::g(n::G__SOGGY_BREAD)], &[])?) {
        return Ok(rt::k(K + 957).clone());
    }
    if rt::truthy(&rt::call(&v__names.clone(), &[rt::g(n::G__SOGGY_LEAF)], &[])?) {
        return Ok(rt::k(K + 958).clone());
    }
    return Ok(rt::k(K + 959).clone());
}
static SIG__soggy_lunch: rt::Sig = rt::Sig { name: "_soggy_lunch", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The keeping sentence for the bakes named in these turns, or the cake's when unnamed.
pub fn _bake_keep_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_bakes = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_bakes.clone()], &[])?;
    if { let mut r1626 = false;
    'g1626: for x1627 in rt::iter(rt::k(K + 960))? {
    let v_word = x1627;
    if rt::contains(&v_said, &v_word)? { r1626 = true; break 'g1626; }
    }
r1626 } {
        return Ok(rt::k(K + 961).clone());
    }
    if { let mut r1628 = false;
    'g1628: for x1629 in rt::iter(rt::k(K + 962))? {
    let v_word = x1629;
    if rt::contains(&v_said, &v_word)? { r1628 = true; break 'g1628; }
    }
r1628 } {
        return Ok(rt::k(K + 963).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 964 /* cupcake */))? || rt::contains(&v_said, rt::k(K + 268 /* muffin */))?) {
        return Ok(rt::k(K + 965).clone());
    }
    return Ok(rt::k(K + 966).clone());
}
static SIG__bake_keep_sentence: rt::Sig = rt::Sig { name: "_bake_keep_sentence", params: &["bakes"], positional: 1, vararg: false, kwarg: false };

/// The keeping sentence for the bake named in the last few turns, or "" when none was.
pub fn _bake_keep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o1633 = rt::get(&{ let o1635 = v_reading.clone(); if rt::truthy(&o1635) { o1635 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o1633) { o1633 } else { { let o1630 = rt::get(&{ let o1632 = v_reading.clone(); if rt::truthy(&o1632) { o1632 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1630) { o1630 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if !{ let mut r1636 = false;
    'g1636: for x1637 in rt::iter(&rt::g(n::G__BAKE_KEEP_SHAPES))? {
    let v_shape = x1637;
    if rt::contains(&v_line, &v_shape)? { r1636 = true; break 'g1636; }
    }
r1636 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = { let o1638 = rt::get(&{ let o1640 = v_memory.clone(); if rt::truthy(&o1640) { o1640 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))?; if rt::truthy(&o1638) { o1638 } else { V::list(vec![]) } };
    'l1642: for x1641 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x1641;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o1643 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o1643) { o1643 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
        if !{ let mut r1644 = false;
        'g1644: for x1645 in rt::iter(&rt::g(n::G__BAKED))? {
        let v_name = x1645;
        if rt::contains(&v_said, &v_name)? { r1644 = true; break 'g1644; }
        }
r1644 } {
            continue 'l1642;
        }
        if (rt::contains(&v_said, rt::k(K + 964 /* cupcake */))? || rt::contains(&v_said, rt::k(K + 268 /* muffin */))?) {
            return Ok(self::_bake_keep_sentence(&[V::list(vec![v_said.clone()])])?);
        }
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__bake_keep: rt::Sig = rt::Sig { name: "_bake_keep", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The cause, the next-time fix or the rescue for the bake fault named a turn ago, or "".
pub fn _bake_follow(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_bakes = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_family = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v__ = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_cure = V::Undef;
    let mut v_rescue = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o1649 = rt::get(&{ let o1651 = v_reading.clone(); if rt::truthy(&o1651) { o1651 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o1649) { o1649 } else { { let o1646 = rt::get(&{ let o1648 = v_reading.clone(); if rt::truthy(&o1648) { o1648 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1646) { o1646 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if !{ let mut r1652 = false;
    'g1652: for x1653 in rt::iter(&rt::g(n::G__BAKE_FOLLOW_SHAPES))? {
    let v_shape = x1653;
    if rt::contains(&v_line, &v_shape)? { r1652 = true; break 'g1652; }
    }
r1652 } {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_turns = { let o1654 = rt::get(&{ let o1656 = v_memory.clone(); if rt::truthy(&o1656) { o1656 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 0 /* turns */))?; if rt::truthy(&o1654) { o1654 } else { V::list(vec![]) } };
    v_bakes = V::list(vec![]);
    'l1658: for x1657 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x1657;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o1659 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o1659) { o1659 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
        if { let mut r1660 = false;
        'g1660: for x1661 in rt::iter(&rt::g(n::G__BAKED))? {
        let v_name = x1661;
        if rt::contains(&v_said, &v_name)? { r1660 = true; break 'g1660; }
        }
r1660 } {
            let _ = rt::method(&v_bakes, "append", &[v_said.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_bakes) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_family = V::None;
    'l1663: for x1662 in rt::iter(&rt::add(&V::list(vec![v_line.clone()]), &v_bakes)?)? {
        v_said = x1662;
        'l1665: for x1664 in rt::iter(&rt::g(n::G__BAKE_FAULT_FAMILIES))? {
            v_candidate = x1664;
            if { let mut r1666 = false;
            'g1666: for x1667 in rt::iter(&rt::index(&v_candidate, &V::Int(0))?)? {
            let v_word = x1667;
            if rt::contains(&v_said, &v_word)? { r1666 = true; break 'g1666; }
            }
r1666 } {
                v_family = v_candidate.clone();
                break 'l1665;
            }
        }
        if !rt::is_none(&v_family) {
            break 'l1663;
        }
    }
    if rt::is_none(&v_family) {
        if { let mut r1668 = false;
        'g1668: for x1669 in rt::iter(&rt::add(&rt::g(n::G__USE_SHAPES), &rt::g(n::G__BAKE_KEEP_SHAPES))?)? {
        let v_shape = x1669;
        if rt::contains(&v_line, &v_shape)? { r1668 = true; break 'g1668; }
        }
r1668 } {
            return Ok(self::_bake_keep_sentence(&[v_bakes.clone()])?);
        }
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    let w1670 = v_family.clone();
    let u1670 = rt::unpack(&w1670, 4)?;
    v__ = u1670[0].clone();
    v_cause = u1670[1].clone();
    v_cure = u1670[2].clone();
    v_rescue = u1670[3].clone();
    if { let mut r1671 = false;
    'g1671: for x1672 in rt::iter(&rt::g(n::G__USE_SHAPES))? {
    let v_shape = x1672;
    if rt::contains(&v_line, &v_shape)? { r1671 = true; break 'g1671; }
    }
r1671 } {
        return Ok({ let mut s1673 = String::new(); s1673.push_str("It is still worth eating: "); rt::push_str(&mut s1673, &v_rescue); s1673.push_str("."); V::from(s1673) });
    }
    if { let mut r1674 = false;
    'g1674: for x1675 in rt::iter(&rt::g(n::G__NEXT_SHAPES))? {
    let v_shape = x1675;
    if rt::contains(&v_line, &v_shape)? { r1674 = true; break 'g1674; }
    }
r1674 } {
        if !rt::truthy(&rt::method(&rt::index(&v_cause, &V::Int(0))?, "isupper", &[], &[])?) {
            v_cause = rt::add(&rt::method(&rt::index(&v_cause, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_cause, &V::Int(1), &V::None, &V::None)?)?;
        }
        return Ok({ let mut s1676 = String::new(); s1676.push_str("Next time, "); rt::push_str(&mut s1676, &v_cure); s1676.push_str(". "); rt::push_str(&mut s1676, &v_cause); s1676.push_str("."); V::from(s1676) });
    }
    return Ok({ let mut s1677 = String::new(); rt::push_str(&mut s1677, &v_cause); s1677.push_str(". "); rt::push_str(&mut s1677, &rt::add(&rt::method(&rt::index(&v_cure, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_cure, &V::Int(1), &V::None, &V::None)?)?); s1677.push_str("."); V::from(s1677) });
}
static SIG__bake_follow: rt::Sig = rt::Sig { name: "_bake_follow", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The bake the line names decides the answer: bread sets by its bake, a cake by its batter.
pub fn _gummy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o1678 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1678) { o1678 } else { rt::k(K + 1 /*  */).clone() } })?;
    if { let mut r1679 = false;
    'g1679: for x1680 in rt::iter(&rt::g(n::G__BREAD_WORDS))? {
    let v_word = x1680;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 967 /* (?<![a-z]) */), &v_word)?, rt::k(K + 968 /* (?![a-z]) */))?, v_clean.clone()], &[])?) { r1679 = true; break 'g1679; }
    }
r1679 } {
        return Ok(rt::g(n::G__GUMMY_BREAD));
    }
    return Ok(rt::g(n::G__GUMMY_CAKE));
}
static SIG__gummy: rt::Sig = rt::Sig { name: "_gummy", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line is about a food that is cooked already, or asks nothing about cooking.
pub fn _already_cooked_is_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1681 = rt::get(&{ let o1683 = v_understood.clone(); if rt::truthy(&o1683) { o1683 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1681) { o1681 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if { let mut r1684 = false;
    'g1684: for x1685 in rt::iter(&rt::g(n::G_COOKED_KEEP_ASK))? {
    let v_word = x1685;
    if rt::contains(&v_text, &v_word)? { r1684 = true; break 'g1684; }
    }
r1684 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_COOKING_VERBS), "search", &[v_text.clone()], &[])?)));
}
static SIG__already_cooked_is_the_question: rt::Sig = rt::Sig { name: "_already_cooked_is_the_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line says "stuff" where the food should be, and that is all it says.
pub fn _a_food_and_not_a_blank(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::str(&{ let o1686 = rt::get(&{ let o1688 = v_understood.clone(); if rt::truthy(&o1688) { o1688 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1686) { o1686 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_BLANK_FILLER), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_food_and_not_a_blank: rt::Sig = rt::Sig { name: "_a_food_and_not_a_blank", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Every food name the pantry and the staples table know, with its plural undone.
pub fn _foods_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    if rt::is_none(&rt::g(n::G__FOODS_SAID)) {
        rt::gset(n::G__FOODS_SAID, rt::bit_or(&V::set({ let mut t1689 = rt::Set::default();
        for x1690 in rt::iter(&rt::g(n::G__NAMED_FOODS))? {
        let v_word = x1690;
        let y1689 = self::_fold(&[rt::lower(&rt::str(&v_word))?])?;
        rt::set_put(&mut t1689, y1689)?;
        }
t1689 }), &V::set({ let mut t1691 = rt::Set::default();
        for x1692 in rt::iter(&rt::g(n::G__STAPLE_NAMES))? {
        let v_word = x1692;
        let y1691 = self::_fold(&[rt::lower(&rt::str(&v_word))?])?;
        rt::set_put(&mut t1691, y1691)?;
        }
t1691 }))?);
    }
    return Ok(rt::g(n::G__FOODS_SAID));
}
static SIG__foods_said: rt::Sig = rt::Sig { name: "_foods_said", params: &[], positional: 0, vararg: false, kwarg: false };

/// Soup for the leftovers nobody named, and the named food's own use when one is named.
///
/// "What can i do with leftover chard" was answered with the soup paragraph above, which is the
/// answer to a fridge with odds and ends in it and not to a chard. The food named is asked for
/// its own use first; where the pantry's idea for it is a dish, that idea wins in the meal table
/// and this row never sees the line.
pub fn _leftover_meal_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "meals")?;
    v_words = { let o1693 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o1693) { o1693 } else { rt::k(K + 19).clone() } };
    if rt::isa(&v_words, &[B::str]) {
        v_words = rt::split(&v_words)?;
    }
    v_words = { let o1695 = rt::b(B::tuple, &[v_words.clone()], &[])?; if rt::truthy(&o1695) { o1695 } else { rt::b(B::tuple, &[rt::split(&rt::lower(&rt::str(&{ let o1694 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1694) { o1694 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])? } };
    v_named = crate::knowledge::meals::named_food(&[v_words.clone(), v_understood.clone()])?;
    if rt::contains(&rt::g(n::G_LEFTOVER_IDEAS), &v_named)? {
        return Ok(rt::index(&rt::g(n::G_LEFTOVER_IDEAS), &v_named)?);
    }
    if rt::truthy(&v_named) {
        v_idea = if rt::isa(&rt::get(&rt::g(n::G_PANTRY), &v_named)?, &[B::tuple]) { rt::index(&rt::method(&rt::g(n::G_PANTRY), "get", &[v_named.clone(), rt::k(K + 969).clone()], &[])?, &V::Int(1))? } else { rt::k(K + 1 /*  */).clone() };
        if !rt::truthy(&crate::knowledge::meals::idea_is_a_dish(&[v_idea.clone()])?) {
            v_said = crate::knowledge::meals::use_it_up(&[v_named.clone()])?;
            if rt::truthy(&v_said) {
                return Ok(v_said.clone());
            }
        }
    }
    return Ok(rt::g(n::G_LEFTOVER_SOUP));
}
static SIG__leftover_meal_reply: rt::Sig = rt::Sig { name: "_leftover_meal_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The words before an ingredient that still describe it, up to a word that joins things.
pub fn _words_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_reach = a[2].clone();
    let mut v_window = V::Undef;
    let mut v_word = V::Undef;
    v_window = V::list(vec![]);
    'l1697: for x1696 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_folded, &rt::b(B::max, &[V::Int(0), rt::sub(&v_place, &v_reach)?], &[])?, &v_place, &V::None)?], &[])?)? {
        v_word = x1696;
        if rt::contains(&rt::g(n::G_JOINERS), &v_word)? {
            break 'l1697;
        }
        let _ = rt::method(&v_window, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_window.clone());
}
static SIG__words_just_before: rt::Sig = rt::Sig { name: "_words_just_before", params: &["folded", "place", "reach"], positional: 3, vararg: false, kwarg: false };

/// What to eat while you are ill: plain, small, and more to drink than you want.
pub fn _eat_when_ill(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o1698 = rt::get(&{ let o1700 = v_understood.clone(); if rt::truthy(&o1700) { o1700 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1698) { o1698 } else { rt::k(K + 1 /*  */).clone() } })?;
    if (rt::truthy(&rt::method(&rt::g(n::G_PREVENTION_ASK), "search", &[v_text.clone()], &[])?) || rt::contains(&v_text, rt::k(K + 970 /* contamination */))? || rt::truthy(&rt::method(&rt::g(n::G__SICK_FROM_FOOD), "search", &[v_text.clone()], &[])?)) {
        if (rt::truthy(&self::ingredients(&[v_understood.clone()])?) || rt::meets(&rt::b(B::set, &[self::_plain_words(&[v_text.clone()])?], &[])?, &rt::g(n::G_AWAY_FROM_HOME))?) {
            return Ok(V::None);
        }
        return Ok(rt::g(n::G_FOOD_SAFETY_RULES));
    }
    return Ok(rt::k(K + 971).clone());
}
static SIG__eat_when_ill: rt::Sig = rt::Sig { name: "_eat_when_ill", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A word with its plural undone, so eggs/egg and tomatoes/tomato are one word.
pub fn _fold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::method(&rt::method(&rt::lower(&rt::str(&v_word))?, "replace", &[rt::k(K + 584 /* ’ */).clone(), rt::k(K + 585 /* ' */).clone()], &[])?, "strip", &[rt::k(K + 972 /* .,!?;:'\" */).clone()], &[])?;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 756 /* ies */).clone()], &[])?)) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 754 /* y */))?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 973 /* oes */).clone()], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 752 /* es */).clone()], &[])?) && rt::contains(rt::k(K + 974 /* sxzh */), &rt::index(&v_word, &V::Int(-3))?)?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 3 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 596 /* ss */).clone()], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG__fold: rt::Sig = rt::Sig { name: "_fold", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Fold the older meal-ideas list into PANTRY, so one table answers every way of asking.
///
/// The list at the top of the file and the pantry below hold the same knowledge kept twice: an
/// ingredient's fuller idea there, a shorter one here, so the same ingredient was answered one
/// way by a pair ("eggs and spinach") and another by a single name ("what can I make with
/// eggs"), and an ingredient in neither table fell through to "I don't know" ("got some turkey
/// mince in"). Each row joins the pantry row that already answers for it and adds any name the
/// pantry did not have; a name that is nobody's yet becomes a row of its own. A name another
/// row already answers for is left where it is, so "salmon" stays salmon and never becomes fish.
pub fn _fold_meal_ideas(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_vague = V::Undef;
    let mut v_name = V::Undef;
    let mut v_aliases = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_claimed = V::Undef;
    let mut v__idea = V::Undef;
    let mut v_alias = V::Undef;
    let mut v_names = V::Undef;
    let mut v_group = V::Undef;
    let mut v_solid = V::Undef;
    let mut v_key = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_short = V::Undef;
    let mut v_extra = V::Undef;
    v_vague = V::set({ let mut t1701 = rt::Set::default();
    for x1702 in rt::iter(&rt::g(n::G_VAGUE))? {
    let v_word = x1702;
    let y1701 = self::_fold(&[v_word.clone()])?;
    rt::set_put(&mut t1701, y1701)?;
    }
t1701 });
    'l1704: for x1703 in rt::iter(&rt::b(B::list, &[rt::g(n::G_PANTRY)], &[])?)? {
        v_name = x1703;
        let w1705 = rt::index(&rt::g(n::G_PANTRY), &v_name)?;
        let u1705 = rt::unpack(&w1705, 2)?;
        v_aliases = u1705[0].clone();
        v_idea = u1705[1].clone();
        v_kept = V::tuple({ let mut l1706: Vec<V> = Vec::new();
        for x1707 in rt::iter(&v_aliases)? {
        let v_alias = x1707;
        if !!rt::contains(&v_vague, &self::_fold(&[v_alias.clone()])?)? { continue; }
        l1706.push(v_alias.clone());
        }
l1706 });
        if (rt::truthy(&v_kept) && !rt::eq(&v_kept, &rt::b(B::tuple, &[v_aliases.clone()], &[])?)) {
            let w1708 = V::tuple(vec![v_kept.clone(), v_idea.clone()]);
            rt::set_index(&rt::g(n::G_PANTRY), &v_name, w1708)?;
        }
    }
    v_claimed = V::dict(rt::Dict::default());
    'l1711: for x1710 in rt::iter(&rt::method(&rt::g(n::G_PANTRY), "items", &[], &[])?)? {
        let w1712 = x1710;
        let u1712 = rt::unpack(&w1712, 2)?;
        v_name = u1712[0].clone();
        let w1713 = u1712[1].clone();
        let u1713 = rt::unpack(&w1713, 2)?;
        v_aliases = u1713[0].clone();
        v__idea = u1713[1].clone();
        let _ = rt::method(&v_claimed, "setdefault", &[v_name.clone(), v_name.clone()], &[])?;
        'l1715: for x1714 in rt::iter(&v_aliases)? {
            v_alias = x1714;
            let _ = rt::method(&v_claimed, "setdefault", &[self::_fold(&[v_alias.clone()])?, v_name.clone()], &[])?;
        }
    }
    'l1717: for x1716 in rt::iter(&rt::g(n::G_MEAL_IDEAS))? {
        let w1718 = x1716;
        let u1718 = rt::unpack(&w1718, 2)?;
        v_names = u1718[0].clone();
        v_idea = u1718[1].clone();
        v_group = V::tuple({ let mut l1719: Vec<V> = Vec::new();
        for x1720 in rt::iter(&v_names)? {
        let v_name = x1720;
        if !rt::contains(&v_vague, &self::_fold(&[v_name.clone()])?)? { continue; }
        l1719.push(v_name.clone());
        }
l1719 });
        v_solid = V::tuple({ let mut l1721: Vec<V> = Vec::new();
        for x1722 in rt::iter(&v_names)? {
        let v_name = x1722;
        if !!rt::contains(&v_vague, &self::_fold(&[v_name.clone()])?)? { continue; }
        l1721.push(v_name.clone());
        }
l1721 });
        if (rt::truthy(&v_group) && { let mut r1723 = true;
        'g1723: for x1724 in rt::iter(&v_solid)? {
        let v_name = x1724;
        if !rt::contains(&v_claimed, &self::_fold(&[v_name.clone()])?)? { r1723 = false; break 'g1723; }
        }
r1723 }) {
            let _ = rt::method(&rt::g(n::G_PANTRY), "setdefault", &[self::_fold(&[rt::index(&v_group, &V::Int(0))?])?, V::tuple(vec![v_group.clone(), v_idea.clone()])], &[])?;
            'l1726: for x1725 in rt::iter(&v_names)? {
                v_name = x1725;
                let _ = rt::method(&v_claimed, "setdefault", &[self::_fold(&[v_name.clone()])?, self::_fold(&[rt::index(&v_group, &V::Int(0))?])?], &[])?;
            }
            continue 'l1717;
        }
        v_key = V::None;
        'l1728: for x1727 in rt::iter(&v_names)? {
            v_name = x1727;
            if rt::contains(&v_vague, &self::_fold(&[v_name.clone()])?)? {
                continue 'l1728;
            }
            v_key = rt::get(&v_claimed, &self::_fold(&[v_name.clone()])?)?;
            break 'l1728;
        }
        if rt::is_none(&v_key) {
            v_key = self::_fold(&[rt::index(&v_names, &V::Int(0))?])?;
            v_alone = V::tuple({ let mut l1729: Vec<V> = Vec::new();
            for x1730 in rt::iter(&v_names)? {
            let v_name = x1730;
            if !(!rt::contains(&v_claimed, &self::_fold(&[v_name.clone()])?)? || rt::eq(&v_name, &rt::index(&v_names, &V::Int(0))?)) { continue; }
            l1729.push(v_name.clone());
            }
l1729 });
            let w1731 = V::tuple(vec![v_alone.clone(), v_idea.clone()]);
            rt::set_index(&rt::g(n::G_PANTRY), &v_key, w1731)?;
        } else {
            let w1732 = rt::index(&rt::g(n::G_PANTRY), &v_key)?;
            let u1732 = rt::unpack(&w1732, 2)?;
            v_aliases = u1732[0].clone();
            v_short = u1732[1].clone();
            v_extra = V::tuple({ let mut l1733: Vec<V> = Vec::new();
            for x1734 in rt::iter(&v_names)? {
            let v_name = x1734;
            if !(!rt::contains(&v_claimed, &self::_fold(&[v_name.clone()])?)? && !rt::contains(&v_vague, &self::_fold(&[v_name.clone()])?)?) { continue; }
            l1733.push(v_name.clone());
            }
l1733 });
            let w1735 = V::tuple(vec![rt::add(&rt::b(B::tuple, &[v_aliases.clone()], &[])?, &v_extra)?, v_short.clone()]);
            rt::set_index(&rt::g(n::G_PANTRY), &v_key, w1735)?;
        }
        'l1737: for x1736 in rt::iter(&v_names)? {
            v_name = x1736;
            let _ = rt::method(&v_claimed, "setdefault", &[self::_fold(&[v_name.clone()])?, v_key.clone()], &[])?;
        }
    }
    Ok(V::None)
}
static SIG__fold_meal_ideas: rt::Sig = rt::Sig { name: "_fold_meal_ideas", params: &[], positional: 0, vararg: false, kwarg: false };

/// The form the matched food is sold in: in its own name or just in front of it.
pub fn _form_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_span = a[2].clone();
    let mut v_word = V::Undef;
    let mut v_form = V::Undef;
    let mut v_names = V::Undef;
    'l1739: for x1738 in rt::iter(&rt::slice(&v_words, &v_start, &rt::add(&v_start, &v_span)?, &V::None)?)? {
        v_word = x1738;
        'l1741: for x1740 in rt::iter(&rt::g(n::G_FORMS))? {
            let w1742 = x1740;
            let u1742 = rt::unpack(&w1742, 2)?;
            v_form = u1742[0].clone();
            v_names = u1742[1].clone();
            if rt::contains(&v_names, &v_word)? {
                return Ok(v_form.clone());
            }
        }
    }
    'l1744: for x1743 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(2))?], &[])?, &v_start, &V::None)?)? {
        v_word = x1743;
        'l1746: for x1745 in rt::iter(&rt::g(n::G_FORMS))? {
            let w1747 = x1745;
            let u1747 = rt::unpack(&w1747, 2)?;
            v_form = u1747[0].clone();
            v_names = u1747[1].clone();
            if rt::contains(&v_names, &v_word)? {
                return Ok(v_form.clone());
            }
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__form_word: rt::Sig = rt::Sig { name: "_form_word", params: &["words", "start", "span"], positional: 3, vararg: false, kwarg: false };

/// The same food in another form, asked with an "instead"/"what can i use" line, or None.
pub fn _form_swap(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_said = V::Undef;
    let mut v_used = V::Undef;
    let mut v_first = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_head = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_name = V::Undef;
    let mut v_span = V::Undef;
    let mut v_start = V::Undef;
    let mut v_offset = V::Undef;
    let mut v_form = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_spoken = V::Undef;
    let mut v_food = V::Undef;
    let mut v_first_word = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list, B::tuple]) {
        v_words = rt::split(&rt::str(&{ let o1748 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1748) { o1748 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    v_folded = V::list({ let mut l1749: Vec<V> = Vec::new();
    for x1750 in rt::iter(&v_words)? {
    let v_word = x1750;
    l1749.push(self::_fold(&[v_word.clone()])?);
    }
l1749 });
    if rt::truthy(&v_text) {
        let z1751 = V::list({ let mut l1752: Vec<V> = Vec::new();
        for x1753 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_text))?)?)? {
        let v_word = x1753;
        l1752.push(self::_fold(&[v_word.clone()])?);
        }
l1752 });
        rt::iadd(&mut v_folded, &z1751)?;
    }
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[v_folded.clone()], &[])?;
    if !{ let mut r1754 = false;
    'g1754: for x1755 in rt::iter(&rt::g(n::G__SWAP_ASK))? {
    let v_ask = x1755;
    if rt::contains(&v_said, &v_ask)? { r1754 = true; break 'g1754; }
    }
r1754 } {
        return Ok(V::None);
    }
    v_used = rt::mul(&V::list(vec![V::Bool(false)]), &V::int(rt::len(&v_folded)?))?;
    v_first = V::None;
    v_seen = V::list(vec![]);
    v_head = rt::k(K + 1 /*  */).clone();
    'l1757: for x1756 in rt::iter(&rt::g(n::G__ALIASES_BY_LENGTH))? {
        let w1758 = x1756;
        let u1758 = rt::unpack(&w1758, 2)?;
        v_parts = u1758[0].clone();
        v_name = u1758[1].clone();
        v_span = V::int(rt::len(&v_parts)?);
        'l1760: for x1759 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_folded)?), &v_span)?, &V::Int(1))?], &[])?)? {
            v_start = x1759;
            if rt::truthy(&rt::b(B::any, &[rt::slice(&v_used, &v_start, &rt::add(&v_start, &v_span)?, &V::None)?], &[])?) {
                continue 'l1760;
            }
            if { let mut r1761 = true;
            'g1761: for x1762 in rt::iter(&rt::b(B::range, &[v_span.clone()], &[])?)? {
            let v_offset = x1762;
            if !rt::eq(&rt::index(&v_folded, &rt::add(&v_start, &v_offset)?)?, &rt::index(&v_parts, &v_offset)?) { r1761 = false; break 'g1761; }
            }
r1761 } {
                'l1764: for x1763 in rt::iter(&rt::b(B::range, &[v_span.clone()], &[])?)? {
                    v_offset = x1763;
                    let w1765 = V::Bool(true);
                    rt::set_index(&v_used, &rt::add(&v_start, &v_offset)?, w1765)?;
                }
                let _ = rt::method(&v_seen, "append", &[v_name.clone()], &[])?;
                v_form = self::_form_word(&[v_folded.clone(), v_start.clone(), v_span.clone()])?;
                if (rt::truthy(&v_form) && rt::is_none(&v_first)) {
                    v_first = V::tuple(vec![v_start.clone(), v_span.clone(), v_form.clone(), rt::method(&rt::g(n::G__ALIAS_TEXT), "get", &[v_parts.clone(), rt::method(rt::k(K + 10 /*   */), "join", &[v_parts.clone()], &[])?], &[])?, v_name.clone()]);
                    v_head = 'n1766: {                     for x1767 in rt::iter(&rt::g(n::G_FORMS))? {
                    let u1768 = rt::unpack(&x1767, 2)?;
                    let v_one = u1768[0].clone();
                    let v_names = u1768[1].clone();
                    if !rt::eq(&v_one, &v_form) { continue; }
                    break 'n1766 v_names.clone();
                    }
rt::exhausted()? };
                }
                break 'l1760;
            }
        }
    }
    if rt::is_none(&v_first) {
        'l1770: for x1769 in rt::iter(&rt::b(B::enumerate, &[v_folded.clone()], &[])?)? {
            let w1771 = x1769;
            let u1771 = rt::unpack(&w1771, 2)?;
            v_index = u1771[0].clone();
            v_word = u1771[1].clone();
            if (rt::contains(&rt::g(n::G_FRUIT_WORDS), &v_word)? && rt::eq_str(&self::_form_word(&[v_folded.clone(), v_index.clone(), V::Int(1)])?, "frozen")) {
                return Ok(rt::g(n::G_FROZEN_FRUIT));
            }
        }
        return Ok(V::None);
    }
    let w1772 = v_first.clone();
    let u1772 = rt::unpack(&w1772, 5)?;
    v_start = u1772[0].clone();
    v_span = u1772[1].clone();
    v_form = u1772[2].clone();
    v_spoken = u1772[3].clone();
    v_food = u1772[4].clone();
    if !rt::contains(&rt::g(n::G_FORM_FOODS), &v_food)? {
        return Ok(V::None);
    }
    if { let mut r1773 = false;
    'g1773: for x1774 in rt::iter(&v_seen)? {
    let v_other = x1774;
    if !rt::eq(&v_other, &v_food) { r1773 = true; break 'g1773; }
    }
r1773 } {
        return Ok(V::None);
    }
    v_first_word = if rt::truthy(&rt::split(&v_spoken)?) { rt::lower(&rt::index(&rt::split(&v_spoken)?, &V::Int(0))?)? } else { rt::k(K + 1 /*  */).clone() };
    if (rt::truthy(&v_first_word) && { let mut r1775 = false;
    'g1775: for x1776 in rt::iter(&v_head)? {
    let v_form_word = x1776;
    if rt::eq(&v_first_word, &v_form_word) { r1775 = true; break 'g1775; }
    }
r1775 }) {
        v_spoken = { let o1777 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&rt::split(&v_spoken)?, &V::Int(1), &V::None, &V::None)?], &[])?; if rt::truthy(&o1777) { o1777 } else { v_spoken.clone() } };
    }
    if { let mut r1778 = false;
    'g1778: for x1779 in rt::iter(&rt::g(n::G_OUT_ASKS))? {
    let v_ask = x1779;
    if rt::contains(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_folded, &V::None, &rt::add(&v_start, &v_span)?, &V::None)?], &[])?, &v_ask)? { r1778 = true; break 'g1778; }
    }
r1778 } {
        return Ok(rt::method(&rt::index(&rt::g(n::G_OUT_OF_FORM), &v_form)?, "format", &[], &[("food", v_spoken.clone())])?);
    }
    if rt::eq_str(&v_form, "frozen") {
        if rt::contains(&rt::g(n::G_MEAT), &v_food)? {
            return Ok(rt::method(&rt::g(n::G_FROZEN_MEAT), "format", &[], &[("food", v_spoken.clone())])?);
        }
        if rt::contains(&rt::g(n::G_FRUIT_WORDS), &v_food)? {
            return Ok(rt::g(n::G_FROZEN_FRUIT));
        }
    }
    return Ok(rt::method(&rt::index(&rt::g(n::G_FORM_ADVICE), &v_form)?, "format", &[], &[("food", v_spoken.clone())])?);
}
static SIG__form_swap: rt::Sig = rt::Sig { name: "_form_swap", params: &["memory", "understood", "text"], positional: 3, vararg: false, kwarg: false };

/// True when a phrase in front of the food rules it out ("im not a fan of lentils").
pub fn _refused_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_window = V::Undef;
    let mut v_word = V::Undef;
    let mut v_plain = V::Undef;
    if rt::le(&v_place, &V::Int(0))? {
        return Ok(V::Bool(false));
    }
    v_window = V::list(vec![]);
    'l1781: for x1780 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_folded, &rt::b(B::max, &[V::Int(0), rt::sub(&v_place, &rt::g(n::G_REFUSAL_REACH))?], &[])?, &v_place, &V::None)?], &[])?)? {
        v_word = x1780;
        if rt::contains(&rt::g(n::G_CLAUSE_BREAK), &v_word)? {
            break 'l1781;
        }
        let _ = rt::method(&v_window, "insert", &[V::Int(0), v_word.clone()], &[])?;
    }
    v_plain = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(rt::k(K + 10 /*   */), "join", &[v_window.clone()], &[])?)?, rt::k(K + 10 /*   */))?;
    return Ok(V::Bool({ let mut r1782 = false;
    'g1782: for x1783 in rt::iter(&rt::g(n::G_RULING_OUT_PHRASES))? {
    let v_cue = x1783;
    if rt::contains(&v_plain, &rt::add(&rt::add(rt::k(K + 10 /*   */), &v_cue)?, rt::k(K + 10 /*   */))?)? { r1782 = true; break 'g1782; }
    }
r1782 }));
}
static SIG__refused_before: rt::Sig = rt::Sig { name: "_refused_before", params: &["folded", "place"], positional: 2, vararg: false, kwarg: false };

/// True when the word just before the food makes it another thing ("easter egg").
pub fn _renamed_by_an_event(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_place = a[1].clone();
    if rt::eq(&v_place, &V::Int(0)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_EVENT_HEADS), &rt::index(&v_folded, &rt::sub(&v_place, &V::Int(1))?)?)?));
}
static SIG__renamed_by_an_event: rt::Sig = rt::Sig { name: "_renamed_by_an_event", params: &["folded", "place"], positional: 2, vararg: false, kwarg: false };

/// Every pantry ingredient the line names, with whether the line rules it out.
///
/// Returns (named, negated): the ingredient names in the order the line names them, and the
/// ones a word like "no", "without" or "allergic to" in front of them takes back out again.
///
/// The longest name wins: "turkey mince" is turkey rather than turkey and mince, and a word
/// already used by a longer name is not counted twice, so one food in the kitchen gives one
/// ingredient instead of two half answers.
pub fn _named_ingredients(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_told = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::tuple(vec![V::list(vec![]), V::list(vec![])]));
    }
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list, B::tuple]) {
        v_words = rt::split(&rt::str(&{ let o1784 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1784) { o1784 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    v_folded = V::list({ let mut l1785: Vec<V> = Vec::new();
    for x1786 in rt::iter(&v_words)? {
    let v_word = x1786;
    l1785.push(self::_fold(&[v_word.clone()])?);
    }
l1785 });
    v_repaired = V::list({ let mut l1787: Vec<V> = Vec::new();
    for x1788 in rt::iter(&rt::split(&rt::str(&{ let o1789 = rt::get(&v_understood, rt::k(K + 778 /* plain */))?; if rt::truthy(&o1789) { o1789 } else { rt::k(K + 1 /*  */).clone() } }))?)? {
    let v_word = x1788;
    l1787.push(self::_fold(&[v_word.clone()])?);
    }
l1787 });
    if (rt::eq(&V::int(rt::len(&v_repaired)?), &V::int(rt::len(&v_folded)?)) && !rt::eq(&v_repaired, &v_folded)) {
        v_folded = v_repaired.clone();
    }
    v_told = rt::get(&rt::g(n::G__READ_FOR_INGREDIENTS), &rt::b(B::tuple, &[v_folded.clone()], &[])?)?;
    if rt::is_none(&v_told) {
        v_told = self::_work_out_ingredients(&[v_folded.clone()])?;
        if rt::ge(&V::int(rt::len(&rt::g(n::G__READ_FOR_INGREDIENTS))?), &rt::g(n::G__READ_FOR_INGREDIENTS_KEEP))? {
            let _ = rt::method(&rt::g(n::G__READ_FOR_INGREDIENTS), "clear", &[], &[])?;
        }
        let w1790 = v_told.clone();
        rt::set_index(&rt::g(n::G__READ_FOR_INGREDIENTS), &rt::b(B::tuple, &[v_folded.clone()], &[])?, w1790)?;
    }
    return Ok(V::tuple(vec![rt::b(B::list, &[rt::index(&v_told, &V::Int(0))?], &[])?, rt::b(B::list, &[rt::index(&v_told, &V::Int(1))?], &[])?]));
}
static SIG__named_ingredients: rt::Sig = rt::Sig { name: "_named_ingredients", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// (the ingredients these folded words name, the ones they rule out).
///
/// Every row about a dish or a recipe asks this about the same line, so the answer is worked
/// out once for the words and kept (see _named_ingredients). An alias is only looked at when
/// its first word is in the line - a 419-alias table against a six-word line is otherwise
/// mostly questions with no answer, and this was 14% of a reply.
pub fn _work_out_ingredients(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_used = V::Undef;
    let mut v_present = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_name = V::Undef;
    let mut v_span = V::Undef;
    let mut v_start = V::Undef;
    let mut v_offset = V::Undef;
    let mut v_named = V::Undef;
    let mut v_negated = V::Undef;
    let mut v_refused_ends = V::Undef;
    let mut v_place = V::Undef;
    let mut v_before = V::Undef;
    let mut v_ruled = V::Undef;
    v_used = rt::mul(&V::list(vec![V::Bool(false)]), &V::int(rt::len(&v_folded)?))?;
    v_present = rt::b(B::set, &[v_folded.clone()], &[])?;
    v_hits = V::list(vec![]);
    'l1792: for x1791 in rt::iter(&rt::g(n::G__ALIASES_BY_LENGTH))? {
        let w1793 = x1791;
        let u1793 = rt::unpack(&w1793, 2)?;
        v_parts = u1793[0].clone();
        v_name = u1793[1].clone();
        if !rt::contains(&v_present, &rt::index(&v_parts, &V::Int(0))?)? {
            continue 'l1792;
        }
        v_span = V::int(rt::len(&v_parts)?);
        'l1795: for x1794 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_folded)?), &v_span)?, &V::Int(1))?], &[])?)? {
            v_start = x1794;
            if rt::truthy(&rt::b(B::any, &[rt::slice(&v_used, &v_start, &rt::add(&v_start, &v_span)?, &V::None)?], &[])?) {
                continue 'l1795;
            }
            if { let mut r1796 = true;
            'g1796: for x1797 in rt::iter(&rt::b(B::range, &[v_span.clone()], &[])?)? {
            let v_offset = x1797;
            if !rt::eq(&rt::index(&v_folded, &rt::add(&v_start, &v_offset)?)?, &rt::index(&v_parts, &v_offset)?) { r1796 = false; break 'g1796; }
            }
r1796 } {
                'l1799: for x1798 in rt::iter(&rt::b(B::range, &[v_span.clone()], &[])?)? {
                    v_offset = x1798;
                    let w1800 = V::Bool(true);
                    rt::set_index(&v_used, &rt::add(&v_start, &v_offset)?, w1800)?;
                }
                let _ = rt::method(&v_hits, "append", &[V::tuple(vec![v_start.clone(), v_name.clone(), v_span.clone()])], &[])?;
                break 'l1795;
            }
        }
    }
    let p1801_0 = V::list(vec![]);
    let p1801_1 = V::list(vec![]);
    v_named = p1801_0;
    v_negated = p1801_1;
    v_refused_ends = V::list(vec![]);
    'l1803: for x1802 in rt::iter(&rt::b(B::sorted, &[v_hits.clone()], &[])?)? {
        let w1804 = x1802;
        let u1804 = rt::unpack(&w1804, 3)?;
        v_place = u1804[0].clone();
        v_name = u1804[1].clone();
        v_span = u1804[2].clone();
        if rt::contains(&v_named, &v_name)? {
            continue 'l1803;
        }
        if rt::truthy(&self::_renamed_by_an_event(&[v_folded.clone(), v_place.clone()])?) {
            continue 'l1803;
        }
        let _ = rt::method(&v_named, "append", &[v_name.clone()], &[])?;
        v_before = rt::slice(&v_folded, &rt::b(B::max, &[V::Int(0), rt::sub(&v_place, &rt::g(n::G_NEGATION_REACH))?], &[])?, &v_place, &V::None)?;
        v_ruled = { let o1811 = self::_refused_before(&[v_folded.clone(), v_place.clone()])?; if rt::truthy(&o1811) { o1811 } else { V::Bool(({ let mut r1807 = false;
        'g1807: for x1808 in rt::iter(&v_before)? {
        let v_word = x1808;
        if rt::contains(&rt::g(n::G_NEGATIONS), &v_word)? { r1807 = true; break 'g1807; }
        }
r1807 } && !{ let mut r1809 = false;
        'g1809: for x1810 in rt::iter(&v_before)? {
        let v_word = x1810;
        if rt::contains(&rt::g(n::G_SOFTENED), &v_word)? { r1809 = true; break 'g1809; }
        }
r1809 })) } };
        if (!rt::truthy(&v_ruled) && rt::truthy(&self::_on_a_list_already_ruled_out(&[v_folded.clone(), v_place.clone(), v_refused_ends.clone()])?)) {
            v_ruled = V::Bool(true);
        }
        if rt::truthy(&v_ruled) {
            let _ = rt::method(&v_negated, "append", &[v_name.clone()], &[])?;
            let _ = rt::method(&v_refused_ends, "append", &[rt::add(&v_place, &v_span)?], &[])?;
        }
    }
    return Ok(V::tuple(vec![v_named.clone(), v_negated.clone()]));
}
static SIG__work_out_ingredients: rt::Sig = rt::Sig { name: "_work_out_ingredients", params: &["folded"], positional: 1, vararg: false, kwarg: false };

/// True when the food at `place` is joined to one the line has already ruled out.
pub fn _on_a_list_already_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_refused_ends = a[2].clone();
    let mut v_end = V::Undef;
    let mut v_between = V::Undef;
    'l1813: for x1812 in rt::iter(&v_refused_ends)? {
        v_end = x1812;
        v_between = rt::slice(&v_folded, &v_end, &v_place, &V::None)?;
        if (rt::truthy(&v_between) && { let mut r1814 = true;
        'g1814: for x1815 in rt::iter(&v_between)? {
        let v_word = x1815;
        if !rt::contains(&rt::g(n::G_REFUSAL_JOINERS), &v_word)? { r1814 = false; break 'g1814; }
        }
r1814 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__on_a_list_already_ruled_out: rt::Sig = rt::Sig { name: "_on_a_list_already_ruled_out", params: &["folded", "place", "refused_ends"], positional: 3, vararg: false, kwarg: false };

/// The pantry foods a stated diet rules out ("i'm vegan" rules out eggs, cheese and meat).
pub fn diet_exclusions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_classes = V::Undef;
    let mut v_cues = V::Undef;
    let mut v_ruled = V::Undef;
    let mut v_cue = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_clean = rt::lower(&rt::str(&{ let o1816 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1816) { o1816 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_words = if rt::isa(&rt::get(&v_understood, rt::k(K + 11 /* words */))?, &[B::list, B::tuple]) { rt::get(&v_understood, rt::k(K + 11 /* words */))? } else { V::None };
    v_folded = V::list({ let mut l1817: Vec<V> = Vec::new();
    for x1818 in rt::iter(&{ let o1819 = v_words.clone(); if rt::truthy(&o1819) { o1819 } else { rt::split(&v_clean)? } })? {
    let v_word = x1818;
    l1817.push(self::_fold(&[v_word.clone()])?);
    }
l1817 });
    v_classes = rt::b(B::set, &[], &[])?;
    'l1821: for x1820 in rt::iter(&rt::g(n::G_DIETS))? {
        let w1822 = x1820;
        let u1822 = rt::unpack(&w1822, 2)?;
        v_cues = u1822[0].clone();
        v_ruled = u1822[1].clone();
        'l1824: for x1823 in rt::iter(&v_cues)? {
            v_cue = x1823;
            if rt::contains(&v_cue, rt::k(K + 10 /*   */))? {
                if rt::contains(&v_clean, &v_cue)? {
                    let _ = rt::method(&v_classes, "update", &[v_ruled.clone()], &[])?;
                    break 'l1824;
                }
            } else {
                if rt::contains(&v_folded, &v_cue)? {
                    let _ = rt::method(&v_classes, "update", &[v_ruled.clone()], &[])?;
                    break 'l1824;
                }
            }
        }
    }
    if !rt::truthy(&v_classes) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l1825: Vec<V> = Vec::new();
    for x1826 in rt::iter(&rt::method(&rt::g(n::G_FOOD_CLASSES), "items", &[], &[])?)? {
    let u1827 = rt::unpack(&x1826, 2)?;
    let v_name = u1827[0].clone();
    let v_kinds = u1827[1].clone();
    if !rt::truthy(&rt::method(&v_classes, "intersection", &[v_kinds.clone()], &[])?) { continue; }
    l1825.push(v_name.clone());
    }
l1825 }));
}
static SIG_diet_exclusions: rt::Sig = rt::Sig { name: "diet_exclusions", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is only foods, so the meal question is there with the words left out.
pub fn _is_food_list(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    v_named = V::Bool(false);
    'l1829: for x1828 in rt::iter(&v_folded)? {
        v_word = x1828;
        if (!rt::truthy(&v_word) || rt::contains(&rt::g(n::G_FILLER), &v_word)? || rt::contains(&rt::g(n::G__DIET_WORDS), &v_word)? || rt::contains(&rt::g(n::G_NEGATIONS), &v_word)?) {
            continue 'l1829;
        }
        if rt::contains(&rt::g(n::G__INGREDIENT_WORDS), &v_word)? {
            if !rt::contains(&rt::g(n::G__VAGUE_KEYS), &rt::index(&rt::g(n::G__INGREDIENT_WORDS), &v_word)?)? {
                v_named = V::Bool(true);
            }
            continue 'l1829;
        }
        return Ok(V::Bool(false));
    }
    return Ok(v_named.clone());
}
static SIG__is_food_list: rt::Sig = rt::Sig { name: "_is_food_list", params: &["folded", "clean"], positional: 2, vararg: false, kwarg: false };

/// The pantry ingredients the line names, in the order it names them.
pub fn ingredients(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_negated = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_clean = V::Undef;
    let w1830 = self::_named_ingredients(&[v_understood.clone()])?;
    let u1830 = rt::unpack(&w1830, 2)?;
    v_named = u1830[0].clone();
    v_negated = u1830[1].clone();
    v_kept = V::list({ let mut l1831: Vec<V> = Vec::new();
    for x1832 in rt::iter(&v_named)? {
    let v_name = x1832;
    if !!rt::contains(&v_negated, &v_name)? { continue; }
    l1831.push(v_name.clone());
    }
l1831 });
    v_kept = V::list({ let mut l1833: Vec<V> = Vec::new();
    for x1834 in rt::iter(&v_kept)? {
    let v_name = x1834;
    if !!{ let mut r1835 = false;
    'g1835: for x1836 in rt::iter(&v_kept)? {
    let v_other = x1836;
    if (!rt::eq(&v_name, &v_other) && rt::contains(&rt::split(&v_other)?, &v_name)?) { r1835 = true; break 'g1835; }
    }
r1835 } { continue; }
    l1833.push(v_name.clone());
    }
l1833 });
    v_clean = rt::lower(&rt::str(&{ let o1837 = rt::get(&{ let o1839 = v_understood.clone(); if rt::truthy(&o1839) { o1839 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1837) { o1837 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::list({ let mut l1840: Vec<V> = Vec::new();
    for x1841 in rt::iter(&v_kept)? {
    let v_name = x1841;
    if !!{ let mut r1842 = false;
    'g1842: for x1843 in rt::iter(&rt::method(&rt::g(n::G_NOT_THIS_FOOD), "get", &[v_name.clone(), rt::k(K + 19).clone()], &[])?)? {
    let v_phrase = x1843;
    if rt::contains(&v_clean, &v_phrase)? { r1842 = true; break 'g1842; }
    }
r1842 } { continue; }
    l1840.push(v_name.clone());
    }
l1840 }));
}
static SIG_ingredients: rt::Sig = rt::Sig { name: "ingredients", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The pantry ingredients the line says it has not got ("but no flour", "without cheese").
pub fn negated_ingredients(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_negated = V::Undef;
    let w1844 = self::_named_ingredients(&[v_understood.clone()])?;
    let u1844 = rt::unpack(&w1844, 2)?;
    v_named = u1844[0].clone();
    v_negated = u1844[1].clone();
    return Ok(V::list({ let mut l1845: Vec<V> = Vec::new();
    for x1846 in rt::iter(&v_negated)? {
    let v_name = x1846;
    if !rt::contains(&v_named, &v_name)? { continue; }
    l1845.push(v_name.clone());
    }
l1845 }));
}
static SIG_negated_ingredients: rt::Sig = rt::Sig { name: "negated_ingredients", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a reply names one of these pantry ingredients ("150g flour", "grated cheese").
pub fn _mentions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_ending = V::Undef;
    if !rt::truthy(&v_names) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l1847: Vec<V> = Vec::new();
    for x1848 in rt::iter(&rt::split(&rt::lower(&rt::str(&{ let o1849 = v_text.clone(); if rt::truthy(&o1849) { o1849 } else { rt::k(K + 1 /*  */).clone() } }))?)?)? {
    let v_word = x1848;
    l1847.push(self::_fold(&[v_word.clone()])?);
    }
l1847 });
    'l1851: for x1850 in rt::iter(&v_words)? {
        v_word = x1850;
        v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &v_word)?;
        if rt::is_none(&v_name) {
            'l1853: for x1852 in rt::iter(rt::k(K + 975))? {
                v_ending = x1852;
                v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &rt::add(&self::_fold(&[rt::method(&v_word, "rstrip", &[rt::k(K + 976 /* ,. */).clone()], &[])?])?, &v_ending)?)?;
                if !rt::is_none(&v_name) {
                    break 'l1853;
                }
            }
        }
        if rt::contains(&v_names, &v_name)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__mentions: rt::Sig = rt::Sig { name: "_mentions", params: &["text", "names"], positional: 2, vararg: false, kwarg: false };

/// The ingredients the line says are already cooked ("leftover roast chicken").
pub fn cooked_ingredients(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_ready = V::Undef;
    let mut v_place = V::Undef;
    let mut v_word = V::Undef;
    let mut v_name = V::Undef;
    let mut v_before = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 11 /* words */))? } else { V::None };
    if !rt::isa(&v_words, &[B::list, B::tuple]) {
        v_words = rt::split(&rt::str(&{ let o1854 = rt::get(&{ let o1856 = v_understood.clone(); if rt::truthy(&o1856) { o1856 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1854) { o1854 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    v_folded = V::list({ let mut l1857: Vec<V> = Vec::new();
    for x1858 in rt::iter(&v_words)? {
    let v_word = x1858;
    l1857.push(self::_fold(&[v_word.clone()])?);
    }
l1857 });
    v_ready = V::list(vec![]);
    'l1860: for x1859 in rt::iter(&rt::b(B::enumerate, &[v_folded.clone()], &[])?)? {
        let w1861 = x1859;
        let u1861 = rt::unpack(&w1861, 2)?;
        v_place = u1861[0].clone();
        v_word = u1861[1].clone();
        v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &v_word)?;
        if (!rt::truthy(&v_name) || rt::contains(&v_ready, &v_name)?) {
            continue 'l1860;
        }
        if !{ let mut r1862 = false;
        'g1862: for x1863 in rt::iter(&self::_words_just_before(&[v_folded.clone(), v_place.clone(), rt::g(n::G_COOKED_REACH)])?)? {
        let v_word = x1863;
        if rt::contains(&rt::g(n::G_COOKED_WORDS), &v_word)? { r1862 = true; break 'g1862; }
        }
r1862 } {
            continue 'l1860;
        }
        v_before = rt::slice(&v_folded, &rt::b(B::max, &[V::Int(0), rt::sub(&v_place, &rt::g(n::G_NEGATION_REACH))?], &[])?, &v_place, &V::None)?;
        if { let mut r1864 = false;
        'g1864: for x1865 in rt::iter(&v_before)? {
        let v_word = x1865;
        if rt::contains(&rt::g(n::G_NEGATIONS), &v_word)? { r1864 = true; break 'g1864; }
        }
r1864 } {
            continue 'l1860;
        }
        let _ = rt::method(&v_ready, "append", &[v_name.clone()], &[])?;
    }
    return Ok(v_ready.clone());
}
static SIG_cooked_ingredients: rt::Sig = rt::Sig { name: "cooked_ingredients", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The words of a line, without the comma or full stop a word can carry at the end.
pub fn _plain_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::lower(&rt::str(&v_text))?], &[])?);
}
static SIG__plain_words: rt::Sig = rt::Sig { name: "_plain_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Two veggie dinners, unless one asks for a food the eater has ruled out.
///
/// Its dhal comes "with rice or bread", and a coeliac reading that has just been told the list
/// is gluten free is the one line that must not mention bread. What the two cost is said only
/// when the line asked about money.
pub fn _veg_dinner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_missing = a[0].clone();
    let mut v_cheap = a[1].clone();
    if rt::truthy(&self::_mentions(&[rt::g(n::G__VEG_DINNER), v_missing.clone()])?) {
        return Ok(self::_any_meal(&[rt::b(B::set, &[v_missing.clone()], &[])?])?);
    }
    return Ok(rt::add(&rt::g(n::G__VEG_DINNER), &if rt::truthy(&v_cheap) { rt::g(n::G__VEG_DINNER_CHEAP) } else { rt::k(K + 1 /*  */).clone() })?);
}
static SIG__veg_dinner: rt::Sig = rt::Sig { name: "_veg_dinner", params: &["missing", "cheap"], positional: 2, vararg: false, kwarg: false };

/// 'vegan', 'vegetarian' or '': what the line says it, or its guests, can eat.
pub fn _diet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_folded = a[0].clone();
    let mut v_clean = a[1].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G__VEG_ELSEWHERE), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SELF_VEG), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    if { let mut r1866 = false;
    'g1866: for x1867 in rt::iter(&v_folded)? {
    let v_word = x1867;
    if rt::contains(rt::k(K + 977), &v_word)? { r1866 = true; break 'g1866; }
    }
r1866 } {
        return Ok(rt::k(K + 978 /* vegan */).clone());
    }
    if ({ let mut r1868 = false;
    'g1868: for x1869 in rt::iter(&v_folded)? {
    let v_word = x1869;
    if rt::contains(&rt::g(n::G__VEG_WORDS), &v_word)? { r1868 = true; break 'g1868; }
    }
r1868 } || { let mut r1870 = false;
    'g1870: for x1871 in rt::iter(&rt::g(n::G__VEG_PHRASES))? {
    let v_phrase = x1871;
    if rt::contains(&v_clean, &v_phrase)? { r1870 = true; break 'g1870; }
    }
r1870 } || rt::truthy(&rt::method(&rt::g(n::G__VEG_GUESTS), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 979 /* vegetarian */).clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__diet: rt::Sig = rt::Sig { name: "_diet", params: &["folded", "clean"], positional: 2, vararg: false, kwarg: false };

/// What the person typed in the last few turns, oldest first.
pub fn _recent_user_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_count = a[1].clone();
    let mut v_turns = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l1872: Vec<V> = Vec::new();
    for x1873 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_count)?, &V::None, &V::None)?)? {
    let v_turn = x1873;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l1872.push(rt::str(&{ let o1874 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o1874) { o1874 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l1872 }));
}
static SIG__recent_user_turns: rt::Sig = rt::Sig { name: "_recent_user_turns", params: &["memory", "count"], positional: 2, vararg: false, kwarg: false };

/// The diet the eater said a turn or two ago, or "" when they said none.
pub fn _diet_from_turns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_earlier = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    'l1876: for x1875 in rt::iter(&rt::b(B::reversed, &[v_earlier.clone()], &[])?)? {
        v_said = x1875;
        v_found = self::_diet(&[rt::b(B::re_findall, &[rt::k(K + 766 /* [a-z0-9']+ */).clone(), rt::lower(&v_said)?], &[])?, rt::lower(&v_said)?])?;
        if rt::truthy(&v_found) {
            return Ok(v_found.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__diet_from_turns: rt::Sig = rt::Sig { name: "_diet_from_turns", params: &["earlier"], positional: 1, vararg: false, kwarg: false };

/// The foods the line says somebody will not eat, from the kitchen's own word list.
///
/// AVOIDED above reads the families that make people ill - meat, dairy, nuts, gluten - and a
/// bare "no"/"without" in front of them. The rest of the kitchen is named the same way and was
/// not read at all: "my wife hates mushrooms, any ideas for dinner" got mushrooms on toast, and
/// "my son wont eat onions what can i cook" got the toddler feeding answer. A refused food is a
/// limit on the dinner in exactly the words of an allergy, so the meal picker has to see it.
///
/// Only a cue near the food counts, and only across the little words that join them ("wont eat
/// onions", "no more of those tomatoes", "no cheese at all"). "i dont know what to do with
/// chicken" is not a ban: "know what to do with" is not one of them.
pub fn _refused_foods(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_families = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_words = V::Undef;
    let mut v_start = V::Undef;
    let mut v_word = V::Undef;
    let mut v_index = V::Undef;
    let mut v_here = V::Undef;
    let mut v_name = V::Undef;
    let mut v_after = V::Undef;
    v_said = self::_fold(&[rt::str(&{ let o1877 = v_text.clone(); if rt::truthy(&o1877) { o1877 } else { rt::k(K + 1 /*  */).clone() } })])?;
    v_said = rt::b(B::re_sub, &[rt::k(K + 980 /* \\b(?:tired|sick|bored)\\s+of\\b|\\bfed\\s+up\\s+(?:of|with)\\b */).clone(), rt::k(K + 981 /*  no  */).clone(), v_said.clone()], &[])?;
    v_refused = rt::b(B::set, &[], &[])?;
    v_words = rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), v_said.clone()], &[])?;
    'l1879: for x1878 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w1880 = x1878;
        let u1880 = rt::unpack(&w1880, 2)?;
        v_start = u1880[0].clone();
        v_word = u1880[1].clone();
        if !rt::contains(&rt::g(n::G__REFUSAL_CUES), &v_word)? {
            continue 'l1879;
        }
        v_index = rt::add(&v_start, &V::Int(1))?;
        'l1881: loop {
            if !rt::lt(&v_index, &V::int(rt::len(&v_words)?))? { break 'l1881; }
            v_here = rt::index(&v_words, &v_index)?;
            v_name = { let o1882 = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &v_here)?; if rt::truthy(&o1882) { o1882 } else { rt::get(&rt::g(n::G__INGREDIENT_WORDS), &self::_fold(&[v_here.clone()])?)? } };
            if rt::truthy(&v_name) {
                v_after = rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(3))?, &V::None)?;
                if (rt::contains(&rt::g(n::G__BARE_NO_CUES), &v_word)? && { let mut r1883 = false;
                'g1883: for x1884 in rt::iter(&v_after)? {
                let v_part = x1884;
                if rt::contains(&rt::g(n::G_SHORTAGE_AFTER), &v_part)? { r1883 = true; break 'g1883; }
                }
r1883 }) {
                    break 'l1881;
                }
                let _ = rt::method(&v_refused, "add", &[v_name.clone()], &[])?;
                let z1885 = V::Int(1);
                rt::iadd(&mut v_index, &z1885)?;
                continue 'l1881;
            }
            if rt::contains(&rt::g(n::G_FAMILIES), &v_here)? {
                if rt::truthy(&v_families) {
                    let _ = rt::method(&v_refused, "update", &[if rt::eq_str(&v_here, "lactose") { rt::g(n::G_DAIRY) } else { rt::index(&rt::g(n::G_FAMILIES), &v_here)? }], &[])?;
                }
                let z1886 = V::Int(1);
                rt::iadd(&mut v_index, &z1886)?;
                continue 'l1881;
            }
            if (rt::contains(&rt::g(n::G__REFUSAL_FILLER), &v_here)? || rt::contains(&rt::g(n::G__REFUSAL_JOINERS), &v_here)?) {
                let z1887 = V::Int(1);
                rt::iadd(&mut v_index, &z1887)?;
                continue 'l1881;
            }
            break 'l1881;
        }
    }
    return Ok(v_refused.clone());
}
static SIG__refused_foods: rt::Sig = rt::Sig { name: "_refused_foods", params: &["text", "families"], positional: 2, vararg: false, kwarg: false };

/// The foods a line says somebody at the table will not eat, worked out by the kitchen.
///
/// A reader that has to decide whether the line is about a food ruled out or about the food
/// itself asks this, so both are read the same way: "she wont eat cheese what can i cook" is a
/// dinner with cheese left out, not a question about cheese.
pub fn refused_foods(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::b(B::frozenset, &[], &[])?);
    }
    v_said = rt::str(&{ let o1889 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1889) { o1889 } else { { let o1888 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o1888) { o1888 } else { rt::k(K + 1 /*  */).clone() } } } });
    return Ok(rt::b(B::frozenset, &[self::_refused_foods(&[v_said.clone(), V::Bool(false)])?], &[])?);
}
static SIG_refused_foods: rt::Sig = rt::Sig { name: "refused_foods", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is asking what stands in for a food, not what to cook with it.
pub fn asks_for_a_stand_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = if !rt::isa(&v_understood, &[B::dict]) { crate::knowledge::cooking_more::_clean(&[v_understood.clone()])? } else { crate::knowledge::cooking_more::_clean(&[v_understood.clone()])? };
    if { let mut r1890 = false;
    'g1890: for x1891 in rt::iter(&rt::g(n::G__STAND_IN_ASK))? {
    let v_phrase = x1891;
    if rt::contains(&v_said, &v_phrase)? { r1890 = true; break 'g1890; }
    }
r1890 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__STAND_IN_USE), "search", &[v_said.clone()], &[])?)));
}
static SIG_asks_for_a_stand_in: rt::Sig = rt::Sig { name: "asks_for_a_stand_in", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A dish for a line that rules a food out and asks what to cook, or None.
///
/// "she wont eat cheese what can i cook" was answered with cheese's calorie figure, and "my wife
/// wont eat bread what can i cook" with the loaf's method, which is the one thing they cannot
/// use. The refusal is the kitchen's own reading (`refused_foods`), so the two agree on what a
/// refusal is, and the dish is the pantry's, so it is the same dinner it picks for an allergy.
/// A line that only says the food is refused keeps its substitute answer: nothing is being
/// cooked yet, so there is no dish to leave it out of.
pub fn a_dinner_without(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_cooked = V::Undef;
    v_said = crate::knowledge::cooking_more::_clean(&[v_understood.clone()])?;
    if rt::truthy(&self::asks_for_a_stand_in(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_refused_foods(&[v_said.clone(), V::Bool(false)])?) {
        return Ok(V::None);
    }
    if !rt::isa(&v_memory, &[B::dict]) {
        v_memory = V::dict(rt::Dict::default());
    }
    if { let mut r1893 = false;
    'g1893: for x1894 in rt::iter(&rt::g(n::G_SHORTAGE_WORDS))? {
    let v_phrase = x1894;
    if rt::contains(&v_said, &v_phrase)? { r1893 = true; break 'g1893; }
    }
r1893 } {
        return Ok(V::None);
    }
    if rt::le(&self::_refused_foods(&[v_said.clone(), V::Bool(false)])?, &rt::g(n::G_NOT_A_DINNER_LIMIT))? {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[crate::knowledge::cooking_more::_said_words(&[v_understood.clone()])?], &[])?;
    if ({ let mut r1895 = false;
    'g1895: for x1896 in rt::iter(&rt::g(n::G_AND_NO))? {
    let v_phrase = x1896;
    if rt::contains(&v_said, &v_phrase)? { r1895 = true; break 'g1895; }
    }
r1895 } && !rt::meets(&v_words, &rt::g(n::G_DINNER_NAMED))?) {
        return Ok(V::None);
    }
    v_asking = V::Bool({ let mut r1897 = false;
    'g1897: for x1898 in rt::iter(&rt::g(n::G_MEAL_ASK_PHRASES))? {
    let v_phrase = x1898;
    if rt::contains(&v_said, &v_phrase)? { r1897 = true; break 'g1897; }
    }
r1897 });
    if !rt::truthy(&v_asking) {
        v_asked = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 29 /* asks */))? } else { V::None };
        v_asking = V::Bool((rt::truthy(&v_asked) && rt::meets(&v_words, &rt::g(n::G_DINNER_ASK_WORDS))?));
    }
    if !rt::truthy(&v_asking) {
        return Ok(V::None);
    }
    if { let mut r1899 = false;
    'g1899: for x1900 in rt::iter(&rt::g(n::G_LUNCH_AND_BREAKFAST))? {
    let v_word = x1900;
    if rt::contains(&rt::split(&v_said)?, &v_word)? { r1899 = true; break 'g1899; }
    }
r1899 } {
        return Ok(V::None);
    }
    v_cooked = { let o1901 = self::dish(&[v_understood.clone(), v_memory.clone(), V::None])?; if rt::truthy(&o1901) { o1901 } else { self::meal(&[v_understood.clone(), V::Bool(false), V::None, V::None, V::None, v_memory.clone(), rt::default(n::G_meal, 6), V::Bool(false)])? } };
    if !(rt::isa(&v_cooked, &[B::str]) && rt::truthy(&rt::strip(&v_cooked)?)) {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&self::unusable(&[v_cooked.clone(), v_understood.clone()])?) { V::None } else { v_cooked.clone() });
}
static SIG_a_dinner_without: rt::Sig = rt::Sig { name: "a_dinner_without", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The whole meals that have none of the foods in `banned`, the biggest first.
pub fn _dishes_without(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_uses = V::Undef;
    v_banned = V::set({ let mut t1902 = rt::Set::default();
    for x1903 in rt::iter(&v_banned)? {
    let v_name = x1903;
    let y1902 = rt::str(&v_name);
    rt::set_put(&mut t1902, y1902)?;
    }
t1902 });
    v_found = V::list(vec![]);
    'l1905: for x1904 in rt::iter(&rt::g(n::G_DISHES))? {
        v_dish = x1904;
        v_uses = rt::b(B::tuple, &[{ let o1906 = rt::get(&v_dish, rt::k(K + 982 /* uses */))?; if rt::truthy(&o1906) { o1906 } else { rt::k(K + 19).clone() } }], &[])?;
        if (!rt::truthy(&v_uses) || { let mut r1907 = false;
        'g1907: for x1908 in rt::iter(&v_uses)? {
        let v_name = x1908;
        if rt::contains(&v_banned, &v_name)? { r1907 = true; break 'g1907; }
        }
r1907 }) {
            continue 'l1905;
        }
        if rt::truthy(&self::_mentions(&[{ let o1909 = rt::get(&v_dish, rt::k(K + 7 /* text */))?; if rt::truthy(&o1909) { o1909 } else { rt::k(K + 1 /*  */).clone() } }, v_banned.clone()])?) {
            continue 'l1905;
        }
        let _ = rt::method(&v_found, "append", &[v_dish.clone()], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__dishes_without: rt::Sig = rt::Sig { name: "_dishes_without", params: &["banned"], positional: 1, vararg: false, kwarg: false };

/// The dish using the most of the ingredients found, so pairs beat single-ingredient ones.
///
/// A dish is skipped when it would cook again something the line already has cooked, unless
/// the dish names that ingredient in "cooked", and when its text is in avoid: a follow-up
/// about the same food gets the next dish that fits rather than the same words again. With a
/// diet, a dish with meat in it is skipped: the line said what it does not eat, so an idea it
/// cannot cook is no answer.
pub fn _best_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_ready = a[1].clone();
    let mut v_missing = a[2].clone();
    let mut v_avoid = a[3].clone();
    let mut v_diet = a[4].clone();
    let mut v_best = V::Undef;
    let mut v_best_uses = V::Undef;
    let mut v_trimmed = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_uses = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_keeps = V::Undef;
    let p1910_0 = V::None;
    let p1910_1 = V::Int(1);
    v_best = p1910_0;
    v_best_uses = p1910_1;
    v_trimmed = V::None;
    'l1912: for x1911 in rt::iter(&rt::g(n::G_DISHES))? {
        v_candidate = x1911;
        v_uses = rt::index(&v_candidate, rt::k(K + 982 /* uses */))?;
        if (rt::truthy(&v_diet) && { let mut r1913 = false;
        'g1913: for x1914 in rt::iter(&v_uses)? {
        let v_name = x1914;
        if rt::contains(&rt::g(n::G_MEAT), &v_name)? { r1913 = true; break 'g1913; }
        }
r1913 }) {
            continue 'l1912;
        }
        if !{ let mut r1915 = true;
        'g1915: for x1916 in rt::iter(&v_uses)? {
        let v_name = x1916;
        if !rt::contains(&v_found, &v_name)? { r1915 = false; break 'g1915; }
        }
r1915 } {
            continue 'l1912;
        }
        if rt::contains(&v_avoid, &rt::get(&v_candidate, rt::k(K + 7 /* text */))?)? {
            continue 'l1912;
        }
        if (rt::truthy(&v_missing) && rt::truthy(&self::_mentions(&[rt::index(&v_candidate, rt::k(K + 7 /* text */))?, v_missing.clone()])?)) {
            if { let mut r1917 = false;
            'g1917: for x1918 in rt::iter(&v_missing)? {
            let v_name = x1918;
            if rt::contains(&v_uses, &v_name)? { r1917 = true; break 'g1917; }
            }
r1917 } {
                continue 'l1912;
            }
            v_cut = self::_without_the_trimmings(&[rt::index(&v_candidate, rt::k(K + 7 /* text */))?, v_missing.clone()])?;
            if (rt::truthy(&v_cut) && rt::is_none(&v_trimmed) && rt::gt(&V::int(rt::len(&v_uses)?), &V::Int(1))?) {
                v_trimmed = rt::b(B::dict, &[v_candidate.clone()], &[("text", v_cut.clone()), ("without", rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l1919: Vec<V> = Vec::new();
                for x1920 in rt::iter(&v_missing)? {
                let v_name = x1920;
                if !rt::truthy(&self::_mentions(&[rt::index(&v_candidate, rt::k(K + 7 /* text */))?, V::tuple(vec![v_name.clone()])])?) { continue; }
                l1919.push(v_name.clone());
                }
l1919 })], &[])?], &[])?)])?;
            }
            continue 'l1912;
        }
        if (rt::truthy(&v_avoid) && { let mut r1921 = true;
        'g1921: for x1922 in rt::iter(&rt::method(&rt::index(&v_candidate, rt::k(K + 26 /* id */))?, "split", &[rt::k(K + 146 /* - */).clone()], &[])?)? {
        let v_word = x1922;
        if !rt::contains(&self::_fold(&[rt::method(rt::k(K + 10 /*   */), "join", &[v_avoid.clone()], &[])?])?, &v_word)? { r1921 = false; break 'g1921; }
        }
r1921 }) {
            continue 'l1912;
        }
        if { let mut r1923 = false;
        'g1923: for x1924 in rt::iter(&v_uses)? {
        let v_name = x1924;
        if rt::contains(&v_missing, &v_name)? { r1923 = true; break 'g1923; }
        }
r1923 } {
            continue 'l1912;
        }
        v_keeps = rt::method(&v_candidate, "get", &[rt::k(K + 983 /* cooked */).clone(), rt::k(K + 19).clone()], &[])?;
        if { let mut r1925 = false;
        'g1925: for x1926 in rt::iter(&v_uses)? {
        let v_name = x1926;
        if (rt::contains(&v_ready, &v_name)? && !rt::contains(&v_keeps, &v_name)?) { r1925 = true; break 'g1925; }
        }
r1925 } {
            continue 'l1912;
        }
        if rt::gt(&V::int(rt::len(&v_uses)?), &v_best_uses)? {
            let p1927_0 = v_candidate.clone();
            let p1927_1 = V::int(rt::len(&v_uses)?);
            v_best = p1927_0;
            v_best_uses = p1927_1;
        }
    }
    return Ok({ let o1928 = v_best.clone(); if rt::truthy(&o1928) { o1928 } else { v_trimmed.clone() } });
}
static SIG__best_dish: rt::Sig = rt::Sig { name: "_best_dish", params: &["found", "ready", "missing", "avoid", "diet"], positional: 5, vararg: false, kwarg: false };

/// A dish said as itself with the trimmings left off ("A frittata, no cheese: whisk ...").
pub fn _served_without(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_dish = a[0].clone();
    let mut v_left_out = V::Undef;
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    let mut v_colon = V::Undef;
    let mut v_method = V::Undef;
    v_left_out = rt::method(rt::k(K + 984 /*  and  */), "join", &[{ let o1929 = rt::get(&v_dish, rt::k(K + 985 /* without */))?; if rt::truthy(&o1929) { o1929 } else { rt::k(K + 19).clone() } }], &[])?;
    v_text = rt::str(&{ let o1930 = rt::get(&v_dish, rt::k(K + 7 /* text */))?; if rt::truthy(&o1930) { o1930 } else { rt::k(K + 1 /*  */).clone() } });
    let w1931 = rt::method(&v_text, "partition", &[rt::k(K + 688 /* :  */).clone()], &[])?;
    let u1931 = rt::unpack(&w1931, 3)?;
    v_name = u1931[0].clone();
    v_colon = u1931[1].clone();
    v_method = u1931[2].clone();
    if (rt::truthy(&v_colon) && rt::truthy(&v_name) && !rt::truthy(&self::_mentions(&[v_name.clone(), { let o1932 = rt::get(&v_dish, rt::k(K + 985 /* without */))?; if rt::truthy(&o1932) { o1932 } else { rt::k(K + 19).clone() } }])?)) {
        return Ok({ let mut s1933 = String::new(); rt::push_str(&mut s1933, &v_name); s1933.push_str(", no "); rt::push_str(&mut s1933, &v_left_out); s1933.push_str(": "); rt::push_str(&mut s1933, &v_method); V::from(s1933) });
    }
    return Ok(rt::add(&{ let mut s1934 = String::new(); s1934.push_str("Without the "); rt::push_str(&mut s1934, &v_left_out); s1934.push_str(": "); V::from(s1934) }, &if rt::truthy(&v_text) { rt::add(&rt::lower(&rt::slice(&v_text, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_text, &V::Int(1), &V::None, &V::None)?)? } else { v_text.clone() })?);
}
static SIG__served_without: rt::Sig = rt::Sig { name: "_served_without", params: &["dish"], positional: 1, vararg: false, kwarg: false };

/// The same dish with the sentences that offer a food the line has not got left off.
///
/// A dish's own words offer more than its ingredients: "cheese on top is worth it" after the
/// method, "serve with crusty bread" at the end. The offer is a sentence at the end, so it comes
/// off whole and the method, with its one time, is what is left. A dish whose first sentence asks
/// for the food is not this dish at all, and comes back empty for the caller to skip.
pub fn _without_the_trimmings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_missing = a[1].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list({ let mut l1935: Vec<V> = Vec::new();
    for x1936 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::strip(&rt::str(&{ let o1937 = v_text.clone(); if rt::truthy(&o1937) { o1937 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_part = x1936;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l1935.push(rt::strip(&v_part)?);
    }
l1935 });
    'l1938: loop {
        if !(rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? && rt::truthy(&self::_mentions(&[rt::index(&v_parts, &V::Int(-1))?, v_missing.clone()])?)) { break 'l1938; }
        let _ = rt::method(&v_parts, "pop", &[], &[])?;
    }
    if (!rt::truthy(&v_parts) || rt::truthy(&self::_mentions(&[rt::index(&v_parts, &V::Int(0))?, v_missing.clone()])?)) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[v_parts.clone()], &[])?);
}
static SIG__without_the_trimmings: rt::Sig = rt::Sig { name: "_without_the_trimmings", params: &["text", "missing"], positional: 2, vararg: false, kwarg: false };

/// The meal that uses most of the ingredients a line names, or None.
///
/// Only for a line naming two or more pantry things: one ingredient on its own is covered by
/// the entries, and those say more about it than one dish can. avoid holds what was already
/// said, so a follow-up about the same food is not answered with the same words again.
/// memory, when given, is read for what the eater ruled out a turn ago, so a dish is not
/// cooked for somebody who said "I'm veggie" before naming the mince ("I'm veggie" then
/// "mince and potatoes").
pub fn dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_avoid = a[1].clone();
    let mut v_memory = a[2].clone();
    if rt::truthy(&self::_names_a_bake(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    return Ok(self::meal(&[v_understood.clone(), V::Bool(true), V::None, V::None, V::None, v_memory.clone(), v_avoid.clone(), V::Bool(false)])?);
}
static SIG_dish: rt::Sig = rt::Sig { name: "dish", params: &["understood", "avoid", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line is news of a meal that happened, not a request for one.
///
/// "we had dinner with no potatoes" names a meal word and a food left out, like "dinner with
/// no potatoes please", and only the tense tells the two apart. The meal table already reads
/// that difference, so its reading is the one used here.
pub fn _reads_as_news(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = a[1].clone();
    let _ = rt::import_from(crate::knowledge::ID, "meals")?;
    return Ok(crate::knowledge::meals::reads_as_news(&[v_understood.clone(), v_clean.clone()])?);
}
static SIG__reads_as_news: rt::Sig = rt::Sig { name: "_reads_as_news", params: &["understood", "clean"], positional: 2, vararg: false, kwarg: false };

/// Every name the pantry answers to, longest first, as one alternation for the "or" test.
pub fn _any_food_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_names = V::Undef;
    if rt::is_none(&rt::g(n::G__ANY_FOOD_TEXT)) {
        v_names = rt::b(B::sorted, &[V::set({ let mut t1939 = rt::Set::default();
        for x1940 in rt::iter(&rt::method(&rt::g(n::G_PANTRY), "values", &[], &[])?)? {
        let u1941 = rt::unpack(&x1940, 2)?;
        let v_aliases = u1941[0].clone();
        let v__idea = u1941[1].clone();
        for x1942 in rt::iter(&v_aliases)? {
        let v_alias = x1942;
        let y1939 = self::_fold(&[rt::str(&v_alias)])?;
        rt::set_put(&mut t1939, y1939)?;
        }
        }
t1939 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?;
        rt::gset(n::G__ANY_FOOD_TEXT, rt::join(rt::k(K + 827 /* | */), { let mut l1943: Vec<V> = Vec::new();
        for x1944 in rt::iter(&v_names)? {
        let v_name = x1944;
        if !rt::truthy(&v_name) { continue; }
        l1943.push(rt::b(B::re_escape, &[v_name.clone()], &[])?);
        }
l1943 })?);
    }
    return Ok(rt::g(n::G__ANY_FOOD_TEXT));
}
static SIG__any_food_text: rt::Sig = rt::Sig { name: "_any_food_text", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the line puts two foods on either side of an "or" and asks which to use.
pub fn _a_choice_of_foods(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_foods = V::Undef;
    let mut v_other = V::Undef;
    v_low = self::_fold(&[rt::str(&{ let o1945 = v_clean.clone(); if rt::truthy(&o1945) { o1945 } else { rt::k(K + 1 /*  */).clone() } })])?;
    if !rt::contains(&v_low, rt::k(K + 175 /*  or  */))? {
        return Ok(V::Bool(false));
    }
    if !{ let mut r1946 = false;
    'g1946: for x1947 in rt::iter(&rt::g(n::G__CHOICE_WORDS))? {
    let v_word = x1947;
    if rt::contains(&v_low, &v_word)? { r1946 = true; break 'g1946; }
    }
r1946 } {
        return Ok(V::Bool(false));
    }
    v_foods = self::_any_food_text(&[])?;
    if !rt::truthy(&v_foods) {
        return Ok(V::Bool(false));
    }
    v_other = rt::add(&rt::add(&v_foods, rt::k(K + 827 /* | */))?, &rt::g(n::G__COOKING_MEDIUM))?;
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 986 /* \\b(?:%s)\\s+or\\s+(?:%s)\\b */), &V::tuple(vec![v_foods.clone(), v_other.clone()]))?, v_low.clone()], &[])?)));
}
static SIG__a_choice_of_foods: rt::Sig = rt::Sig { name: "_a_choice_of_foods", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A meal idea for the ingredients a line names, or None when it names none it knows.
///
/// understood: memory["understood"]. The line has to be a food question ("what can I make
/// with...", "any dinner ideas with...", "use up the..."), read as the cooking topic, and it
/// has to name at least one ingredient from PANTRY. A dish that uses more of the named
/// ingredients wins, so eggs and spinach get the frittata rather than an omelette; without
/// one, the line gets a quick idea for each of the first two ingredients it names.
///
/// banned: the foods the eater has ruled out, this turn or in the turns before it. A dish or
/// an idea that needs one of them is no answer ("I'm dairy free" then "what can I cook with
/// the cheese" must not get cheese on toast). Left out, the line's own words are read for
/// them, so "my partner doesnt eat cheese" never gets a cheese dish; a caller that also reads
/// the turns before this one passes a wider set.
///
/// diet: "vegetarian" or "vegan" when the eater said so a turn ago ("I'm veggie and skint this
/// week" then "any ideas for dinner"). Left out, the line's own words decide.
///
/// memory: the conversation, when the caller has it. What the person said a turn or two ago
/// counts here too, so a diet or a food they ruled out is not forgotten the moment the next
/// line names that food ("my partner doesnt eat cheese" then "potatoes and cheese").
pub fn meal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_dishes_only = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_banned = a[3].clone();
    let mut v_diet = a[4].clone();
    let mut v_memory = a[5].clone();
    let mut v_avoid = a[6].clone();
    let mut v_pointed_back = a[7].clone();
    let mut v__said = V::Undef;
    let mut v_shared = V::Undef;
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_clean_now = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_crowd = V::Undef;
    let mut v_refused = V::Undef;
    let mut v_lower = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_repaired = V::Undef;
    let mut v_own = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_empty_kitchen = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_bought = V::Undef;
    let mut v_asks_what_to_cook = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let mut v_missing = V::Undef;
    let mut v_said_no = V::Undef;
    let mut v_name = V::Undef;
    let mut v_refused_here = V::Undef;
    let mut v_said = V::Undef;
    let mut v_dish = V::Undef;
    let mut v_no_meat = V::Undef;
    let mut v_leftover = V::Undef;
    let mut v_swap = V::Undef;
    let mut v_left = V::Undef;
    let mut v_meat = V::Undef;
    let mut v_instead = V::Undef;
    let mut v_picked = V::Undef;
    let mut v_word = V::Undef;
    let mut v_best = V::Undef;
    let mut v_row = V::Undef;
    let mut v_idea = V::Undef;
    let mut v_said_name = V::Undef;
    let mut v_use = V::Undef;
    let mut v_ideas = V::Undef;
    if rt::truthy(&self::_names_a_bake(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::truthy(&crate::knowledge::lookup::says_it_has_gone_off(&[rt::get(&v_understood, rt::k(K + 6 /* clean */))?])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::names_a_dish(&[v_understood.clone()])?) {
        v__said = rt::lower(&rt::str(&{ let o1948 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1948) { o1948 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if !{ let mut r1949 = false;
        'g1949: for x1950 in rt::iter(&rt::g(n::G__USE_UP_WORDS))? {
        let v_word = x1950;
        if rt::contains(&v__said, &v_word)? { r1949 = true; break 'g1949; }
        }
r1949 } {
            return Ok(V::None);
        }
    }
    let _ = rt::import_from(crate::knowledge::ID, "picking")?;
    if rt::truthy(&crate::knowledge::picking::choosing(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_shared = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list(vec![rt::str(&{ let o1951 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1951) { o1951 } else { rt::k(K + 1 /*  */).clone() } })]), &V::list({ let mut l1952: Vec<V> = Vec::new();
    for x1953 in rt::iter(&{ let o1954 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o1954) { o1954 } else { rt::k(K + 19).clone() } })? {
    let v_word = x1953;
    l1952.push(rt::str(&v_word));
    }
l1952 }))?], &[])?;
    if rt::truthy(&self::_feeding_ask(&[v_shared.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_pet_not_dinner(&[v_shared.clone()])?) || rt::truthy(&self::_reads_as_a_pet(&[v_shared.clone()])?)) {
        return Ok(self::_pet_or_meat(&[v_shared.clone()])?);
    }
    if rt::truthy(&self::_a_brew_not_a_dinner(&[v_shared.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_a_plant_not_a_dinner(&[v_shared.clone()])?) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 987), &rt::get(&v_understood, rt::k(K + 386 /* kind */))?)? {
        return Ok(V::None);
    }
    v_words = { let o1955 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o1955) { o1955 } else { rt::k(K + 19).clone() } };
    v_folded = V::list({ let mut l1956: Vec<V> = Vec::new();
    for x1957 in rt::iter(&v_words)? {
    let v_word = x1957;
    l1956.push(self::_fold(&[v_word.clone()])?);
    }
l1956 });
    v_earlier = self::_recent_user_turns(&[v_memory.clone(), V::Int(4)])?;
    v_clean_now = rt::lower(&rt::str(&{ let o1958 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1958) { o1958 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_whole = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list(vec![v_clean_now.clone()]), &V::list({ let mut l1959: Vec<V> = Vec::new();
    for x1960 in rt::iter(&v_earlier)? {
    let v_said = x1960;
    l1959.push(rt::lower(&rt::str(&v_said))?);
    }
l1959 }))?], &[])?;
    v_crowd = self::_crowd_ask(&[v_clean_now.clone()])?;
    if (!rt::truthy(&v_crowd) && rt::truthy(&v_earlier) && { let mut r1961 = false;
    'g1961: for x1962 in rt::iter(&rt::add(&rt::g(n::G__CROWD_FOOD), &rt::g(n::G__CROWD_VERBS))?)? {
    let v_word = x1962;
    if rt::contains(&v_clean_now, &v_word)? { r1961 = true; break 'g1961; }
    }
r1961 }) {
        v_crowd = self::_crowd_ask(&[v_whole.clone()])?;
    }
    if rt::is_none(&v_banned) {
        v_banned = rt::b(B::frozenset, &[self::_excluded(&[rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list(vec![rt::str(&{ let o1963 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1963) { o1963 } else { rt::k(K + 1 /*  */).clone() } }), rt::join(rt::k(K + 10 /*   */), { let mut l1964: Vec<V> = Vec::new();
        for x1965 in rt::iter(&v_words)? {
        let v_word = x1965;
        l1964.push(rt::str(&v_word));
        }
l1964 })?]), &v_earlier)?], &[])?])?], &[])?;
    }
    v_refused = self::_refused_foods(&[rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list(vec![rt::str(&{ let o1966 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1966) { o1966 } else { rt::k(K + 1 /*  */).clone() } })]), &v_earlier)?], &[])?, V::Bool(false)])?;
    if rt::truthy(&rt::sub(&v_refused, &rt::b(B::set, &[v_banned.clone()], &[])?)?) {
        v_banned = rt::b(B::frozenset, &[rt::bit_or(&v_banned, &v_refused)?], &[])?;
    }
    if !rt::is_none(&v_text) {
        v_lower = rt::lower(&rt::str(&v_text))?;
        v_typed = rt::lower(&rt::str(&{ let o1967 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o1967) { o1967 } else { rt::k(K + 1 /*  */).clone() } }))?;
        v_repaired = rt::lower(&rt::str(&{ let o1968 = rt::get(&v_understood, rt::k(K + 778 /* plain */))?; if rt::truthy(&o1968) { o1968 } else { rt::k(K + 1 /*  */).clone() } }))?;
        if (rt::truthy(&v_repaired) && !rt::eq(&v_repaired, &v_typed) && rt::eq(&v_lower, &v_typed)) {
            v_lower = v_repaired.clone();
        }
        v_own = V::list({ let mut l1969: Vec<V> = Vec::new();
        for x1970 in rt::iter(&rt::split(&v_lower)?)? {
        let v_word = x1970;
        l1969.push(self::_fold(&[v_word.clone()])?);
        }
l1969 });
        if (!{ let mut r1971 = false;
        'g1971: for x1972 in rt::iter(&v_own)? {
        let v_word = x1972;
        if rt::contains(&rt::g(n::G__INGREDIENT_WORDS), &v_word)? { r1971 = true; break 'g1971; }
        }
r1971 } && !{ let mut r1973 = false;
        'g1973: for x1974 in rt::iter(&rt::g(n::G_EMPTY_PHRASES))? {
        let v_phrase = x1974;
        if rt::contains(&v_lower, &v_phrase)? { r1973 = true; break 'g1973; }
        }
r1973 } && !{ let mut r1975 = false;
        'g1975: for x1976 in rt::iter(&rt::g(n::G_EMPTY_ASK_PHRASES))? {
        let v_phrase = x1976;
        if rt::contains(&v_lower, &v_phrase)? { r1975 = true; break 'g1975; }
        }
r1975 } && !{ let mut r1977 = false;
        'g1977: for x1978 in rt::iter(&rt::add(&rt::g(n::G_LEFT_POINTER), &rt::g(n::G_USE_UP_ASKS))?)? {
        let v_phrase = x1978;
        if rt::contains(&v_lower, &v_phrase)? { r1977 = true; break 'g1977; }
        }
r1977 } && !rt::truthy(&v_crowd)) {
            return Ok(V::None);
        }
    }
    v_asks = rt::b(B::set, &[{ let o1979 = rt::get(&v_understood, rt::k(K + 29 /* asks */))?; if rt::truthy(&o1979) { o1979 } else { rt::k(K + 19).clone() } }], &[])?;
    if (rt::meets(&v_asks, &rt::g(n::G_NOT_MEAL_ASKS))? && !rt::truthy(&self::_crowd_ask(&[{ let o1980 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1980) { o1980 } else { rt::k(K + 1 /*  */).clone() } }])?) && !(rt::eq(&rt::bit_and(&v_asks, &rt::g(n::G_NOT_MEAL_ASKS))?, &rt::const_set(rt::k(K + 988), false)) && { let mut r1981 = false;
    'g1981: for x1982 in rt::iter(&rt::g(n::G_USE_UP_ASKS))? {
    let v_phrase = x1982;
    if rt::contains(&rt::lower(&rt::str(&{ let o1983 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1983) { o1983 } else { rt::k(K + 1 /*  */).clone() } }))?, &v_phrase)? { r1981 = true; break 'g1981; }
    }
r1981 })) {
        return Ok(V::None);
    }
    if { let mut r1984 = false;
    'g1984: for x1985 in rt::iter(&v_folded)? {
    let v_word = x1985;
    if rt::contains(&rt::g(n::G_PROBLEM_WORDS), &v_word)? { r1984 = true; break 'g1984; }
    }
r1984 } {
        return Ok(V::None);
    }
    if { let mut r1986 = false;
    'g1986: for x1987 in rt::iter(&v_folded)? {
    let v_word = x1987;
    if rt::contains(&rt::g(n::G_SUBSTITUTE_WORDS), &v_word)? { r1986 = true; break 'g1986; }
    }
r1986 } {
        return Ok(V::None);
    }
    v_clean = rt::lower(&rt::str(&{ let o1988 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o1988) { o1988 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__WHAT_IS_IT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__VEG_GUESTS), "search", &[v_clean.clone()], &[])?) {
        v_banned = rt::b(B::frozenset, &[rt::bit_or(&v_banned, &rt::g(n::G_MEAT))?], &[])?;
    }
    if { let mut r1989 = false;
    'g1989: for x1990 in rt::iter(&rt::g(n::G_SUBSTITUTE_PHRASES))? {
    let v_phrase = x1990;
    if rt::contains(&v_clean, &v_phrase)? { r1989 = true; break 'g1989; }
    }
r1989 } {
        return Ok(V::None);
    }
    if { let mut r1991 = false;
    'g1991: for x1992 in rt::iter(&rt::g(n::G_PROBLEM_PHRASES))? {
    let v_phrase = x1992;
    if rt::contains(&v_clean, &v_phrase)? { r1991 = true; break 'g1991; }
    }
r1991 } {
        return Ok(V::None);
    }
    if { let mut r1993 = false;
    'g1993: for x1994 in rt::iter(&rt::g(n::G_RESTRICTED_EATING))? {
    let v_phrase = x1994;
    if rt::contains(&v_clean, &v_phrase)? { r1993 = true; break 'g1993; }
    }
r1993 } {
        if !({ let mut r1995 = false;
        'g1995: for x1996 in rt::iter(&v_folded)? {
        let v_word = x1996;
        if rt::contains(&rt::g(n::G_MEAL_CUES), &v_word)? { r1995 = true; break 'g1995; }
        }
r1995 } && rt::truthy(&self::_refused_foods(&[v_clean.clone(), V::Bool(false)])?)) {
            return Ok(V::None);
        }
    }
    if { let mut r1997 = false;
    'g1997: for x1998 in rt::iter(&rt::g(n::G_ILLNESS_PHRASES))? {
    let v_phrase = x1998;
    if rt::contains(&v_clean, &v_phrase)? { r1997 = true; break 'g1997; }
    }
r1997 } {
        return Ok(V::None);
    }
    if { let mut r1999 = false;
    'g1999: for x2000 in rt::iter(&rt::g(n::G_ACTIVITY_PHRASES))? {
    let v_phrase = x2000;
    if rt::contains(&v_clean, &v_phrase)? { r1999 = true; break 'g1999; }
    }
r1999 } {
        return Ok(V::None);
    }
    if { let mut r2001 = false;
    'g2001: for x2002 in rt::iter(&rt::g(n::G_MAKING_IT_YOURSELF_PHRASES))? {
    let v_phrase = x2002;
    if rt::contains(&v_clean, &v_phrase)? { r2001 = true; break 'g2001; }
    }
r2001 } {
        return Ok(V::None);
    }
    v_empty_kitchen = V::Bool({ let mut r2003 = false;
    'g2003: for x2004 in rt::iter(&rt::g(n::G_EMPTY_PHRASES))? {
    let v_phrase = x2004;
    if rt::contains(&v_clean, &v_phrase)? { r2003 = true; break 'g2003; }
    }
r2003 });
    if (!rt::truthy(&v_empty_kitchen) && { let mut r2005 = false;
    'g2005: for x2006 in rt::iter(&rt::g(n::G_EMPTY_ASK_PHRASES))? {
    let v_phrase = x2006;
    if rt::contains(&v_clean, &v_phrase)? { r2005 = true; break 'g2005; }
    }
r2005 }) {
        v_empty_kitchen = V::Bool({ let mut r2007 = false;
        'g2007: for x2008 in rt::iter(&v_folded)? {
        let v_word = x2008;
        if rt::contains(&rt::g(n::G_MEAL_WORDS), &v_word)? { r2007 = true; break 'g2007; }
        }
r2007 });
    }
    if (rt::truthy(&v_empty_kitchen) && !{ let mut r2009 = false;
    'g2009: for x2010 in rt::iter(&v_folded)? {
    let v_word = x2010;
    if rt::contains(&rt::g(n::G_PET_WORDS), &v_word)? { r2009 = true; break 'g2009; }
    }
r2009 }) {
        return Ok(rt::g(n::G_EMPTY_KITCHEN));
    }
    v_asked = { let o2014 = V::Bool({ let mut r2015 = false;
    'g2015: for x2016 in rt::iter(&v_folded)? {
    let v_word = x2016;
    if rt::contains(&rt::g(n::G_MEAL_CUES), &v_word)? { r2015 = true; break 'g2015; }
    }
r2015 }); if rt::truthy(&o2014) { o2014 } else { { let o2011 = V::Bool({ let mut r2012 = false;
    'g2012: for x2013 in rt::iter(&rt::g(n::G_MEAL_PHRASES))? {
    let v_phrase = x2013;
    if rt::contains(&v_clean, &v_phrase)? { r2012 = true; break 'g2012; }
    }
r2012 }); if rt::truthy(&o2011) { o2011 } else { v_crowd.clone() } } } };
    v_bought = V::Bool({ let mut r2017 = false;
    'g2017: for x2018 in rt::iter(&rt::g(n::G_BOUGHT_PHRASES))? {
    let v_phrase = x2018;
    if rt::contains(&v_clean, &v_phrase)? { r2017 = true; break 'g2017; }
    }
r2017 });
    v_asked = { let o2019 = v_asked.clone(); if rt::truthy(&o2019) { o2019 } else { v_bought.clone() } };
    v_asks_what_to_cook = V::Bool(({ let mut r2022 = false;
    'g2022: for x2023 in rt::iter(&v_folded)? {
    let v_word = x2023;
    if rt::contains(&rt::g(n::G_MEAL_CUES), &v_word)? { r2022 = true; break 'g2022; }
    }
r2022 } || { let mut r2024 = false;
    'g2024: for x2025 in rt::iter(&rt::g(n::G_MEAL_ASK_PHRASES))? {
    let v_phrase = x2025;
    if rt::contains(&v_clean, &v_phrase)? { r2024 = true; break 'g2024; }
    }
r2024 }));
    v_named = self::ingredients(&[v_understood.clone()])?;
    if (!rt::contains(rt::k(K + 697), &rt::get(&v_understood, rt::k(K + 698 /* topic */))?)? && !{ let mut r2026 = false;
    'g2026: for x2027 in rt::iter(&v_folded)? {
    let v_word = x2027;
    if rt::contains(&rt::g(n::G_FOOD_CUES), &v_word)? { r2026 = true; break 'g2026; }
    }
r2026 } && !(rt::truthy(&v_named) && (rt::truthy(&v_asks_what_to_cook) || rt::truthy(&v_bought))) && !rt::truthy(&v_crowd) && !rt::truthy(&self::_is_food_list(&[v_folded.clone(), v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&v_asked) || rt::truthy(&self::_is_food_list(&[v_folded.clone(), v_clean.clone()])?)) {
        return Ok(V::None);
    }
    v_found = { let o2028 = V::list({ let mut l2029: Vec<V> = Vec::new();
    for x2030 in rt::iter(&v_named)? {
    let v_name = x2030;
    if !(!rt::contains(&rt::g(n::G__VAGUE_KEYS), &v_name)? && !rt::contains(&rt::g(n::G_VAGUE), &v_name)?) { continue; }
    l2029.push(v_name.clone());
    }
l2029 }); if rt::truthy(&o2028) { o2028 } else { v_named.clone() } };
    v_missing = rt::b(B::list, &[self::negated_ingredients(&[v_understood.clone()])?], &[])?;
    v_said_no = rt::b(B::list, &[v_missing.clone()], &[])?;
    'l2032: for x2031 in rt::iter(&self::diet_exclusions(&[v_understood.clone()])?)? {
        v_name = x2031;
        if rt::contains(&v_found, &v_name)? {
            v_found = V::list({ let mut l2033: Vec<V> = Vec::new();
            for x2034 in rt::iter(&v_found)? {
            let v_other = x2034;
            if !!rt::eq(&v_other, &v_name) { continue; }
            l2033.push(v_other.clone());
            }
l2033 });
        }
        if !rt::contains(&v_missing, &v_name)? {
            let _ = rt::method(&v_missing, "append", &[v_name.clone()], &[])?;
        }
    }
    if rt::truthy(&v_banned) {
        v_refused_here = V::list({ let mut l2035: Vec<V> = Vec::new();
        for x2036 in rt::iter(&v_found)? {
        let v_name = x2036;
        if !(rt::contains(&v_banned, &v_name)? || { let mut r2037 = false;
        'g2037: for x2038 in rt::iter(&rt::split(&v_name)?)? {
        let v_part = x2038;
        if rt::contains(&v_banned, &v_part)? { r2037 = true; break 'g2037; }
        }
r2037 }) { continue; }
        l2035.push(v_name.clone());
        }
l2035 });
        let _ = rt::method(&v_missing, "extend", &[v_refused_here.clone()], &[])?;
        v_found = V::list({ let mut l2039: Vec<V> = Vec::new();
        for x2040 in rt::iter(&v_found)? {
        let v_name = x2040;
        if !!rt::contains(&v_refused_here, &v_name)? { continue; }
        l2039.push(v_name.clone());
        }
l2039 });
    }
    v_diet = { let o2042 = v_diet.clone(); if rt::truthy(&o2042) { o2042 } else { { let o2041 = self::_diet(&[v_folded.clone(), v_clean.clone()])?; if rt::truthy(&o2041) { o2041 } else { self::_diet_from_turns(&[v_earlier.clone()])? } } } };
    if !rt::truthy(&v_found) {
        if { let mut r2043 = false;
        'g2043: for x2044 in rt::iter(&rt::g(n::G_EMPTY_ASK_PHRASES))? {
        let v_phrase = x2044;
        if rt::contains(&v_clean, &v_phrase)? { r2043 = true; break 'g2043; }
        }
r2043 } {
            return Ok(rt::g(n::G_EMPTY_KITCHEN));
        }
        if rt::truthy(&v_crowd) {
            return Ok(self::_crowd_meal(&[v_banned.clone(), rt::call(&rt::g(n::G__occasion), &[v_whole.clone()], &[])?, self::_crowd(&[v_whole.clone()])?])?);
        }
        if (rt::truthy(&v_earlier) && { let mut r2045 = false;
        'g2045: for x2046 in rt::iter(&rt::g(n::G_LEFT_POINTER))? {
        let v_phrase = x2046;
        if rt::contains(&v_clean, &v_phrase)? { r2045 = true; break 'g2045; }
        }
r2045 }) {
            'l2048: for x2047 in rt::iter(&rt::b(B::reversed, &[v_earlier.clone()], &[])?)? {
                v_said = x2047;
                'l2051: for x2049 in rt::iter(&self::ingredients(&[{ let mut d2050 = rt::Dict::default();
rt::dict_put(&mut d2050, rt::k(K + 11 /* words */).clone(), rt::split(&rt::lower(&rt::str(&v_said))?)?)?;
rt::dict_put(&mut d2050, rt::k(K + 6 /* clean */).clone(), rt::lower(&rt::str(&v_said))?)?;
V::dict(d2050) }])?)? {
                    v_name = x2049;
                    if rt::contains(&rt::g(n::G_LEFTOVER_IDEAS), &v_name)? {
                        return Ok(rt::index(&rt::g(n::G_LEFTOVER_IDEAS), &v_name)?);
                    }
                }
            }
        }
        if rt::truthy(&v_diet) {
            v_whole = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&V::list(vec![v_clean.clone()]), &V::list({ let mut l2052: Vec<V> = Vec::new();
            for x2053 in rt::iter(&v_earlier)? {
            let v_said = x2053;
            l2052.push(rt::lower(&v_said)?);
            }
l2052 }))?], &[])?;
            if (rt::ge(&self::_crowd(&[v_whole.clone()])?, &V::Int(6))? || rt::truthy(&rt::call(&rt::g(n::G__occasion), &[v_whole.clone()], &[])?)) {
                return Ok(self::_crowd_meal(&[v_banned.clone(), rt::call(&rt::g(n::G__occasion), &[v_whole.clone()], &[])?, self::_crowd(&[v_whole.clone()])?])?);
            }
            return Ok(self::_veg_dinner(&[rt::bit_or(&rt::b(B::set, &[v_banned.clone()], &[])?, &rt::b(B::set, &[v_missing.clone()], &[])?)?, V::Bool({ let mut r2054 = false;
            'g2054: for x2055 in rt::iter(&self::_plain_words(&[v_whole.clone()])?)? {
            let v_word = x2055;
            if rt::contains(&rt::g(n::G_CHEAP_PLAN_WORDS), &v_word)? { r2054 = true; break 'g2054; }
            }
r2054 })])?);
        }
        if (rt::truthy(&self::_refused_foods(&[v_clean.clone(), V::Bool(false)])?) && rt::truthy(&v_banned)) {
            'l2057: for x2056 in rt::iter(&self::_dishes_without(&[v_banned.clone()])?)? {
                v_dish = x2056;
                if (rt::truthy(&rt::get(&v_dish, rt::k(K + 7 /* text */))?) && !rt::contains(&v_avoid, &rt::index(&v_dish, rt::k(K + 7 /* text */))?)?) {
                    return Ok(rt::index(&v_dish, rt::k(K + 7 /* text */))?);
                }
            }
        }
        if (rt::truthy(&v_said_no) && { let mut r2058 = false;
        'g2058: for x2059 in rt::iter(&v_folded)? {
        let v_word = x2059;
        if rt::contains(&rt::g(n::G_MEAL_WORDS), &v_word)? { r2058 = true; break 'g2058; }
        }
r2058 } && !rt::truthy(&self::_reads_as_news(&[v_understood.clone(), v_clean.clone()])?)) {
            return Ok(self::_any_meal(&[rt::bit_or(&rt::b(B::set, &[v_banned.clone()], &[])?, &rt::b(B::set, &[v_said_no.clone()], &[])?)?])?);
        }
        return Ok(V::None);
    }
    v_no_meat = V::Bool((rt::truthy(&v_diet) || rt::meets(&rt::g(n::G_MEAT), &rt::b(B::set, &[v_banned.clone()], &[])?)?));
    v_leftover = self::_leftover(&[v_folded.clone(), v_clean.clone()])?;
    if (rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) && !rt::truthy(&v_pointed_back) && !rt::truthy(&v_bought) && !rt::truthy(&self::_is_food_list(&[v_folded.clone(), v_clean.clone()])?) && !{ let mut r2060 = false;
    'g2060: for x2061 in rt::iter(&rt::g(n::G_MEAL_PHRASES))? {
    let v_phrase = x2061;
    if rt::contains(&v_clean, &v_phrase)? { r2060 = true; break 'g2060; }
    }
r2060 } && !rt::truthy(&v_leftover) && !(rt::truthy(&v_no_meat) && { let mut r2062 = false;
    'g2062: for x2063 in rt::iter(&v_found)? {
    let v_name = x2063;
    if rt::contains(&rt::g(n::G_MEAT), &v_name)? { r2062 = true; break 'g2062; }
    }
r2062 })) {
        return Ok(V::None);
    }
    v_swap = rt::k(K + 1 /*  */).clone();
    if rt::truthy(&v_no_meat) {
        v_left = V::list({ let mut l2064: Vec<V> = Vec::new();
        for x2065 in rt::iter(&v_found)? {
        let v_name = x2065;
        if !rt::contains(&rt::g(n::G_MEAT), &v_name)? { continue; }
        l2064.push(v_name.clone());
        }
l2064 });
        if rt::truthy(&v_left) {
            v_meat = rt::index(&v_left, &V::Int(0))?;
            v_instead = rt::method(&rt::g(n::G_MEAT_SWAPS), "get", &[v_meat.clone(), rt::k(K + 989 /* chickpeas */).clone()], &[])?;
            v_swap = { let mut s2066 = String::new(); rt::push_str(&mut s2066, &rt::add(&rt::method(&rt::index(&v_instead, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_instead, &V::Int(1), &V::None, &V::None)?)?); s2066.push_str(" do the same job in most dishes. "); V::from(s2066) };
            v_picked = V::list(vec![]);
            'l2068: for x2067 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 990 /* [a-z]+ */).clone(), v_instead.clone()], &[])?)? {
                v_word = x2067;
                v_name = rt::get(&rt::g(n::G__INGREDIENT_WORDS), &self::_fold(&[v_word.clone()])?)?;
                if (rt::truthy(&v_name) && !rt::contains(&v_banned, &v_name)?) {
                    let _ = rt::method(&v_picked, "append", &[v_name.clone()], &[])?;
                    break 'l2068;
                }
            }
            v_found = rt::add(&{ let o2069 = v_picked.clone(); if rt::truthy(&o2069) { o2069 } else { V::list(vec![rt::k(K + 991 /* chickpea */).clone()]) } }, &V::list({ let mut l2070: Vec<V> = Vec::new();
            for x2071 in rt::iter(&v_found)? {
            let v_name = x2071;
            if !!rt::contains(&rt::g(n::G_MEAT), &v_name)? { continue; }
            l2070.push(v_name.clone());
            }
l2070 }))?;
        }
    }
    v_best = self::_best_dish(&[v_found.clone(), self::cooked_ingredients(&[v_understood.clone()])?, v_missing.clone(), v_avoid.clone(), v_diet.clone()])?;
    if !rt::is_none(&v_best) {
        if rt::truthy(&rt::get(&v_best, rt::k(K + 985 /* without */))?) {
            return Ok(rt::add(&v_swap, &self::_served_without(&[v_best.clone()])?)?);
        }
        return Ok(rt::add(&v_swap, &rt::index(&v_best, rt::k(K + 7 /* text */))?)?);
    }
    if rt::truthy(&v_dishes_only) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::ID, "meals")?;
    if ({ let mut r2072 = false;
    'g2072: for x2073 in rt::iter(&v_folded)? {
    let v_word = x2073;
    if rt::contains(&rt::g(n::G_LEFTOVER_WORDS), &v_word)? { r2072 = true; break 'g2072; }
    }
r2072 } || { let mut r2074 = false;
    'g2074: for x2075 in rt::iter(&rt::g(n::G_LEFTOVER_PHRASES))? {
    let v_phrase = x2075;
    if rt::contains(&v_clean, &v_phrase)? { r2074 = true; break 'g2074; }
    }
r2074 }) {
        'l2077: for x2076 in rt::iter(&v_found)? {
            v_name = x2076;
            v_row = rt::get(&rt::g(n::G_PANTRY), &v_name)?;
            v_idea = if rt::truthy(&v_row) { rt::index(&v_row, &V::Int(1))? } else { rt::k(K + 1 /*  */).clone() };
            if (!rt::truthy(&v_idea) || rt::truthy(&self::_mentions(&[v_idea.clone(), v_missing.clone()])?) || rt::contains(&v_avoid, &v_idea)?) {
                continue 'l2077;
            }
            if rt::truthy(&crate::knowledge::meals::idea_is_a_dish(&[v_idea.clone()])?) {
                continue 'l2077;
            }
            v_said_name = v_name.clone();
            'l2079: for x2078 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 990 /* [a-z]+ */).clone(), v_clean.clone()], &[])?)? {
                v_word = x2078;
                if (rt::eq(&self::_fold(&[v_word.clone()])?, &self::_fold(&[v_name.clone()])?) || rt::eq(&self::_fold(&[v_word.clone()])?, &v_name)) {
                    v_said_name = v_word.clone();
                    break 'l2079;
                }
            }
            v_use = crate::knowledge::meals::use_it_up(&[v_said_name.clone()])?;
            if rt::truthy(&v_use) {
                return Ok(v_use.clone());
            }
        }
    }
    if (!rt::truthy(&v_swap) && ({ let mut r2080 = false;
    'g2080: for x2081 in rt::iter(&v_folded)? {
    let v_word = x2081;
    if rt::contains(&rt::g(n::G_LEFTOVER_WORDS), &v_word)? { r2080 = true; break 'g2080; }
    }
r2080 } || { let mut r2082 = false;
    'g2082: for x2083 in rt::iter(&rt::g(n::G_LEFTOVER_PHRASES))? {
    let v_phrase = x2083;
    if rt::contains(&v_clean, &v_phrase)? { r2082 = true; break 'g2082; }
    }
r2082 })) {
        'l2085: for x2084 in rt::iter(&v_found)? {
            v_name = x2084;
            if (rt::contains(&rt::g(n::G_LEFTOVER_IDEAS), &v_name)? && !rt::contains(&v_avoid, &rt::index(&rt::g(n::G_LEFTOVER_IDEAS), &v_name)?)? && !rt::truthy(&self::_mentions(&[rt::index(&rt::g(n::G_LEFTOVER_IDEAS), &v_name)?, v_missing.clone()])?)) {
                if (rt::eq_str(&v_name, "milk") && rt::truthy(&self::_mentions(&[v_clean.clone(), rt::g(n::G_PLANT_MILKS)])?)) {
                    continue 'l2085;
                }
                return Ok(rt::index(&rt::g(n::G_LEFTOVER_IDEAS), &v_name)?);
            }
        }
    }
    if rt::truthy(&self::_a_choice_of_foods(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_ideas = V::list({ let mut l2086: Vec<V> = Vec::new();
    for x2087 in rt::iter(&rt::slice(&v_found, &V::None, &V::Int(2), &V::None)?)? {
    let v_name = x2087;
    if !(!rt::truthy(&self::_mentions(&[rt::index(&rt::index(&rt::g(n::G_PANTRY), &v_name)?, &V::Int(1))?, v_missing.clone()])?) && !rt::contains(&v_avoid, &rt::index(&rt::index(&rt::g(n::G_PANTRY), &v_name)?, &V::Int(1))?)?) { continue; }
    l2086.push(rt::index(&rt::index(&rt::g(n::G_PANTRY), &v_name)?, &V::Int(1))?);
    }
l2086 });
    if !rt::truthy(&v_ideas) {
        v_ideas = V::list({ let mut l2088: Vec<V> = Vec::new();
        for x2089 in rt::iter(&rt::slice(&v_found, &V::None, &V::Int(2), &V::None)?)? {
        let v_name = x2089;
        if !(rt::contains(&rt::g(n::G_WITHOUT), &v_name)? && !rt::truthy(&self::_mentions(&[rt::index(&rt::g(n::G_WITHOUT), &v_name)?, v_missing.clone()])?) && !rt::contains(&v_avoid, &rt::index(&rt::g(n::G_WITHOUT), &v_name)?)?) { continue; }
        l2088.push(rt::index(&rt::g(n::G_WITHOUT), &v_name)?);
        }
l2088 });
    }
    v_said = if rt::truthy(&v_ideas) { rt::method(rt::k(K + 10 /*   */), "join", &[v_ideas.clone()], &[])? } else { V::None };
    if (!rt::is_none(&v_said) && rt::contains(&v_avoid, &v_said)?) {
        return Ok(V::None);
    }
    return Ok(v_said.clone());
}
static SIG_meal: rt::Sig = rt::Sig { name: "meal", params: &["understood", "dishes_only", "text", "banned", "diet", "memory", "avoid", "pointed_back"], positional: 8, vararg: false, kwarg: false };

/// Every whole-meal answer this table can give, so a follow-up can tell one from an entry.
pub fn _meal_texts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_texts = V::Undef;
    let mut v_name = V::Undef;
    v_texts = V::list({ let mut l2090: Vec<V> = Vec::new();
    for x2091 in rt::iter(&rt::g(n::G_DISHES))? {
    let v_dish = x2091;
    if !rt::truthy(&rt::get(&v_dish, rt::k(K + 7 /* text */))?) { continue; }
    l2090.push(rt::index(&v_dish, rt::k(K + 7 /* text */))?);
    }
l2090 });
    'l2093: for x2092 in rt::iter(&rt::g(n::G_PANTRY))? {
        v_name = x2092;
        let _ = rt::method(&v_texts, "extend", &[V::list(vec![rt::index(&rt::index(&rt::g(n::G_PANTRY), &v_name)?, &V::Int(1))?, rt::method(&rt::g(n::G_LEFTOVER_IDEAS), "get", &[v_name.clone(), rt::k(K + 1 /*  */).clone()], &[])?, rt::method(&rt::g(n::G_WITHOUT), "get", &[v_name.clone(), rt::k(K + 1 /*  */).clone()], &[])?])], &[])?;
    }
    let _ = rt::method(&v_texts, "extend", &[V::list({ let mut i2094: Vec<V> = Vec::new();
i2094.push(rt::g(n::G_EMPTY_KITCHEN));
i2094.extend(rt::collect(&rt::g(n::G_EMPTY_ASK_PHRASES))?); i2094 })], &[])?;
    return Ok(rt::freeze({ let mut t2095 = rt::Set::default();
    for x2096 in rt::iter(&v_texts)? {
    let v_text = x2096;
    if !rt::truthy(&v_text) { continue; }
    let y2095 = rt::strip(&v_text)?;
    rt::set_put(&mut t2095, y2095)?;
    }
t2095 }));
}
static SIG__meal_texts: rt::Sig = rt::Sig { name: "_meal_texts", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when this reply is one whole meal from this table, with or without its trimmings.
pub fn _is_meal_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_method = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o2097 = v_said.clone(); if rt::truthy(&o2097) { o2097 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G__MEAL_TEXTS), &v_said)? {
        return Ok(V::Bool(true));
    }
    v_method = rt::index(&rt::method(&v_said, "partition", &[rt::k(K + 688 /* :  */).clone()], &[])?, &V::Int(2))?;
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_method)?), &V::Int(40))? && { let mut r2100 = false;
    'g2100: for x2101 in rt::iter(&rt::g(n::G__MEAL_METHODS))? {
    let v_m = x2101;
    if rt::truthy(&rt::method(&v_m, "startswith", &[v_method.clone()], &[])?) { r2100 = true; break 'g2100; }
    }
r2100 })));
}
static SIG__is_meal_answer: rt::Sig = rt::Sig { name: "_is_meal_answer", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether a reply says how long something keeps, so a keeping line can be answered by it.
pub fn speaks_of_keeping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    return Ok(V::Bool((rt::isa(&v_reply, &[B::str]) && rt::truthy(&rt::method(&rt::g(n::G__SPEAKS_OF_KEEPING), "search", &[v_reply.clone()], &[])?))));
}
static SIG_speaks_of_keeping: rt::Sig = rt::Sig { name: "speaks_of_keeping", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// True for "how long does a cooked chicken last" - how long it KEEPS, not how long it cooks.
///
/// The words have to ask how long, carry a keeping word, and carry none of the words that put the
/// question back in the oven or the pan: "how long do i keep stirring it" is cooking.
pub fn keeping_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::lower(&rt::str(&{ let o2102 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o2102) { o2102 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_words = rt::b(B::set, &[rt::method(&rt::g(n::G__WORD), "findall", &[v_clean.clone()], &[])?], &[])?;
    if (!rt::meets(&v_words, &rt::g(n::G__KEEP_WORDS))? || rt::meets(&v_words, &rt::sub(&rt::g(n::G__COOKING_SENSE), &rt::const_set(rt::k(K + 992), false))?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__KEEP_TIME_ASK), "search", &[v_clean.clone()], &[])?)));
}
static SIG_keeping_ask: rt::Sig = rt::Sig { name: "keeping_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the answer names a food the pantry and the staples table know.
///
/// Whole words, folded: the same set the keeping entries are keyed by, so an answer about a dish
/// passes and an answer about anything else does not.
pub fn _the_answer_names_a_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool(rt::meets(&V::set({ let mut t2103 = rt::Set::default();
    for x2104 in rt::iter(&rt::method(&rt::g(n::G__WORD), "findall", &[rt::lower(&rt::str(&{ let o2105 = v_said.clone(); if rt::truthy(&o2105) { o2105 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x2104;
    let y2103 = self::_fold(&[v_word.clone()])?;
    rt::set_put(&mut t2103, y2103)?;
    }
t2103 }), &self::_foods_said(&[])?)?));
}
static SIG__the_answer_names_a_food: rt::Sig = rt::Sig { name: "_the_answer_names_a_food", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The keeping answer for "how long does that keep" after a dish we just gave.
///
/// A meal answer states how long the dish takes, and a keeping question leans on the answer just
/// given ("ive got chicken and spinach in the fridge", "how long does that keep"), so the time in
/// it was read out as the answer: twenty minutes is how long it takes to cook, not how long it
/// keeps. The keeping fact is the same for any cooked dish, so it is what this returns. A line
/// that names a food of its own keeps its own entry ("how long does cooked chicken keep").
pub fn keeping_followup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_clean = rt::lower(&rt::str(&{ let o2106 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o2106) { o2106 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_words = rt::b(B::set, &[rt::method(&rt::g(n::G__WORD), "findall", &[v_clean.clone()], &[])?], &[])?;
    if (!rt::meets(&v_words, &rt::g(n::G__KEEP_WORDS))? || rt::meets(&v_words, &rt::g(n::G__COOKING_SENSE))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__KEEP_TIME_ASK), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    if !rt::meets(&v_words, &rt::g(n::G__BACK_REFERENCE))? {
        return Ok(V::None);
    }
    'l2109: for x2107 in rt::iter(&if rt::isa(&rt::get(&v_memory, rt::k(K + 0 /* turns */))?, &[B::list]) { rt::slice(&{ let o2108 = rt::get(&v_memory, rt::k(K + 0 /* turns */))?; if rt::truthy(&o2108) { o2108 } else { V::list(vec![]) } }, &V::Int(-3), &V::None, &V::None)? } else { V::list(vec![]) })? {
        v_turn = x2107;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::lower(&rt::str(&{ let o2110 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o2110) { o2110 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
        if { let mut r2111 = false;
        'g2111: for x2112 in rt::iter(&rt::g(n::G__BAKED_GOODS))? {
        let v_name = x2112;
        if rt::contains(&v_said, &v_name)? { r2111 = true; break 'g2111; }
        }
r2111 } {
            return Ok(V::None);
        }
    }
    v_turns = rt::get(&v_memory, rt::k(K + 0 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    if !rt::eq_str(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 994 /* module */))?, "answers") {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o2113 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 38 /* bot */))?; if rt::truthy(&o2113) { o2113 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::meets(&rt::b(B::set, &[rt::method(&rt::g(n::G__WORD), "findall", &[rt::lower(&v_said)?], &[])?], &[])?, &rt::g(n::G__KEEP_WORDS))? {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__TIMING), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__RECIPE_STEP), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_answer_names_a_food(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_COOKED_KEEPING));
}
static SIG_keeping_followup: rt::Sig = rt::Sig { name: "keeping_followup", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The time our own last meal answer gave, when the line only asks how long it takes.
///
/// "i have chickpeas and spinach, what can i make" gets a dish and its time; the next line,
/// "how long does that take", is asking about the answer just given rather than about a food
/// of its own. The time already in that answer is the reply. Passes on anything that names a
/// food we have not just talked about, so "how long do i boil an egg" keeps its own entry.
pub fn timing_followup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_asks = V::Undef;
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_kept_text = V::Undef;
    let mut v_head = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_total = V::Undef;
    let mut v_when = V::Undef;
    let mut v_part = V::Undef;
    let mut v_times = V::Undef;
    let mut v_said_words = V::Undef;
    let mut v_named = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_asks = rt::b(B::set, &[{ let o2114 = rt::get(&v_understood, rt::k(K + 29 /* asks */))?; if rt::truthy(&o2114) { o2114 } else { rt::k(K + 19).clone() } }], &[])?;
    v_words = rt::b(B::set, &[{ let o2115 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o2115) { o2115 } else { rt::k(K + 19).clone() } }], &[])?;
    v_clean = rt::lower(&rt::str(&{ let o2116 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o2116) { o2116 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !(rt::meets(&v_asks, &rt::const_set(rt::k(K + 995), false))? || rt::contains(&v_clean, rt::k(K + 996 /* how long */))? || rt::contains(&v_clean, rt::k(K + 997 /* how many minutes */))?) {
        return Ok(V::None);
    }
    if !rt::meets(&v_words, &rt::g(n::G__BACK_REFERENCE))? {
        if rt::meets(&V::set({ let mut t2117 = rt::Set::default();
        for x2118 in rt::iter(&v_words)? {
        let v_word = x2118;
        let y2117 = self::_fold(&[v_word.clone()])?;
        rt::set_put(&mut t2117, y2117)?;
        }
t2117 }), &rt::b(B::set, &[rt::g(n::G__INGREDIENT_WORDS)], &[])?)? {
            return Ok(V::None);
        }
        if rt::meets(&V::set({ let mut t2119 = rt::Set::default();
        for x2120 in rt::iter(&v_words)? {
        let v_word = x2120;
        let y2119 = self::_fold(&[v_word.clone()])?;
        rt::set_put(&mut t2119, y2119)?;
        }
t2119 }), &rt::g(n::G__KEEP_WORDS))? {
            return Ok(V::None);
        }
    }
    v_turns = rt::get(&v_memory, rt::k(K + 0 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_said = rt::strip(&rt::str(&{ let o2121 = rt::get(&v_last, rt::k(K + 38 /* bot */))?; if rt::truthy(&o2121) { o2121 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::eq_str(&rt::get(&v_last, rt::k(K + 994 /* module */))?, "answers") {
        v_kept = rt::get(&v_memory, rt::k(K + 998 /* last_answer */))?;
        v_kept_text = if rt::isa(&v_kept, &[B::dict]) { rt::strip(&rt::str(&{ let o2122 = rt::get(&{ let o2124 = v_kept.clone(); if rt::truthy(&o2124) { o2124 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 999 /* reply */))?; if rt::truthy(&o2122) { o2122 } else { rt::k(K + 1 /*  */).clone() } }))? } else { rt::k(K + 1 /*  */).clone() };
        v_head = rt::lower(&rt::slice(&v_kept_text, &V::None, &V::Int(40), &V::None)?)?;
        if (!rt::truthy(&v_kept_text) || rt::lt(&V::int(rt::len(&v_kept_text)?), &V::Int(40))? || !rt::contains(&rt::lower(&v_said)?, &v_head)?) {
            return Ok(V::None);
        }
        v_said = v_kept_text.clone();
    }
    if !rt::truthy(&self::_is_meal_answer(&[v_said.clone()])?) {
        return Ok(V::None);
    }
    v_sentences = V::list({ let mut l2125: Vec<V> = Vec::new();
    for x2126 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 658 /* (?<=[.!?])\\s+ */).clone(), v_said.clone()], &[])?)? {
    let v_part = x2126;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l2125.push(v_part.clone());
    }
l2125 });
    v_total = V::list({ let mut l2127: Vec<V> = Vec::new();
    for x2128 in rt::iter(&v_sentences)? {
    let v_part = x2128;
    if !rt::truthy(&rt::method(&rt::g(n::G__TOTAL_TIME), "search", &[v_part.clone()], &[])?) { continue; }
    l2127.push(v_part.clone());
    }
l2127 });
    v_when = V::None;
    'l2132: for x2129 in rt::iter(&rt::add(&v_total, &V::list({ let mut l2130: Vec<V> = Vec::new();
    for x2131 in rt::iter(&v_sentences)? {
    let v_part = x2131;
    if !!rt::contains(&v_total, &v_part)? { continue; }
    l2130.push(v_part.clone());
    }
l2130 }))?)? {
        v_part = x2129;
        v_times = V::set({ let mut t2133 = rt::Set::default();
        for x2134 in rt::iter(&rt::method(&rt::g(n::G__TIMING), "finditer", &[v_part.clone()], &[])?)? {
        let v_found = x2134;
        let y2133 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?)?], &[])?;
        rt::set_put(&mut t2133, y2133)?;
        }
t2133 });
        if rt::eq(&V::int(rt::len(&v_times)?), &V::Int(1)) {
            v_when = rt::method(&v_times, "pop", &[], &[])?;
            break 'l2132;
        }
    }
    if rt::is_none(&v_when) {
        return Ok(V::None);
    }
    v_said_words = V::set({ let mut t2135 = rt::Set::default();
    for x2136 in rt::iter(&rt::method(&rt::g(n::G__WORD), "findall", &[rt::lower(&v_said)?], &[])?)? {
    let v_word = x2136;
    let y2135 = self::_fold(&[v_word.clone()])?;
    rt::set_put(&mut t2135, y2135)?;
    }
t2135 });
    v_named = V::list({ let mut l2137: Vec<V> = Vec::new();
    for x2138 in rt::iter(&{ let o2139 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o2139) { o2139 } else { rt::k(K + 19).clone() } })? {
    let v_word = x2138;
    if !(rt::contains(&rt::g(n::G__INGREDIENT_WORDS), &self::_fold(&[v_word.clone()])?)? && !rt::contains(&v_said_words, &self::_fold(&[v_word.clone()])?)?) { continue; }
    l2137.push(v_word.clone());
    }
l2137 });
    if rt::truthy(&v_named) {
        return Ok(V::None);
    }
    return Ok(rt::rem(rt::k(K + 1000 /* About %s for that one, start to finish. */), &v_when)?);
}
static SIG_timing_followup: rt::Sig = rt::Sig { name: "timing_followup", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// This turn's line and not the turns before it, lower-cased, for the dish-on-its-own test.
///
/// `_said_so_far` puts the earlier turns in front for the exclusions, and "im vegetarian" then
/// "lasagne" would read as a line with two subjects in it.
pub fn _this_line_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if (rt::isa(&v_words, &[B::list]) && rt::truthy(&v_words)) {
        return Ok(rt::join(rt::k(K + 10 /*   */), { let mut l2140: Vec<V> = Vec::new();
        for x2141 in rt::iter(&v_words)? {
        let v_word = x2141;
        l2140.push(rt::lower(&rt::str(&v_word))?);
        }
l2140 })?);
    }
    return Ok(rt::lower(&rt::str(&{ let o2142 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o2142) { o2142 } else { rt::k(K + 1 /*  */).clone() } }))?);
}
static SIG__this_line_only: rt::Sig = rt::Sig { name: "_this_line_only", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is one of these dish names and nothing else that says anything.
pub fn _names_nothing_but_the_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_left = V::Undef;
    let mut v_named = V::Undef;
    let mut v_name = V::Undef;
    let mut v_needle = V::Undef;
    v_left = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o2143 = v_text.clone(); if rt::truthy(&o2143) { o2143 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?)?, rt::k(K + 10 /*   */))?;
    v_named = V::Bool(false);
    'l2145: for x2144 in rt::iter(&rt::b(B::sorted, &[v_names.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x2144;
        v_needle = rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::lower(&rt::str(&v_name))?)?, rt::k(K + 10 /*   */))?;
        if rt::contains(&v_left, &v_needle)? {
            v_left = rt::method(&v_left, "replace", &[v_needle.clone(), rt::k(K + 10 /*   */).clone()], &[])?;
            v_named = V::Bool(true);
        }
    }
    return Ok({ let o2148 = v_named.clone(); if !rt::truthy(&o2148) { o2148 } else { V::Bool({ let mut r2146 = true;
    'g2146: for x2147 in rt::iter(&rt::split(&v_left)?)? {
    let v_word = x2147;
    if !rt::contains(&rt::g(n::G__DISH_ON_ITS_OWN_FILLER), &v_word)? { r2146 = false; break 'g2146; }
    }
r2146 }) } });
}
static SIG__names_nothing_but_the_dish: rt::Sig = rt::Sig { name: "_names_nothing_but_the_dish", params: &["text", "names"], positional: 2, vararg: false, kwarg: false };

/// Whether the want in this line is for a dish ("i fancy a curry") rather than an action.
pub fn _wants_the_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (rt::truthy(&rt::method(&rt::g(n::G__WANT_TO_COOK), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__WANT_TO_LEARN_COOK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__WANT_PHRASES), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__WANT_ACTION), "search", &[v_text.clone()], &[])?))));
}
static SIG__wants_the_dish: rt::Sig = rt::Sig { name: "_wants_the_dish", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// This method, unless the line is not asking for it, wants a swap, or another way.
///
/// no_yeast_ok is for the soda loaf: every other loaf row is a yeast method, and a line that
/// says it has no yeast in it cannot use one. names are the row's own dish names, read here to
/// tell a dish typed on its own from a line that only names the dish on the way to something
/// else, which is a question for another row.
pub fn _recipe_only_when_asked_for_this(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_no_yeast_ok = a[2].clone();
    let mut v_total = V::Undef;
    let mut v_answer = V::Undef;
    v_total = rt::index(&rt::b(B::re_split, &[rt::k(K + 658 /* (?<=[.!?])\\s+ */).clone(), rt::strip(&v_reply)?], &[])?, &V::Int(0))?;
    v_answer = { static SIG: rt::Sig = rt::Sig { name: "answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_names = v_names.clone(); let v_no_yeast_ok = v_no_yeast_ok.clone(); let v_reply = v_reply.clone(); let v_total = v_total.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_line = V::Undef;
    v_text = self::_said_so_far(&[v_understood.clone(), v_memory.clone()])?;
    v_alone = self::_names_nothing_but_the_dish(&[self::_this_line_only(&[v_understood.clone()])?, v_names.clone()])?;
    if (!rt::truthy(&v_alone) && !rt::truthy(&rt::method(&rt::g(n::G__RECIPE_ASK_WORDS), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__WANT_ACTION), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__WANT_TO_COOK), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__WANT_TO_LEARN_COOK), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    if (!rt::contains(&rt::g(n::G__RECIPE_ANSWERS), &rt::get(&v_understood, rt::k(K + 695 /* intent */))?)? && !rt::truthy(&self::_wants_the_dish(&[v_text.clone()])?) && !rt::truthy(&v_alone)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_no_yeast_ok) && { let mut r2149 = false;
    'g2149: for x2150 in rt::iter(&rt::g(n::G__NO_YEAST))? {
    let v_one = x2150;
    if rt::contains(&v_text, &v_one)? { r2149 = true; break 'g2149; }
    }
r2149 }) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__RECIPE_NOT_THIS), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    v_line = rt::lower(&rt::str(&{ let o2151 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o2151) { o2151 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__RECIPE_KEEPING), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__RECIPE_COOKING), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::eq(&rt::get(&v_understood, rt::k(K + 29 /* asks */))?, &V::list(vec![rt::k(K + 1001 /* how_long */).clone()])) {
        return Ok(v_total.clone());
    }
    return Ok(v_reply.clone());
}) };
    return Ok(v_answer.clone());
}
static SIG__recipe_only_when_asked_for_this: rt::Sig = rt::Sig { name: "_recipe_only_when_asked_for_this", params: &["reply", "names", "no_yeast_ok"], positional: 3, vararg: false, kwarg: false };

/// True when the recipe row may answer: the line asks for the method of a dish, not the pot.
pub fn _a_made_pot_is_not_its_recipe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = { let o2153 = rt::get(&v_understood, rt::k(K + 39 /* norm_text */))?; if rt::truthy(&o2153) { o2153 } else { { let o2152 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o2152) { o2152 } else { rt::k(K + 1 /*  */).clone() } } } };
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_POT_ALREADY_MADE), "search", &[rt::str(&v_text)], &[])?)));
}
static SIG__a_made_pot_is_not_its_recipe: rt::Sig = rt::Sig { name: "_a_made_pot_is_not_its_recipe", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v__only = a[1].clone();
    return Ok(self::_names_nothing_but_the_dish(&[v_line.clone(), v__only.clone()])?);
}
static SIG__alone: rt::Sig = rt::Sig { name: "_alone", params: &["line", "_only"], positional: 2, vararg: false, kwarg: false };

/// The dish a line names from the recipe table, or None when it names no dish.
///
/// The whole line is read, not only the words above MIN_SCORE, because a dish is a subject: the
/// alias has to arrive whole ("spag bol" is one dish, not the word "bol"), and a single-word
/// alias counts when the line says it and the kitchen holds a recipe for it.
pub fn names_a_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_folded = V::Undef;
    let mut v_aliases = V::Undef;
    let mut v__keys = V::Undef;
    let mut v__body = V::Undef;
    let mut v__avoid = V::Undef;
    let mut v_alias = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_hit = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_words = rt::get(&v_understood, rt::k(K + 11 /* words */))?;
    if !rt::isa(&v_words, &[B::list, B::tuple]) {
        v_words = rt::split(&rt::str(&{ let o2154 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o2154) { o2154 } else { rt::k(K + 1 /*  */).clone() } }))?;
    }
    v_folded = V::list({ let mut l2155: Vec<V> = Vec::new();
    for x2156 in rt::iter(&v_words)? {
    let v_word = x2156;
    if !rt::truthy(&rt::strip(&rt::str(&v_word))?) { continue; }
    l2155.push(self::_fold(&[v_word.clone()])?);
    }
l2155 });
    'l2158: for x2157 in rt::iter(&rt::g(n::G_RECIPES))? {
        let w2159 = x2157;
        let u2159 = rt::unpack(&w2159, 4)?;
        v_aliases = u2159[0].clone();
        v__keys = u2159[1].clone();
        v__body = u2159[2].clone();
        v__avoid = u2159[3].clone();
        'l2161: for x2160 in rt::iter(&v_aliases)? {
            v_alias = x2160;
            v_parts = V::list({ let mut l2162: Vec<V> = Vec::new();
            for x2163 in rt::iter(&rt::split(&v_alias)?)? {
            let v_part = x2163;
            l2162.push(self::_fold(&[v_part.clone()])?);
            }
l2162 });
            if (!rt::truthy(&v_parts) || rt::contains(&rt::g(n::G__PANTRY_FOODS), &rt::method(rt::k(K + 10 /*   */), "join", &[v_parts.clone()], &[])?)?) {
                continue 'l2161;
            }
            if rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) {
                v_hit = V::Bool(rt::contains(&v_folded, &rt::index(&v_parts, &V::Int(0))?)?);
            } else {
                v_hit = V::Bool({ let mut r2164 = false;
                'g2164: for x2165 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_folded)?), &V::int(rt::len(&v_parts)?))?, &V::Int(1))?], &[])?)? {
                let v_at = x2165;
                if rt::eq(&rt::slice(&v_folded, &v_at, &rt::add(&v_at, &V::int(rt::len(&v_parts)?))?, &V::None)?, &v_parts) { r2164 = true; break 'g2164; }
                }
r2164 });
            }
            if rt::truthy(&v_hit) {
                return Ok(v_alias.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_names_a_dish: rt::Sig = rt::Sig { name: "names_a_dish", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether a bare ask for ideas or suggestions names a subject of its own.
pub fn _ideas_are_for_something_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_named = V::Undef;
    v_named = rt::method(&rt::g(n::G_POINT_BACK_OBJECT), "search", &[v_said.clone()], &[])?;
    if rt::is_none(&v_named) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?], &[])?], &[])?, &rt::g(n::G_THE_FOOD_OR_THE_MEAL))?));
}
static SIG__ideas_are_for_something_else: rt::Sig = rt::Sig { name: "_ideas_are_for_something_else", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The last few replies the bot gave, newest last, so a follow-up is not a repeat.
pub fn recent_replies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_count = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 19).clone());
    }
    v_said = V::list({ let mut l2166: Vec<V> = Vec::new();
    for x2167 in rt::iter(&rt::slice(&v_turns, &rt::neg(&v_count)?, &V::None, &V::None)?)? {
    let v_turn = x2167;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l2166.push(rt::str(&{ let o2168 = rt::get(&v_turn, rt::k(K + 38 /* bot */))?; if rt::truthy(&o2168) { o2168 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l2166 });
    return Ok(rt::b(B::tuple, &[rt::slice(&v_said, &rt::neg(&v_count)?, &V::None, &V::None)?], &[])?);
}
static SIG_recent_replies: rt::Sig = rt::Sig { name: "recent_replies", params: &["memory", "count"], positional: 2, vararg: false, kwarg: false };

pub fn _words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::b(B::re_findall, &[rt::k(K + 766 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o2169 = v_text.clone(); if rt::truthy(&o2169) { o2169 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?);
}
static SIG__words_of: rt::Sig = rt::Sig { name: "_words_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words of the nearest earlier turn that named food, or none.
pub fn _food_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 0 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    'l2171: for x2170 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x2170;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l2171;
        }
        v_said = rt::str(&{ let o2172 = rt::get(&v_turn, rt::k(K + 2 /* user */))?; if rt::truthy(&o2172) { o2172 } else { rt::k(K + 1 /*  */).clone() } });
        if { let mut r2173 = false;
        'g2173: for x2174 in rt::iter(&rt::g(n::G_POINT_BACK_STOP))? {
        let v_phrase = x2174;
        if rt::contains(&rt::lower(&v_said)?, &v_phrase)? { r2173 = true; break 'g2173; }
        }
r2173 } {
            return Ok(V::list(vec![]));
        }
        v_words = self::_words_of(&[v_said.clone()])?;
        if rt::truthy(&self::ingredients(&[{ let mut d2175 = rt::Dict::default();
rt::dict_put(&mut d2175, rt::k(K + 11 /* words */).clone(), v_words.clone())?;
V::dict(d2175) }])?) {
            return Ok(v_words.clone());
        }
    }
    return Ok(V::list(vec![]));
}
static SIG__food_before: rt::Sig = rt::Sig { name: "_food_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The reading a line that points back at earlier food means, or None.
///
/// "what can i make with them" names no food of its own, and a reply built from the words of
/// that line alone has none to work with, so it falls back to a list of quick dinners. The food
/// is the one the last turn or two named, so the line is read as if it had been said again:
/// the earlier food in front of these words. None when the line names its own food, points at
/// nothing in the kitchen, or points back at something that is off or unsafe.
pub fn pointed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_reading = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    if rt::truthy(&self::ingredients(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_clean = rt::lower(&rt::str(&{ let o2176 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o2176) { o2176 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !{ let mut r2177 = false;
    'g2177: for x2178 in rt::iter(&rt::g(n::G_POINT_BACK))? {
    let v_phrase = x2178;
    if rt::contains(&v_clean, &v_phrase)? { r2177 = true; break 'g2177; }
    }
r2177 } {
        return Ok(V::None);
    }
    if (!{ let mut r2179 = false;
    'g2179: for x2180 in rt::iter(&rt::g(n::G_POINT_BACK))? {
    let v_phrase = x2180;
    if !!rt::contains(&rt::g(n::G_POINT_BACK_BARE), &v_phrase)? { continue; }
    if rt::contains(&v_clean, &v_phrase)? { r2179 = true; break 'g2179; }
    }
r2179 } && rt::truthy(&self::_ideas_are_for_something_else(&[v_clean.clone()])?)) {
        return Ok(V::None);
    }
    if { let mut r2181 = false;
    'g2181: for x2182 in rt::iter(&rt::g(n::G_PAIRING_WORDS))? {
    let v_phrase = x2182;
    if rt::contains(&v_clean, &v_phrase)? { r2181 = true; break 'g2181; }
    }
r2181 } {
        return Ok(V::None);
    }
    v_earlier = self::_food_before(&[v_memory.clone()])?;
    if !rt::truthy(&v_earlier) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w2184 = rt::add(&v_earlier, &self::_words_of(&[rt::method(rt::k(K + 10 /*   */), "join", &[{ let o2183 = rt::get(&v_understood, rt::k(K + 11 /* words */))?; if rt::truthy(&o2183) { o2183 } else { rt::k(K + 19).clone() } }], &[])?])?)?;
    rt::set_index(&v_reading, rt::k(K + 11 /* words */), w2184)?;
    let w2185 = rt::add(&rt::add(&rt::method(rt::k(K + 10 /*   */), "join", &[v_earlier.clone()], &[])?, rt::k(K + 10 /*   */))?, &v_clean)?;
    rt::set_index(&v_reading, rt::k(K + 6 /* clean */), w2185)?;
    if { let mut r2186 = false;
    'g2186: for x2187 in rt::iter(&rt::g(n::G_SECOND_IDEA))? {
    let v_phrase = x2187;
    if rt::contains(&v_clean, &v_phrase)? { r2186 = true; break 'g2186; }
    }
r2186 } {
        let w2188 = V::Bool(true);
        rt::set_index(&v_reading, rt::k(K + 1002 /* new_dish_only */), w2188)?;
    }
    return Ok(v_reading.clone());
}
static SIG_pointed: rt::Sig = rt::Sig { name: "pointed", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// Halving or doubling, whichever the line asked for.
pub fn _scaling_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o2192 = rt::get(&{ let o2194 = v_reading.clone(); if rt::truthy(&o2194) { o2194 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o2192) { o2192 } else { { let o2189 = rt::get(&{ let o2191 = v_reading.clone(); if rt::truthy(&o2191) { o2191 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 901 /* norm */))?; if rt::truthy(&o2189) { o2189 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 190 /* [a-z']+ */).clone(), v_line.clone()], &[])?], &[])?;
    if { let mut r2195 = false;
    'g2195: for x2196 in rt::iter(&rt::g(n::G_SCALE_UP_WORDS))? {
    let v_word = x2196;
    if (rt::contains(&v_words, &v_word)? || (rt::contains(&v_word, rt::k(K + 10 /*   */))? && rt::contains(&v_line, &v_word)?)) { r2195 = true; break 'g2195; }
    }
r2195 } {
        return Ok(rt::g(n::G_SCALE_UP));
    }
    if (rt::contains(&v_words, rt::k(K + 1003 /* scale */))? && rt::contains(&v_words, rt::k(K + 1004 /* up */))?) {
        return Ok(rt::g(n::G_SCALE_UP));
    }
    return Ok(rt::g(n::G_SCALE_DOWN));
}
static SIG__scaling_reply: rt::Sig = rt::Sig { name: "_scaling_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_line_as_read, rt::import_from(crate::understanding::ID, "line_as_read")?);
    rt::gset(n::G_KEEP_QUALITY_WORDS, rt::import_from(crate::knowledge::dishes::ID, "KEEP_QUALITY_WORDS")?);
    rt::gset(n::G_PLAN_NAMES, rt::import_from(crate::knowledge::dishes::ID, "PLAN_NAMES")?);
    rt::gset(n::G_COOKED_KEEP_ASK, rt::import_from(crate::knowledge::keeping_cooked::ID, "COOKED_KEEP_ASK")?);
    rt::gset(n::G_COOKED_KEEP_AVOID, rt::import_from(crate::knowledge::keeping_cooked::ID, "COOKED_KEEP_AVOID")?);
    rt::gset(n::G_COOKED_KEEPS, rt::import_from(crate::knowledge::keeping_cooked::ID, "COOKED_KEEPS")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_find, rt::import_from(crate::knowledge::lookup::ID, "find")?);
    rt::gset(n::G_kinds_entries, rt::import_from(crate::knowledge::lookup::ID, "kinds_entries")?);
    rt::gset(n::G__says_it_has_gone_off, rt::import_from(crate::knowledge::lookup::ID, "says_it_has_gone_off")?);
    rt::gset(n::G_TOOTH_OR_GUM, rt::import_from(crate::knowledge::lookup::ID, "TOOTH_OR_GUM")?);
    rt::gset(n::G__NOT_MINE, rt::import_from(crate::knowledge::meals::ID, "NOT_MINE_ENTRY")?);
    rt::gset(n::G__says_a_diet, rt::import_from(crate::knowledge::meals::ID, "says_a_diet")?);
    rt::gset(n::G__BAKE_FAULT, rt::import_from(crate::knowledge::bake_faults::ID, "_BAKE_FAULT")?);
    rt::gset(n::G__BAKE_FAULT_FAMILIES, rt::import_from(crate::knowledge::bake_faults::ID, "_BAKE_FAULT_FAMILIES")?);
    rt::gset(n::G__BAKE_THING, rt::import_from(crate::knowledge::bake_faults::ID, "_BAKE_THING")?);
    rt::gset(n::G__bake_always, rt::import_from(crate::knowledge::bake_faults::ID, "_bake_always")?);
    rt::gset(n::G__bake_fault, rt::import_from(crate::knowledge::bake_faults::ID, "_bake_fault")?);
    rt::gset(n::G_a_price_is_judged, rt::import_from(crate::knowledge::prices::ID, "a_price_is_judged")?);
    rt::gset(n::G_BIRD_GRAMS, rt::import_from(crate::knowledge::units::ID, "BIRD_GRAMS")?);
    rt::gset(n::G_people_in_groups, rt::import_from(crate::knowledge::units::ID, "people_in_groups")?);
    rt::gset(n::G_NOT_WANTED, rt::import_from(crate::knowledge::cooking_tables::ID, "NOT_WANTED")?);
    rt::gset(n::G_MEAL_IDEAS, rt::import_from(crate::knowledge::cooking_tables::ID, "MEAL_IDEAS")?);
    rt::gset(n::G_SIDES, rt::import_from(crate::knowledge::cooking_tables::ID, "SIDES")?);
    rt::gset(n::G_SEASONINGS, rt::import_from(crate::knowledge::cooking_tables::ID, "SEASONINGS")?);
    rt::gset(n::G_DIET_VARIANTS, rt::import_from(crate::knowledge::cooking_tables::ID, "DIET_VARIANTS")?);
    rt::gset(n::G_FREEZE_FACTS, rt::import_from(crate::knowledge::cooking_tables::ID, "FREEZE_FACTS")?);
    rt::gset(n::G_FOOD_CALORIES, rt::import_from(crate::knowledge::cooking_tables::ID, "FOOD_CALORIES")?);
    rt::gset(n::G_FOOD_NUTRIENTS, rt::import_from(crate::knowledge::cooking_tables::ID, "FOOD_NUTRIENTS")?);
    rt::gset(n::G_FOOD_CALORIE_MEALS, rt::import_from(crate::knowledge::cooking_tables::ID, "FOOD_CALORIE_MEALS")?);
    rt::gset(n::G_BAKES, rt::import_from(crate::knowledge::cooking_tables::ID, "BAKES")?);
    rt::gset(n::G_KEEPS, rt::import_from(crate::knowledge::cooking_tables::ID, "KEEPS")?);
    rt::gset(n::G_PANTRY, rt::import_from(crate::knowledge::cooking_tables::ID, "PANTRY")?);
    rt::gset(n::G_DISHES, rt::import_from(crate::knowledge::cooking_tables::ID, "DISHES")?);
    rt::gset(n::G_RECIPES, rt::import_from(crate::knowledge::cooking_tables::ID, "RECIPES")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 697).clone());
    rt::gset(n::G_BREAD_TIP, rt::k(K + 1005).clone());
    rt::gset(n::G_BAKED_GOODS, { let mut d2197 = rt::Dict::default();
rt::dict_put(&mut d2197, rt::k(K + 266 /* brownie */).clone(), V::tuple(vec![rt::k(K + 1006 /* Brownies */).clone(), rt::k(K + 1007 /* 4 to 5 days in a sealed tin at room temperature */).clone(), rt::k(K + 1008 /* They freeze for 3 months, cut into squares first. */).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 1009 /* blondie */).clone(), V::tuple(vec![rt::k(K + 1010 /* Blondies */).clone(), rt::k(K + 1011 /* 4 to 5 days in a sealed tin */).clone(), rt::k(K + 1012 /* They freeze for 3 months. */).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 264 /* cookie */).clone(), V::tuple(vec![rt::k(K + 1013 /* Cookies */).clone(), rt::k(K + 1014 /* a week in an airtight tin */).clone(), rt::k(K + 1015).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 262 /* biscuit */).clone(), V::tuple(vec![rt::k(K + 1016 /* Biscuits */).clone(), rt::k(K + 1017 /* a week or two in a tin */).clone(), rt::k(K + 1018 /* A baked tin freezes for 3 months. */).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 268 /* muffin */).clone(), V::tuple(vec![rt::k(K + 1019 /* Muffins */).clone(), rt::k(K + 1020 /* 2 to 3 days in a tin, best the day they are baked */).clone(), rt::k(K + 1021 /* They freeze for 2 months. */).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 1022 /* flapjack */).clone(), V::tuple(vec![rt::k(K + 1023 /* Flapjacks */).clone(), rt::k(K + 1024 /* a week in a tin */).clone(), rt::k(K + 1012 /* They freeze for 3 months. */).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 1025 /* oat bar */).clone(), V::tuple(vec![rt::k(K + 1026 /* Oat bars */).clone(), rt::k(K + 1024 /* a week in a tin */).clone(), rt::k(K + 1012 /* They freeze for 3 months. */).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 1027 /* oat cracker */).clone(), V::tuple(vec![rt::k(K + 1028 /* Oat crackers */).clone(), rt::k(K + 1017 /* a week or two in a tin */).clone(), rt::k(K + 1018 /* A baked tin freezes for 3 months. */).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 964 /* cupcake */).clone(), V::tuple(vec![rt::k(K + 1029 /* Cupcakes */).clone(), rt::k(K + 1030 /* 2 to 3 days in a tin, unfrosted */).clone(), rt::k(K + 1031 /* They freeze for 2 months, unfrosted. */).clone(), rt::g_checked(n::G_BREAD_TIP, "BREAD_TIP")?]))?;
rt::dict_put(&mut d2197, rt::k(K + 1032 /* doughnut */).clone(), rt::k(K + 1033).clone())?;
V::dict(d2197) });
    rt::gset(n::G_BAKED_GOODS_WORDS, rt::k(K + 1034).clone());
    rt::gset(n::G_CONTAINER_FOODS, rt::k(K + 1035).clone());
    rt::gset(n::G_CONTAINER_MONTHS, rt::k(K + 1036).clone());
    rt::gset(n::G__container_keep, rt::def(&SIG__container_keep, vec![], self::_container_keep));
    rt::gset(n::G__stuck_jar, rt::def(&SIG__stuck_jar, vec![], self::_stuck_jar));
    rt::gset(n::G__baked_keep, rt::def(&SIG__baked_keep, vec![], self::_baked_keep));
    rt::gset(n::G_KEEP_ASK, rt::k(K + 1037).clone());
    rt::gset(n::G_OPEN_ASK, rt::k(K + 1038).clone());
    rt::gset(n::G__FOOD, rt::k(K + 1039).clone());
    rt::gset(n::G__A_FAULT_SAID, rt::k(K + 1040).clone());
    rt::gset(n::G__A_TASTE, V::tuple({ let mut l2198: Vec<V> = Vec::new();
    for x2199 in rt::iter(&rt::g_checked(n::G__FOOD, "_FOOD")?)? {
    let v_word = x2199;
    if !!rt::contains(&rt::g_checked(n::G__A_FAULT_SAID, "_A_FAULT_SAID")?, &v_word)? { continue; }
    l2198.push(v_word.clone());
    }
l2198 }));
    rt::gset(n::G__corn, rt::def(&SIG__corn, vec![], self::_corn));
    rt::gset(n::G_BASICS, V::tuple({ let mut i2200: Vec<V> = Vec::new();
i2200.push(rt::k(K + 1041).clone());
i2200.push(rt::k(K + 1042).clone());
i2200.push(rt::k(K + 1043).clone());
i2200.push(rt::k(K + 1044).clone());
i2200.push(rt::k(K + 1045).clone());
i2200.push(rt::k(K + 1046).clone());
i2200.push(rt::k(K + 1047).clone());
i2200.push(rt::k(K + 1048).clone());
i2200.push(rt::k(K + 1049).clone());
i2200.push(rt::k(K + 1050).clone());
i2200.push(rt::k(K + 1051).clone());
i2200.push(rt::k(K + 1052).clone());
i2200.push(rt::k(K + 1053).clone());
i2200.push(rt::k(K + 1054).clone());
i2200.push(rt::k(K + 1055).clone());
i2200.push(rt::k(K + 1056).clone());
i2200.push(rt::k(K + 1057).clone());
i2200.push(rt::k(K + 1058).clone());
i2200.push(rt::k(K + 1059).clone());
i2200.push(rt::k(K + 1060).clone());
i2200.push(rt::k(K + 1061).clone());
i2200.push(rt::k(K + 1062).clone());
i2200.push(rt::k(K + 1063).clone());
i2200.push(V::tuple(vec![rt::k(K + 1064).clone(), rt::g(n::G__corn)]));
i2200.push(rt::k(K + 1065).clone());
i2200.push(rt::k(K + 1066).clone());
i2200.push(rt::k(K + 1067).clone());
i2200.push(rt::k(K + 1068).clone());
i2200.push(rt::k(K + 1069).clone());
i2200.push(rt::k(K + 1070).clone());
i2200.push(rt::k(K + 1071).clone());
i2200.push(rt::k(K + 1072).clone());
i2200.push(rt::k(K + 1073).clone());
i2200.push(rt::k(K + 1074).clone());
i2200.push(rt::k(K + 1075).clone());
i2200.push(rt::k(K + 1076).clone());
i2200.push(rt::k(K + 1077).clone());
i2200.push(rt::k(K + 1078).clone());
i2200.push(rt::k(K + 1079).clone());
i2200.push(rt::k(K + 1080).clone());
i2200.push(rt::k(K + 1081).clone()); i2200 }));
    rt::gset(n::G__STAPLE_NAMES, V::tuple({ let mut l2201: Vec<V> = Vec::new();
    for x2202 in rt::iter(&rt::g_checked(n::G_BASICS, "BASICS")?)? {
    let u2203 = rt::unpack(&x2202, 2)?;
    let v__names = u2203[0].clone();
    let v__reply = u2203[1].clone();
    for x2204 in rt::iter(&v__names)? {
    let v_name = x2204;
    l2201.push(v_name.clone());
    }
    }
l2201 }));
    rt::gset(n::G__learn_to_cook, rt::def(&SIG__learn_to_cook, vec![], self::_learn_to_cook));
    rt::gset(n::G_NOT_A_METHOD, rt::k(K + 1082).clone());
    rt::gset(n::G_KNOWS_READY, rt::k(K + 1083).clone());
    rt::gset(n::G_DISH_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1084))?], &[])?);
    rt::gset(n::G_DISH_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1085))?], &[])?);
    rt::gset(n::G_STAPLE_ASK, rt::k(K + 1086).clone());
    rt::gset(n::G__BODY_TOO_THICK, rt::k(K + 1087).clone());
    rt::gset(n::G__BODY_TOO_THIN, rt::k(K + 1088).clone());
    rt::gset(n::G__TOO_THICK_SAID, rt::k(K + 1089).clone());
    rt::gset(n::G__REST_BODY, rt::k(K + 1090).clone());
    rt::gset(n::G__REST_CUT, rt::k(K + 1091).clone());
    rt::gset(n::G__REST_CUT_PHRASE, rt::k(K + 1092).clone());
    rt::gset(n::G__resting_a_body_part, rt::def(&SIG__resting_a_body_part, vec![], self::_resting_a_body_part));
    rt::gset(n::G__rest_the_meat, rt::def(&SIG__rest_the_meat, vec![], self::_rest_the_meat));
    rt::gset(n::G__body, rt::def(&SIG__body, vec![], self::_body));
    rt::gset(n::G_CHILD_WORDS, rt::k(K + 1093).clone());
    rt::gset(n::G__about_a_child, rt::def(&SIG__about_a_child, vec![], self::_about_a_child));
    rt::gset(n::G_KIDS_VEG, rt::k(K + 1094).clone());
    rt::gset(n::G_ADULT_VEG, rt::k(K + 1095).clone());
    rt::gset(n::G__more_veg, rt::def(&SIG__more_veg, vec![], self::_more_veg));
    rt::gset(n::G__the_veg_card_was_just_said, rt::def(&SIG__the_veg_card_was_just_said, vec![], self::_the_veg_card_was_just_said));
    rt::gset(n::G__kids_veg, rt::def(&SIG__kids_veg, vec![], self::_kids_veg));
    rt::gset(n::G__harvest_crops, rt::def(&SIG__harvest_crops, vec![], self::_harvest_crops));
    rt::gset(n::G__done_words, rt::def(&SIG__done_words, vec![], self::_done_words));
    rt::gset(n::G__A_HEAT_OR_TIME, rt::pattern(rt::k(K + 1096), &V::Int(0))?);
    rt::gset(n::G__A_HOW_MUCH, rt::pattern(rt::k(K + 1097 /* \\bhow (much|many)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_SIDE_SAID, rt::pattern(rt::k(K + 1098 /* \\bsides?\\b */), &V::Int(0))?);
    rt::gset(n::G__not_a_portion_ask, rt::def(&SIG__not_a_portion_ask, vec![], self::_not_a_portion_ask));
    rt::gset(n::G__staple, rt::def(&SIG__staple, vec![], self::_staple));
    rt::gset(n::G__AN_APPLIANCE, rt::k(K + 1099).clone());
    rt::gset(n::G__an_appliance_has_the_line, rt::def(&SIG__an_appliance_has_the_line, vec![], self::_an_appliance_has_the_line));
    rt::gset(n::G__a_guard_said, rt::def(&SIG__a_guard_said, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_a_guard_said));
    rt::gset(n::G__pancakes, rt::def(&SIG__pancakes, vec![], self::_pancakes));
    rt::gset(n::G__pancake_batch, rt::def(&SIG__pancake_batch, vec![], self::_pancake_batch));
    rt::gset(n::G__sweet_potato, rt::def(&SIG__sweet_potato, vec![], self::_sweet_potato));
    rt::gset(n::G_PET_LINE_WORDS, rt::k(K + 1100).clone());
    rt::gset(n::G__thighs, rt::def(&SIG__thighs, vec![], self::_thighs));
    rt::gset(n::G__weight_words, rt::def(&SIG__weight_words, vec![], self::_weight_words));
    rt::gset(n::G__legs, rt::def(&SIG__legs, vec![], self::_legs));
    rt::gset(n::G__legs_method, rt::def(&SIG__legs_method, vec![], self::_legs_method));
    rt::gset(n::G_TENDER_ADJECTIVE_BEFORE, rt::b(B::frozenset, &[rt::k(K + 1101).clone()], &[])?);
    rt::gset(n::G__tenders_are_a_piece, rt::def(&SIG__tenders_are_a_piece, vec![], self::_tenders_are_a_piece));
    rt::gset(n::G__tenders_method, rt::def(&SIG__tenders_method, vec![], self::_tenders_method));
    rt::gset(n::G__bird_weight, rt::def(&SIG__bird_weight, vec![], self::_bird_weight));
    rt::gset(n::G__hours_words, rt::def(&SIG__hours_words, vec![], self::_hours_words));
    rt::gset(n::G__in_words, rt::def(&SIG__in_words, vec![], self::_in_words));
    rt::gset(n::G__chicken_time, rt::def(&SIG__chicken_time, vec![], self::_chicken_time));
    rt::gset(n::G_SEASONING_ASKS, rt::pattern(rt::k(K + 1102), &V::Int(0))?);
    rt::gset(n::G__A_RUB, rt::k(K + 1103).clone());
    rt::gset(n::G__a_seasoning, rt::def(&SIG__a_seasoning, vec![], self::_a_seasoning));
    rt::gset(n::G_SIDE_ASKS, rt::pattern(rt::k(K + 1104), &V::Int(0))?);
    rt::gset(n::G__ONES, rt::k(K + 1105).clone());
    rt::gset(n::G__TEENS, rt::k(K + 1106).clone());
    rt::gset(n::G__TENS, rt::k(K + 1107).clone());
    rt::gset(n::G__spelled_counts, rt::def(&SIG__spelled_counts, vec![], self::_spelled_counts));
    rt::gset(n::G__CROWD_NUMBERS, self::_spelled_counts(&[])?);
    rt::gset(n::G__CROWD_SPELLED, rt::method(rt::k(K + 827 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G__CROWD_NUMBERS, "_CROWD_NUMBERS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__CROWD_FOR, rt::pattern(&rt::add(&rt::add(rt::k(K + 1108 /* \\bfor\\s+( */), &rt::g_checked(n::G__CROWD_SPELLED, "_CROWD_SPELLED")?)?, rt::k(K + 774 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__CROWD_WITHIN, rt::pattern(&rt::add(&rt::add(rt::k(K + 1109 /* \\b( */), &rt::g_checked(n::G__CROWD_SPELLED, "_CROWD_SPELLED")?)?, rt::k(K + 1110 /* )\\s+(?:people|of us|adults|guests|coming)\\b */))?, &V::Int(0))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__CROWD_PHRASES, rt::k(K + 1111).clone());
    rt::gset(n::G__OCCASIONS, rt::k(K + 1112).clone());
    rt::gset(n::G__NOT_A_TABLE, rt::k(K + 1113).clone());
    rt::gset(n::G__people_after, rt::def(&SIG__people_after, vec![], self::_people_after));
    rt::gset(n::G__crowd, rt::def(&SIG__crowd, vec![], self::_crowd));
    rt::gset(n::G__TABLE_PHRASES, rt::k(K + 1114).clone());
    rt::gset(n::G__NAMED_TABLE, rt::pattern(rt::k(K + 1115), &V::Int(2))?);
    rt::gset(n::G__named_table, rt::def(&SIG__named_table, vec![], self::_named_table));
    rt::gset(n::G__table_text, rt::def(&SIG__table_text, vec![], self::_table_text));
    rt::gset(n::G__CROWD_VERBS, rt::k(K + 1116).clone());
    rt::gset(n::G__CROWD_FOOD, rt::k(K + 1117).clone());
    rt::gset(n::G__CROWD_QUANTITY, rt::k(K + 1118).clone());
    rt::gset(n::G__CROWD_NOT_A_MEAL, rt::k(K + 1119).clone());
    rt::gset(n::G__crowd_ask, rt::def(&SIG__crowd_ask, vec![], self::_crowd_ask));
    rt::gset(n::G__CROWD_WORDS, { let mut d2205 = rt::Dict::default();
    for x2206 in rt::iter(&rt::method(&rt::g_checked(n::G__CROWD_NUMBERS, "_CROWD_NUMBERS")?, "items", &[], &[])?)? {
    let u2207 = rt::unpack(&x2206, 2)?;
    let v_k = u2207[0].clone();
    let v_v = u2207[1].clone();
    let (a2205, b2205) = (v_v.clone(), v_k.clone());
    rt::dict_put(&mut d2205, a2205, b2205)?;
    }
V::dict(d2205) });
    rt::gset(n::G__trays, rt::def(&SIG__trays, vec![], self::_trays));
    rt::gset(n::G__crowd_meal, rt::def(&SIG__crowd_meal, vec![V::Undef, V::Undef, V::Int(0)], self::_crowd_meal));
    rt::gset(n::G__occasion, rt::def(&SIG__occasion, vec![], self::_occasion));
    rt::gset(n::G__crowd_or_any, rt::def(&SIG__crowd_or_any, vec![], self::_crowd_or_any));
    rt::gset(n::G_A_TIME_OR_HEAT_ASK, rt::pattern(rt::k(K + 1120), &V::Int(0))?);
    rt::gset(n::G__sides, rt::def(&SIG__sides, vec![], self::_sides));
    rt::gset(n::G_plan_side, rt::def(&SIG_plan_side, vec![], self::plan_side));
    rt::gset(n::G_side_for, rt::def(&SIG_side_for, vec![], self::side_for));
    rt::gset(n::G__table_side, rt::def(&SIG__table_side, vec![], self::_table_side));
    rt::gset(n::G__plan_side, rt::def(&SIG__plan_side, vec![], self::_plan_side));
    rt::gset(n::G_ANY_MEAL, rt::k(K + 1121).clone());
    rt::gset(n::G_DIABETIC_PLATE, rt::k(K + 1122).clone());
    rt::gset(n::G_DIABETES_WORDS, rt::k(K + 1123).clone());
    rt::gset(n::G__says_diabetes, rt::def(&SIG__says_diabetes, vec![], self::_says_diabetes));
    rt::gset(n::G_PLAN_WEEK, rt::k(K + 1124).clone());
    rt::gset(n::G_PLAN_CHEAP, rt::k(K + 1125).clone());
    rt::gset(n::G_PLAN_BATCH, rt::k(K + 1126).clone());
    rt::gset(n::G_MONTHS_SAID, rt::pattern(rt::k(K + 1127), &V::Int(0))?);
    rt::gset(n::G_GOING_SAID, rt::pattern(rt::k(K + 1128), &V::Int(0))?);
    rt::gset(n::G_EATING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1129))?], &[])?);
    rt::gset(n::G_PLAN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1130))?], &[])?);
    rt::gset(n::G_CHEAP_PLAN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1131 /* cheap cheapest skint budget broke money afford tight */))?], &[])?);
    rt::gset(n::G_TONIGHT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1132 /* tonight tonite tnite today now */))?], &[])?);
    rt::gset(n::G_TIME_PHRASES, rt::k(K + 1133).clone());
    rt::gset(n::G_TIME_WORDS, rt::k(K + 1134).clone());
    rt::gset(n::G_TIME_TWENTY, rt::k(K + 1135).clone());
    rt::gset(n::G_TIME_SOON, rt::k(K + 1136).clone());
    rt::gset(n::G_TIME_MIDDLING, rt::k(K + 1137).clone());
    rt::gset(n::G__minutes_named, rt::def(&SIG__minutes_named, vec![], self::_minutes_named));
    rt::gset(n::G__time_budget, rt::def(&SIG__time_budget, vec![V::Undef, V::Undef, V::None], self::_time_budget));
    rt::gset(n::G_CHEAP_DISHES, rt::k(K + 1138).clone());
    rt::gset(n::G_CHEAP_TAIL, rt::k(K + 1139).clone());
    rt::gset(n::G_CHEAP_TAIL_MEATFREE, rt::k(K + 1140).clone());
    rt::gset(n::G__cheap_dinners, rt::def(&SIG__cheap_dinners, vec![rt::b(B::frozenset, &[], &[])?], self::_cheap_dinners));
    rt::gset(n::G_PROTEIN_SOURCES, rt::k(K + 1141).clone());
    rt::gset(n::G_PROTEIN_COMPLETE, rt::k(K + 1142).clone());
    rt::gset(n::G__protein, rt::def(&SIG__protein, vec![], self::_protein));
    rt::gset(n::G_BAKED_APPLES, rt::k(K + 1143).clone());
    rt::gset(n::G_BAKED_FRUIT, rt::k(K + 1144).clone());
    rt::gset(n::G_STEWED_FRUIT, rt::k(K + 1145).clone());
    rt::gset(n::G_MICROWAVED_FRUIT, rt::k(K + 1146).clone());
    rt::gset(n::G__SOFT_FRUIT, rt::pattern(rt::k(K + 1147), &V::Int(0))?);
    rt::gset(n::G__SOFT_FRUIT_WANTS_THE_OVEN, rt::pattern(rt::k(K + 1148), &V::Int(0))?);
    rt::gset(n::G__a_soft_fruit_is_still_a_cooking_question, rt::def(&SIG__a_soft_fruit_is_still_a_cooking_question, vec![], self::_a_soft_fruit_is_still_a_cooking_question));
    rt::gset(n::G__the_baked_fruit, rt::def(&SIG__the_baked_fruit, vec![], self::_the_baked_fruit));
    rt::gset(n::G__bake_fruit, rt::def(&SIG__bake_fruit, vec![], self::_bake_fruit));
    rt::gset(n::G_JACKET_BAKE, rt::k(K + 1149).clone());
    rt::gset(n::G_JACKET_FILL, rt::k(K + 1150).clone());
    rt::gset(n::G__jacket, rt::def(&SIG__jacket, vec![], self::_jacket));
    rt::gset(n::G_JAM_RECIPE, rt::k(K + 1151).clone());
    rt::gset(n::G_CHUTNEY_RECIPE, rt::k(K + 1152).clone());
    rt::gset(n::G__jam_make, rt::def(&SIG__jam_make, vec![], self::_jam_make));
    rt::gset(n::G_POACH_FISH, rt::k(K + 1153).clone());
    rt::gset(n::G__poach_fish, rt::def(&SIG__poach_fish, vec![], self::_poach_fish));
    rt::gset(n::G_MUSHROOM_WASH, rt::k(K + 1154).clone());
    rt::gset(n::G_MUSHROOM_PEEL, rt::k(K + 1155).clone());
    rt::gset(n::G__mushroom_wash, rt::def(&SIG__mushroom_wash, vec![], self::_mushroom_wash));
    rt::gset(n::G__meal_plan, rt::def(&SIG__meal_plan, vec![], self::_meal_plan));
    rt::gset(n::G__same, rt::def(&SIG__same, vec![], self::_same));
    rt::gset(n::G__BAKED_GOODS, rt::k(K + 1156).clone());
    rt::gset(n::G__NO_SPREAD_RISE, V::tuple({ let mut l2208: Vec<V> = Vec::new();
    for x2209 in rt::iter(&rt::g_checked(n::G__BAKED_GOODS, "_BAKED_GOODS")?)? {
    let v_name = x2209;
    if !!rt::contains(rt::k(K + 1157), &v_name)? { continue; }
    l2208.push(v_name.clone());
    }
l2208 }));
    rt::gset(n::G__CAKE_NAMES, rt::k(K + 1158).clone());
    rt::gset(n::G__NO_CAKE_RISE, V::tuple({ let mut l2210: Vec<V> = Vec::new();
    for x2211 in rt::iter(&rt::g_checked(n::G__NO_SPREAD_RISE, "_NO_SPREAD_RISE")?)? {
    let v_name = x2211;
    if !!rt::contains(&rt::g_checked(n::G__CAKE_NAMES, "_CAKE_NAMES")?, &v_name)? { continue; }
    l2210.push(v_name.clone());
    }
l2210 }));
    rt::gset(n::G__NO_LOAF_RISE, V::tuple({ let mut l2212: Vec<V> = Vec::new();
    for x2213 in rt::iter(&rt::g_checked(n::G__NO_SPREAD_RISE, "_NO_SPREAD_RISE")?)? {
    let v_name = x2213;
    if !!rt::contains(rt::k(K + 1159), &v_name)? { continue; }
    l2212.push(v_name.clone());
    }
l2212 }));
    rt::gset(n::G__BAKE_KEEPING, rt::k(K + 1160).clone());
    rt::gset(n::G__BAKED, rt::add(&rt::g_checked(n::G__BAKED_GOODS, "_BAKED_GOODS")?, rt::k(K + 1161))?);
    rt::gset(n::G__BAKE_NAMES, rt::k(K + 1162).clone());
    rt::gset(n::G__the_bake_named, rt::def(&SIG__the_bake_named, vec![], self::_the_bake_named));
    rt::gset(n::G__BAKE_DISH, rt::k(K + 1163).clone());
    rt::gset(n::G__RICE_DISH, rt::k(K + 1164).clone());
    rt::gset(n::G__DIP_DISH, rt::k(K + 1165).clone());
    rt::gset(n::G__SAUCE_DISH, rt::k(K + 1166).clone());
    rt::gset(n::G__asks_why, rt::def(&SIG__asks_why, vec![], self::_asks_why));
    rt::gset(n::G__dry, rt::def(&SIG__dry, vec![], self::_dry));
    rt::gset(n::G__bread, rt::def(&SIG__bread, vec![], self::_bread));
    rt::gset(n::G_COMING_APART, rt::k(K + 1167).clone());
    rt::gset(n::G__FISH_NAMES, rt::k(K + 1168).clone());
    rt::gset(n::G__COMING_APART_ON_PURPOSE, rt::k(K + 1169).clone());
    rt::gset(n::G__MUSHY_OWN_ROW, rt::k(K + 1170).clone());
    rt::gset(n::G__falls_apart, rt::def(&SIG__falls_apart, vec![], self::_falls_apart));
    rt::gset(n::G__DOUGH_WET, rt::k(K + 1171).clone());
    rt::gset(n::G__DOUGH_DRY, rt::k(K + 1172).clone());
    rt::gset(n::G__DOUGH_NOT, rt::k(K + 1173).clone());
    rt::gset(n::G__dough, rt::def(&SIG__dough, vec![], self::_dough));
    rt::gset(n::G__MASH_DISH, rt::k(K + 1174).clone());
    rt::gset(n::G__CHICKPEA_WET, rt::k(K + 1175).clone());
    rt::gset(n::G__GREEN_DIP_WET, rt::k(K + 1176).clone());
    rt::gset(n::G__OLIVE_DIP_WET, rt::k(K + 1177).clone());
    rt::gset(n::G__DIP_DISH_WET, rt::k(K + 1178).clone());
    rt::gset(n::G__AVOCADO_WET, rt::k(K + 1179).clone());
    rt::gset(n::G__PASTRY_WET, rt::k(K + 1180).clone());
    rt::gset(n::G__PASTRY_DOUGH_WET, rt::k(K + 1181).clone());
    rt::gset(n::G__DUMPLING_WET, rt::k(K + 1182).clone());
    rt::gset(n::G__RICE_WET, rt::k(K + 1183).clone());
    rt::gset(n::G__RISOTTO_WET, rt::k(K + 1184).clone());
    rt::gset(n::G__COUSCOUS_WET, rt::k(K + 1185).clone());
    rt::gset(n::G__WET_FOOD, rt::k(K + 1186).clone());
    rt::gset(n::G__BAKE_WET, rt::k(K + 1187).clone());
    rt::gset(n::G__FRY_MIX_WET, rt::k(K + 1188).clone());
    rt::gset(n::G__BREAD_DOUGH_WET, rt::k(K + 1189).clone());
    rt::gset(n::G__BATTER_WET, rt::k(K + 1190).clone());
    rt::gset(n::G__PORRIDGE_WET, rt::k(K + 1191).clone());
    rt::gset(n::G__WET_CUSTARD, rt::k(K + 1192).clone());
    rt::gset(n::G__WET_ICING, rt::k(K + 1193).clone());
    rt::gset(n::G__WET_DRINK, rt::k(K + 1194).clone());
    rt::gset(n::G__WET_YOGHURT, rt::k(K + 1195).clone());
    rt::gset(n::G__WET_DIP_WORDS, rt::k(K + 1196).clone());
    rt::gset(n::G__WET_DAL, rt::k(K + 1197).clone());
    rt::gset(n::G__WET_SLAW, rt::k(K + 1198).clone());
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__PLANT_MILK, rt::k(K + 1199).clone());
    rt::gset(n::G__PLANT_MILK_DISH, rt::k(K + 1200).clone());
    rt::gset(n::G__watery, rt::def(&SIG__watery, vec![], self::_watery));
    rt::gset(n::G__lumpy, rt::def(&SIG__lumpy, vec![], self::_lumpy));
    rt::gset(n::G__FREEZE_AVOID, rt::k(K + 1201).clone());
    rt::gset(n::G__CHEAP_AVOID, rt::k(K + 1202).clone());
    rt::gset(n::G__MEAL_ASK_AVOID, rt::k(K + 1203).clone());
    rt::gset(n::G_WANT_SOMETHING_ELSE, rt::k(K + 1204).clone());
    rt::gset(n::G__CLUMP_WORDS, rt::k(K + 1205).clone());
    rt::gset(n::G__EGG_STORE, rt::k(K + 1206).clone());
    rt::gset(n::G__EGG_STORE_TEXT, rt::k(K + 1207).clone());
    rt::gset(n::G__EGG_TEST_TEXT, rt::k(K + 1208).clone());
    rt::gset(n::G__eggs, rt::def(&SIG__eggs, vec![], self::_eggs));
    rt::gset(n::G__pasta_cook, rt::def(&SIG__pasta_cook, vec![], self::_pasta_cook));
    rt::gset(n::G__popcorn_make, rt::def(&SIG__popcorn_make, vec![], self::_popcorn_make));
    rt::gset(n::G__popcorn_keep, rt::def(&SIG__popcorn_keep, vec![], self::_popcorn_keep));
    rt::gset(n::G__STEWED_FRUIT, rt::k(K + 1209).clone());
    rt::gset(n::G__STEWED_WHY, rt::k(K + 1210).clone());
    rt::gset(n::G__stewed_fruit, rt::def(&SIG__stewed_fruit, vec![], self::_stewed_fruit));
    rt::gset(n::G__tough, rt::def(&SIG__tough, vec![], self::_tough));
    rt::gset(n::G__BAKE, rt::k(K + 1211).clone());
    rt::gset(n::G__salty, rt::def(&SIG__salty, vec![], self::_salty));
    rt::gset(n::G__scramble, rt::def(&SIG__scramble, vec![], self::_scramble));
    rt::gset(n::G__EGG_DISH, rt::k(K + 1212).clone());
    rt::gset(n::G__EGG_FAULT, rt::k(K + 1213).clone());
    rt::gset(n::G__EGG_PAN, rt::k(K + 1214).clone());
    rt::gset(n::G__EGG_FRITTATA, rt::k(K + 1215).clone());
    rt::gset(n::G__EGG_QUICHE, rt::k(K + 1216).clone());
    rt::gset(n::G__EGG_FRIED, rt::k(K + 1217).clone());
    rt::gset(n::G__EGG_SAUCE, rt::k(K + 1218).clone());
    rt::gset(n::G__egg_fault, rt::def(&SIG__egg_fault, vec![], self::_egg_fault));
    rt::gset(n::G__cookies, rt::def(&SIG__cookies, vec![], self::_cookies));
    rt::gset(n::G__chocolate, rt::def(&SIG__chocolate, vec![], self::_chocolate));
    rt::gset(n::G__GRAIN_FOOD, rt::k(K + 1219).clone());
    rt::gset(n::G__GRAIN_WORD, rt::k(K + 1220).clone());
    rt::gset(n::G__grainy, rt::def(&SIG__grainy, vec![], self::_grainy));
    rt::gset(n::G__SUGAR_MAKING, rt::k(K + 1221).clone());
    rt::gset(n::G__SUGAR_TROUBLE, rt::k(K + 1222).clone());
    rt::gset(n::G__sugar_work, rt::def(&SIG__sugar_work, vec![], self::_sugar_work));
    rt::gset(n::G__soup, rt::def(&SIG__soup, vec![], self::_soup));
    rt::gset(n::G__flat, rt::def(&SIG__flat, vec![], self::_flat));
    rt::gset(n::G__FROM_FROZEN, rt::k(K + 1223).clone());
    rt::gset(n::G__FROZEN_TIME, rt::k(K + 1224).clone());
    rt::gset(n::G__FROZEN_WHAT, rt::k(K + 1225).clone());
    rt::gset(n::G__FROZEN_ASK, rt::k(K + 1226).clone());
    rt::gset(n::G__FROZEN_CUTS, rt::k(K + 1227).clone());
    rt::gset(n::G__FROZEN_WHOLE, rt::k(K + 1228).clone());
    rt::gset(n::G__FROZEN_ONE, rt::k(K + 1229).clone());
    rt::gset(n::G__FROZEN_MANY, rt::k(K + 1230).clone());
    rt::gset(n::G__frozen_from_the_bag, rt::def(&SIG__frozen_from_the_bag, vec![], self::_frozen_from_the_bag));
    rt::gset(n::G__FROZEN_CUT_WORDS, rt::add(&rt::b(B::tuple, &[rt::index(&rt::g_checked(n::G__FROZEN_CUTS, "_FROZEN_CUTS")?, &V::Int(0))?], &[])?, &V::tuple({ let mut l2214: Vec<V> = Vec::new();
    for x2215 in rt::iter(&rt::g_checked(n::G__FROZEN_WHOLE, "_FROZEN_WHOLE")?)? {
    let u2216 = rt::unpack(&x2215, 3)?;
    let v_word = u2216[0].clone();
    let v__ = u2216[1].clone();
    let v__ = u2216[2].clone();
    l2214.push(v_word.clone());
    }
l2214 }))?);
    rt::gset(n::G__frozen_cook_reply, rt::def(&SIG__frozen_cook_reply, vec![], self::_frozen_cook_reply));
    rt::gset(n::G__meat_defrost, rt::def(&SIG__meat_defrost, vec![], self::_meat_defrost));
    rt::gset(n::G__turkey, rt::def(&SIG__turkey, vec![], self::_turkey));
    rt::gset(n::G__cut_time, rt::def(&SIG__cut_time, vec![], self::_cut_time));
    rt::gset(n::G__turkey_cut, rt::def(&SIG__turkey_cut, vec![], self::_turkey_cut));
    rt::gset(n::G__hummus, rt::def(&SIG__hummus, vec![], self::_hummus));
    rt::gset(n::G_JOINT_BEEF, rt::k(K + 1231).clone());
    rt::gset(n::G_JOINT_PORK, rt::k(K + 1232).clone());
    rt::gset(n::G_GOING_OFF_ASK, rt::k(K + 1233).clone());
    rt::gset(n::G_KEEPING_VERB, rt::k(K + 1234).clone());
    rt::gset(n::G_IN_THE_OVEN, rt::k(K + 1235).clone());
    rt::gset(n::G__roast_joint, rt::def(&SIG__roast_joint, vec![], self::_roast_joint));
    rt::gset(n::G_KEEPING_SENSE, rt::k(K + 1236).clone());
    rt::gset(n::G__MINCE_GRAIN_DISH, rt::k(K + 1237).clone());
    rt::gset(n::G__MINCE_GRAIN_WORD, rt::k(K + 1238).clone());
    rt::gset(n::G__MINCE_PIE_PHRASE, rt::pattern(rt::k(K + 1239 /* \\bmince ?pies?\\b */), &V::Int(0))?);
    rt::gset(n::G__BOLOGNESE_WORDS, rt::k(K + 1240).clone());
    rt::gset(n::G__mince_grainy, rt::def(&SIG__mince_grainy, vec![], self::_mince_grainy));
    rt::gset(n::G__mince, rt::def(&SIG__mince, vec![], self::_mince));
    rt::gset(n::G_VAGUE, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 1241), false)], &[])?);
    rt::gset(n::G__VAGUE_KEYS, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 1242), true)], &[])?);
    rt::gset(n::G_MEAT, rt::b(B::frozenset, &[rt::split(rt::k(K + 1243))?], &[])?);
    rt::gset(n::G_FISH, rt::b(B::frozenset, &[rt::split(rt::k(K + 1244 /* fish salmon cod tuna */))?], &[])?);
    rt::gset(n::G_DAIRY, rt::b(B::frozenset, &[rt::split(rt::k(K + 1245 /* dairy milk cheese butter cream yoghurt yogurt */))?], &[])?);
    rt::gset(n::G_CHEESES, rt::b(B::frozenset, &[rt::split(rt::k(K + 1246))?], &[])?);
    rt::gset(n::G_EGGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1247 /* egg eggs */))?], &[])?);
    rt::gset(n::G_NUTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1248 /* nut nuts peanut peanuts */))?], &[])?);
    rt::gset(n::G_GLUTEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 1249))?], &[])?);
    rt::gset(n::G_SHELLFISH, rt::b(B::frozenset, &[rt::split(rt::k(K + 1250))?], &[])?);
    rt::gset(n::G_FAMILIES, { let mut d2217 = rt::Dict::default();
rt::dict_put(&mut d2217, rt::k(K + 610 /* meat */).clone(), rt::g_checked(n::G_MEAT, "MEAT")?)?;
rt::dict_put(&mut d2217, rt::k(K + 612 /* fish */).clone(), rt::g_checked(n::G_FISH, "FISH")?)?;
rt::dict_put(&mut d2217, rt::k(K + 1251 /* dairy */).clone(), rt::g_checked(n::G_DAIRY, "DAIRY")?)?;
rt::dict_put(&mut d2217, rt::k(K + 712 /* egg */).clone(), rt::g_checked(n::G_EGGS, "EGGS")?)?;
rt::dict_put(&mut d2217, rt::k(K + 1252 /* nut */).clone(), rt::g_checked(n::G_NUTS, "NUTS")?)?;
rt::dict_put(&mut d2217, rt::k(K + 644 /* gluten */).clone(), rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?;
rt::dict_put(&mut d2217, rt::k(K + 611 /* shellfish */).clone(), rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?)?;
V::dict(d2217) });
    rt::gset(n::G_NO_MEAT_DIET, rt::bit_or(&rt::g_checked(n::G_MEAT, "MEAT")?, &rt::g_checked(n::G_FISH, "FISH")?)?);
    rt::gset(n::G_CONDITION_BANS, { let mut d2218 = rt::Dict::default();
rt::dict_put(&mut d2218, rt::k(K + 1253 /* coeliac */).clone(), rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?;
rt::dict_put(&mut d2218, rt::k(K + 1254 /* celiac */).clone(), rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?;
rt::dict_put(&mut d2218, rt::k(K + 1255 /* gluten intolerant */).clone(), rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?;
rt::dict_put(&mut d2218, rt::k(K + 1256 /* lactose intolerant */).clone(), rt::g_checked(n::G_DAIRY, "DAIRY")?)?;
V::dict(d2218) });
    rt::gset(n::G_NOT_THIS, rt::pattern(rt::k(K + 1257), &V::Int(0))?);
    rt::gset(n::G_FOOD, rt::k(K + 1258).clone());
    rt::gset(n::G_AVOIDED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1259 /* \\b(?:no|without)\\s+(?:(?:any|more|the|any more)\\s+)? */), &rt::g_checked(n::G_FOOD, "FOOD")?)?, rt::k(K + 1260))?, &rt::g_checked(n::G_FOOD, "FOOD")?)?, rt::k(K + 1261 /* \\b|\\b(?:allergic|allergy|intolerant|intolerance)\\s+to\\s+ */))?, &rt::g_checked(n::G_FOOD, "FOOD")?)?, rt::k(K + 1262))?, &rt::g_checked(n::G_FOOD, "FOOD")?)?, rt::k(K + 1263 /* \\b|\\bnot\\s+(?:a fan of|keen on|fussed about)\\s+ */))?, &rt::g_checked(n::G_FOOD, "FOOD")?)?, rt::k(K + 1264))?, &rt::g_checked(n::G_FOOD, "FOOD")?)?, rt::k(K + 1265))?, &rt::g_checked(n::G_FOOD, "FOOD")?)?, rt::k(K + 141 /* \\b */))?, &V::Int(0))?);
    rt::gset(n::G_FREEFROM, rt::pattern(rt::k(K + 1266), &V::Int(0))?);
    rt::gset(n::G_TROUBLE, rt::pattern(rt::k(K + 1267), &V::Int(0))?);
    rt::gset(n::G__said_so_far, rt::def(&SIG__said_so_far, vec![], self::_said_so_far));
    rt::gset(n::G__PEOPLE_AFTER, rt::k(K + 1268).clone());
    rt::gset(n::G__COUNT_WORD_SHAPES, rt::k(K + 1269).clone());
    rt::gset(n::G__COUNT_VALUE, rt::k(K + 1270).clone());
    rt::gset(n::G_MEATLESS_ROAST, rt::k(K + 1271).clone());
    rt::gset(n::G__head_count, rt::def(&SIG__head_count, vec![], self::_head_count));
    rt::gset(n::G__roast_shopping, rt::def(&SIG__roast_shopping, vec![], self::_roast_shopping));
    rt::gset(n::G__DIET_ASKED, rt::pattern(rt::k(K + 1272), &V::Int(2))?);
    rt::gset(n::G__DIET_ASK_NOT_A_FOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 1273))?], &[])?);
    rt::gset(n::G__ask_about_the_food, rt::def(&SIG__ask_about_the_food, vec![], self::_ask_about_the_food));
    rt::gset(n::G__excluded, rt::def(&SIG__excluded, vec![], self::_excluded));
    rt::gset(n::G__LACTOSE_WORDS, rt::k(K + 1274).clone());
    rt::gset(n::G__NOT_LACTOSE_WORDS, rt::k(K + 1275).clone());
    rt::gset(n::G__a_lactose_intolerance, rt::def(&SIG__a_lactose_intolerance, vec![], self::_a_lactose_intolerance));
    rt::gset(n::G__record_says_lactose, rt::def(&SIG__record_says_lactose, vec![], self::_record_says_lactose));
    rt::gset(n::G__their_diet_is_a_lactose_intolerance, rt::def(&SIG__their_diet_is_a_lactose_intolerance, vec![], self::_their_diet_is_a_lactose_intolerance));
    rt::gset(n::G_LIST_JOINERS, rt::b(B::frozenset, &[rt::k(K + 1276).clone()], &[])?);
    rt::gset(n::G_LIST_FOODS, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_FAMILIES, "FAMILIES")?], &[])?, &rt::g_checked(n::G_EGGS, "EGGS")?)?, &rt::g_checked(n::G_NUTS, "NUTS")?)?, &rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?, &rt::g_checked(n::G_DAIRY, "DAIRY")?)?, &rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?)?, &rt::g_checked(n::G_FISH, "FISH")?)?, &rt::g_checked(n::G_MEAT, "MEAT")?)?, &rt::g_checked(n::G_CHEESES, "CHEESES")?)?, &rt::b(B::frozenset, &[rt::k(K + 602).clone()], &[])?)?);
    rt::gset(n::G__families_of, rt::def(&SIG__families_of, vec![], self::_families_of));
    rt::gset(n::G__foods_in_list, rt::def(&SIG__foods_in_list, vec![], self::_foods_in_list));
    rt::gset(n::G__list_words, rt::def(&SIG__list_words, vec![V::Undef, V::Bool(false)], self::_list_words));
    rt::gset(n::G__denied_at, rt::def(&SIG__denied_at, vec![], self::_denied_at));
    rt::gset(n::G_EAT_ASK, rt::pattern(rt::k(K + 1277), &V::Int(2))?);
    rt::gset(n::G_FANCY_ASK, rt::pattern(rt::k(K + 1278), &V::Int(2))?);
    rt::gset(n::G_EAT_ASK_THEM, rt::pattern(rt::k(K + 1279), &V::Int(2))?);
    rt::gset(n::G_MADE_OF, V::dict(rt::Dict::default()));
    Ok(())
}

fn init_3() -> R<()> {
    'l2221: for x2220 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::k(K + 1280).clone(), V::tuple(vec![rt::g_checked(n::G_NUTS, "NUTS")?])]), V::tuple(vec![rt::k(K + 1281).clone(), V::tuple(vec![rt::g_checked(n::G_GLUTEN, "GLUTEN")?])]), V::tuple(vec![rt::k(K + 1282).clone(), V::tuple(vec![rt::g_checked(n::G_GLUTEN, "GLUTEN")?, rt::g_checked(n::G_DAIRY, "DAIRY")?, rt::g_checked(n::G_EGGS, "EGGS")?])]), V::tuple(vec![rt::k(K + 1283).clone(), V::tuple(vec![rt::g_checked(n::G_DAIRY, "DAIRY")?])]), rt::k(K + 1284).clone(), V::tuple(vec![rt::k(K + 1285).clone(), V::tuple(vec![rt::g_checked(n::G_NUTS, "NUTS")?])]), V::tuple(vec![rt::k(K + 1286).clone(), V::tuple(vec![rt::g_checked(n::G_GLUTEN, "GLUTEN")?, rt::g_checked(n::G_DAIRY, "DAIRY")?])]), V::tuple(vec![rt::k(K + 1287).clone(), V::tuple(vec![rt::g_checked(n::G_MEAT, "MEAT")?])]), V::tuple(vec![rt::k(K + 1288).clone(), V::tuple(vec![rt::g_checked(n::G_FISH, "FISH")?])]), V::tuple(vec![rt::k(K + 1289).clone(), V::tuple(vec![rt::g_checked(n::G_MEAT, "MEAT")?, rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?])]), V::tuple(vec![rt::k(K + 1290).clone(), V::tuple(vec![rt::g_checked(n::G_EGGS, "EGGS")?])]), rt::k(K + 1291).clone()]))? {
        let w2222 = x2220;
        let u2222 = rt::unpack(&w2222, 2)?;
        rt::gset(n::G__names, u2222[0].clone());
        rt::gset(n::G__families, u2222[1].clone());
        'l2224: for x2223 in rt::iter(&rt::g_checked(n::G__names, "_names")?)? {
            rt::gset(n::G__name, x2223);
            let w2226 = rt::method(&rt::b(B::frozenset, &[], &[])?, "union", &{ let mut i2225: Vec<V> = Vec::new();
i2225.extend(rt::collect(&rt::g_checked(n::G__families, "_families")?)?); i2225 }, &[])?;
            rt::set_index(&rt::g_checked(n::G_MADE_OF, "MADE_OF")?, &rt::g_checked(n::G__name, "_name")?, w2226)?;
        }
    }
    rt::gset(n::G_FAMILY_SAY, { let mut d2227 = rt::Dict::default();
rt::dict_put(&mut d2227, rt::b(B::id, &[rt::g_checked(n::G_NUTS, "NUTS")?], &[])?, rt::k(K + 1292).clone())?;
rt::dict_put(&mut d2227, rt::b(B::id, &[rt::g_checked(n::G_GLUTEN, "GLUTEN")?], &[])?, rt::k(K + 1293).clone())?;
rt::dict_put(&mut d2227, rt::b(B::id, &[rt::g_checked(n::G_DAIRY, "DAIRY")?], &[])?, rt::k(K + 1294).clone())?;
rt::dict_put(&mut d2227, rt::b(B::id, &[rt::g_checked(n::G_EGGS, "EGGS")?], &[])?, rt::k(K + 1295).clone())?;
rt::dict_put(&mut d2227, rt::b(B::id, &[rt::g_checked(n::G_MEAT, "MEAT")?], &[])?, rt::k(K + 1296).clone())?;
rt::dict_put(&mut d2227, rt::b(B::id, &[rt::g_checked(n::G_FISH, "FISH")?], &[])?, rt::k(K + 1297).clone())?;
rt::dict_put(&mut d2227, rt::b(B::id, &[rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?], &[])?, rt::k(K + 1298).clone())?;
V::dict(d2227) });
    rt::gset(n::G_SELF_SAY, { let mut d2228 = rt::Dict::default();
rt::dict_put(&mut d2228, rt::b(B::id, &[rt::g_checked(n::G_NUTS, "NUTS")?], &[])?, rt::k(K + 1299 /* that is nuts */).clone())?;
rt::dict_put(&mut d2228, rt::b(B::id, &[rt::g_checked(n::G_DAIRY, "DAIRY")?], &[])?, rt::k(K + 1300 /* that is dairy */).clone())?;
rt::dict_put(&mut d2228, rt::b(B::id, &[rt::g_checked(n::G_EGGS, "EGGS")?], &[])?, rt::k(K + 1301 /* that is egg */).clone())?;
rt::dict_put(&mut d2228, rt::b(B::id, &[rt::g_checked(n::G_MEAT, "MEAT")?], &[])?, rt::k(K + 1302 /* that is meat */).clone())?;
rt::dict_put(&mut d2228, rt::b(B::id, &[rt::g_checked(n::G_FISH, "FISH")?], &[])?, rt::k(K + 1303 /* that is fish */).clone())?;
rt::dict_put(&mut d2228, rt::b(B::id, &[rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?], &[])?, rt::k(K + 1304 /* that is shellfish */).clone())?;
V::dict(d2228) });
    rt::gset(n::G_FISH_SPLIT, rt::k(K + 1305).clone());
    rt::gset(n::G_EAT_ASK_BARE, rt::pattern(rt::k(K + 1306), &V::Int(2))?);
    rt::gset(n::G_EAT_ASK_IF, rt::pattern(rt::k(K + 1307), &V::Int(2))?);
    rt::gset(n::G_EAT_ANY, rt::pattern(rt::k(K + 1308), &V::Int(2))?);
    rt::gset(n::G_EAT_ANY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1309))?], &[])?);
    rt::gset(n::G_MAY_HAVE, V::dict(rt::Dict::default()));
    'l2231: for x2230 in rt::iter(rt::k(K + 1310))? {
        rt::gset(n::G__name, x2230);
        let w2232 = rt::g_checked(n::G_NUTS, "NUTS")?;
        rt::set_index(&rt::g_checked(n::G_MAY_HAVE, "MAY_HAVE")?, &rt::g_checked(n::G__name, "_name")?, w2232)?;
    }
    rt::gset(n::G_BAN_SAY, V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_NUTS, "NUTS")?, rt::k(K + 624 /* nuts */).clone()]), V::tuple(vec![rt::g_checked(n::G_GLUTEN, "GLUTEN")?, rt::k(K + 644 /* gluten */).clone()]), V::tuple(vec![rt::g_checked(n::G_DAIRY, "DAIRY")?, rt::k(K + 1251 /* dairy */).clone()]), V::tuple(vec![rt::g_checked(n::G_EGGS, "EGGS")?, rt::k(K + 712 /* egg */).clone()]), V::tuple(vec![rt::g_checked(n::G_MEAT, "MEAT")?, rt::k(K + 610 /* meat */).clone()]), V::tuple(vec![rt::g_checked(n::G_FISH, "FISH")?, rt::k(K + 612 /* fish */).clone()]), V::tuple(vec![rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?, rt::k(K + 611 /* shellfish */).clone()])]));
    rt::gset(n::G_ANY_FAMILY, V::tuple(vec![rt::g_checked(n::G_NUTS, "NUTS")?, rt::g_checked(n::G_GLUTEN, "GLUTEN")?, rt::g_checked(n::G_DAIRY, "DAIRY")?, rt::g_checked(n::G_EGGS, "EGGS")?, rt::g_checked(n::G_MEAT, "MEAT")?, rt::g_checked(n::G_FISH, "FISH")?, rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?]));
    rt::gset(n::G__food_named, rt::def(&SIG__food_named, vec![], self::_food_named));
    rt::gset(n::G__foods_named, rt::def(&SIG__foods_named, vec![], self::_foods_named));
    rt::gset(n::G_SINGULAR_IN_S, rt::b(B::frozenset, &[rt::split(rt::k(K + 1311 /* couscous hummus muesli asparagus fish veg molasses */))?], &[])?);
    rt::gset(n::G__is_plural, rt::def(&SIG__is_plural, vec![], self::_is_plural));
    rt::gset(n::G__named_as, rt::def(&SIG__named_as, vec![], self::_named_as));
    rt::gset(n::G__bans_for, rt::def(&SIG__bans_for, vec![], self::_bans_for));
    rt::gset(n::G_THIRD_PERSON, rt::pattern(rt::k(K + 1312), &V::Int(2))?);
    rt::gset(n::G__mine_only, rt::def(&SIG__mine_only, vec![], self::_mine_only));
    rt::gset(n::G__bans_from_store, rt::def(&SIG__bans_from_store, vec![], self::_bans_from_store));
    rt::gset(n::G__bans_of, rt::def(&SIG__bans_of, vec![], self::_bans_of));
    rt::gset(n::G__named_families, rt::def(&SIG__named_families, vec![], self::_named_families));
    rt::gset(n::G__bans_said, rt::def(&SIG__bans_said, vec![], self::_bans_said));
    rt::gset(n::G_BAN_SAY_NAME, { let mut d2233 = rt::Dict::default();
rt::dict_put(&mut d2233, rt::b(B::id, &[rt::g_checked(n::G_NUTS, "NUTS")?], &[])?, rt::k(K + 624 /* nuts */).clone())?;
rt::dict_put(&mut d2233, rt::b(B::id, &[rt::g_checked(n::G_GLUTEN, "GLUTEN")?], &[])?, rt::k(K + 644 /* gluten */).clone())?;
rt::dict_put(&mut d2233, rt::b(B::id, &[rt::g_checked(n::G_DAIRY, "DAIRY")?], &[])?, rt::k(K + 701 /* milk */).clone())?;
rt::dict_put(&mut d2233, rt::b(B::id, &[rt::g_checked(n::G_EGGS, "EGGS")?], &[])?, rt::k(K + 712 /* egg */).clone())?;
rt::dict_put(&mut d2233, rt::b(B::id, &[rt::g_checked(n::G_MEAT, "MEAT")?], &[])?, rt::k(K + 610 /* meat */).clone())?;
rt::dict_put(&mut d2233, rt::b(B::id, &[rt::g_checked(n::G_FISH, "FISH")?], &[])?, rt::k(K + 612 /* fish */).clone())?;
rt::dict_put(&mut d2233, rt::b(B::id, &[rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?], &[])?, rt::k(K + 611 /* shellfish */).clone())?;
V::dict(d2233) });
    rt::gset(n::G_FREE_OF, { let mut d2234 = rt::Dict::default();
rt::dict_put(&mut d2234, rt::b(B::id, &[rt::g_checked(n::G_NUTS, "NUTS")?], &[])?, rt::k(K + 1313 /* nut-free */).clone())?;
rt::dict_put(&mut d2234, rt::b(B::id, &[rt::g_checked(n::G_GLUTEN, "GLUTEN")?], &[])?, rt::k(K + 1314 /* gluten-free */).clone())?;
rt::dict_put(&mut d2234, rt::b(B::id, &[rt::g_checked(n::G_DAIRY, "DAIRY")?], &[])?, rt::k(K + 1315 /* dairy-free */).clone())?;
rt::dict_put(&mut d2234, rt::b(B::id, &[rt::g_checked(n::G_EGGS, "EGGS")?], &[])?, rt::k(K + 1316 /* egg-free */).clone())?;
rt::dict_put(&mut d2234, rt::b(B::id, &[rt::g_checked(n::G_MEAT, "MEAT")?], &[])?, rt::k(K + 1317 /* meat-free */).clone())?;
rt::dict_put(&mut d2234, rt::b(B::id, &[rt::g_checked(n::G_FISH, "FISH")?], &[])?, rt::k(K + 1318 /* fish-free */).clone())?;
rt::dict_put(&mut d2234, rt::b(B::id, &[rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?], &[])?, rt::k(K + 1319 /* shellfish-free */).clone())?;
V::dict(d2234) });
    rt::gset(n::G__the_guest, rt::def(&SIG__the_guest, vec![], self::_the_guest));
    rt::gset(n::G__food_may, rt::def(&SIG__food_may, vec![], self::_food_may));
    rt::gset(n::G__someones_else_can_eat, rt::def(&SIG__someones_else_can_eat, vec![], self::_someones_else_can_eat));
    rt::gset(n::G__not_for_them, rt::def(&SIG__not_for_them, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_not_for_them));
    rt::gset(n::G__POINTING, rt::b(B::frozenset, &[rt::k(K + 1320).clone()], &[])?);
    rt::gset(n::G__LEAVE_IT_OUT, rt::b(B::frozenset, &[rt::k(K + 1321).clone()], &[])?);
    rt::gset(n::G__foods_a_line_points_at, rt::def(&SIG__foods_a_line_points_at, vec![], self::_foods_a_line_points_at));
    rt::gset(n::G_pointed_at_a_food, rt::def(&SIG_pointed_at_a_food, vec![], self::pointed_at_a_food));
    rt::gset(n::G_suits_them, rt::def(&SIG_suits_them, vec![], self::suits_them));
    rt::gset(n::G_considered, rt::def(&SIG_considered, vec![], self::considered));
    rt::gset(n::G_FREE_OF, { let mut d2235 = rt::Dict::default();
rt::dict_put(&mut d2235, rt::k(K + 610 /* meat */).clone(), rt::g_checked(n::G_MEAT, "MEAT")?)?;
rt::dict_put(&mut d2235, rt::k(K + 612 /* fish */).clone(), rt::g_checked(n::G_FISH, "FISH")?)?;
rt::dict_put(&mut d2235, rt::k(K + 1251 /* dairy */).clone(), rt::g_checked(n::G_DAIRY, "DAIRY")?)?;
rt::dict_put(&mut d2235, rt::k(K + 701 /* milk */).clone(), rt::g_checked(n::G_DAIRY, "DAIRY")?)?;
rt::dict_put(&mut d2235, rt::k(K + 591 /* lactose */).clone(), rt::g_checked(n::G_DAIRY, "DAIRY")?)?;
rt::dict_put(&mut d2235, rt::k(K + 589 /* cheese */).clone(), rt::g_checked(n::G_DAIRY, "DAIRY")?)?;
rt::dict_put(&mut d2235, rt::k(K + 644 /* gluten */).clone(), rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?;
rt::dict_put(&mut d2235, rt::k(K + 592 /* wheat */).clone(), rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?;
rt::dict_put(&mut d2235, rt::k(K + 1252 /* nut */).clone(), rt::g_checked(n::G_NUTS, "NUTS")?)?;
rt::dict_put(&mut d2235, rt::k(K + 624 /* nuts */).clone(), rt::g_checked(n::G_NUTS, "NUTS")?)?;
rt::dict_put(&mut d2235, rt::k(K + 1322 /* peanut */).clone(), rt::g_checked(n::G_NUTS, "NUTS")?)?;
rt::dict_put(&mut d2235, rt::k(K + 1323 /* peanuts */).clone(), rt::g_checked(n::G_NUTS, "NUTS")?)?;
rt::dict_put(&mut d2235, rt::k(K + 712 /* egg */).clone(), rt::g_checked(n::G_EGGS, "EGGS")?)?;
rt::dict_put(&mut d2235, rt::k(K + 1324 /* eggs */).clone(), rt::g_checked(n::G_EGGS, "EGGS")?)?;
rt::dict_put(&mut d2235, rt::k(K + 611 /* shellfish */).clone(), rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?)?;
rt::dict_put(&mut d2235, rt::k(K + 1325 /* sugar */).clone(), rt::b(B::frozenset, &[], &[])?)?;
rt::dict_put(&mut d2235, rt::k(K + 729 /* soya */).clone(), rt::b(B::frozenset, &[], &[])?)?;
rt::dict_put(&mut d2235, rt::k(K + 1326 /* soy */).clone(), rt::b(B::frozenset, &[], &[])?)?;
V::dict(d2235) });
    rt::gset(n::G__free_of, rt::def(&SIG__free_of, vec![], self::_free_of));
    rt::gset(n::G_NOT_SETTLED_BY_THE_RECIPE, rt::k(K + 1327).clone());
    rt::gset(n::G__bans_it, rt::def(&SIG__bans_it, vec![], self::_bans_it));
    rt::gset(n::G__food_they_avoid, rt::def(&SIG__food_they_avoid, vec![], self::_food_they_avoid));
    rt::gset(n::G_LACTOSE_LOW, rt::k(K + 1328).clone());
    rt::gset(n::G_LACTOSE_HIGH, rt::k(K + 1329).clone());
    rt::gset(n::G__LACTOSE_SAYS, rt::k(K + 1330).clone());
    rt::gset(n::G__LACTOSE_FREE_ASK, rt::pattern(rt::k(K + 1331 /* lactose[\\s-]*free */), &V::Int(2))?);
    rt::gset(n::G__lactose_answer, rt::def(&SIG__lactose_answer, vec![], self::_lactose_answer));
    rt::gset(n::G__one_food_answer, rt::def(&SIG__one_food_answer, vec![V::Undef, V::Undef, V::Undef, V::Bool(false)], self::_one_food_answer));
    rt::gset(n::G__no_meat_also_means_fish, rt::def(&SIG__no_meat_also_means_fish, vec![], self::_no_meat_also_means_fish));
    rt::gset(n::G__bans, rt::def(&SIG__bans, vec![], self::_bans));
    rt::gset(n::G_MEAT_SAYS, rt::bit_or(&rt::g_checked(n::G_MEAT, "MEAT")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1332))?], &[])?)?);
    rt::gset(n::G_FISH_SAYS, rt::bit_or(&rt::g_checked(n::G_FISH, "FISH")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1333))?], &[])?)?);
    rt::gset(n::G_DAIRY_SAYS, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_DAIRY, "DAIRY")?, &rt::g_checked(n::G_CHEESES, "CHEESES")?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1334 /* mozzarella creme buttermilk ghee */))?], &[])?)?);
    rt::gset(n::G_EGG_SAYS, rt::bit_or(&rt::g_checked(n::G_EGGS, "EGGS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1335 /* mayonnaise mayo omelette quiche custard meringue */))?], &[])?)?);
    rt::gset(n::G_NUT_SAYS, rt::bit_or(&rt::g_checked(n::G_NUTS, "NUTS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1336))?], &[])?)?);
    rt::gset(n::G_SHELLFISH_SAYS, rt::bit_or(&rt::g_checked(n::G_SHELLFISH, "SHELLFISH")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1337))?], &[])?)?);
    rt::gset(n::G_DAIRY_SWAPS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 1338 /* \\ba knob of butter\\b */), &V::Int(2))?, rt::k(K + 1339 /* a little oil */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1340 /* \\b(?:a|one) spoon of cream\\b */), &V::Int(2))?, rt::k(K + 1341 /* a spoon of oat cream */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1342 /* \\bdouble cream\\b */), &V::Int(2))?, rt::k(K + 1343 /* oat cream */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1344 /* \\bmashed with butter\\b */), &V::Int(2))?, rt::k(K + 1345 /* mashed with olive oil */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1346), &V::Int(2))?, rt::k(K + 1347 /* oil */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1348), &V::Int(2))?, rt::k(K + 1349 /* plant milk */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1350 /* \\bsour cream\\b */), &V::Int(2))?, rt::k(K + 1351 /* soya yogurt */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1352 /* \\bcr[eè]me fra[iî]che\\b */), &V::Int(2))?, rt::k(K + 1353 /* soya cream */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1354 /* \\bor buttermilk\\b */), &V::Int(2))?, rt::k(K + 1355 /* or plant milk with a squeeze of lemon */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1356), &V::Int(2))?, rt::k(K + 1357 /* soya yoghurt */).clone()])]));
    rt::gset(n::G_NUT_SWAPS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 1358 /* \\balmond milk\\b */), &V::Int(2))?, rt::k(K + 700 /* oat milk */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1359 /* \\balmond flour\\b */), &V::Int(2))?, rt::k(K + 1360 /* plain flour */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1361 /* \\bground almonds\\b */), &V::Int(2))?, rt::k(K + 1362 /* ground seeds */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1363 /* \\bflaked almonds\\b */), &V::Int(2))?, rt::k(K + 1364 /* seeds */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1365), &V::Int(2))?, rt::k(K + 1366 /* sunflower seed butter */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1367 /* \\bnut butter\\b */), &V::Int(2))?, rt::k(K + 1368 /* seed butter */).clone()])]));
    rt::gset(n::G_GLUTEN_WORDS, rt::k(K + 1369).clone());
    rt::gset(n::G_GLUTEN_SWAPS, V::tuple(vec![V::tuple(vec![rt::k(K + 277 /* pasta */).clone(), rt::pattern(rt::k(K + 1370 /* \\b(?<!free )(?<!free- )pasta\\b */), &V::Int(2))?, rt::k(K + 1371 /* gluten-free pasta */).clone()]), V::tuple(vec![rt::k(K + 1372 /* toast */).clone(), rt::pattern(rt::k(K + 1373 /* \\b(?<!free )(?<!free- )toast\\b */), &V::Int(2))?, rt::k(K + 1374 /* gluten-free toast */).clone()])]));
    rt::gset(n::G_NOT_THE_DAIRY, rt::pattern(rt::k(K + 1375), &V::Int(2))?);
    rt::gset(n::G_CAUTION_SAID, rt::pattern(rt::k(K + 1376), &V::Int(2))?);
    rt::gset(n::G_PLANT_SAID, rt::pattern(rt::k(K + 1377), &V::Int(2))?);
    rt::gset(n::G_SWAP_BEFORE, rt::pattern(rt::k(K + 1378), &V::Int(2))?);
    rt::gset(n::G_SWAP_AFTER, rt::pattern(rt::k(K + 1379 /* \\s*-?\\s*(?:free|replacer|substitute|swap)\\b */), &V::Int(2))?);
    rt::gset(n::G_SWAP_WINDOW, V::Int(34));
    rt::gset(n::G__a_swap_not_a_dish, rt::def(&SIG__a_swap_not_a_dish, vec![], self::_a_swap_not_a_dish));
    rt::gset(n::G__says_a_food, rt::def(&SIG__says_a_food, vec![], self::_says_a_food));
    rt::gset(n::G_avoids, rt::def(&SIG_avoids, vec![V::Undef, V::None], self::avoids));
    rt::gset(n::G__family_of, rt::def(&SIG__family_of, vec![], self::_family_of));
    rt::gset(n::G_avoids_for_the_one_talked_about, rt::def(&SIG_avoids_for_the_one_talked_about, vec![], self::avoids_for_the_one_talked_about));
    rt::gset(n::G__the_banned_words, rt::def(&SIG__the_banned_words, vec![], self::_the_banned_words));
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_SWAP_CLAUSE, rt::pattern(rt::k(K + 1380), &V::Int(2))?);
    rt::gset(n::G_SAYS_THE_FOOD_IS_OUT, rt::pattern(rt::k(K + 1381), &V::Int(2))?);
    rt::gset(n::G_GLUTEN_FREE_ALREADY, rt::pattern(rt::k(K + 1382), &V::Int(2))?);
    rt::gset(n::G_SUBSTITUTE_ASK, rt::pattern(rt::k(K + 1383), &V::Int(2))?);
    rt::gset(n::G__rewritten_outside_swaps, rt::def(&SIG__rewritten_outside_swaps, vec![V::Undef, V::Undef, V::Undef, V::None], self::_rewritten_outside_swaps));
    rt::gset(n::G__uncautioned, rt::def(&SIG__uncautioned, vec![], self::_uncautioned));
    rt::gset(n::G__nut_swapped, rt::def(&SIG__nut_swapped, vec![], self::_nut_swapped));
    rt::gset(n::G__a_nut_swap_is_safe, rt::def(&SIG__a_nut_swap_is_safe, vec![], self::_a_nut_swap_is_safe));
    rt::gset(n::G_fitted_for_the_one_talked_about, rt::def(&SIG_fitted_for_the_one_talked_about, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::fitted_for_the_one_talked_about));
    rt::gset(n::G_names_a_banned_food, rt::def(&SIG_names_a_banned_food, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::names_a_banned_food));
    rt::gset(n::G_fits_the_diet, rt::def(&SIG_fits_the_diet, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::fits_the_diet));
    rt::gset(n::G__the_card_without_that_sentence, rt::def(&SIG__the_card_without_that_sentence, vec![], self::_the_card_without_that_sentence));
    rt::gset(n::G__any_meal, rt::def(&SIG__any_meal, vec![], self::_any_meal));
    rt::gset(n::G__NOT_A_DISH, rt::b(B::frozenset, &[rt::k(K + 1384).clone()], &[])?);
    rt::gset(n::G__cauliflower_rice, rt::def(&SIG__cauliflower_rice, vec![], self::_cauliflower_rice));
    rt::gset(n::G__recipe_for_unknown_dish, rt::def(&SIG__recipe_for_unknown_dish, vec![], self::_recipe_for_unknown_dish));
    rt::gset(n::G__first_sentence, rt::def(&SIG__first_sentence, vec![], self::_first_sentence));
    rt::gset(n::G__leftover, rt::def(&SIG__leftover, vec![], self::_leftover));
    rt::gset(n::G__PULSES_HARD, rt::pattern(rt::k(K + 1385), &V::Int(0))?);
    rt::gset(n::G__PULSES_NO_SOAK, rt::pattern(rt::k(K + 1386), &V::Int(0))?);
    rt::gset(n::G__PULSES_TIN, rt::pattern(rt::k(K + 1387), &V::Int(0))?);
    rt::gset(n::G__PULSES_FRESH, rt::pattern(rt::k(K + 1388), &V::Int(0))?);
    rt::gset(n::G__PULSES_DRIED, rt::pattern(rt::k(K + 1389), &V::Int(0))?);
    rt::gset(n::G__PULSES_APPLIANCE, rt::pattern(rt::k(K + 1390), &V::Int(0))?);
    rt::gset(n::G__PULSES_KIDNEY, rt::pattern(rt::k(K + 1391 /* \\b(?:kidney|kidney beans?)\\b */), &V::Int(0))?);
    rt::gset(n::G__pulses, rt::def(&SIG__pulses, vec![], self::_pulses));
    rt::gset(n::G__lentils, rt::def(&SIG__lentils, vec![], self::_lentils));
    rt::gset(n::G__PLAN_ASK, rt::pattern(rt::k(K + 1392), &V::Int(0))?);
    rt::gset(n::G__keeps_its_own_name, rt::def(&SIG__keeps_its_own_name, vec![], self::_keeps_its_own_name));
    rt::gset(n::G_PET_ANIMALS, rt::k(K + 1393).clone());
    rt::gset(n::G__PET_OWNED, rt::k(K + 1394).clone());
    rt::gset(n::G__PET_EATING, rt::k(K + 1395).clone());
    rt::gset(n::G__ORDER_NOT_A_MEAL, rt::k(K + 1396).clone());
    rt::gset(n::G__MILK_IN_TEA_NOT_A_MEAL, rt::k(K + 1397).clone());
    rt::gset(n::G__a_brew_not_a_dinner, rt::def(&SIG__a_brew_not_a_dinner, vec![], self::_a_brew_not_a_dinner));
    rt::gset(n::G__an_order_not_a_dinner, rt::def(&SIG__an_order_not_a_dinner, vec![], self::_an_order_not_a_dinner));
    rt::gset(n::G__PLANT_NOT_A_DINNER, rt::k(K + 1398).clone());
    rt::gset(n::G__PLANT_GARDEN_VERB, rt::k(K + 1399).clone());
    rt::gset(n::G__PLANT_COOK_ASK, rt::k(K + 1400).clone());
    rt::gset(n::G__PLANT_SOURCE, rt::pattern(&rt::add(&rt::add(rt::k(K + 1401), &rt::method(rt::k(K + 827 /* | */), "join", &[rt::g_checked(n::G__PLANT_NOT_A_DINNER, "_PLANT_NOT_A_DINNER")?], &[])?)?, rt::k(K + 774 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__PLANT_KITCHEN_PLANT, rt::k(K + 1402).clone());
    rt::gset(n::G__PLANT_BEARS, rt::k(K + 1403).clone());
    rt::gset(n::G__PLANT_DO_WITH, rt::k(K + 1404).clone());
    rt::gset(n::G__the_garden_has_this_plant, rt::def(&SIG__the_garden_has_this_plant, vec![], self::_the_garden_has_this_plant));
    rt::gset(n::G__PLANT_WOODY, rt::k(K + 1405).clone());
    rt::gset(n::G__PLANT_PURCHASE, rt::k(K + 1406).clone());
    rt::gset(n::G__a_plant_from_the_shop, rt::def(&SIG__a_plant_from_the_shop, vec![], self::_a_plant_from_the_shop));
    rt::gset(n::G__a_plant_not_a_dinner, rt::def(&SIG__a_plant_not_a_dinner, vec![], self::_a_plant_not_a_dinner));
    rt::gset(n::G__FEEDING_ANIMALS, rt::k(K + 1407).clone());
    rt::gset(n::G_FEEDING_EATS, rt::pattern(&rt::add(&rt::add(rt::k(K + 1408 /* \\b(?: */), &rt::g_checked(n::G__FEEDING_ANIMALS, "_FEEDING_ANIMALS")?)?, rt::k(K + 1409))?, &V::Int(0))?);
    rt::gset(n::G_FEEDING_GIVEN, rt::pattern(&rt::add(&rt::add(rt::k(K + 1410), &rt::g_checked(n::G__FEEDING_ANIMALS, "_FEEDING_ANIMALS")?)?, rt::k(K + 774 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_FEEDING_SAFE_FOR, rt::pattern(&rt::add(&rt::add(rt::k(K + 1411), &rt::g_checked(n::G__FEEDING_ANIMALS, "_FEEDING_ANIMALS")?)?, rt::k(K + 774 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G_FEEDING_NOT_FOOD, rt::k(K + 1412).clone());
    rt::gset(n::G__feeding_ask, rt::def(&SIG__feeding_ask, vec![], self::_feeding_ask));
    rt::gset(n::G__pet_not_dinner, rt::def(&SIG__pet_not_dinner, vec![], self::_pet_not_dinner));
    rt::gset(n::G_PET_MEAT_ANIMALS, rt::k(K + 1413).clone());
    rt::gset(n::G_PET_HOME, rt::pattern(rt::k(K + 1414), &V::Int(0))?);
    rt::gset(n::G_PET_NOT_FOOD, rt::k(K + 1415).clone());
    rt::gset(n::G_PET_CARE, rt::k(K + 1416).clone());
    rt::gset(n::G_PET_COOKING_ASK, rt::k(K + 1417).clone());
    rt::gset(n::G__reads_as_a_pet, rt::def(&SIG__reads_as_a_pet, vec![], self::_reads_as_a_pet));
    rt::gset(n::G__pet_or_meat, rt::def(&SIG__pet_or_meat, vec![], self::_pet_or_meat));
    rt::gset(n::G__meal_ideas, rt::def(&SIG__meal_ideas, vec![], self::_meal_ideas));
    rt::gset(n::G_pantry_idea, rt::def(&SIG_pantry_idea, vec![], self::pantry_idea));
    rt::gset(n::G__pantry_idea, rt::def(&SIG__pantry_idea, vec![V::Undef, V::Undef, rt::k(K + 1 /*  */).clone()], self::_pantry_idea));
    rt::gset(n::G__occasion, rt::def(&SIG__occasion_2, vec![], self::_occasion_2));
    rt::gset(n::G__crowd_or_any, rt::def(&SIG__crowd_or_any_2, vec![], self::_crowd_or_any_2));
    rt::gset(n::G_ANY_BREAKFAST, rt::k(K + 1418).clone());
    rt::gset(n::G__porridge, rt::def(&SIG__porridge, vec![], self::_porridge));
    rt::gset(n::G_BREAKFAST_CHOICES, V::tuple(vec![V::tuple(vec![rt::b(B::frozenset, &[], &[])?, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["banned"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_banned = a[0].clone();
    Ok(self::_porridge(&[v_banned.clone()])?)
}) }]), V::tuple(vec![rt::bit_or(&rt::g_checked(n::G_EGGS, "EGGS")?, &rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?, rt::k(K + 1419 /* eggs on toast */).clone()]), V::tuple(vec![rt::bit_or(&rt::g_checked(n::G_GLUTEN, "GLUTEN")?, &rt::g_checked(n::G_NUTS, "NUTS")?)?, rt::k(K + 1420 /* toast with peanut butter */).clone()]), V::tuple(vec![rt::g_checked(n::G_GLUTEN, "GLUTEN")?, rt::k(K + 1421 /* beans on toast */).clone()]), V::tuple(vec![rt::g_checked(n::G_GLUTEN, "GLUTEN")?, rt::k(K + 1422 /* toast with hummus */).clone()]), V::tuple(vec![rt::bit_or(&rt::g_checked(n::G_DAIRY, "DAIRY")?, &rt::g_checked(n::G_GLUTEN, "GLUTEN")?)?, rt::k(K + 1423 /* yoghurt with fruit and oats */).clone()]), V::tuple(vec![rt::g_checked(n::G_DAIRY, "DAIRY")?, rt::k(K + 1424 /* rice cakes with cheese */).clone()]), V::tuple(vec![rt::g_checked(n::G_EGGS, "EGGS")?, rt::k(K + 1425 /* a boiled egg with fruit */).clone()]), V::tuple(vec![rt::g_checked(n::G_NUTS, "NUTS")?, rt::k(K + 1426 /* a banana with a handful of nuts */).clone()])]));
    rt::gset(n::G_BREAKFAST_TAIL, rt::k(K + 1427).clone());
    rt::gset(n::G_SHORT_OF_ASK, rt::pattern(rt::k(K + 1428), &V::Int(0))?);
    rt::gset(n::G__short_of_food, rt::def(&SIG__short_of_food, vec![], self::_short_of_food));
    rt::gset(n::G__rushed, rt::def(&SIG__rushed, vec![], self::_rushed));
    rt::gset(n::G__breakfast_ideas, rt::def(&SIG__breakfast_ideas, vec![], self::_breakfast_ideas));
    rt::gset(n::G_ANY_LUNCH, rt::k(K + 1429).clone());
    rt::gset(n::G__lunch_ideas, rt::def(&SIG__lunch_ideas, vec![], self::_lunch_ideas));
    rt::gset(n::G_FREEZER_KEEP, rt::k(K + 1430).clone());
    rt::gset(n::G_FREEZE_ANY, rt::k(K + 1431).clone());
    rt::gset(n::G_HONEY_BABY, rt::k(K + 1432).clone());
    rt::gset(n::G_HONEY_OLDER, rt::k(K + 1433).clone());
    rt::gset(n::G__honey_age, rt::def(&SIG__honey_age, vec![], self::_honey_age));
    rt::gset(n::G__FREEZE_WORD_FORMS, rt::k(K + 1434).clone());
    rt::gset(n::G__FREEZE_POINTS_AT, rt::k(K + 1435).clone());
    rt::gset(n::G__points_at_something, rt::def(&SIG__points_at_something, vec![], self::_points_at_something));
    rt::gset(n::G__freeze_units, rt::def(&SIG__freeze_units, vec![], self::_freeze_units));
    rt::gset(n::G__a_freeze_fact, rt::def(&SIG__a_freeze_fact, vec![], self::_a_freeze_fact));
    rt::gset(n::G__NOT_A_FREEZER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1436))?], &[])?);
    rt::gset(n::G__names_one_food, rt::def(&SIG__names_one_food, vec![], self::_names_one_food));
    rt::gset(n::G__the_dish_the_chat_names, rt::def(&SIG__the_dish_the_chat_names, vec![], self::_the_dish_the_chat_names));
    rt::gset(n::G__freeze_food, rt::def(&SIG__freeze_food, vec![], self::_freeze_food));
    rt::gset(n::G_SOYA, rt::b(B::frozenset, &[rt::split(rt::k(K + 1437 /* soya soy soya bean soy bean soya sauce tofu edamame */))?], &[])?);
    rt::gset(n::G_ALSO_OUT, rt::k(K + 1438).clone());
    rt::gset(n::G__nut_free, rt::def(&SIG__nut_free, vec![], self::_nut_free));
    rt::gset(n::G__HAVE_NONE, rt::k(K + 1439).clone());
    rt::gset(n::G__OUT_ASK, rt::add(rt::k(K + 1440), &rt::g_checked(n::G__HAVE_NONE, "_HAVE_NONE")?)?);
    rt::gset(n::G__vegan_bake, rt::def(&SIG__vegan_bake, vec![], self::_vegan_bake));
    rt::gset(n::G__VEGAN_ASK, rt::k(K + 1441).clone());
    rt::gset(n::G__asks_vegan, rt::def(&SIG__asks_vegan, vec![], self::_asks_vegan));
    rt::gset(n::G__SWAP_ASK, V::tuple({ let mut i2236: Vec<V> = Vec::new();
i2236.push(rt::k(K + 1442 /* instead */).clone());
i2236.push(rt::k(K + 1443 /* substitute */).clone());
i2236.push(rt::k(K + 1444 /* swap */).clone());
i2236.push(rt::k(K + 1445 /* replace */).clone());
i2236.push(rt::k(K + 1446 /* replacement */).clone());
i2236.push(rt::k(K + 1447 /* alternative */).clone());
i2236.push(rt::k(K + 985 /* without */).clone());
i2236.push(rt::k(K + 1448 /* what can i use */).clone());
i2236.push(rt::k(K + 1449 /* what do i use */).clone());
i2236.push(rt::k(K + 1450 /* what should i use */).clone());
i2236.push(rt::k(K + 1451 /* what else can i use */).clone());
i2236.push(rt::k(K + 1452 /* ran out */).clone());
i2236.push(rt::k(K + 1453 /* run out */).clone());
i2236.push(rt::k(K + 1454 /* havent got */).clone());
i2236.push(rt::k(K + 1455 /* haven't got */).clone());
i2236.push(rt::k(K + 1456 /* dont have */).clone());
i2236.push(rt::k(K + 1457 /* don't have */).clone());
i2236.push(rt::k(K + 1458 /* im out of */).clone());
i2236.push(rt::k(K + 1459 /* i'm out of */).clone());
i2236.push(rt::k(K + 1460 /* were out of */).clone());
i2236.push(rt::k(K + 1461 /* we're out of */).clone());
i2236.push(rt::k(K + 1462 /* are out of */).clone());
i2236.push(rt::k(K + 1463 /* im all out */).clone());
i2236.push(rt::k(K + 1464 /* i'm all out */).clone());
i2236.push(rt::k(K + 1465 /* out of stock of */).clone());
i2236.push(rt::k(K + 1466 /* none of */).clone());
i2236.push(rt::k(K + 1467 /* none left */).clone());
i2236.push(rt::k(K + 1468 /* nothing left */).clone());
i2236.push(rt::k(K + 1469 /* no longer have */).clone());
i2236.extend(rt::collect(&rt::g_checked(n::G__HAVE_NONE, "_HAVE_NONE")?)?);
i2236.push(rt::k(K + 1470 /* egg free */).clone());
i2236.push(rt::k(K + 1316 /* egg-free */).clone());
i2236.push(rt::k(K + 1471 /* eggless */).clone());
i2236.push(rt::k(K + 1472 /* no egg */).clone());
i2236.push(rt::k(K + 1473 /* no eggs */).clone()); i2236 }));
    rt::gset(n::G_SUBSTITUTE_PHRASES, rt::k(K + 1474).clone());
    rt::gset(n::G_KEEPING, rt::k(K + 1475).clone());
    rt::gset(n::G_COOK_VERBS, rt::k(K + 1476).clone());
    rt::gset(n::G_STORAGE, rt::k(K + 1477).clone());
    rt::gset(n::G_NUTRIENT_COLUMNS, rt::k(K + 1478).clone());
    rt::gset(n::G_NUTRIENT_CONTEXT, rt::k(K + 1479).clone());
    rt::gset(n::G__MINERALS, rt::k(K + 1480).clone());
    rt::gset(n::G__NUTRIENT_WORDS, rt::k(K + 1481).clone());
    rt::gset(n::G__NUTRIENT_ASK_WORDS, rt::add(&V::tuple({ let mut l2237: Vec<V> = Vec::new();
    for x2238 in rt::iter(&rt::g_checked(n::G__NUTRIENT_WORDS, "_NUTRIENT_WORDS")?)? {
    let u2239 = rt::unpack(&x2238, 2)?;
    let v_word = u2239[0].clone();
    let v__column = u2239[1].clone();
    l2237.push(v_word.clone());
    }
l2237 }), rt::k(K + 1482))?);
    rt::gset(n::G__NUTRIENT_DISH, rt::k(K + 1483).clone());
    rt::gset(n::G__NUTRIENT_JOIN, rt::k(K + 1484).clone());
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G__COUNT_WORDS, rt::k(K + 1485).clone());
    rt::gset(n::G__plurals, rt::def(&SIG__plurals, vec![], self::_plurals));
    rt::gset(n::G__portion_count, rt::def(&SIG__portion_count, vec![], self::_portion_count));
    rt::gset(n::G__squashed, rt::def(&SIG__squashed, vec![], self::_squashed));
    rt::gset(n::G__one_letter_apart, rt::def(&SIG__one_letter_apart, vec![], self::_one_letter_apart));
    rt::gset(n::G__the_food_named_by_a_slip, rt::def(&SIG__the_food_named_by_a_slip, vec![], self::_the_food_named_by_a_slip));
    rt::gset(n::G__a_food_word_misspelt, rt::def(&SIG__a_food_word_misspelt, vec![], self::_a_food_word_misspelt));
    rt::gset(n::G__nutrient_food, rt::def(&SIG__nutrient_food, vec![], self::_nutrient_food));
    rt::gset(n::G__nutrient_asked, rt::def(&SIG__nutrient_asked, vec![], self::_nutrient_asked));
    rt::gset(n::G__PROTEIN_SHARES, rt::k(K + 1486).clone());
    rt::gset(n::G__grams, rt::def(&SIG__grams, vec![], self::_grams));
    rt::gset(n::G__WEIGHT_WORDS, rt::k(K + 1487).clone());
    rt::gset(n::G__AMOUNT_ASKED, rt::pattern(rt::k(K + 1488), &V::Int(0))?);
    rt::gset(n::G__portion_size, rt::def(&SIG__portion_size, vec![], self::_portion_size));
    rt::gset(n::G__weight_in_the_line, rt::def(&SIG__weight_in_the_line, vec![], self::_weight_in_the_line));
    rt::gset(n::G__figure, rt::def(&SIG__figure, vec![], self::_figure));
    rt::gset(n::G__nutrients, rt::def(&SIG__nutrients, vec![], self::_nutrients));
    rt::gset(n::G__CALORIE_PLURAL, rt::k(K + 1489).clone());
    rt::gset(n::G__CALORIE_NOT_A_DISH, rt::k(K + 1490).clone());
    rt::gset(n::G_CALORIE_ASKS, rt::k(K + 1491).clone());
    rt::gset(n::G__CALORIE_OWN, rt::k(K + 1492).clone());
    rt::gset(n::G__CALORIE_DISH, rt::k(K + 1493).clone());
    rt::gset(n::G__CALORIE_JOIN, rt::k(K + 1484).clone());
    rt::gset(n::G__names_a_food, rt::def(&SIG__names_a_food, vec![], self::_names_a_food));
    rt::gset(n::G__calories, rt::def(&SIG__calories, vec![], self::_calories));
    rt::gset(n::G_GLUTEN_FREE_ASKS, rt::k(K + 1494).clone());
    rt::gset(n::G_GLUTEN_FREE_DISHES, rt::k(K + 1495).clone());
    rt::gset(n::G__GLUTEN_FREE_SKIP, rt::k(K + 1496).clone());
    rt::gset(n::G__GLUTEN_MAKING, rt::k(K + 1497).clone());
    rt::gset(n::G__gluten_free, rt::def(&SIG__gluten_free, vec![], self::_gluten_free));
    rt::gset(n::G_GLUTEN_FACT_DIET, rt::k(K + 1498).clone());
    rt::gset(n::G_GLUTEN_FACT_ASKS, rt::b(B::tuple, &[rt::add(&V::list({ let mut l2240: Vec<V> = Vec::new();
    for x2241 in rt::iter(&rt::g_checked(n::G_GLUTEN_FREE_ASKS, "GLUTEN_FREE_ASKS")?)? {
    let v_ask = x2241;
    if !!rt::contains(&rt::g_checked(n::G_GLUTEN_FACT_DIET, "GLUTEN_FACT_DIET")?, &v_ask)? { continue; }
    l2240.push(v_ask.clone());
    }
l2240 }), &rt::k(K + 1499).clone())?], &[])?);
    rt::gset(n::G_GLUTEN_FACT_FOODS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_MADE_OF, "MADE_OF")?], &[])?], &[])?);
    rt::gset(n::G_GLUTEN_FACT_SWAPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1500))?], &[])?);
    rt::gset(n::G_GLUTEN_FACT_NAMED_SWAP, rt::k(K + 1501).clone());
    rt::gset(n::G_GLUTEN_FACT_NOT_PLAIN, rt::k(K + 1502).clone());
    rt::gset(n::G_GLUTEN_FACT_OPENING, rt::pattern(rt::k(K + 1503), &V::Int(2))?);
    rt::gset(n::G_GLUTEN_FACT_MAKING, rt::pattern(rt::k(K + 1504), &V::Int(2))?);
    rt::gset(n::G_asks_a_gluten_fact, rt::def(&SIG_asks_a_gluten_fact, vec![], self::asks_a_gluten_fact));
    rt::gset(n::G__free_of_gluten_fact, rt::def(&SIG__free_of_gluten_fact, vec![], self::_free_of_gluten_fact));
    rt::gset(n::G__SWAP_VERDICTS, rt::k(K + 1505).clone());
    rt::gset(n::G_LACKS, rt::k(K + 1506).clone());
    rt::gset(n::G_REQUIRES, rt::k(K + 1507).clone());
    rt::gset(n::G_LACK_HEADS, rt::k(K + 1508).clone());
    rt::gset(n::G_LACK_NOUNS, rt::k(K + 1509).clone());
    rt::gset(n::G_LACK_SAID, V::tuple({ let mut l2242: Vec<V> = Vec::new();
    for x2243 in rt::iter(&rt::method(&rt::g_checked(n::G_LACK_NOUNS, "LACK_NOUNS")?, "items", &[], &[])?)? {
    let u2244 = rt::unpack(&x2243, 2)?;
    let v_name = u2244[0].clone();
    let v_nouns = u2244[1].clone();
    for x2245 in rt::iter(&rt::g_checked(n::G_LACK_HEADS, "LACK_HEADS")?)? {
    let v_head = x2245;
    for x2246 in rt::iter(&v_nouns)? {
    let v_noun = x2246;
    l2242.push(V::tuple(vec![v_name.clone(), rt::add(&rt::add(&v_head, rt::k(K + 10 /*   */))?, &v_noun)?]));
    }
    }
    }
l2242 }));
    rt::gset(n::G_LACK_ATTACHED, rt::k(K + 1510).clone());
    rt::gset(n::G__says_gone, rt::def(&SIG__says_gone, vec![], self::_says_gone));
    rt::gset(n::G__line, rt::def(&SIG__line, vec![], self::_line));
    rt::gset(n::G_missing, rt::def(&SIG_missing, vec![], self::missing));
    rt::gset(n::G_TURNS_DOWN, rt::k(K + 1511).clone());
    rt::gset(n::G_DECIDING, rt::k(K + 1512).clone());
    rt::gset(n::G__sentences, rt::def(&SIG__sentences, vec![], self::_sentences));
    rt::gset(n::G_unusable, rt::def(&SIG_unusable, vec![], self::unusable));
    rt::gset(n::G_NO_OVEN, rt::k(K + 1513).clone());
    rt::gset(n::G_NO_HOB, rt::k(K + 1514).clone());
    rt::gset(n::G_NO_BAKING, rt::k(K + 1515).clone());
    rt::gset(n::G__GRIDDLE_DOUGH, rt::k(K + 1516).clone());
    rt::gset(n::G__GRIDDLE_BATTER, rt::k(K + 1517).clone());
    rt::gset(n::G__GRIDDLE_WARM, rt::k(K + 1518).clone());
    rt::gset(n::G_GRIDDLE_BAKES, rt::pattern(&rt::add(&rt::add(rt::k(K + 1408 /* \\b(?: */), &rt::method(rt::k(K + 827 /* | */), "join", &[rt::add(&rt::add(&rt::g_checked(n::G__GRIDDLE_DOUGH, "_GRIDDLE_DOUGH")?, &rt::g_checked(n::G__GRIDDLE_BATTER, "_GRIDDLE_BATTER")?)?, &rt::g_checked(n::G__GRIDDLE_WARM, "_GRIDDLE_WARM")?)?], &[])?)?, rt::k(K + 774 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_GRIDDLE_DOUGH, rt::pattern(&rt::add(&rt::add(rt::k(K + 1408 /* \\b(?: */), &rt::method(rt::k(K + 827 /* | */), "join", &[rt::g_checked(n::G__GRIDDLE_DOUGH, "_GRIDDLE_DOUGH")?], &[])?)?, rt::k(K + 774 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_GRIDDLE_BATTER, rt::pattern(&rt::add(&rt::add(rt::k(K + 1408 /* \\b(?: */), &rt::method(rt::k(K + 827 /* | */), "join", &[rt::g_checked(n::G__GRIDDLE_BATTER, "_GRIDDLE_BATTER")?], &[])?)?, rt::k(K + 774 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G__GRIDDLE_TAIL, rt::k(K + 1519).clone());
    rt::gset(n::G__griddle_answer, rt::def(&SIG__griddle_answer, vec![], self::_griddle_answer));
    rt::gset(n::G_NO_OVEN_BREAD, rt::k(K + 1520).clone());
    rt::gset(n::G_NO_KETTLE, rt::k(K + 1521).clone());
    rt::gset(n::G_NO_OVEN_ONLY, rt::k(K + 1522).clone());
    rt::gset(n::G_NO_MICROWAVE, rt::k(K + 1523).clone());
    rt::gset(n::G_LISTING, rt::k(K + 1524).clone());
    rt::gset(n::G_COOKING_ASKS, rt::k(K + 1525).clone());
    rt::gset(n::G_SWEET_ASK, rt::pattern(rt::k(K + 1526), &V::Int(0))?);
    rt::gset(n::G_CROWD, rt::pattern(rt::k(K + 1527 /* \\b(?:[89]|1[0-9]|[2-9][0-9])\\b */), &V::Int(0))?);
    rt::gset(n::G_BREAD, rt::pattern(rt::k(K + 1528 /* \\b(?:bread|loaf|loaves|flatbread|naan|pitta|pita)\\b */), &V::Int(2))?);
    rt::gset(n::G_CAKEISH, rt::pattern(rt::k(K + 1529), &V::Int(2))?);
    rt::gset(n::G__asks_for_sweet, rt::def(&SIG__asks_for_sweet, vec![], self::_asks_for_sweet));
    rt::gset(n::G__no_baking, rt::def(&SIG__no_baking, vec![], self::_no_baking));
    rt::gset(n::G_PUDDING_IDEAS, rt::k(K + 1530).clone());
    rt::gset(n::G__pudding_ideas, rt::def(&SIG__pudding_ideas, vec![], self::_pudding_ideas));
    rt::gset(n::G_without, rt::def(&SIG_without, vec![], self::without));
    rt::gset(n::G_ONLY_ONE, rt::k(K + 1531).clone());
    rt::gset(n::G_HAVE_ONE, rt::k(K + 1532).clone());
    rt::gset(n::G_available, rt::def(&SIG_available, vec![], self::available));
    rt::gset(n::G__herbs_keep, rt::def(&SIG__herbs_keep, vec![], self::_herbs_keep));
    rt::gset(n::G_COOK_WORDS, rt::k(K + 1533).clone());
    rt::gset(n::G_NEEDS_DEFINITION, rt::b(B::frozenset, &[rt::k(K + 1534).clone()], &[])?);
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G_WORD_SUBJECT, rt::k(K + 1535).clone());
    rt::gset(n::G_NOT_A_COOKING_LINE, rt::k(K + 1536).clone());
    rt::gset(n::G_DEFINITION_WORDS, rt::k(K + 1537).clone());
    rt::gset(n::G__names_a_subject, rt::def(&SIG__names_a_subject, vec![], self::_names_a_subject));
    rt::gset(n::G__cook_word_hit, rt::def(&SIG__cook_word_hit, vec![], self::_cook_word_hit));
    rt::gset(n::G__cook_word, rt::def(&SIG__cook_word, vec![], self::_cook_word));
    rt::gset(n::G__MASH_NOT_THIS, rt::k(K + 1538).clone());
    rt::gset(n::G__NO_MEAT, rt::k(K + 1539).clone());
    rt::gset(n::G__BAKE_ALIASES, V::None);
    rt::gset(n::G__bake_aliases, rt::def(&SIG__bake_aliases, vec![], self::_bake_aliases));
    rt::gset(n::G__TIMING_ASKS, rt::k(K + 1540).clone());
    rt::gset(n::G__PANTRY_AS_WORDS, V::None);
    rt::gset(n::G__pantry_words, rt::def(&SIG__pantry_words, vec![], self::_pantry_words));
    rt::gset(n::G__bake_hits, rt::def(&SIG__bake_hits, vec![V::Undef, V::Bool(false)], self::_bake_hits));
    rt::gset(n::G__names_a_bake, rt::def(&SIG__names_a_bake, vec![], self::_names_a_bake));
    rt::gset(n::G__ALREADY_BAKED_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1541 /* leftover leftovers stale old yesterday already */))?], &[])?);
    rt::gset(n::G__ALREADY_BAKED_PHRASES, rt::k(K + 1542).clone());
    rt::gset(n::G__already_baked, rt::def(&SIG__already_baked, vec![], self::_already_baked));
    rt::gset(n::G__bake, rt::def(&SIG__bake, vec![V::Undef, V::Undef, V::None], self::_bake));
    rt::gset(n::G__NONSTICK_CLEAN, rt::k(K + 1543).clone());
    rt::gset(n::G__NONSTICK_KEEP, rt::k(K + 1544).clone());
    rt::gset(n::G__non_stick_pan, rt::def(&SIG__non_stick_pan, vec![], self::_non_stick_pan));
    rt::gset(n::G_TEA_METHOD_TEXT, rt::k(K + 1545).clone());
    rt::gset(n::G_TEA_POT_TEXT, rt::k(K + 1546).clone());
    rt::gset(n::G_TEA_ICED_TEXT, rt::k(K + 1547).clone());
    rt::gset(n::G_TEA_CLOUDY_TEXT, rt::k(K + 1548).clone());
    rt::gset(n::G_TEA_FAULT_TEXT, rt::k(K + 1549).clone());
    rt::gset(n::G_TEA_GREEN_TEXT, rt::k(K + 1550).clone());
    rt::gset(n::G_TEA_TWICE_TEXT, rt::k(K + 1551).clone());
    rt::gset(n::G__ASKS_WHAT_TO_HAVE, rt::pattern(rt::k(K + 1552), &V::Int(0))?);
    rt::gset(n::G__FOR_A_MEAL, rt::pattern(rt::k(K + 1553), &V::Int(0))?);
    rt::gset(n::G__tea_reply, rt::def(&SIG__tea_reply, vec![], self::_tea_reply));
    rt::gset(n::G__rice_time, rt::def(&SIG__rice_time, vec![], self::_rice_time));
    rt::gset(n::G__NO_YEAST, rt::k(K + 1554).clone());
    rt::gset(n::G__bread_rise_answer, rt::def(&SIG__bread_rise_answer, vec![], self::_bread_rise_answer));
    rt::gset(n::G__COFFEE_BITTER, rt::k(K + 1555).clone());
    rt::gset(n::G__COFFEE_SOUR, rt::k(K + 1556).clone());
    rt::gset(n::G__COFFEE_BURNT, rt::k(K + 1557).clone());
    rt::gset(n::G__coffee_fault, rt::def(&SIG__coffee_fault, vec![], self::_coffee_fault));
    rt::gset(n::G_LEAFY, rt::k(K + 1558).clone());
    rt::gset(n::G_LEAFY_AVOID, rt::k(K + 1559).clone());
    rt::gset(n::G__PAN_DISH, rt::k(K + 1560).clone());
    rt::gset(n::G__PAN_CLEAN, rt::k(K + 1561).clone());
    rt::gset(n::G__BURNT_PAN_REPLY, rt::k(K + 1562).clone());
    rt::gset(n::G__PAN_WORDS, rt::k(K + 1563).clone());
    rt::gset(n::G__REMOVAL_FROM_A_PAN, rt::k(K + 1564).clone());
    rt::gset(n::G__BURNT_ON_A_PAN, rt::add(&rt::g_checked(n::G__REMOVAL_FROM_A_PAN, "_REMOVAL_FROM_A_PAN")?, rt::k(K + 1565))?);
    rt::gset(n::G__burnt_on_the_pan, rt::def(&SIG__burnt_on_the_pan, vec![], self::_burnt_on_the_pan));
    rt::gset(n::G__BURNT_DISH_REPLY, rt::k(K + 913).clone());
    rt::gset(n::G__BURNT_MEAT, rt::k(K + 1566).clone());
    rt::gset(n::G__BURNT_MEAT_REPLY, rt::k(K + 1567).clone());
    rt::gset(n::G__BURNT_VEG, rt::k(K + 1568).clone());
    rt::gset(n::G__BURNT_VEG_REPLY, rt::k(K + 1569).clone());
    rt::gset(n::G__BURNT_BATTER, rt::k(K + 1570).clone());
    rt::gset(n::G__BURNT_BATTER_REPLY, rt::k(K + 1571).clone());
    rt::gset(n::G__BURNT_EATING_ASK, rt::k(K + 1572).clone());
    rt::gset(n::G__BURNT_EATING_REPLY, rt::k(K + 1573).clone());
    rt::gset(n::G__ROAST_PARTS, rt::k(K + 1574).clone());
    rt::gset(n::G__ROAST_PART_REPLY, rt::k(K + 1575).clone());
    rt::gset(n::G__burnt_dish, rt::def(&SIG__burnt_dish, vec![], self::_burnt_dish));
    rt::gset(n::G__BAKE_NOUNS, rt::k(K + 1576).clone());
    rt::gset(n::G__GRIME_WORDS, rt::k(K + 1577).clone());
    rt::gset(n::G__TIN_OR_OVEN, rt::k(K + 1578).clone());
    rt::gset(n::G__BURNT_ON, rt::k(K + 1579).clone());
    rt::gset(n::G__VESSEL_PHRASES, rt::pattern(rt::k(K + 1580), &V::Int(0))?);
    rt::gset(n::G__words_and_text, rt::def(&SIG__words_and_text, vec![], self::_words_and_text));
    rt::gset(n::G__says, rt::def(&SIG__says, vec![], self::_says));
    rt::gset(n::G__burnt_pan, rt::def(&SIG__burnt_pan, vec![], self::_burnt_pan));
    rt::gset(n::G__BAKED_BURNT, rt::k(K + 1581).clone());
    rt::gset(n::G__TIN_SIZE, rt::k(K + 1582).clone());
    rt::gset(n::G__TIN_FILL, rt::k(K + 1583).clone());
    rt::gset(n::G__TIN_LINE, rt::k(K + 1584).clone());
    rt::gset(n::G__TIN_GREASE, rt::k(K + 1585).clone());
    rt::gset(n::G__TIN_FRUIT, rt::k(K + 1586).clone());
    rt::gset(n::G__TIN_GREASE_WORDS, rt::k(K + 1587).clone());
    rt::gset(n::G__TIN_LINE_WORDS, rt::k(K + 1588).clone());
    rt::gset(n::G__TIN_FRUIT_WORDS, rt::k(K + 1589).clone());
    rt::gset(n::G__tin_answer, rt::def(&SIG__tin_answer, vec![], self::_tin_answer));
    rt::gset(n::G__CAKE_FAULT_WORDS, rt::k(K + 1590).clone());
    rt::gset(n::G__cake_fault, rt::def(&SIG__cake_fault, vec![], self::_cake_fault));
    rt::gset(n::G__PASTRY_SHRINK_WORDS, rt::k(K + 1591).clone());
    rt::gset(n::G__pastry_fault, rt::def(&SIG__pastry_fault, vec![], self::_pastry_fault));
    rt::gset(n::G__BAKE_PREVENTION, rt::k(K + 1592).clone());
    rt::gset(n::G__BAKE_BURNT, rt::k(K + 1593).clone());
    rt::gset(n::G__BAKE_BOTTOM, rt::pattern(rt::k(K + 1594 /* \\b(?:bottom|bottoms|underneath|underside|base of the tin)\\b */), &V::Int(2))?);
    rt::gset(n::G__BAKE_BOTTOM_REPLY, rt::k(K + 1595).clone());
    rt::gset(n::G__BAKE_STOP, rt::pattern(rt::k(K + 1596 /* \\b(?:stop|stops|prevent|avoid)\\b|\\bwhy\\b */), &V::Int(2))?);
    rt::gset(n::G__BAKE_DONE, rt::pattern(rt::k(K + 1597 /* \\b(?:burnt|burned|caught)\\b */), &V::Int(2))?);
    rt::gset(n::G__bake_burning, rt::def(&SIG__bake_burning, vec![], self::_bake_burning));
    rt::gset(n::G__burnt, rt::def(&SIG__burnt, vec![], self::_burnt));
    rt::gset(n::G__FRIED_GREASY, rt::k(K + 1598).clone());
    rt::gset(n::G__POT_GREASY, rt::k(K + 1599).clone());
    rt::gset(n::G__MEAT_GREASY, rt::k(K + 1600).clone());
    rt::gset(n::G__PASTRY_GREASY, rt::k(K + 1601).clone());
    rt::gset(n::G__greasy, rt::def(&SIG__greasy, vec![], self::_greasy));
    rt::gset(n::G__CUSTARD_NAMES, rt::k(K + 1602).clone());
    rt::gset(n::G__split, rt::def(&SIG__split, vec![], self::_split));
    rt::gset(n::G__UNDER_BAKE, rt::k(K + 1603).clone());
    rt::gset(n::G__UNDER_BREAD, rt::k(K + 1604).clone());
    rt::gset(n::G__UNDER_STARCH, rt::k(K + 1605).clone());
    rt::gset(n::G__UNDER_VEG, rt::k(K + 1606).clone());
    rt::gset(n::G__undercooked, rt::def(&SIG__undercooked, vec![], self::_undercooked));
    Ok(())
}

fn init_7() -> R<()> {
    rt::gset(n::G__DIP_FIXES, rt::k(K + 1607).clone());
    rt::gset(n::G__DIP_PLAIN, rt::k(K + 1608).clone());
    rt::gset(n::G_OIL_SMOKE_POINTS, rt::k(K + 1609).clone());
    rt::gset(n::G__BODY_PART, rt::pattern(rt::k(K + 1610), &V::Int(0))?);
    rt::gset(n::G__ONTO_A_PERSON, rt::k(K + 1611).clone());
    rt::gset(n::G__a_dish_with_a_heat, rt::def(&SIG__a_dish_with_a_heat, vec![], self::_a_dish_with_a_heat));
    rt::gset(n::G__fat_has_landed_on_a_person, rt::def(&SIG__fat_has_landed_on_a_person, vec![], self::_fat_has_landed_on_a_person));
    rt::gset(n::G__SOMETHING_IS_WRONG_WITH_THE_PAN, rt::k(K + 1612).clone());
    rt::gset(n::G__oil_smoking, rt::def(&SIG__oil_smoking, vec![], self::_oil_smoking));
    rt::gset(n::G__dip_fault, rt::def(&SIG__dip_fault, vec![], self::_dip_fault));
    rt::gset(n::G__SOGGY_BREAD, rt::k(K + 1613).clone());
    rt::gset(n::G__SOGGY_LEAF, rt::k(K + 1614).clone());
    rt::gset(n::G__soggy_lunch, rt::def(&SIG__soggy_lunch, vec![], self::_soggy_lunch));
    rt::gset(n::G__BAKE_FOLLOW_SHAPES, rt::k(K + 1615).clone());
    rt::gset(n::G__NEXT_SHAPES, rt::k(K + 1616).clone());
    rt::gset(n::G__USE_SHAPES, rt::k(K + 1617).clone());
    rt::gset(n::G__BAKE_KEEP_SHAPES, rt::k(K + 1618).clone());
    rt::gset(n::G__bake_keep_sentence, rt::def(&SIG__bake_keep_sentence, vec![], self::_bake_keep_sentence));
    rt::gset(n::G__bake_keep, rt::def(&SIG__bake_keep, vec![], self::_bake_keep));
    rt::gset(n::G__bake_follow, rt::def(&SIG__bake_follow, vec![], self::_bake_follow));
    rt::gset(n::G__BREAD_WORDS, rt::k(K + 1619).clone());
    rt::gset(n::G__GUMMY_CAKE, rt::k(K + 1620).clone());
    rt::gset(n::G__GUMMY_BREAD, rt::k(K + 1621).clone());
    rt::gset(n::G__gummy, rt::def(&SIG__gummy, vec![], self::_gummy));
    rt::gset(n::G__LISTED_ENTRIES, rt::import_from(crate::knowledge::cooking_entries::ID, "ENTRIES")?);
    rt::gset(n::G__NO_SUGAR, rt::import_from(crate::knowledge::cooking_entries::ID, "NO_SUGAR")?);
    rt::gset(n::G_ENTRIES, rt::b(B::list, &[rt::g_checked(n::G__LISTED_ENTRIES, "_LISTED_ENTRIES")?], &[])?);
    rt::gset(n::G__KINDS, rt::k(K + 1622).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[crate::knowledge::lookup::kinds_entries(&[rt::g_checked(n::G__KINDS, "_KINDS")?])?], &[])?;
    'l2248: for x2247 in rt::iter(&rt::g_checked(n::G__SWAP_VERDICTS, "_SWAP_VERDICTS")?)? {
        let w2249 = x2247;
        let u2249 = rt::unpack(&w2249, 3)?;
        rt::gset(n::G__offered, u2249[0].clone());
        rt::gset(n::G__replaced, u2249[1].clone());
        rt::gset(n::G__verdict, u2249[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 1623 /* uses-%s-for-%s */), &V::tuple(vec![rt::method(&rt::index(&rt::g_checked(n::G__offered, "_offered")?, &V::Int(0))?, "replace", &[rt::k(K + 10 /*   */).clone(), rt::k(K + 146 /* - */).clone()], &[])?, rt::method(&rt::index(&rt::g_checked(n::G__replaced, "_replaced")?, &V::Int(0))?, "replace", &[rt::k(K + 10 /*   */).clone(), rt::k(K + 146 /* - */).clone()], &[])?]))?, V::tuple(vec![rt::g_checked(n::G__offered, "_offered")?, rt::g_checked(n::G__replaced, "_replaced")?]), rt::g_checked(n::G__verdict, "_verdict")?, V::tuple({ let mut l2250: Vec<V> = Vec::new();
        for x2251 in rt::iter(&rt::g_checked(n::G__replaced, "_replaced")?)? {
        let v_name = x2251;
        l2250.push(rt::rem(rt::k(K + 1624 /* %s instead of */), &v_name)?);
        }
l2250 }), V::Int(2), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    rt::gset(n::G_FREEZER_WORDS, rt::k(K + 1625).clone());
    rt::gset(n::G_STILL_FROZEN_WORDS, rt::k(K + 1626).clone());
    rt::gset(n::G_COOKING_VERBS, rt::pattern(rt::k(K + 1627), &V::Int(0))?);
    rt::gset(n::G__already_cooked_is_the_question, rt::def(&SIG__already_cooked_is_the_question, vec![], self::_already_cooked_is_the_question));
    rt::gset(n::G_KEEP_WORDS, rt::k(K + 1628).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1629 /* gone-off-pot */).clone(), rt::k(K + 1630).clone(), rt::k(K + 1631).clone(), rt::k(K + 1632).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1633 /* keep-eggs */).clone(), V::tuple(vec![rt::k(K + 663).clone(), rt::g_checked(n::G_KEEP_WORDS, "KEEP_WORDS")?]), rt::k(K + 1634).clone(), rt::k(K + 1635).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1636 /* keep-egg-salad */).clone(), V::tuple(vec![rt::k(K + 1637).clone(), rt::add(&rt::g_checked(n::G_KEEP_WORDS, "KEEP_WORDS")?, rt::k(K + 1638))?]), rt::k(K + 1639).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1640 /* keep-boiled-eggs */).clone(), rt::k(K + 1641).clone(), rt::k(K + 1642).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1643).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_COOKED_WORDS, rt::k(K + 1644).clone());
    rt::gset(n::G_USE_UP_WORDS, rt::k(K + 1645).clone());
    rt::gset(n::G_COOKING_WORDS, rt::k(K + 1646).clone());
    rt::gset(n::G_STORING, rt::k(K + 1647).clone());
    rt::gset(n::G_KEEP_DATE_WORDS, rt::k(K + 1648).clone());
    rt::gset(n::G_KEEP_EXTRA_WORDS, { let mut d2252 = rt::Dict::default();
    for x2253 in rt::iter(rt::k(K + 1649))? {
    let v_food = x2253;
    let (a2252, b2252) = (v_food.clone(), rt::g_checked(n::G_KEEP_DATE_WORDS, "KEEP_DATE_WORDS")?);
    rt::dict_put(&mut d2252, a2252, b2252)?;
    }
V::dict(d2252) });
    rt::gset(n::G_MOULD_WORDS, rt::k(K + 1650).clone());
    rt::gset(n::G__SPOILT_WORDS, rt::k(K + 1651).clone());
    rt::gset(n::G_KEEP_STAND_DOWN, { let mut d2254 = rt::Dict::default();
rt::dict_put(&mut d2254, rt::k(K + 1652 /* garlic */).clone(), rt::k(K + 1653).clone())?;
rt::dict_put(&mut d2254, rt::k(K + 589 /* cheese */).clone(), rt::add(&rt::add(&rt::g_checked(n::G_STORING, "STORING")?, &rt::g_checked(n::G_MOULD_WORDS, "MOULD_WORDS")?)?, rt::k(K + 1654))?)?;
rt::dict_put(&mut d2254, rt::k(K + 1655 /* cream */).clone(), rt::add(&rt::g_checked(n::G__SPOILT_WORDS, "_SPOILT_WORDS")?, rt::k(K + 1656))?)?;
rt::dict_put(&mut d2254, rt::k(K + 713 /* avocado */).clone(), rt::g_checked(n::G__SPOILT_WORDS, "_SPOILT_WORDS")?)?;
rt::dict_put(&mut d2254, rt::k(K + 1657 /* mince */).clone(), rt::g_checked(n::G__SPOILT_WORDS, "_SPOILT_WORDS")?)?;
rt::dict_put(&mut d2254, rt::k(K + 290 /* ham */).clone(), rt::g_checked(n::G__SPOILT_WORDS, "_SPOILT_WORDS")?)?;
rt::dict_put(&mut d2254, rt::k(K + 1658 /* lemons */).clone(), rt::k(K + 1659).clone())?;
rt::dict_put(&mut d2254, rt::k(K + 1660 /* soup */).clone(), rt::add(&rt::add(rt::k(K + 1661), &rt::g_checked(n::G_MOULD_WORDS, "MOULD_WORDS")?)?, rt::k(K + 1662))?)?;
V::dict(d2254) });
    rt::gset(n::G_METHOD_WORDS, rt::k(K + 1663).clone());
    rt::gset(n::G_DONENESS, rt::k(K + 1664).clone());
    rt::gset(n::G_GREEN_SAFETY_WORDS, rt::k(K + 1665).clone());
    rt::gset(n::G_BAKED_LINE_WORDS, rt::k(K + 1666).clone());
    rt::gset(n::G__COOKED_KEEPING, rt::k(K + 1667).clone());
    rt::gset(n::G__KEEPING_ASK, rt::k(K + 1668).clone());
    'l2256: for x2255 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__row, x2255);
        if rt::eq_str(&rt::getattr(&rt::g_checked(n::G__row, "_row")?, "id")?, "fridge-life") {
            let w2261 = rt::add(&rt::getattr(&rt::g_checked(n::G__row, "_row")?, "avoid")?, &V::tuple({ let mut l2257: Vec<V> = Vec::new();
            for x2258 in rt::iter(&rt::g_checked(n::G_KEEPS, "KEEPS")?)? {
            let u2259 = rt::unpack(&x2258, 2)?;
            let v__names = u2259[0].clone();
            let v__ = u2259[1].clone();
            for x2260 in rt::iter(&v__names)? {
            let v__name = x2260;
            l2257.push(v__name.clone());
            }
            }
l2257 }))?;
            rt::setattr(&rt::g_checked(n::G__row, "_row")?, "avoid", w2261)?;
            let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1670 /* fridge-life-cooked */).clone(), V::tuple(vec![rt::g_checked(n::G__COOKED_KEEPING, "_COOKED_KEEPING")?, rt::g_checked(n::G__KEEPING_ASK, "_KEEPING_ASK")?]), rt::getattr(&rt::g_checked(n::G__row, "_row")?, "reply")?, rt::k(K + 1671).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
        }
    }
    rt::gset(n::G__A_BLANK_FILLER, rt::pattern(rt::k(K + 1672 /* \\b(?:stuff|junk|odds and ends)\\b */), &V::Int(0))?);
    rt::gset(n::G__a_food_and_not_a_blank, rt::def(&SIG__a_food_and_not_a_blank, vec![], self::_a_food_and_not_a_blank));
    rt::gset(n::G__OFF_ASK, rt::k(K + 1673).clone());
    rt::gset(n::G__OFF_THE_THING, rt::k(K + 1674).clone());
    Ok(())
}

fn init_8() -> R<()> {
    rt::gset(n::G_KEEP_AHEAD_OF_THE_GENERAL, rt::b(B::frozenset, &[rt::k(K + 1675).clone()], &[])?);
    'l2263: for x2262 in rt::iter(&rt::g_checked(n::G_KEEPS, "KEEPS")?)? {
        let w2264 = x2262;
        let u2264 = rt::unpack(&w2264, 2)?;
        rt::gset(n::G__names, u2264[0].clone());
        rt::gset(n::G__reply, u2264[1].clone());
        rt::gset(n::G__avoid, rt::add(&if rt::contains(&rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?, rt::k(K + 712 /* egg */))? { rt::g_checked(n::G_STORING, "STORING")? } else { rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_COOKED_WORDS, "COOKED_WORDS")?, &rt::g_checked(n::G_USE_UP_WORDS, "USE_UP_WORDS")?)?, &rt::g_checked(n::G_COOKING_WORDS, "COOKING_WORDS")?)?, &rt::g_checked(n::G_DONENESS, "DONENESS")?)?, &rt::g_checked(n::G_METHOD_WORDS, "METHOD_WORDS")?)? }, &rt::g_checked(n::G_BAKED_LINE_WORDS, "BAKED_LINE_WORDS")?)?);
        if rt::eq_str(&rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?, "potato") {
            rt::gset(n::G__avoid, rt::add(&rt::g_checked(n::G__avoid, "_avoid")?, &rt::g_checked(n::G_GREEN_SAFETY_WORDS, "GREEN_SAFETY_WORDS")?)?);
        }
        let mut y2265 = rt::g_checked(n::G__avoid, "_avoid")?;
        let z2265 = rt::add(&rt::add(&rt::method(&rt::g_checked(n::G_KEEP_STAND_DOWN, "KEEP_STAND_DOWN")?, "get", &[rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?, rt::k(K + 19).clone()], &[])?, &rt::g_checked(n::G_KEEP_QUALITY_WORDS, "KEEP_QUALITY_WORDS")?)?, &rt::g_checked(n::G__OFF_THE_THING, "_OFF_THE_THING")?)?;
        rt::iadd(&mut y2265, &z2265)?;
        rt::gset(n::G__avoid, y2265);
        rt::gset(n::G__key, rt::add(&rt::add(&rt::g_checked(n::G_KEEP_WORDS, "KEEP_WORDS")?, &rt::g_checked(n::G__OFF_ASK, "_OFF_ASK")?)?, &rt::method(&rt::g_checked(n::G_KEEP_EXTRA_WORDS, "KEEP_EXTRA_WORDS")?, "get", &[rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?, rt::k(K + 19).clone()], &[])?)?);
        rt::gset(n::G__bias, if rt::contains(&rt::g_checked(n::G_KEEP_AHEAD_OF_THE_GENERAL, "KEEP_AHEAD_OF_THE_GENERAL")?, &rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?)? { V::Int(2) } else { V::Int(1) });
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 1676 /* keep-%s */), &rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?)?, V::tuple(vec![rt::g_checked(n::G__names, "_names")?, rt::g_checked(n::G__key, "_key")?]), rt::g_checked(n::G__reply, "_reply")?, rt::g_checked(n::G__avoid, "_avoid")?, rt::g_checked(n::G__bias, "_bias")?, rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_food_and_not_a_blank), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    'l2267: for x2266 in rt::iter(&rt::g_checked(n::G_COOKED_KEEPS, "COOKED_KEEPS")?)? {
        let w2268 = x2266;
        let u2268 = rt::unpack(&w2268, 2)?;
        rt::gset(n::G__names, u2268[0].clone());
        rt::gset(n::G__reply, u2268[1].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 1677 /* cooked-keep-%s */), &rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?)?, V::tuple(vec![rt::g_checked(n::G__names, "_names")?, rt::add(&rt::add(&rt::g_checked(n::G_KEEP_WORDS, "KEEP_WORDS")?, rt::k(K + 1678))?, &rt::g_checked(n::G_FREEZER_WORDS, "FREEZER_WORDS")?)?]), rt::g_checked(n::G__reply, "_reply")?, rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_USE_UP_WORDS, "USE_UP_WORDS")?, rt::k(K + 1679))?, &rt::g_checked(n::G_STILL_FROZEN_WORDS, "STILL_FROZEN_WORDS")?)?, rt::k(K + 1680))?, &rt::g_checked(n::G_COOKED_KEEP_AVOID, "COOKED_KEEP_AVOID")?)?, V::Int(2), rt::g_checked(n::G_COOKED_KEEP_ASK, "COOKED_KEEP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_u = a[0].clone();
        Ok({ let o2269 = self::_already_cooked_is_the_question(&[v_u.clone()])?; if !rt::truthy(&o2269) { o2269 } else { self::_a_food_and_not_a_blank(&[v_u.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    rt::gset(n::G_KEEPS_COOKED, rt::k(K + 1681).clone());
    rt::gset(n::G_KEEPS_COOKED_WORDS, rt::add(&rt::g_checked(n::G_KEEP_WORDS, "KEEP_WORDS")?, rt::k(K + 1682))?);
    'l2271: for x2270 in rt::iter(&rt::g_checked(n::G_KEEPS_COOKED, "KEEPS_COOKED")?)? {
        let w2272 = x2270;
        let u2272 = rt::unpack(&w2272, 2)?;
        rt::gset(n::G__names, u2272[0].clone());
        rt::gset(n::G__reply, u2272[1].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 1683 /* keep- */), &rt::method(&rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?, "replace", &[rt::k(K + 10 /*   */).clone(), rt::k(K + 146 /* - */).clone()], &[])?)?, V::tuple(vec![rt::g_checked(n::G__names, "_names")?, rt::g_checked(n::G_KEEPS_COOKED_WORDS, "KEEPS_COOKED_WORDS")?]), rt::g_checked(n::G__reply, "_reply")?, rt::add(&rt::add(&rt::g_checked(n::G_USE_UP_WORDS, "USE_UP_WORDS")?, &rt::g_checked(n::G_DONENESS, "DONENESS")?)?, rt::k(K + 1684))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_food_and_not_a_blank), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    'l2274: for x2273 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__row, x2273);
        if rt::eq_str(&rt::getattr(&rt::g_checked(n::G__row, "_row")?, "id")?, "fridge-life") {
            let w2279 = rt::add(&rt::getattr(&rt::g_checked(n::G__row, "_row")?, "avoid")?, &V::tuple({ let mut l2275: Vec<V> = Vec::new();
            for x2276 in rt::iter(&rt::g_checked(n::G_KEEPS_COOKED, "KEEPS_COOKED")?)? {
            let u2277 = rt::unpack(&x2276, 2)?;
            let v__names = u2277[0].clone();
            let v__reply = u2277[1].clone();
            for x2278 in rt::iter(&v__names)? {
            let v__name = x2278;
            l2275.push(v__name.clone());
            }
            }
l2275 }))?;
            rt::setattr(&rt::g_checked(n::G__row, "_row")?, "avoid", w2279)?;
        }
    }
    rt::gset(n::G_LEFTOVER_IDEAS, rt::k(K + 1685).clone());
    rt::gset(n::G__NAMED_FOODS, rt::b(B::tuple, &[rt::b(B::sorted, &[V::set({ let mut t2280 = rt::Set::default();
    for x2281 in rt::iter(&rt::method(&rt::g_checked(n::G_PANTRY, "PANTRY")?, "values", &[], &[])?)? {
    let u2282 = rt::unpack(&x2281, 2)?;
    let v_aliases = u2282[0].clone();
    let v__reply = u2282[1].clone();
    for x2283 in rt::iter(&v_aliases)? {
    let v_word = x2283;
    let y2280 = v_word.clone();
    rt::set_put(&mut t2280, y2280)?;
    }
    }
t2280 })], &[])?], &[])?);
    rt::gset(n::G__FOODS_SAID, V::None);
    rt::gset(n::G__foods_said, rt::def(&SIG__foods_said, vec![], self::_foods_said));
    rt::gset(n::G_LEFTOVER_SOUP, rt::k(K + 1686).clone());
    rt::gset(n::G__leftover_meal_reply, rt::def(&SIG__leftover_meal_reply, vec![], self::_leftover_meal_reply));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1687 /* leftover-meal */).clone(), rt::k(K + 1688).clone(), rt::g(n::G__leftover_meal_reply), rt::add(rt::k(K + 1689), &rt::g_checked(n::G__NAMED_FOODS, "_NAMED_FOODS")?)?, V::Int(-2), rt::k(K + 1690).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_NOT_THIS_FOOD, rt::k(K + 1691).clone());
    rt::gset(n::G_PLANT_MILKS, rt::k(K + 1692).clone());
    rt::gset(n::G_LEFTOVER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1693 /* leftover leftovers cooked stale yesterday */))?], &[])?);
    rt::gset(n::G_LEFT_POINTER, rt::k(K + 1694).clone());
    rt::gset(n::G_LEFTOVER_PHRASES, rt::k(K + 1695).clone());
    rt::gset(n::G_COOKED_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1696))?], &[])?);
    rt::gset(n::G_JOINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1697 /* and or plus with also then & */))?], &[])?);
    rt::gset(n::G__words_just_before, rt::def(&SIG__words_just_before, vec![], self::_words_just_before));
    rt::gset(n::G_MEAL_CUES, rt::b(B::frozenset, &[rt::split(rt::k(K + 1698))?], &[])?);
    rt::gset(n::G_MEAL_WANTS, rt::k(K + 1699).clone());
    rt::gset(n::G_MEAL_PHRASES, rt::add(&rt::g_checked(n::G_MEAL_WANTS, "MEAL_WANTS")?, rt::k(K + 1700))?);
    rt::gset(n::G_BOUGHT_PHRASES, rt::k(K + 1701).clone());
    rt::gset(n::G_MEAL_ASK_PHRASES, rt::add(&rt::g_checked(n::G_MEAL_WANTS, "MEAL_WANTS")?, rt::k(K + 1702))?);
    rt::gset(n::G_FOOD_CUES, rt::b(B::frozenset, &[rt::split(rt::k(K + 1703))?], &[])?);
    rt::gset(n::G_NOT_MEAL_ASKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1704 /* how_long how_much how_often how why */))?], &[])?);
    rt::gset(n::G_USE_UP_ASKS, rt::k(K + 1705).clone());
    rt::gset(n::G_RESTRICTED_EATING, rt::k(K + 1706).clone());
    rt::gset(n::G_SUBSTITUTE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1707))?], &[])?);
    rt::gset(n::G_SUBSTITUTE_PHRASES, rt::k(K + 1708).clone());
    rt::gset(n::G_PROBLEM_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1709))?], &[])?);
    rt::gset(n::G_ACTIVITY_PHRASES, rt::k(K + 1710).clone());
    rt::gset(n::G_MAKING_IT_YOURSELF_PHRASES, rt::k(K + 1711).clone());
    rt::gset(n::G_ILLNESS_PHRASES, rt::k(K + 1712).clone());
    rt::gset(n::G_SICK_PHRASES, rt::k(K + 1713).clone());
    rt::gset(n::G_SICK_EAT_WORDS, rt::k(K + 1714).clone());
    rt::gset(n::G_PREVENTION_ASK, rt::pattern(rt::k(K + 1715), &V::Int(0))?);
    rt::gset(n::G_AWAY_FROM_HOME, rt::b(B::frozenset, &[rt::split(rt::k(K + 1716))?], &[])?);
    rt::gset(n::G__SICK_FROM_FOOD, rt::pattern(rt::k(K + 1717 /* \\b(?:ill|sick)\\s+(?:from|off)\\s+food\\b */), &V::Int(0))?);
    rt::gset(n::G_FOOD_SAFETY_RULES, rt::k(K + 1718).clone());
    rt::gset(n::G__eat_when_ill, rt::def(&SIG__eat_when_ill, vec![], self::_eat_when_ill));
    rt::gset(n::G_PROBLEM_PHRASES, rt::k(K + 1719).clone());
    rt::gset(n::G_EMPTY_PHRASES, rt::k(K + 1720).clone());
    rt::gset(n::G_EMPTY_ASK_PHRASES, rt::k(K + 1721).clone());
    rt::gset(n::G_MEAL_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1722))?], &[])?);
    rt::gset(n::G_PET_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1723 /* dog dogs cat cats puppy kitten hamster rabbit pet pets bird */))?], &[])?);
    rt::gset(n::G_EMPTY_KITCHEN, rt::k(K + 1724).clone());
    rt::gset(n::G__INGREDIENT_WORDS, V::dict(rt::Dict::default()));
    rt::gset(n::G__fold, rt::def(&SIG__fold, vec![], self::_fold));
    rt::gset(n::G__fold_meal_ideas, rt::def(&SIG__fold_meal_ideas, vec![], self::_fold_meal_ideas));
    let _ = self::_fold_meal_ideas(&[])?;
    'l2286: for x2285 in rt::iter(&rt::method(&rt::g_checked(n::G_PANTRY, "PANTRY")?, "items", &[], &[])?)? {
        let w2287 = x2285;
        let u2287 = rt::unpack(&w2287, 2)?;
        rt::gset(n::G__name, u2287[0].clone());
        let w2288 = u2287[1].clone();
        let u2288 = rt::unpack(&w2288, 2)?;
        rt::gset(n::G__aliases, u2288[0].clone());
        rt::gset(n::G__idea, u2288[1].clone());
        'l2290: for x2289 in rt::iter(&rt::g_checked(n::G__aliases, "_aliases")?)? {
            rt::gset(n::G__alias, x2289);
            let w2291 = rt::g_checked(n::G__name, "_name")?;
            rt::set_index(&rt::g_checked(n::G__INGREDIENT_WORDS, "_INGREDIENT_WORDS")?, &self::_fold(&[rt::g_checked(n::G__alias, "_alias")?])?, w2291)?;
        }
    }
    rt::gset(n::G__ALIASES_BY_LENGTH, rt::b(B::sorted, &[rt::generator({ let mut l2292: Vec<V> = Vec::new();
    for x2293 in rt::iter(&rt::method(&rt::g_checked(n::G_PANTRY, "PANTRY")?, "items", &[], &[])?)? {
    let u2294 = rt::unpack(&x2293, 2)?;
    let v__name = u2294[0].clone();
    let u2295 = rt::unpack(&u2294[1], 2)?;
    let v__aliases = u2295[0].clone();
    let v__idea = u2295[1].clone();
    for x2296 in rt::iter(&v__aliases)? {
    let v__alias = x2296;
    l2292.push(V::tuple(vec![rt::b(B::tuple, &[rt::split(&self::_fold(&[v__alias.clone()])?)?], &[])?, v__name.clone()]));
    }
    }
l2292 })], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pair = a[0].clone();
    Ok(rt::neg(&V::int(rt::len(&rt::index(&v_pair, &V::Int(0))?)?))?)
}) })])?);
    rt::gset(n::G__ALIAS_TEXT, { let mut d2297 = rt::Dict::default();
    for x2298 in rt::iter(&rt::method(&rt::g_checked(n::G_PANTRY, "PANTRY")?, "items", &[], &[])?)? {
    let u2299 = rt::unpack(&x2298, 2)?;
    let v__name = u2299[0].clone();
    let u2300 = rt::unpack(&u2299[1], 2)?;
    let v__aliases = u2300[0].clone();
    let v__idea = u2300[1].clone();
    for x2301 in rt::iter(&v__aliases)? {
    let v__alias = x2301;
    let (a2297, b2297) = (rt::b(B::tuple, &[rt::split(&self::_fold(&[v__alias.clone()])?)?], &[])?, v__alias.clone());
    rt::dict_put(&mut d2297, a2297, b2297)?;
    }
    }
V::dict(d2297) });
    Ok(())
}

fn init_9() -> R<()> {
    rt::gset(n::G_FORMS, rt::k(K + 1725).clone());
    rt::gset(n::G_OUT_ASKS, rt::k(K + 1726).clone());
    rt::gset(n::G_OUT_OF_FRESH, rt::k(K + 1727).clone());
    rt::gset(n::G_OUT_OF_FORM, { let mut d2302 = rt::Dict::default();
rt::dict_put(&mut d2302, rt::k(K + 1728 /* fresh */).clone(), rt::g_checked(n::G_OUT_OF_FRESH, "OUT_OF_FRESH")?)?;
rt::dict_put(&mut d2302, rt::k(K + 1729 /* tinned */).clone(), rt::k(K + 1730).clone())?;
rt::dict_put(&mut d2302, rt::k(K + 77 /* frozen */).clone(), rt::k(K + 1731).clone())?;
rt::dict_put(&mut d2302, rt::k(K + 1732 /* dried */).clone(), rt::k(K + 1733).clone())?;
rt::dict_put(&mut d2302, rt::k(K + 1734 /* jarred */).clone(), rt::k(K + 1735).clone())?;
V::dict(d2302) });
    rt::gset(n::G_FORM_ADVICE, rt::k(K + 1736).clone());
    rt::gset(n::G_FROZEN_MEAT, rt::k(K + 1737).clone());
    rt::gset(n::G_FROZEN_FRUIT, rt::k(K + 1738).clone());
    rt::gset(n::G_FRUIT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1739))?], &[])?);
    rt::gset(n::G__form_word, rt::def(&SIG__form_word, vec![], self::_form_word));
    rt::gset(n::G__form_swap, rt::def(&SIG__form_swap, vec![V::Undef, V::Undef, V::None], self::_form_swap));
    rt::gset(n::G_FORM_FOODS, rt::k(K + 1740).clone());
    rt::gset(n::G__FORM_FOOD_WORDS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::bit_or(&V::set({ let mut t2303 = rt::Set::default();
    for x2304 in rt::iter(&rt::g_checked(n::G_FORM_FOODS, "FORM_FOODS")?)? {
    let v_name = x2304;
    for x2305 in rt::iter(&rt::index(&rt::method(&rt::g_checked(n::G_PANTRY, "PANTRY")?, "get", &[v_name.clone(), rt::k(K + 1741).clone()], &[])?, &V::Int(0))?)? {
    let v_alias = x2305;
    for x2306 in rt::iter(&rt::split(&self::_fold(&[v_alias.clone()])?)?)? {
    let v_word = x2306;
    let y2303 = v_word.clone();
    rt::set_put(&mut t2303, y2303)?;
    }
    }
    }
t2303 }), &rt::b(B::set, &[rt::g_checked(n::G_FORM_FOODS, "FORM_FOODS")?], &[])?)?], &[])?], &[])?);
    rt::gset(n::G_FORM_SWAP_WORDS, rt::k(K + 1742).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1743 /* form-swap */).clone(), V::tuple(vec![V::tuple({ let mut l2307: Vec<V> = Vec::new();
    for x2308 in rt::iter(&rt::g_checked(n::G_FORMS, "FORMS")?)? {
    let u2309 = rt::unpack(&x2308, 2)?;
    let v__form = u2309[0].clone();
    let v_names = u2309[1].clone();
    for x2310 in rt::iter(&v_names)? {
    let v_word = x2310;
    if !!rt::eq_str(&v_word, "canned") { continue; }
    l2307.push(v_word.clone());
    }
    }
l2307 }), rt::g_checked(n::G_FORM_SWAP_WORDS, "FORM_SWAP_WORDS")?]), rt::g(n::G__form_swap), rt::k(K + 1745).clone(), V::Int(0), rt::g_checked(n::G__SWAP_ASK, "_SWAP_ASK")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_NEGATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1746))?], &[])?);
    rt::gset(n::G_RULING_OUT_PHRASES, rt::k(K + 1747).clone());
    rt::gset(n::G_REFUSAL_REACH, V::Int(6));
    rt::gset(n::G_CLAUSE_BREAK, rt::b(B::frozenset, &[rt::split(rt::k(K + 1748))?], &[])?);
    rt::gset(n::G__refused_before, rt::def(&SIG__refused_before, vec![], self::_refused_before));
    rt::gset(n::G_FOOD_CLASSES, rt::k(K + 1749).clone());
    rt::gset(n::G_DIETS, rt::k(K + 1750).clone());
    rt::gset(n::G_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1751))?], &[])?);
    rt::gset(n::G__DIET_WORDS, rt::freeze({ let mut t2311 = rt::Set::default();
    for x2312 in rt::iter(&rt::g_checked(n::G_DIETS, "DIETS")?)? {
    let u2313 = rt::unpack(&x2312, 2)?;
    let v__cues = u2313[0].clone();
    let v__ruled = u2313[1].clone();
    for x2314 in rt::iter(&v__cues)? {
    let v__cue = x2314;
    for x2315 in rt::iter(&rt::split(&v__cue)?)? {
    let v_word = x2315;
    let y2311 = v_word.clone();
    rt::set_put(&mut t2311, y2311)?;
    }
    }
    }
t2311 }));
    rt::gset(n::G_NEGATION_REACH, V::Int(3));
    rt::gset(n::G_COOKED_REACH, V::Int(3));
    rt::gset(n::G_SOFTENED, rt::b(B::frozenset, &[rt::split(rt::k(K + 1752 /* much many sure enough lots lot bit little some just only */))?], &[])?);
    rt::gset(n::G_EVENT_HEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1753))?], &[])?);
    rt::gset(n::G__renamed_by_an_event, rt::def(&SIG__renamed_by_an_event, vec![], self::_renamed_by_an_event));
    rt::gset(n::G__READ_FOR_INGREDIENTS, V::dict(rt::Dict::default()));
    rt::gset(n::G__READ_FOR_INGREDIENTS_KEEP, V::Int(4000));
    rt::gset(n::G__named_ingredients, rt::def(&SIG__named_ingredients, vec![], self::_named_ingredients));
    rt::gset(n::G__work_out_ingredients, rt::def(&SIG__work_out_ingredients, vec![], self::_work_out_ingredients));
    rt::gset(n::G_REFUSAL_JOINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1754 /* or and nor either plus also both */))?], &[])?);
    rt::gset(n::G__on_a_list_already_ruled_out, rt::def(&SIG__on_a_list_already_ruled_out, vec![], self::_on_a_list_already_ruled_out));
    rt::gset(n::G_diet_exclusions, rt::def(&SIG_diet_exclusions, vec![], self::diet_exclusions));
    rt::gset(n::G_WITHOUT, rt::k(K + 1755).clone());
    let _ = rt::method(&rt::g_checked(n::G_WITHOUT, "WITHOUT")?, "pop", &[rt::k(K + 1756 /* potato_wedges */).clone()], &[])?;
    rt::gset(n::G__is_food_list, rt::def(&SIG__is_food_list, vec![], self::_is_food_list));
    rt::gset(n::G_ingredients, rt::def(&SIG_ingredients, vec![], self::ingredients));
    rt::gset(n::G_negated_ingredients, rt::def(&SIG_negated_ingredients, vec![], self::negated_ingredients));
    rt::gset(n::G__mentions, rt::def(&SIG__mentions, vec![], self::_mentions));
    rt::gset(n::G_cooked_ingredients, rt::def(&SIG_cooked_ingredients, vec![], self::cooked_ingredients));
    rt::gset(n::G_MEAT_SWAPS, rt::k(K + 1757).clone());
    rt::gset(n::G__VEG_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1758 /* vegetarian vegetarians veggie veggies vegan vegans */))?], &[])?);
    rt::gset(n::G__VEG_PHRASES, rt::k(K + 1759).clone());
    rt::gset(n::G__VEG_GUESTS, rt::pattern(rt::k(K + 1760), &V::Int(0))?);
    rt::gset(n::G__VEG_DINNER, rt::k(K + 1761).clone());
    rt::gset(n::G__VEG_DINNER_CHEAP, rt::k(K + 1762 /*  Both cost about 50p a head. */).clone());
    rt::gset(n::G__VEG_ELSEWHERE, rt::pattern(rt::k(K + 1763), &V::Int(0))?);
    rt::gset(n::G__SELF_VEG, rt::pattern(rt::k(K + 1764), &V::Int(0))?);
    rt::gset(n::G__plain_words, rt::def(&SIG__plain_words, vec![], self::_plain_words));
    rt::gset(n::G__veg_dinner, rt::def(&SIG__veg_dinner, vec![V::Undef, V::Bool(false)], self::_veg_dinner));
    rt::gset(n::G__diet, rt::def(&SIG__diet, vec![], self::_diet));
    rt::gset(n::G__recent_user_turns, rt::def(&SIG__recent_user_turns, vec![V::Undef, V::Int(4)], self::_recent_user_turns));
    rt::gset(n::G__diet_from_turns, rt::def(&SIG__diet_from_turns, vec![], self::_diet_from_turns));
    rt::gset(n::G__BARE_NO_CUES, rt::b(B::frozenset, &[rt::k(K + 1765).clone()], &[])?);
    rt::gset(n::G_SHORTAGE_AFTER, rt::b(B::frozenset, &[rt::k(K + 1766).clone()], &[])?);
    rt::gset(n::G__refused_foods, rt::def(&SIG__refused_foods, vec![V::Undef, V::Bool(false)], self::_refused_foods));
    rt::gset(n::G_refused_foods, rt::def(&SIG_refused_foods, vec![], self::refused_foods));
    rt::gset(n::G_DINNER_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1767))?], &[])?);
    rt::gset(n::G_NOT_A_DINNER_LIMIT, rt::b(B::frozenset, &[rt::k(K + 1768).clone()], &[])?);
    rt::gset(n::G_AND_NO, rt::k(K + 1769).clone());
    rt::gset(n::G_DINNER_NAMED, rt::b(B::frozenset, &[rt::split(rt::k(K + 1770))?], &[])?);
    rt::gset(n::G_SHORTAGE_WORDS, rt::k(K + 1771).clone());
    rt::gset(n::G_LUNCH_AND_BREAKFAST, rt::b(B::frozenset, &[rt::split(rt::k(K + 1772 /* lunch lunches breakfast brunch lunchbox lunchboxes */))?], &[])?);
    rt::gset(n::G__STAND_IN_ASK, rt::k(K + 1773).clone());
    rt::gset(n::G__STAND_IN_USE, rt::pattern(rt::k(K + 1774), &V::Int(0))?);
    rt::gset(n::G_asks_for_a_stand_in, rt::def(&SIG_asks_for_a_stand_in, vec![], self::asks_for_a_stand_in));
    rt::gset(n::G_a_dinner_without, rt::def(&SIG_a_dinner_without, vec![V::Undef, V::None], self::a_dinner_without));
    rt::gset(n::G__REFUSAL_CUES, rt::b(B::frozenset, &[rt::k(K + 1775).clone()], &[])?);
    rt::gset(n::G__REFUSAL_JOINERS, rt::b(B::frozenset, &[rt::k(K + 1776).clone()], &[])?);
    rt::gset(n::G__REFUSAL_FILLER, rt::b(B::frozenset, &[rt::k(K + 1777).clone()], &[])?);
    rt::gset(n::G__dishes_without, rt::def(&SIG__dishes_without, vec![], self::_dishes_without));
    rt::gset(n::G__best_dish, rt::def(&SIG__best_dish, vec![V::Undef, rt::k(K + 19).clone(), rt::k(K + 19).clone(), rt::k(K + 19).clone(), rt::k(K + 1 /*  */).clone()], self::_best_dish));
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 658 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G__served_without, rt::def(&SIG__served_without, vec![], self::_served_without));
    rt::gset(n::G__without_the_trimmings, rt::def(&SIG__without_the_trimmings, vec![], self::_without_the_trimmings));
    rt::gset(n::G_dish, rt::def(&SIG_dish, vec![V::Undef, rt::k(K + 19).clone(), V::None], self::dish));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1778 /* eat-when-ill */).clone(), V::tuple(vec![rt::g_checked(n::G_SICK_PHRASES, "SICK_PHRASES")?, rt::g_checked(n::G_SICK_EAT_WORDS, "SICK_EAT_WORDS")?]), rt::g(n::G__eat_when_ill), rt::add(rt::k(K + 1779), &rt::g_checked(n::G_TOOTH_OR_GUM, "TOOTH_OR_GUM")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__WHAT_IS_IT, rt::pattern(rt::k(K + 1780), &V::Int(0))?);
    rt::gset(n::G__reads_as_news, rt::def(&SIG__reads_as_news, vec![V::Undef, rt::k(K + 1 /*  */).clone()], self::_reads_as_news));
    rt::gset(n::G__CHOICE_WORDS, rt::k(K + 1781).clone());
    rt::gset(n::G__COOKING_MEDIUM, rt::k(K + 1782).clone());
    rt::gset(n::G__ANY_FOOD_TEXT, V::None);
    rt::gset(n::G__any_food_text, rt::def(&SIG__any_food_text, vec![], self::_any_food_text));
    rt::gset(n::G__a_choice_of_foods, rt::def(&SIG__a_choice_of_foods, vec![], self::_a_choice_of_foods));
    rt::gset(n::G_meal, rt::def(&SIG_meal, vec![V::Undef, V::Bool(false), V::None, V::None, V::None, V::None, rt::k(K + 19).clone(), V::Bool(false)], self::meal));
    rt::gset(n::G__meal_texts, rt::def(&SIG__meal_texts, vec![], self::_meal_texts));
    rt::gset(n::G__MEAL_TEXTS, self::_meal_texts(&[])?);
    rt::gset(n::G__MEAL_METHODS, V::tuple({ let mut l2317: Vec<V> = Vec::new();
    for x2318 in rt::iter(&rt::g_checked(n::G__MEAL_TEXTS, "_MEAL_TEXTS")?)? {
    let v_text = x2318;
    if !rt::contains(&v_text, rt::k(K + 688 /* :  */))? { continue; }
    l2317.push(rt::index(&rt::method(&v_text, "partition", &[rt::k(K + 688 /* :  */).clone()], &[])?, &V::Int(2))?);
    }
l2317 }));
    rt::gset(n::G__is_meal_answer, rt::def(&SIG__is_meal_answer, vec![], self::_is_meal_answer));
    rt::gset(n::G__NUMBER_WORD, rt::k(K + 1783).clone());
    rt::gset(n::G__TIMING, rt::pattern(&rt::rem(rt::k(K + 1784), &V::tuple(vec![rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?, rt::g_checked(n::G__NUMBER_WORD, "_NUMBER_WORD")?]))?, &V::Int(2))?);
    rt::gset(n::G__BACK_REFERENCE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1785))?], &[])?);
    rt::gset(n::G__WORD, rt::pattern(rt::k(K + 190 /* [a-z']+ */), &V::Int(0))?);
    rt::gset(n::G__KEEP_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1786))?], &[])?);
    rt::gset(n::G__KEEP_TIME, rt::pattern(&rt::rem(rt::k(K + 1787), &rt::getattr(&rt::g_checked(n::G__TIMING, "_TIMING")?, "pattern")?)?, &V::Int(2))?);
    rt::gset(n::G__KEEP_TIME_ASK, rt::pattern(rt::k(K + 1788 /* \\bhow (?:long|many (?:days?|weeks?|hours?|months?))\\b */), &V::Int(2))?);
    rt::gset(n::G__COOKING_SENSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1789))?], &[])?);
    rt::gset(n::G_COOKED_KEEPING, rt::k(K + 1790).clone());
    rt::gset(n::G__SPEAKS_OF_KEEPING, rt::pattern(rt::k(K + 1791), &V::Int(2))?);
    rt::gset(n::G_speaks_of_keeping, rt::def(&SIG_speaks_of_keeping, vec![], self::speaks_of_keeping));
    rt::gset(n::G_keeping_ask, rt::def(&SIG_keeping_ask, vec![], self::keeping_ask));
    rt::gset(n::G__TOTAL_TIME, rt::pattern(rt::k(K + 1792), &V::Int(2))?);
    rt::gset(n::G__RECIPE_STEP, rt::pattern(rt::k(K + 1793), &V::Int(2))?);
    rt::gset(n::G__the_answer_names_a_food, rt::def(&SIG__the_answer_names_a_food, vec![], self::_the_answer_names_a_food));
    Ok(())
}

fn init_10() -> R<()> {
    rt::gset(n::G_keeping_followup, rt::def(&SIG_keeping_followup, vec![], self::keeping_followup));
    rt::gset(n::G_timing_followup, rt::def(&SIG_timing_followup, vec![], self::timing_followup));
    rt::gset(n::G__RECIPE_ASK, rt::k(K + 1794).clone());
    rt::gset(n::G__RECIPE_ASK_WORDS, rt::pattern(&rt::add(&rt::add(rt::k(K + 1795 /* (?<![a-z])(?: */), &rt::join(rt::k(K + 827 /* | */), { let mut l2319: Vec<V> = Vec::new();
    for x2320 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G__RECIPE_ASK, "_RECIPE_ASK")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_one = x2320;
    l2319.push(rt::b(B::re_escape, &[v_one.clone()], &[])?);
    }
l2319 })?)?, rt::k(K + 1796 /* )(?![a-z]) */))?, &V::Int(0))?);
    rt::gset(n::G__DISH_ON_ITS_OWN_FILLER, rt::b(B::frozenset, &[rt::k(K + 1797).clone()], &[])?);
    rt::gset(n::G__this_line_only, rt::def(&SIG__this_line_only, vec![], self::_this_line_only));
    rt::gset(n::G__names_nothing_but_the_dish, rt::def(&SIG__names_nothing_but_the_dish, vec![], self::_names_nothing_but_the_dish));
    rt::gset(n::G__WANT_PHRASES, rt::pattern(rt::k(K + 1798), &V::Int(0))?);
    rt::gset(n::G__WANT_ACTION, rt::pattern(rt::k(K + 1799), &V::Int(0))?);
    rt::gset(n::G__WANT_TO_COOK, rt::pattern(rt::k(K + 1800), &V::Int(0))?);
    rt::gset(n::G__WANT_TO_LEARN_COOK, rt::pattern(rt::k(K + 1801), &V::Int(0))?);
    rt::gset(n::G__wants_the_dish, rt::def(&SIG__wants_the_dish, vec![], self::_wants_the_dish));
    rt::gset(n::G__RECIPE_NOT_THIS, rt::pattern(rt::k(K + 1802), &V::Int(0))?);
    rt::gset(n::G__RECIPE_ANSWERS, rt::k(K + 1803).clone());
    rt::gset(n::G__recipe_only_when_asked_for_this, rt::def(&SIG__recipe_only_when_asked_for_this, vec![V::Undef, rt::k(K + 19).clone(), V::Bool(false)], self::_recipe_only_when_asked_for_this));
    rt::gset(n::G__RECIPE_KEEPING, rt::pattern(rt::k(K + 1804), &V::Int(0))?);
    rt::gset(n::G__RECIPE_COOKING, rt::pattern(rt::k(K + 1805), &V::Int(0))?);
    rt::gset(n::G__RECIPE_GROWING_WORDS, rt::k(K + 1806).clone());
    rt::gset(n::G_ANNOUNCED_DISH, rt::k(K + 1807).clone());
    rt::gset(n::G__A_POT_ALREADY_MADE, rt::pattern(rt::k(K + 1808), &V::Int(2))?);
    rt::gset(n::G__a_made_pot_is_not_its_recipe, rt::def(&SIG__a_made_pot_is_not_its_recipe, vec![], self::_a_made_pot_is_not_its_recipe));
    rt::gset(n::G__RECIPE_FAULT_WORDS, rt::k(K + 1809).clone());
    'l2322: for x2321 in rt::iter(&rt::g_checked(n::G_RECIPES, "RECIPES")?)? {
        let w2323 = x2321;
        let u2323 = rt::unpack(&w2323, 4)?;
        rt::gset(n::G__names, u2323[0].clone());
        rt::gset(n::G__key, u2323[1].clone());
        rt::gset(n::G__reply, u2323[2].clone());
        rt::gset(n::G__avoid, u2323[3].clone());
        rt::gset(n::G__alone, rt::def(&SIG__alone, vec![V::Undef, rt::b(B::tuple, &[rt::g_checked(n::G__names, "_names")?], &[])?], self::_alone));
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 1810 /* recipe- */), &rt::method(&rt::index(&rt::g_checked(n::G__key, "_key")?, &V::Int(0))?, "replace", &[rt::k(K + 10 /*   */).clone(), rt::k(K + 146 /* - */).clone()], &[])?)?, V::tuple(vec![rt::g_checked(n::G__names, "_names")?, rt::g_checked(n::G__RECIPE_ASK, "_RECIPE_ASK")?]), self::_recipe_only_when_asked_for_this(&[rt::g_checked(n::G__reply, "_reply")?, rt::g_checked(n::G__names, "_names")?, V::Bool(rt::eq_str(&rt::index(&rt::g_checked(n::G__key, "_key")?, &V::Int(0))?, "soda bread"))])?, rt::add(&rt::add(&rt::add(&rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G__avoid, "_avoid")?], &[])?, &rt::g_checked(n::G__RECIPE_FAULT_WORDS, "_RECIPE_FAULT_WORDS")?)?, &rt::g_checked(n::G__RECIPE_GROWING_WORDS, "_RECIPE_GROWING_WORDS")?)?, &rt::g_checked(n::G__NO_SUGAR, "_NO_SUGAR")?)?, &rt::g_checked(n::G_ANNOUNCED_DISH, "ANNOUNCED_DISH")?)?, if rt::contains(rt::k(K + 1812), &rt::index(&rt::g_checked(n::G__key, "_key")?, &V::Int(0))?)? { V::Int(2) } else { if rt::eq_str(&rt::index(&rt::g_checked(n::G__key, "_key")?, &V::Int(0))?, "sandwich") { V::Int(1) } else { V::Int(0) } }, rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G__RECIPE_ASK, "_RECIPE_ASK")?], &[])?, &rt::b(B::tuple, &[rt::g_checked(n::G__names, "_names")?], &[])?)?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_made_pot_is_not_its_recipe), V::tuple(vec![rt::g(n::G__alone)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    rt::gset(n::G__USE_UP_WORDS, rt::k(K + 1814).clone());
    rt::gset(n::G__PANTRY_FOODS, rt::b(B::frozenset, &[rt::add(&V::list({ let mut l2324: Vec<V> = Vec::new();
    for x2325 in rt::iter(&rt::method(&rt::g_checked(n::G_PANTRY, "PANTRY")?, "values", &[], &[])?)? {
    let u2326 = rt::unpack(&x2325, 2)?;
    let v_aliases = u2326[0].clone();
    let v__reply = u2326[1].clone();
    for x2327 in rt::iter(&v_aliases)? {
    let v_alias = x2327;
    l2324.push(self::_fold(&[v_alias.clone()])?);
    }
    }
l2324 }), &V::list({ let mut l2328: Vec<V> = Vec::new();
    for x2329 in rt::iter(&rt::g_checked(n::G_PANTRY, "PANTRY")?)? {
    let v_name = x2329;
    l2328.push(self::_fold(&[v_name.clone()])?);
    }
l2328 }))?], &[])?);
    rt::gset(n::G_names_a_dish, rt::def(&SIG_names_a_dish, vec![], self::names_a_dish));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1815 /* blind-bake */).clone(), rt::k(K + 1816).clone(), rt::k(K + 1817).clone(), rt::k(K + 1818).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1819 /* season-pan */).clone(), rt::k(K + 1820).clone(), rt::k(K + 1821).clone(), rt::k(K + 1822).clone(), V::Int(0), rt::k(K + 1823).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_POINT_BACK, rt::k(K + 1824).clone());
    rt::gset(n::G_POINT_BACK_BARE, rt::b(B::frozenset, &[rt::k(K + 1825).clone()], &[])?);
    rt::gset(n::G_THE_FOOD_OR_THE_MEAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 1826))?], &[])?);
    rt::gset(n::G_POINT_BACK_OBJECT, rt::pattern(rt::k(K + 1827 /* \\b(?:for|about|on)\\s+(.+)$ */), &V::Int(2))?);
    rt::gset(n::G__ideas_are_for_something_else, rt::def(&SIG__ideas_are_for_something_else, vec![], self::_ideas_are_for_something_else));
    rt::gset(n::G_PAIRING_WORDS, rt::k(K + 1828).clone());
    rt::gset(n::G_SECOND_IDEA, rt::k(K + 1829).clone());
    rt::gset(n::G_POINT_BACK_STOP, rt::k(K + 1830).clone());
    rt::gset(n::G_recent_replies, rt::def(&SIG_recent_replies, vec![V::Undef, V::Int(2)], self::recent_replies));
    rt::gset(n::G__words_of, rt::def(&SIG__words_of, vec![], self::_words_of));
    rt::gset(n::G__food_before, rt::def(&SIG__food_before, vec![], self::_food_before));
    rt::gset(n::G_pointed, rt::def(&SIG_pointed, vec![], self::pointed));
    rt::gset(n::G__PLANNED_FOOD, rt::k(K + 1831).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1832 /* meal-prep */).clone(), rt::k(K + 1833).clone(), rt::k(K + 1834).clone(), rt::k(K + 1835).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1836 /* plan-the-week */).clone(), rt::k(K + 1837).clone(), rt::k(K + 1838).clone(), rt::k(K + 1839).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1840 /* food-waste */).clone(), rt::k(K + 1841).clone(), rt::k(K + 1842).clone(), rt::k(K + 1843).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_SCALE_DOWN, rt::k(K + 1844).clone());
    rt::gset(n::G_SCALE_UP, rt::k(K + 1845).clone());
    rt::gset(n::G_SCALE_UP_WORDS, rt::k(K + 1846).clone());
    rt::gset(n::G__scaling_reply, rt::def(&SIG__scaling_reply, vec![], self::_scaling_reply));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1847 /* halve-a-recipe */).clone(), rt::k(K + 1848).clone(), rt::g(n::G__scaling_reply), rt::k(K + 1849).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1850 /* cook-for-one */).clone(), rt::k(K + 1851).clone(), rt::k(K + 1852).clone(), rt::k(K + 1853).clone(), V::Int(1), rt::k(K + 1854).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_11() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1855 /* more-vegetables */).clone(), rt::k(K + 1856).clone(), rt::g(n::G__more_veg), rt::k(K + 1857).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1858 /* freeze-meals */).clone(), rt::k(K + 1859).clone(), rt::k(K + 1860).clone(), rt::k(K + 1861).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1862 /* guests-cheap */).clone(), rt::k(K + 1863).clone(), rt::k(K + 1864).clone(), rt::k(K + 1865).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1866 /* mussels-unopened */).clone(), rt::k(K + 1867).clone(), rt::k(K + 1868).clone(), rt::k(K + 1869).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__TAIL_ENTRIES, rt::import_from(crate::knowledge::cooking_more::ID, "ENTRIES")?);
    rt::gset(n::G_PLAN_KEYS, rt::import_from(crate::knowledge::cooking_more::ID, "PLAN_KEYS")?);
    rt::gset(n::G_asks_a_food_fact, rt::import_from(crate::knowledge::cooking_more::ID, "asks_a_food_fact")?);
    rt::gset(n::G_first_plan, rt::import_from(crate::knowledge::cooking_more::ID, "first_plan")?);
    rt::gset(n::G_follow_up, rt::import_from(crate::knowledge::cooking_more::ID, "follow_up")?);
    rt::gset(n::G_minutes_said, rt::import_from(crate::knowledge::cooking_more::ID, "minutes_said")?);
    rt::gset(n::G_plan_recent, rt::import_from(crate::knowledge::cooking_more::ID, "plan_recent")?);
    rt::gset(n::G_remembered, rt::import_from(crate::knowledge::cooking_more::ID, "remembered")?);
    rt::gset(n::G_wants, rt::import_from(crate::knowledge::cooking_more::ID, "wants")?);
    rt::gset(n::G__clean, rt::import_from(crate::knowledge::cooking_more::ID, "_clean")?);
    rt::gset(n::G__said_words, rt::import_from(crate::knowledge::cooking_more::ID, "_said_words")?);
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[rt::g_checked(n::G__TAIL_ENTRIES, "_TAIL_ENTRIES")?], &[])?;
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
    init_8()?;
    init_9()?;
    init_10()?;
    init_11()?;
    Ok(())
}
