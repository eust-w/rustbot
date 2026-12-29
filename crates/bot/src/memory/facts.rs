//! Generated from `bot/memory/facts.py` by tools/py2rs.py.
//!
//! Facts about the user, pulled out of what they say. The conversation lane owns this file.
//!
//! `extract(text)` returns only the facts a line clearly states, e.g.
//! {"name": "Jess", "job": "nurse", "city": "Leeds", "allergies": ["nuts"]}.
//! Callers merge the result into memory["user"] with bot.memory.remember(), which keeps an
//! ordered log so the bot can answer "what did I say my name was?" and "which city did I say
//! first?". Nothing here replies; it is data extraction only.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 316;
const K: u32 = 57179;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 25202;
    pub const G_breeds: u32 = 25203;
    pub const G_lexicon: u32 = 25204;
    pub const G_normalize: u32 = 25205;
    pub const G_EMOTION_WORDS: u32 = 25206;
    pub const G_VERB_FORMS: u32 = 25207;
    pub const G_STRONG: u32 = 25208;
    pub const G_PHRASES: u32 = 25209;
    pub const G_WORD_NUMBERS: u32 = 25210;
    pub const G_CONDITIONS: u32 = 25211;
    pub const G_the_name_in: u32 = 25212;
    pub const G_taste: u32 = 25213;
    pub const G_TAIL_OFF: u32 = 25214;
    pub const G_NOT_NAMES: u32 = 25215;
    pub const G_NAME_TAIL_MIN: u32 = 25216;
    pub const G_NAMES_THAT_LOOK_LIKE_STATES: u32 = 25217;
    pub const G_NOT_NAMES_EXTRA: u32 = 25218;
    pub const G_NOT_A_NAME_FEELING: u32 = 25219;
    pub const G_NOT_A_NAME_LAUGH: u32 = 25220;
    pub const G_CONDITIONS_OF_THE_MIND: u32 = 25221;
    pub const G__health_words: u32 = 25222;
    pub const G_NOT_A_NAME_ILLNESS: u32 = 25223;
    pub const G_NOT_A_NAME_TRAIT: u32 = 25224;
    pub const G_NOT_A_NAME_DESCRIBING: u32 = 25225;
    pub const G_NOT_A_NAME_CONDITION: u32 = 25226;
    pub const G_NOT_A_NAME_STATE: u32 = 25227;
    pub const G_NAME_FILLER: u32 = 25228;
    pub const G_NAME_FILLER_PHRASES: u32 = 25229;
    pub const G_NAME_FOLLOWERS: u32 = 25230;
    pub const G_NAME_PLACE_WORDS: u32 = 25231;
    pub const G_PLACE_JOIN: u32 = 25232;
    pub const G_NAME_SAYS_ABOUT_ME: u32 = 25233;
    pub const G_NAME_ASIDES: u32 = 25234;
    pub const G_NAME_ANSWER_HEDGES: u32 = 25235;
    pub const G_without_the_hedges: u32 = 25236;
    pub const G_NAME_MIDDLE: u32 = 25237;
    pub const G_ANNOUNCED_NAME_PATTERNS: u32 = 25238;
    pub const G_GOES_BY_NAME: u32 = 25239;
    pub const G_CLAUSE_SPLIT: u32 = 25240;
    pub const G_GUESSED_NAME_PATTERNS: u32 = 25241;
    pub const G_GO_BY_WAYS: u32 = 25242;
    pub const G_MONTHS: u32 = 25243;
    pub const G_DAYS: u32 = 25244;
    pub const G_COUNTRIES: u32 = 25245;
    pub const G_NOT_POSITIONS: u32 = 25246;
    pub const G_NOT_PLACES: u32 = 25247;
    pub const G_PLACE_AFTER: u32 = 25248;
    pub const G_PLACE_LOWER: u32 = 25249;
    pub const G_NOT_A_FACT: u32 = 25250;
    pub const G_ASK_WORDS: u32 = 25251;
    pub const G_AFTER_THEN: u32 = 25252;
    pub const G__fact_value: u32 = 25253;
    pub const G_HOME_IN: u32 = 25254;
    pub const G_DWELLING: u32 = 25255;
    pub const G_HOME_DWELL: u32 = 25256;
    pub const G_HOME_PLACE: u32 = 25257;
    pub const G_HOME_STOP: u32 = 25258;
    pub const G_FROM_PLACE: u32 = 25259;
    pub const G_FROM_MORE: u32 = 25260;
    pub const G_FROM_GROWN: u32 = 25261;
    pub const G_GROWN_NOT_PLACE: u32 = 25262;
    pub const G_GROWN_ARTICLE: u32 = 25263;
    pub const G_GROWN_NEAR: u32 = 25264;
    pub const G_grown_up_in_a_place: u32 = 25265;
    pub const G__grown_up_in_a_place: u32 = 25266;
    pub const G_PLACE_MIDDLE: u32 = 25267;
    pub const G_PLACE_NAME_FIRST: u32 = 25268;
    pub const G_PLACE_LOWER_NAMED: u32 = 25269;
    pub const G__an_everyday_word: u32 = 25270;
    pub const G_COUNTRY_CAPS: u32 = 25271;
    pub const G_COUNTRY_ARTICLE: u32 = 25272;
    pub const G_PLACE_VERBS: u32 = 25273;
    pub const G_HOME_LOOSE: u32 = 25274;
    pub const G_SHORT_LIST: u32 = 25275;
    pub const G_DENIAL_WORDS: u32 = 25276;
    pub const G_DENIAL_OF: u32 = 25277;
    pub const G_DIET_PLANS: u32 = 25278;
    pub const G_DIET_PLAN_WORD: u32 = 25279;
    pub const G_DIET_OFF: u32 = 25280;
    pub const G_CLAUSE_EDGE: u32 = 25281;
    pub const G_NOT_HAVE: u32 = 25282;
    pub const G_NOT_HAVE_LONGER: u32 = 25283;
    pub const G_HAVE_NONE: u32 = 25284;
    pub const G_A_COMPOUND_AFTER: u32 = 25285;
    pub const G_WITHOUT_ANIMAL: u32 = 25286;
    pub const G_NOT_JUST: u32 = 25287;
    pub const G_TAKEN_BACK_BEFORE: u32 = 25288;
    pub const G_BARE_NO: u32 = 25289;
    pub const G_NO_THEN_A_THING: u32 = 25290;
    pub const G_GIVEN_AWAY: u32 = 25291;
    pub const G_NO_PETS: u32 = 25292;
    pub const G_EVERYTHING: u32 = 25293;
    pub const G_DIED: u32 = 25294;
    pub const G_ANIMAL_DEATH: u32 = 25295;
    pub const G_LOSS_ALL: u32 = 25296;
    pub const G_PET_PRONOUN: u32 = 25297;
    pub const G_PLURAL_PRONOUN: u32 = 25298;
    pub const G_HEDGE: u32 = 25299;
    pub const G_ALLERGY: u32 = 25300;
    pub const G_CONTRAST: u32 = 25301;
    pub const G_CANNOT_EAT: u32 = 25302;
    pub const G_X_ALLERGY: u32 = 25303;
    pub const G_NOT_AN_ALLERGEN: u32 = 25304;
    pub const G_VEGETARIAN: u32 = 25305;
    pub const G_NO_MEAT: u32 = 25306;
    pub const G_DRINK: u32 = 25307;
    pub const G_NO_DRINK: u32 = 25308;
    pub const G_GAVE_UP_DRINK: u32 = 25309;
    pub const G_GAVE_UP_DRINK_THING: u32 = 25310;
    pub const G_NOT_DRINKING: u32 = 25311;
    pub const G_NO_DRINK_THING: u32 = 25312;
    pub const G__the_drink_they_do_not_take: u32 = 25313;
    pub const G_MEAT: u32 = 25314;
    pub const G_ANIMALS: u32 = 25315;
    pub const G_FREE_FROM: u32 = 25316;
    pub const G_DIET_FREE_WORDS: u32 = 25317;
    pub const G_OTHER_DIET: u32 = 25318;
    pub const G_THEIR_BACK: u32 = 25319;
    pub const G_A_CORRECTION: u32 = 25320;
    pub const G_A_NEGATOR_IN_BETWEEN: u32 = 25321;
    pub const G_ALLERGEN_PLURALS: u32 = 25322;
    pub const G_ONE_MORE_FOODS: u32 = 25323;
    pub const G_ONE_MORE_HEAD: u32 = 25324;
    pub const G_ONE_MORE_TAIL: u32 = 25325;
    pub const G_NOT_THEIRS: u32 = 25326;
    pub const G_A_WISH: u32 = 25327;
    pub const G_NOT_THEIRS_AFTER: u32 = 25328;
    pub const G_THEIRS_WORD: u32 = 25329;
    pub const G_COMING_HOME: u32 = 25330;
    pub const G_ON_ITS_WAY_BETWEEN: u32 = 25331;
    pub const G__coming_home: u32 = 25332;
    pub const G__only_wanted: u32 = 25333;
    pub const G__not_theirs: u32 = 25334;
    pub const G__a_wish_for: u32 = 25335;
    pub const G_CONDITION: u32 = 25336;
    pub const G_DIET_NAMES: u32 = 25337;
    pub const G_DIET_WORDS: u32 = 25338;
    pub const G_SOBER_WORDS: u32 = 25339;
    pub const G_DIET_NAMED: u32 = 25340;
    pub const G_DIET_UNDERWAY: u32 = 25341;
    pub const G_DIET_BARE: u32 = 25342;
    pub const G_DIET_DOING: u32 = 25343;
    pub const G_DIET_WHAT: u32 = 25344;
    pub const G_DIET_WHAT_TWO: u32 = 25345;
    pub const G__the_food_named: u32 = 25346;
    pub const G_DIET_QUIT: u32 = 25347;
    pub const G_EATING_VERB: u32 = 25348;
    pub const G_QUIT_AS_DOING: u32 = 25349;
    pub const G__a_way_of_eating_said_with_a_verb: u32 = 25350;
    pub const G_DIET_BACK: u32 = 25351;
    pub const G_DIET_STOP_A_WAY_OF_EATING: u32 = 25352;
    pub const G_NO_EAT_QUALIFIER: u32 = 25353;
    pub const G_PETS: u32 = 25354;
    pub const G_NOT_A_COUNT_GAP: u32 = 25355;
    pub const G_AGE_GAP_WORD: u32 = 25356;
    pub const G_PET_COUNT: u32 = 25357;
    pub const G_PET_COUNT_WORDS: u32 = 25358;
    pub const G_NAME_WORD: u32 = 25359;
    pub const G_NOT_A_NAME: u32 = 25360;
    pub const G_ANOTHER_ANIMAL: u32 = 25361;
    pub const G_ALSO_HAVE: u32 = 25362;
    pub const G_NOT_THEIR_DETERMINER: u32 = 25363;
    pub const G_PET_TITLE: u32 = 25364;
    pub const G_PET_VERB_NAME: u32 = 25365;
    pub const G_PET_PRONOUN_NAME: u32 = 25366;
    pub const G_NOT_THE_VERB_NAME: u32 = 25367;
    pub const G_NOT_A_PRONOUN_NAME: u32 = 25368;
    pub const G_PET_NAME: u32 = 25369;
    pub const G_NAME_AFTER_TITLE: u32 = 25370;
    pub const G__with_title: u32 = 25371;
    pub const G__name_at: u32 = 25372;
    pub const G_PET_IS_NAME: u32 = 25373;
    pub const G_PET_POSSESSIVE_NAME: u32 = 25374;
    pub const G_PET_APPOSITIVE: u32 = 25375;
    pub const G_PET_BEFORE_FACT: u32 = 25376;
    pub const G_NOT_A_NAME_MIDDLE: u32 = 25377;
    pub const G_PET_ANIMALS: u32 = 25378;
    pub const G_ANIMAL_KINDS: u32 = 25379;
    pub const G_another_animal: u32 = 25380;
    pub const G_NOT_A_PET_NAME: u32 = 25381;
    pub const G_PET_NAME_ONLY: u32 = 25382;
    pub const G_PET_NAME_ONLY_LOWER: u32 = 25383;
    pub const G_A_COMMENT_ON_THE_NAME: u32 = 25384;
    pub const G__a_name_for_the_pet: u32 = 25385;
    pub const G_PET_NAME_ASKED: u32 = 25386;
    pub const G_USER_NAME_ASKED: u32 = 25387;
    pub const G_NOT_A_NAME_THING: u32 = 25388;
    pub const G_JOB_WORDS: u32 = 25389;
    pub const G_NUMBER_WORDS: u32 = 25390;
    pub const G__names_something_else: u32 = 25391;
    pub const G_reads_as_a_name: u32 = 25392;
    pub const G_NAME_ANSWER_ANNOUNCED: u32 = 25393;
    pub const G_NAME_ANSWER_ANNOUNCED_LAST: u32 = 25394;
    pub const G_NAMES_OFFERED: u32 = 25395;
    pub const G_NAME_PICK_ASK: u32 = 25396;
    pub const G_BUDGET: u32 = 25397;
    pub const G_SPEND_BUDGET: u32 = 25398;
    pub const G__INTENT: u32 = 25399;
    pub const G__WHAT_THEY_MEAN_TO_DO: u32 = 25400;
    pub const G__A_CAP: u32 = 25401;
    pub const G__MONEY_AGAIN: u32 = 25402;
    pub const G_INTENDED_SPEND: u32 = 25403;
    pub const G_THE_THING_MAY_COST: u32 = 25404;
    pub const G_ALL_I_CAN_DO: u32 = 25405;
    pub const G_SPEND_FOR: u32 = 25406;
    pub const G_MONEY_AMOUNT: u32 = 25407;
    pub const G_ONLY_HAVE: u32 = 25408;
    pub const G_SPEND_BUDGET_NOW: u32 = 25409;
    pub const G_MONEY_FIGURE: u32 = 25410;
    pub const G_STRETCH_BUDGET: u32 = 25411;
    pub const G_INCOME_PERIOD: u32 = 25412;
    pub const G_INCOME_QUALIFIER: u32 = 25413;
    pub const G_INCOME_RATE: u32 = 25414;
    pub const G_INCOME: u32 = 25415;
    pub const G_INCOME_BARE: u32 = 25416;
    pub const G_INCOME_A_YEAR: u32 = 25417;
    pub const G_BARE_BUDGET_LEAD: u32 = 25418;
    pub const G_BARE_BUDGET: u32 = 25419;
    pub const G_CEILING_BUDGET: u32 = 25420;
    pub const G_BUDGET_THOUGHT: u32 = 25421;
    pub const G_BUDGET_ASKED: u32 = 25422;
    pub const G_vague_budget: u32 = 25423;
    pub const G_VAGUE_BUDGET: u32 = 25424;
    pub const G_MONEY: u32 = 25425;
    pub const G_AGE_UNIT: u32 = 25426;
    pub const G_AGE: u32 = 25427;
    pub const G_HEIGHT_FEET: u32 = 25428;
    pub const G_HEIGHT_BARE: u32 = 25429;
    pub const G_INCH_WORDS: u32 = 25430;
    pub const G_HEIGHT_CM: u32 = 25431;
    pub const G__NUMBER_IN_WORDS: u32 = 25432;
    pub const G__A_UNIT_WORD: u32 = 25433;
    pub const G__A_TEEN_WORD: u32 = 25434;
    pub const G__A_TEN_WORD: u32 = 25435;
    pub const G_AGE_IN_WORDS: u32 = 25436;
    pub const G_BEFORE_A_FIGURE: u32 = 25437;
    pub const G_AFTER_A_FIGURE: u32 = 25438;
    pub const G_NOT_YEARS_AFTER: u32 = 25439;
    pub const G__the_numbers_in_words: u32 = 25440;
    pub const G__how_tall: u32 = 25441;
    pub const G_BIRTHDAY: u32 = 25442;
    pub const G_BIRTHDAY_PRONOUN: u32 = 25443;
    pub const G_A_DATE_CLAUSE_ENDS: u32 = 25444;
    pub const G__the_date_clause: u32 = 25445;
    pub const G__a_birthday_date: u32 = 25446;
    pub const G_WEIGH_UNITS: u32 = 25447;
    pub const G__weight_unit: u32 = 25448;
    pub const G_WEIGH: u32 = 25449;
    pub const G_WEIGH_IM: u32 = 25450;
    pub const G_WEIGH_MY: u32 = 25451;
    pub const G_COMPOUND_AFTER: u32 = 25452;
    pub const G_COMPOUND_THAT_IS_THEIRS: u32 = 25453;
    pub const G_MY_AGE: u32 = 25454;
    pub const G__STEP_OF: u32 = 25455;
    pub const G__GRAND_OF: u32 = 25456;
    pub const G__BUILT_KIN: u32 = 25457;
    pub const G_RELATIONS: u32 = 25458;
    pub const G_SPOKEN_RELATION: u32 = 25459;
    pub const G_PEOPLE_WORD: u32 = 25460;
    pub const G_NOT_A_UNIT: u32 = 25461;
    pub const G_ROLE_PEOPLE: u32 = 25462;
    pub const G_KIN: u32 = 25463;
    pub const G_ALONE_PERSON: u32 = 25464;
    pub const G_PERSON_MODIFIER: u32 = 25465;
    pub const G_MODIFIER_BEFORE: u32 = 25466;
    pub const G_IN_LAW: u32 = 25467;
    pub const G_IN_LAW_WORD: u32 = 25468;
    pub const G_an_in_law: u32 = 25469;
    pub const G_IN_LAW_AFTER: u32 = 25470;
    pub const G_KIN_WORDS: u32 = 25471;
    pub const G__RELATION_WORDS: u32 = 25472;
    pub const G__A_PERSON: u32 = 25473;
    pub const G__A_WORD_FOR_A_PERSON: u32 = 25474;
    pub const G_TITLE: u32 = 25475;
    pub const G_TITLE_WORDS: u32 = 25476;
    pub const G_TITLE_GENDER: u32 = 25477;
    pub const G__NAME: u32 = 25478;
    pub const G_RELATION_NAME: u32 = 25479;
    pub const G_RELATION_HAVE_NAME: u32 = 25480;
    pub const G_RELATION_POSSESSIVE_NAME: u32 = 25481;
    pub const G__NOT_A_PERSON_NAME: u32 = 25482;
    pub const G_RELATION_NAMED_AGE: u32 = 25483;
    pub const G_RELATION_POSSESSIVE_AGE: u32 = 25484;
    pub const G_RELATION_AGE: u32 = 25485;
    pub const G_THE_PLACE_AGE: u32 = 25486;
    pub const G_BABY_AGE: u32 = 25487;
    pub const G_MONTH_OLD_BABY: u32 = 25488;
    pub const G_RELATION_BARE_NAME: u32 = 25489;
    pub const G_RELATION_PAIR_NAMES: u32 = 25490;
    pub const G_GROUP_NAMED_NAMES: u32 = 25491;
    pub const G_GROUP_NAMED_AGES: u32 = 25492;
    pub const G_RELATION_WHOS_AGE: u32 = 25493;
    pub const G_CHAINED_RELATION_AGE: u32 = 25494;
    pub const G_CHAINED_PERSON: u32 = 25495;
    pub const G_a_chained_person: u32 = 25496;
    pub const G_AGE_TO_COME_TAIL: u32 = 25497;
    pub const G_HOW_THEY_FEEL: u32 = 25498;
    pub const G__AN_AGE_IN_WORDS: u32 = 25499;
    pub const G_PRONOUN_AGE: u32 = 25500;
    pub const G_a_stated_number: u32 = 25501;
    pub const G_a_person_word: u32 = 25502;
    pub const G__the_person: u32 = 25503;
    pub const G__relation_facts: u32 = 25504;
    pub const G__SHE_SAID: u32 = 25505;
    pub const G__HE_SAID: u32 = 25506;
    pub const G__kin_pronoun: u32 = 25507;
    pub const G_SHE: u32 = 25508;
    pub const G_HE: u32 = 25509;
    pub const G__sided: u32 = 25510;
    pub const G__UNPOINTED: u32 = 25511;
    pub const G_A_LIMIT: u32 = 25512;
    pub const G_COMMITS_TO: u32 = 25513;
    pub const G_MONEY_LIMIT: u32 = 25514;
    pub const G__own_body_is_the_trouble: u32 = 25515;
    pub const G_a_limit_on_the_plan: u32 = 25516;
    pub const G_PLAN: u32 = 25517;
    pub const G_PARTICLES: u32 = 25518;
    pub const G_INFINITIVE_FRAME: u32 = 25519;
    pub const G_PERSON_OPEN: u32 = 25520;
    pub const G_PREPOSITIONS: u32 = 25521;
    pub const G_POINTING: u32 = 25522;
    pub const G_ARTICLES: u32 = 25523;
    pub const G__FAREWELL: u32 = 25524;
    pub const G__GOT_A: u32 = 25525;
    pub const G__GOT_TO: u32 = 25526;
    pub const G_MONTH_NAMES: u32 = 25527;
    pub const G_DAY_AND_MONTH: u32 = 25528;
    pub const G_FUTURE: u32 = 25529;
    pub const G_PAST: u32 = 25530;
    pub const G_PAST_VERBS: u32 = 25531;
    pub const G_PAST_ARRANGED: u32 = 25532;
    pub const G_PAST_STATES: u32 = 25533;
    pub const G_INTENTION_AFTER: u32 = 25534;
    pub const G_PAST_DEED: u32 = 25535;
    pub const G_a_deed: u32 = 25536;
    pub const G_OWN: u32 = 25537;
    pub const G_SECOND_PERSON: u32 = 25538;
    pub const G_NEGATED: u32 = 25539;
    pub const G_DETERMINERS: u32 = 25540;
    pub const G_ASKED_BEFORE: u32 = 25541;
    pub const G_ASKING: u32 = 25542;
    pub const G_CORRECTION_WHY: u32 = 25543;
    pub const G_CORRECTION: u32 = 25544;
    pub const G_TAKES_BACK_THE_VALUE: u32 = 25545;
    pub const G_CORRECTION_PAIR: u32 = 25546;
    pub const G_CORRECTION_MAKE: u32 = 25547;
    pub const G_CORRECTION_SAID: u32 = 25548;
    pub const G_MOVED_VERB: u32 = 25549;
    pub const G_MOVED_TO: u32 = 25550;
    pub const G_CORRECTION_MOVED: u32 = 25551;
    pub const G_CLOCK_SAID: u32 = 25552;
    pub const G_CLOCK_VALUE: u32 = 25553;
    pub const G_CLOCK_IN_PLAN: u32 = 25554;
    pub const G_a_clock_time: u32 = 25555;
    pub const G_the_clock_in: u32 = 25556;
    pub const G_a_moved_time: u32 = 25557;
    pub const G__a_day_taken_back: u32 = 25558;
    pub const G__a_moved_time: u32 = 25559;
    pub const G_CORRECTION_NUMBER_PAIR: u32 = 25560;
    pub const G_A_DATE_VALUE: u32 = 25561;
    pub const G_AFTER_THE_VALUE: u32 = 25562;
    pub const G_CHANGED_TO: u32 = 25563;
    pub const G_CHANGED_BARE: u32 = 25564;
    pub const G_CHANGED_NOW: u32 = 25565;
    pub const G_CORRECTION_A_DATE: u32 = 25566;
    pub const G_A_DAY_TAKEN_BACK: u32 = 25567;
    pub const G_A_DAY_I_MEANT: u32 = 25568;
    pub const G_A_TIME_INSTEAD: u32 = 25569;
    pub const G_MOVED_BY_ITS_OWN_VERB: u32 = 25570;
    pub const G_TRIP_DATE_MOVED: u32 = 25571;
    pub const G_NOT_A_DAY: u32 = 25572;
    pub const G_CORRECTION_NOT: u32 = 25573;
    pub const G_RETRACT: u32 = 25574;
    pub const G_CORRECTION_NOT_TO: u32 = 25575;
    pub const G_CORRECTION_NOT_PAIR: u32 = 25576;
    pub const G_DENIAL_OF_A_VALUE: u32 = 25577;
    pub const G_A_NAME_IS_TAKEN_BACK: u32 = 25578;
    pub const G_a_name_is_taken_back: u32 = 25579;
    pub const G__A_SAID_NAME: u32 = 25580;
    pub const G_NAME_TAKEN_BACK: u32 = 25581;
    pub const G__the_same_name: u32 = 25582;
    pub const G_the_name_they_take_back: u32 = 25583;
    pub const G_CORRECTION_STALL: u32 = 25584;
    pub const G_NOT_A_VALUE_START: u32 = 25585;
    pub const G_CORRECTION_HEDGE: u32 = 25586;
    pub const G_CORRECTION_TAKEBACK: u32 = 25587;
    pub const G_CORRECTION_LEAD: u32 = 25588;
    pub const G_A_MARKER_ON_THE_END: u32 = 25589;
    pub const G__the_marker_in_front: u32 = 25590;
    pub const G_CORRECTION_FRAME: u32 = 25591;
    pub const G_CORRECTION_BARE: u32 = 25592;
    pub const G_CORRECTION_HEDGED: u32 = 25593;
    pub const G_CLOCK_PREFERENCE: u32 = 25594;
    pub const G_CORRECTION_CLOCK: u32 = 25595;
    pub const G_CLOCK_PREFERRED: u32 = 25596;
    pub const G_AMOUNT_CORRECTION: u32 = 25597;
    pub const G_AMOUNT_CORRECTION_BARE: u32 = 25598;
    pub const G_AMOUNT_WISH: u32 = 25599;
    pub const G_CORRECTION_MARK: u32 = 25600;
    pub const G_CORRECT_FROM_MARK: u32 = 25601;
    pub const G_CORRECTION_BARE_NO: u32 = 25602;
    pub const G_CORRECTION_SHAPE: u32 = 25603;
    pub const G_CLAUSE_OPENERS: u32 = 25604;
    pub const G_COPULA_SPLIT: u32 = 25605;
    pub const G_NOT_A_VALUE: u32 = 25606;
    pub const G_POINTING_AT: u32 = 25607;
    pub const G__MONTH_ALT: u32 = 25608;
    pub const G_DATE_VALUE: u32 = 25609;
    pub const G__DAY_NUMBER: u32 = 25610;
    pub const G_CORRECTION_DATE: u32 = 25611;
    pub const G__GOING_VERB: u32 = 25612;
    pub const G__GOING_SAID: u32 = 25613;
    pub const G__GOING_DATE: u32 = 25614;
    pub const G_CORRECTION_DATE_GOING: u32 = 25615;
    pub const G_CORRECTION_GOING_MOVED: u32 = 25616;
    pub const G_CORRECTION_TAIL_WORDS: u32 = 25617;
    pub const G_CORRECTION_TAIL: u32 = 25618;
    pub const G__a_tail_hangs_off: u32 = 25619;
    pub const G_CORRECTION_TRIP_FRAME: u32 = 25620;
    pub const G_a_value: u32 = 25621;
    pub const G_reread: u32 = 25622;
    pub const G_NO_THEN_A_THING_NAMED: u32 = 25623;
    pub const G_JOB_AFTER: u32 = 25624;
    pub const G_JOB_BECOME: u32 = 25625;
    pub const G_JOB_WAS: u32 = 25626;
    pub const G_WAS_NOT_A_JOB: u32 = 25627;
    pub const G_JOB_WORK: u32 = 25628;
    pub const G_JOB_FRAME: u32 = 25629;
    pub const G_JOB_APPOSITIVE: u32 = 25630;
    pub const G_POSSESSION: u32 = 25631;
    pub const G_CORRECTION_OPENER_WORDS: u32 = 25632;
    pub const G_JOB_GOT_AT: u32 = 25633;
    pub const G_JOB_GOT_FRAME: u32 = 25634;
    pub const G_JOB_GOT_NOT_A_PLACE: u32 = 25635;
    pub const G_JOB_GOT_POSSESSIVE: u32 = 25636;
    pub const G_JOB_GOT_AN_EMPLOYER: u32 = 25637;
    pub const G_a_place_that_employs: u32 = 25638;
    pub const G_JOB_AS_A: u32 = 25639;
    pub const G_JOB_OWN_VOICE: u32 = 25640;
    pub const G_JOB_MINE: u32 = 25641;
    pub const G_JOB_WANTED: u32 = 25642;
    pub const G_JUDGEMENT_NOUNS: u32 = 25643;
    pub const G_JOB_STOP: u32 = 25644;
    pub const G_SELF_JUDGEMENT: u32 = 25645;
    pub const G_ROLE_YOU_CAN_FAIL: u32 = 25646;
    pub const G_SELF_JUDGEMENT_ROLE_ONLY: u32 = 25647;
    pub const G_SELF_AS_A_ROLE: u32 = 25648;
    pub const G_NOT_A_JUDGEMENT_AFTER: u32 = 25649;
    pub const G_SELF_JUDGEMENT_SAID: u32 = 25650;
    pub const G_SELF_JUDGEMENT_ABOUT_A_NOUN: u32 = 25651;
    pub const G_JUDGEMENT_TAIL: u32 = 25652;
    pub const G_is_a_judgement: u32 = 25653;
    pub const G_TAKE_BACK: u32 = 25654;
    pub const G_TAKE_BACK_SPLIT: u32 = 25655;
    pub const G_QUALIFYING: u32 = 25656;
    pub const G_take_back_cut: u32 = 25657;
    pub const G_qualified_by: u32 = 25658;
    pub const G__the_role: u32 = 25659;
    pub const G_JOB_DANGLING: u32 = 25660;
    pub const G_JOB_TAIL: u32 = 25661;
    pub const G_JOB_TAIL_PLACE: u32 = 25662;
    pub const G_CHANGED_WORK: u32 = 25663;
    pub const G_WORK_NOW: u32 = 25664;
    pub const G_WORK_DETAIL: u32 = 25665;
    pub const G_WORK_DETAIL_FILLER: u32 = 25666;
    pub const G_is_a_place_of_work: u32 = 25667;
    pub const G_is_a_work_detail: u32 = 25668;
    pub const G_work_weight: u32 = 25669;
    pub const G__finish: u32 = 25670;
    pub const G_THE_MOMENT: u32 = 25671;
    pub const G_without_the_moment: u32 = 25672;
    pub const G_TONE_TAIL: u32 = 25673;
    pub const G_INFINITIVE: u32 = 25674;
    pub const G_NOT_AN_END: u32 = 25675;
    pub const G_MAY_AS_A_MONTH: u32 = 25676;
    pub const G_DAY_OF_A_MONTH: u32 = 25677;
    pub const G__can_end: u32 = 25678;
    pub const G_no_tone: u32 = 25679;
    pub const G__date_change: u32 = 25680;
    pub const G_ORDINAL_DAY: u32 = 25681;
    pub const G_A_DATE_WORD: u32 = 25682;
    pub const G_MOVED_PLACE_TO: u32 = 25683;
    pub const G_MOVED_PLACE_PASSIVE: u32 = 25684;
    pub const G_NOT_A_PLACE_NAME: u32 = 25685;
    pub const G_a_moved_place: u32 = 25686;
    pub const G_a_date_put_right: u32 = 25687;
    pub const G_the_date_put_right: u32 = 25688;
    pub const G_a_trip_date_put_right: u32 = 25689;
    pub const G__a_date: u32 = 25690;
    pub const G__tidy: u32 = 25691;
    pub const G__tidy_a_titled_name: u32 = 25692;
    pub const G_A_LEAD_PREPOSITION: u32 = 25693;
    pub const G_A_LEAD_IDIOM: u32 = 25694;
    pub const G__the_value_alone: u32 = 25695;
    pub const G__tidy_apart: u32 = 25696;
    pub const G_INTRO_WORDS: u32 = 25697;
    pub const G_NAME_FRAMES: u32 = 25698;
    pub const G__lowercase_name_fits: u32 = 25699;
    pub const G__filler_or_intro: u32 = 25700;
    pub const G__squeezed: u32 = 25701;
    pub const G__SQUEEZED_INTROS: u32 = 25702;
    pub const G_VERB_ISH: u32 = 25703;
    pub const G_TAIL_DETERMINERS: u32 = 25704;
    pub const G__tail_has_a_verb: u32 = 25705;
    pub const G_SAYS_SOMETHING_VERBS: u32 = 25706;
    pub const G_SAYS_SOMETHING_ELSE: u32 = 25707;
    pub const G__followers_fit: u32 = 25708;
    pub const G__without_asides: u32 = 25709;
    pub const G__a_state_word: u32 = 25710;
    pub const G_STATE_DEGREES: u32 = 25711;
    pub const G__a_degree_of_a_state: u32 = 25712;
    pub const G__a_letter_too_many: u32 = 25713;
    pub const G__sounds_like_a_state: u32 = 25714;
    pub const G__a_word_that_is_a_state: u32 = 25715;
    pub const G_LOOKS_WORDS: u32 = 25716;
    pub const G__a_word_not_a_name: u32 = 25717;
    pub const G_COMPARED: u32 = 25718;
    pub const G__the_state_compared: u32 = 25719;
    pub const G__with_its_y_back: u32 = 25720;
    pub const G__a_letter_off_each_run: u32 = 25721;
    pub const G__a_state_written_as_a_comparison_or_a_double: u32 = 25722;
    pub const G__name: u32 = 25723;
    pub const G_SAYS_A_NAME: u32 = 25724;
    pub const G__a_judgement_on_themselves: u32 = 25725;
    pub const G__name_from: u32 = 25726;
    pub const G__first_tail: u32 = 25727;
    pub const G__job_as_a: u32 = 25728;
    pub const G_JUDGEMENT_AFTER: u32 = 25729;
    pub const G__is_a_judgement_phrase: u32 = 25730;
    pub const G__only_discourse_before: u32 = 25731;
    pub const G__the_correction_named_a_thing: u32 = 25732;
    pub const G_ROLE_ENDING: u32 = 25733;
    pub const G__was_names_a_role: u32 = 25734;
    pub const G__job_and_city: u32 = 25735;
    pub const G_place_value: u32 = 25736;
    pub const G_TAKES_ONE_BACK: u32 = 25737;
    pub const G_I_DRIVE: u32 = 25738;
    pub const G_NOT_A_CAR: u32 = 25739;
    pub const G_MEASURED: u32 = 25740;
    pub const G_CAR_ASKED: u32 = 25741;
    pub const G_CAR_NAMED: u32 = 25742;
    pub const G__CAR_NAMES: u32 = 25743;
    pub const G__the_car_name_in: u32 = 25744;
    pub const G_CAR_IN_THE_PAST: u32 = 25745;
    pub const G__car_named_in_passing: u32 = 25746;
    pub const G__car: u32 = 25747;
    pub const G_ADJECTIVE_NAMING: u32 = 25748;
    pub const G__reads_as_a_plural: u32 = 25749;
    pub const G_NOT_A_PLACE_WORD: u32 = 25750;
    pub const G__place_name: u32 = 25751;
    pub const G__born_place: u32 = 25752;
    pub const G_FROM_A_MOVE: u32 = 25753;
    pub const G_A_MOVE_FROM_THEN_TO: u32 = 25754;
    pub const G__the_person_moved: u32 = 25755;
    pub const G__from_place: u32 = 25756;
    pub const G_A_HOME_BEFORE: u32 = 25757;
    pub const G__places: u32 = 25758;
    pub const G__QUANTITY_WORDS: u32 = 25759;
    pub const G_ALLERGY_STOP: u32 = 25760;
    pub const G_OTHER_NOUNS: u32 = 25761;
    pub const G_CLAUSE_BREAK: u32 = 25762;
    pub const G_QUESTION_OPEN: u32 = 25763;
    pub const G_CLAUSE_JOIN: u32 = 25764;
    pub const G_stated_not_asked: u32 = 25765;
    pub const G_PRONOUN_SUBJECT: u32 = 25766;
    pub const G_SUBJECT: u32 = 25767;
    pub const G_A_ME_WITH_SOMEONE: u32 = 25768;
    pub const G__the_person_is_in_it: u32 = 25769;
    pub const G_subject: u32 = 25770;
    pub const G_BARE_RELATION: u32 = 25771;
    pub const G_NOT_A_PERSON_WORD: u32 = 25772;
    pub const G_BETWEEN_PERSON_AND_FACT: u32 = 25773;
    pub const G_NOT_A_BARE_PERSON_AHEAD: u32 = 25774;
    pub const G_A_PRONOUN_NOT_A_NAME: u32 = 25775;
    pub const G__a_person_word: u32 = 25776;
    pub const G__the_person_without_a_relation: u32 = 25777;
    pub const G_FILLER_TAIL: u32 = 25778;
    pub const G_FILLER_TAIL_PHRASES: u32 = 25779;
    pub const G__trim_filler: u32 = 25780;
    pub const G_QUESTION_START: u32 = 25781;
    pub const G_NOT_A_FOOD: u32 = 25782;
    pub const G_A_GENERIC_FOOD: u32 = 25783;
    pub const G__trim_time_tail: u32 = 25784;
    pub const G_NOT_A_FOOD_IN_IT: u32 = 25785;
    pub const G__a_modifier_before_a_generic_noun: u32 = 25786;
    pub const G__only_stop_words: u32 = 25787;
    pub const G__allergy_items: u32 = 25788;
    pub const G_ONE_MORE_DETERMINERS: u32 = 25789;
    pub const G_NOT_AN_ADDITION: u32 = 25790;
    pub const G_one_more: u32 = 25791;
    pub const G_SHARE_LEAD: u32 = 25792;
    pub const G_I_SHARE_IT: u32 = 25793;
    pub const G_I_SHARE_IT_SHORT: u32 = 25794;
    pub const G_SOMEONE_SHARES_IT_VERB_FIRST: u32 = 25795;
    pub const G_SOMEONE_SHARES_IT: u32 = 25796;
    pub const G_SOMEONE_SHARES_IT_PRONOUN: u32 = 25797;
    pub const G_LAST_PERSON: u32 = 25798;
    pub const G_the_limit_they_share: u32 = 25799;
    pub const G_denied_before: u32 = 25800;
    pub const G__clause: u32 = 25801;
    pub const G__the_clause_before: u32 = 25802;
    pub const G__opens_a_subject: u32 = 25803;
    pub const G__around: u32 = 25804;
    pub const G__own_named: u32 = 25805;
    pub const G__own_in_denial: u32 = 25806;
    pub const G_ONE_TAKEN: u32 = 25807;
    pub const G_DIY_OF_ALL: u32 = 25808;
    pub const G_ONE_OF_THEM: u32 = 25809;
    pub const G_given_away_one: u32 = 25810;
    pub const G__pointed_at: u32 = 25811;
    pub const G_not_had: u32 = 25812;
    pub const G__have_none: u32 = 25813;
    pub const G_taken_back_before: u32 = 25814;
    pub const G_denials: u32 = 25815;
    pub const G_their_back: u32 = 25816;
    pub const G_ALL_OF_THEM: u32 = 25817;
    pub const G__one_of_several: u32 = 25818;
    pub const G__merge_pets: u32 = 25819;
    pub const G__the_one_they_have: u32 = 25820;
    pub const G__only_pet: u32 = 25821;
    pub const G__names_a_relative: u32 = 25822;
    pub const G__may_be_an_animal: u32 = 25823;
    pub const G_losses: u32 = 25824;
    pub const G__allergies: u32 = 25825;
    pub const G_AGE_MONTHS_TAIL: u32 = 25826;
    pub const G_AGE_TAIL: u32 = 25827;
    pub const G__month_age_after: u32 = 25828;
    pub const G_AGE_TO_COME: u32 = 25829;
    pub const G_OTHER_CALLED: u32 = 25830;
    pub const G_OTHER_NAME_IS: u32 = 25831;
    pub const G_OTHER_NAMED_BARE: u32 = 25832;
    pub const G_OTHER_BIRTHDAY: u32 = 25833;
    pub const G_OTHER_NAMED_BEFORE_VERB: u32 = 25834;
    pub const G__the_word_then_a_verb: u32 = 25835;
    pub const G_OTHER_NAMED_CAPITAL: u32 = 25836;
    pub const G_OTHER_NAME_POSSESSIVE: u32 = 25837;
    pub const G_OTHER_NAMED_MIDLINE: u32 = 25838;
    pub const G_NOT_A_NAME_MIDLINE: u32 = 25839;
    pub const G_NOT_A_NAME_THERE: u32 = 25840;
    pub const G__may_be_a_name: u32 = 25841;
    pub const G_NOT_NAME_ENDING: u32 = 25842;
    pub const G_NAMES_THAT_END_LIKE_A_VERB: u32 = 25843;
    pub const G_a_titled_name: u32 = 25844;
    pub const G__looks_like_a_name: u32 = 25845;
    pub const G__name_after_a_title: u32 = 25846;
    pub const G__the_name_without_a_possessive: u32 = 25847;
    pub const G__a_relations_name: u32 = 25848;
    pub const G_KID_COUNT: u32 = 25849;
    pub const G_KID_COUNT_AND: u32 = 25850;
    pub const G_KID_NUMBERS: u32 = 25851;
    pub const G_KID_NUMBER_WORDS: u32 = 25852;
    pub const G_FIGURE_WORDS: u32 = 25853;
    pub const G_FIGURE_PAIR: u32 = 25854;
    pub const G_FIGURE_WORD: u32 = 25855;
    pub const G_figures_as_digits: u32 = 25856;
    pub const G_KID_AGES: u32 = 25857;
    pub const G_KID_AGES_AFTER_A_COMMA: u32 = 25858;
    pub const G_kid_ages: u32 = 25859;
    pub const G_ONES_BY_ONE: u32 = 25860;
    pub const G_AGES_ONLY_WORD: u32 = 25861;
    pub const G_the_ones_are_given_one_at_a_time: u32 = 25862;
    pub const G_ages_said_one_by_one: u32 = 25863;
    pub const G_KID_ELSEWHERE: u32 = 25864;
    pub const G_KID_ASKING: u32 = 25865;
    pub const G_KID_NONE: u32 = 25866;
    pub const G_KID_NONE_NOT_AFTER_ALL: u32 = 25867;
    pub const G_kid_count: u32 = 25868;
    pub const G_COUNT_OF_THEM: u32 = 25869;
    pub const G_COUNT_OF_THEM_ELSEWHERE: u32 = 25870;
    pub const G_CHILDREN_WORDS: u32 = 25871;
    pub const G_count_of_the_people: u32 = 25872;
    pub const G__the_group_in_hand_is_the_children: u32 = 25873;
    pub const G_KIDS: u32 = 25874;
    pub const G_KID_GROUP: u32 = 25875;
    pub const G_KID_ONE_BY_ONE: u32 = 25876;
    pub const G_A_COUNTED_GROUP: u32 = 25877;
    pub const G_KID_AGES_ARE: u32 = 25878;
    pub const G_KID_GROUP_AGES_ARE: u32 = 25879;
    pub const G_KID_COUNT_AGES: u32 = 25880;
    pub const G_KID_ADULTS_AGES: u32 = 25881;
    pub const G_KID_AGES_NOT: u32 = 25882;
    pub const G_KID_NAME_AGES: u32 = 25883;
    pub const G_KID_NAME_AGE: u32 = 25884;
    pub const G_FIGURE_AFTER: u32 = 25885;
    pub const G_NOT_A_NAME_HEDGE: u32 = 25886;
    pub const G__kids_named_with_ages: u32 = 25887;
    pub const G__the_same_person: u32 = 25888;
    pub const G__STATE_WHO: u32 = 25889;
    pub const G_OTHER_STATE: u32 = 25890;
    pub const G_PREGNANCY_STATES: u32 = 25891;
    pub const G_OTHER_LIMIT: u32 = 25892;
    pub const G_OWN_STATE: u32 = 25893;
    pub const G_OWN_PREGNANCY_WEEKS_MAX: u32 = 25894;
    pub const G__own_states: u32 = 25895;
    pub const G__other_states: u32 = 25896;
    pub const G_YEAR_OLD: u32 = 25897;
    pub const G_OWN_AGE_BEFORE_IT: u32 = 25898;
    pub const G_YEAR_OLD_ANIMAL: u32 = 25899;
    pub const G_THING_AGED: u32 = 25900;
    pub const G_A_PERSON_AGED: u32 = 25901;
    pub const G_NAMED_THING_AGED: u32 = 25902;
    pub const G_THING_AGED_QUALIFIED: u32 = 25903;
    pub const G_PERSON_ELSEWHERE: u32 = 25904;
    pub const G_PEOPLE_AGED: u32 = 25905;
    pub const G_AFTER_YEAR_OLD: u32 = 25906;
    pub const G_AFTER_YEAR_OLD_OKAY: u32 = 25907;
    pub const G_CHILD_AGE_UNDER: u32 = 25908;
    pub const G_LIST_BEFORE_IT: u32 = 25909;
    pub const G_A_LIST_OF_AGES: u32 = 25910;
    pub const G_GROUP_NAMED: u32 = 25911;
    pub const G_THING_NAMED_BACK: u32 = 25912;
    pub const G_PEOPLE_NAMED_ANYWHERE: u32 = 25913;
    pub const G_SUBJECT_REACH: u32 = 25914;
    pub const G__A_THING_SAID_IS: u32 = 25915;
    pub const G__A_THING_POINTED_AT: u32 = 25916;
    pub const G__the_years_are_a_things: u32 = 25917;
    pub const G__children_by_year_old: u32 = 25918;
    pub const G__ages_held: u32 = 25919;
    pub const G__keep_the_ages: u32 = 25920;
    pub const G__other_ages: u32 = 25921;
    pub const G__relation_before: u32 = 25922;
    pub const G_pet_appositive: u32 = 25923;
    pub const G_BARE_NAME: u32 = 25924;
    pub const G_NOT_A_BARE_NAME: u32 = 25925;
    pub const G_names_offered: u32 = 25926;
    pub const G_a_name_picked: u32 = 25927;
    pub const G_bare_name: u32 = 25928;
    pub const G_NOT_DIET: u32 = 25929;
    pub const G_DIET_STOP: u32 = 25930;
    pub const G_foods_ruled_out: u32 = 25931;
    pub const G_DIET_GROUP: u32 = 25932;
    pub const G_OTHER_NO_DRINK: u32 = 25933;
    pub const G__other_no_drink: u32 = 25934;
    pub const G__somebody: u32 = 25935;
    pub const G__other_diets: u32 = 25936;
    pub const G_OTHER_CONDITION: u32 = 25937;
    pub const G_CONDITION_AS_A_WORD: u32 = 25938;
    pub const G__other_conditions: u32 = 25939;
    pub const G_JOB_PHRASE: u32 = 25940;
    pub const G_OTHER_JOB: u32 = 25941;
    pub const G_OTHER_JOB_AS: u32 = 25942;
    pub const G_OTHER_JOB_NAMED: u32 = 25943;
    pub const G__the_job_phrase: u32 = 25944;
    pub const G__other_jobs: u32 = 25945;
    pub const G__names_before_a_fact: u32 = 25946;
    pub const G_pet_name_only: u32 = 25947;
    pub const G__count_before: u32 = 25948;
    pub const G_MOST_NAMES: u32 = 25949;
    pub const G_pet_counts: u32 = 25950;
    pub const G__names_after: u32 = 25951;
    pub const G_OTHER_PET: u32 = 25952;
    pub const G_OWNER_OF: u32 = 25953;
    pub const G_LIVES_ELSEWHERE: u32 = 25954;
    pub const G_OTHER_PEOPLE: u32 = 25955;
    pub const G_OWNER_OF_PLAIN: u32 = 25956;
    pub const G_OWN_ANIMAL: u32 = 25957;
    pub const G_OURS_ANOTHER: u32 = 25958;
    pub const G_KIN_OWNER: u32 = 25959;
    pub const G__not_their_animal: u32 = 25960;
    pub const G__someone_elses: u32 = 25961;
    pub const G_FOOD_BEFORE: u32 = 25962;
    pub const G_FOOD_AFTER: u32 = 25963;
    pub const G_NAME_BEFORE: u32 = 25964;
    pub const G_PET_COMPOUND: u32 = 25965;
    pub const G_AFTER_ANIMAL: u32 = 25966;
    pub const G_AFTER_A_PET: u32 = 25967;
    pub const G_THEIR_ANIMAL: u32 = 25968;
    pub const G_SOMEONE_ELSE_HAS: u32 = 25969;
    pub const G_A_RELATION_OWNED: u32 = 25970;
    pub const G__people: u32 = 25971;
    pub const G_OWNED: u32 = 25972;
    pub const G_OWNED_VALUE: u32 = 25973;
    pub const G_OWNED_STOP: u32 = 25974;
    pub const G_OWNED_MAKES: u32 = 25975;
    pub const G_OWNED_MODELS: u32 = 25976;
    pub const G_OWNED_KIND: u32 = 25977;
    pub const G_OWNED_NOT_A_MODEL: u32 = 25978;
    pub const G_OPENS_AN_ASK: u32 = 25979;
    pub const G_TELLS_ABOUT: u32 = 25980;
    pub const G__a_question: u32 = 25981;
    pub const G__owns: u32 = 25982;
    pub const G__the_thing_of: u32 = 25983;
    pub const G__the_model: u32 = 25984;
    pub const G__spell_the_model: u32 = 25985;
    pub const G__a_name_given_by_the_verb: u32 = 25986;
    pub const G_GROWN_UP: u32 = 25987;
    pub const G__the_same_animal: u32 = 25988;
    pub const G__with_the_breed: u32 = 25989;
    pub const G__pets: u32 = 25990;
    pub const G_PET_AGE_TAIL: u32 = 25991;
    pub const G__pet_age_tail: u32 = 25992;
    pub const G_PET_AGE: u32 = 25993;
    pub const G_PET_AGE_BARE: u32 = 25994;
    pub const G__pet_age: u32 = 25995;
    pub const G_ADDRESSING: u32 = 25996;
    pub const G_is_addressing: u32 = 25997;
    pub const G__names_it_aside: u32 = 25998;
    pub const G_NOT_A_NAME_EITHER: u32 = 25999;
    pub const G_DESCRIBING_ENDS: u32 = 26000;
    pub const G_DESCRIBING_WORDS: u32 = 26001;
    pub const G_ED_NAMES: u32 = 26002;
    pub const G__describes_them: u32 = 26003;
    pub const G_NOT_A_NAME_WORD: u32 = 26004;
    pub const G__bare_name: u32 = 26005;
    pub const G_COMMON_WORDS: u32 = 26006;
    pub const G_NOT_A_NAME_ENDINGS: u32 = 26007;
    pub const G_a_name_could_be: u32 = 26008;
    pub const G_NEGATED_VERB: u32 = 26009;
    pub const G_is_a_contraction: u32 = 26010;
    pub const G__not_a_name: u32 = 26011;
    pub const G__object_words: u32 = 26012;
    pub const G__object_plan: u32 = 26013;
    pub const G__plan_verb: u32 = 26014;
    pub const G__a_plan_has_a_thing: u32 = 26015;
    pub const G_PLAN_CLAUSE_BREAK: u32 = 26016;
    pub const G_PLAN_CLAUSE_OPENER: u32 = 26017;
    pub const G__asks_about_the_plan: u32 = 26018;
    pub const G__plan_text: u32 = 26019;
    pub const G_COPULA: u32 = 26020;
    pub const G_STATE_FILLER: u32 = 26021;
    pub const G_STATE_PARTICLE: u32 = 26022;
    pub const G_STATE_MORE: u32 = 26023;
    pub const G_STATE_WORDS: u32 = 26024;
    pub const G_OFF_ABSENCE: u32 = 26025;
    pub const G_OFF_AHEAD: u32 = 26026;
    pub const G__how_they_are: u32 = 26027;
    pub const G_THING_COPULA: u32 = 26028;
    pub const G_AHEAD_OF_THE_THING: u32 = 26029;
    pub const G_THING_TODAY: u32 = 26030;
    pub const G__how_their_things_are: u32 = 26031;
    pub const G_APPOINTMENT_CLOCK: u32 = 26032;
    pub const G_APPOINTMENT_DAY: u32 = 26033;
    pub const G_APPOINTMENT_PAST: u32 = 26034;
    pub const G_APPOINTMENT_OWN_SUBJECT: u32 = 26035;
    pub const G_TAKE_BACK_WORDS: u32 = 26036;
    pub const G_APPOINTMENT_NOT_A_THING: u32 = 26037;
    pub const G_APPOINTMENT_PAST_VERB: u32 = 26038;
    pub const G_APPOINTMENT_A_VERB: u32 = 26039;
    pub const G_APPOINTMENT_A_DATE_VERB: u32 = 26040;
    pub const G_APPOINTMENT_NOT_A_VERB: u32 = 26041;
    pub const G_APPOINTMENT_CORRECTION: u32 = 26042;
    pub const G_DAY_REMARK_WORDS: u32 = 26043;
    pub const G_DAY_REMARK_GLUE: u32 = 26044;
    pub const G__the_day_described: u32 = 26045;
    pub const G_A_DAY_SAID_FIRST: u32 = 26046;
    pub const G__A_COUNT_NOT_A_CLOCK: u32 = 26047;
    pub const G__the_thing_said_after_the_day: u32 = 26048;
    pub const G__appointment: u32 = 26049;
    pub const G_OBLIGATION: u32 = 26050;
    pub const G_RECURRENCE: u32 = 26051;
    pub const G_A_CLOCKED_EVENT: u32 = 26052;
    pub const G__coming_up: u32 = 26053;
    pub const G__dated_plan: u32 = 26054;
    pub const G_CLAUSE_SUBJECT: u32 = 26055;
    pub const G_WHEN_OR_WHERE: u32 = 26056;
    pub const G_A_SHARED_VERB: u32 = 26057;
    pub const G_CORRECTION_LEAD_RE: u32 = 26058;
    pub const G_OPENER_WORDS: u32 = 26059;
    pub const G_OPENER_PUNCTUATION: u32 = 26060;
    pub const G__the_opener_end: u32 = 26061;
    pub const G_without_the_correction_opener: u32 = 26062;
    pub const G_is_a_correction_opener: u32 = 26063;
    pub const G__said_after_the_subject: u32 = 26064;
    pub const G__the_verb_for: u32 = 26065;
    pub const G__with_the_verb_lent: u32 = 26066;
    pub const G__dated_plans: u32 = 26067;
    pub const G_THE_THING_HAS_A_DAY: u32 = 26068;
    pub const G_JOINED_PERSON: u32 = 26069;
    pub const G_SUBJECT_JOIN: u32 = 26070;
    pub const G__with_the_person_joined_to_the_subject: u32 = 26071;
    pub const G_SELF_INTRO: u32 = 26072;
    pub const G_OTHER_START: u32 = 26073;
    pub const G_NOT_A_PART: u32 = 26074;
    pub const G_CONTINUATION_SPLIT: u32 = 26075;
    pub const G_PERSON_SUBJECT: u32 = 26076;
    pub const G_ANY_SUBJECT: u32 = 26077;
    pub const G__continued_parts: u32 = 26078;
    pub const G_WISHING: u32 = 26079;
    pub const G_CONTINUATION_VERB: u32 = 26080;
    pub const G_CONTINUATION_KEYS: u32 = 26081;
    pub const G_SAME_PERSON_CLAUSE: u32 = 26082;
    pub const G_SAME_PERSON_SPLIT: u32 = 26083;
    pub const G__the_relation_named: u32 = 26084;
    pub const G__a_clause_about_the_same_person: u32 = 26085;
    pub const G__self_intro_parts: u32 = 26086;
    pub const G__same_thing: u32 = 26087;
    pub const G__is_only_the_take_back: u32 = 26088;
    pub const G_BOT_NAME: u32 = 26089;
    pub const G_BOT_NAME_ASKED: u32 = 26090;
    pub const G_BOT_NAME_TAG: u32 = 26091;
    pub const G_BOT_NAME_TITLE: u32 = 26092;
    pub const G_BOT_NAME_STOP: u32 = 26093;
    pub const G_BOT_NAME_ASK: u32 = 26094;
    pub const G_bot_name: u32 = 26095;
    pub const G_CORRECTION_OPENER: u32 = 26096;
    pub const G_SUBJECT_OPENERS: u32 = 26097;
    pub const G_a_correction_without_a_subject: u32 = 26098;
    pub const G_REPORTED: u32 = 26099;
    pub const G__reported_clause: u32 = 26100;
    pub const G__paid_by_a_period: u32 = 26101;
    pub const G__a_years_pay: u32 = 26102;
    pub const G_extract: u32 = 26103;
    pub const G_SAYS_WHAT_THEY_ARE: u32 = 26104;
    pub const G_THEIR_NAME: u32 = 26105;
    pub const G_THEIR_PLAN: u32 = 26106;
    pub const G_about_themselves: u32 = 26107;
    pub const G__one_entry_per_person: u32 = 26108;
    pub const G__union: u32 = 26109;
    pub const G__the_pronoun: u32 = 26110;
    pub const G_RELATION_SAID: u32 = 26111;
    pub const G__the_person_the_pronoun_is: u32 = 26112;
    pub const G_NAME_THEN_THE_VERB: u32 = 26113;
    pub const G__a_name_opening_the_clause: u32 = 26114;
    pub const G__the_name_in_front: u32 = 26115;
    pub const G__a_person: u32 = 26116;
    pub const G__same_person: u32 = 26117;
    pub const G_NAME_AND_A_FIGURE: u32 = 26118;
    pub const G_NOT_A_NAME_FIGURE: u32 = 26119;
    pub const G__a_name_and_a_figure: u32 = 26120;
    pub const G_BODY_PARTS: u32 = 26121;
    pub const G_BODY_PART: u32 = 26122;
    pub const G_BODY_HURTS: u32 = 26123;
    pub const G_BODY_LATERAL: u32 = 26124;
    pub const G_BODY_PLACE: u32 = 26125;
    pub const G_SOMEONE_ELSE: u32 = 26126;
    pub const G_A_PART_HANDED_OVER: u32 = 26127;
    pub const G_MY_OWN_PART: u32 = 26128;
    pub const G_THE_PART_HURTS: u32 = 26129;
    pub const G_THE_PERSON_SAYS: u32 = 26130;
    pub const G_A_PLACE_ON_IT: u32 = 26131;
    pub const G__tied_to_them: u32 = 26132;
    pub const G__theirs: u32 = 26133;
    pub const G_the_part_it_hurts: u32 = 26134;
    pub const G__extract: u32 = 26135;
}


/// The words the reading engine already uses for an illness, as whole words.
pub fn _health_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = V::Undef;
    let mut v_phrase = V::Undef;
    v_words = rt::b(B::set, &[rt::split(&rt::index(&rt::g(n::G_STRONG), rt::k(K + 0 /* health */))?)?], &[])?;
    'l2: for x1 in rt::iter(&rt::index(&rt::g(n::G_PHRASES), rt::k(K + 0 /* health */))?)? {
        v_phrase = x1;
        let _ = rt::method(&v_words, "update", &[rt::split(&v_phrase)?], &[])?;
    }
    let _ = rt::method(&v_words, "update", &[rt::g(n::G_CONDITIONS)], &[])?;
    let _ = rt::method(&v_words, "update", &[rt::g(n::G_CONDITIONS_OF_THE_MIND)], &[])?;
    return Ok(rt::b(B::frozenset, &[v_words.clone()], &[])?);
}
static SIG__health_words: rt::Sig = rt::Sig { name: "_health_words", params: &[], positional: 0, vararg: false, kwarg: false };

/// A name answer with its hedges taken off: "its sam by the way" -> "its sam".
///
/// Only the words in `NAME_ASIDES` and a courtesy after the name are removed, so the name itself
/// is handed on exactly as it was typed.
pub fn without_the_hedges(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    return Ok(rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G_NAME_ANSWER_HEDGES), "sub", &[rt::k(K + 1 /*   */).clone(), v_low.clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 3 /*  ,.:;!? */).clone()], &[])?);
}
static SIG_without_the_hedges: rt::Sig = rt::Sig { name: "without_the_hedges", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing a pattern caught, cut short where the question starts: "" when there is none.
///
/// "what am i allergic to again" caught "again", and "nuts, what can I have?" caught "nuts,
/// what can": neither is a fact. Returns the value itself otherwise.
pub fn _fact_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_i = V::Undef;
    let mut v_value = V::Undef;
    let mut v_out = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 4 /* ([\\s,]+) */).clone(), rt::strip(&rt::str(&{ let o4 = v_word.clone(); if rt::truthy(&o4) { o4 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    v_words = V::list({ let mut l5: Vec<V> = Vec::new();
    for x6 in rt::iter(&rt::b(B::range, &[V::Int(0), V::int(rt::len(&v_parts)?), V::Int(2)], &[])?)? {
    let v_i = x6;
    l5.push(rt::index(&v_parts, &v_i)?);
    }
l5 });
    v_kept = V::list(vec![]);
    'l8: for x7 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w9 = x7;
        let u9 = rt::unpack(&w9, 2)?;
        v_i = u9[0].clone();
        v_value = u9[1].clone();
        if (rt::contains(&rt::g(n::G_AFTER_THEN), &rt::lower(&v_value)?)? && rt::truthy(&v_i) && rt::eq_str(&rt::lower(&rt::index(&v_words, &rt::sub(&v_i, &V::Int(1))?)?)?, "then")) {
            let _ = rt::method(&v_kept, "append", &[rt::add(&rt::index(&v_parts, &rt::mul(&V::Int(2), &v_i)?)?, &if rt::lt(&rt::add(&rt::mul(&V::Int(2), &v_i)?, &V::Int(1))?, &V::int(rt::len(&v_parts)?))? { rt::index(&v_parts, &rt::add(&rt::mul(&V::Int(2), &v_i)?, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() })?], &[])?;
            continue 'l8;
        }
        if rt::contains(&rt::g(n::G_ASK_WORDS), &rt::lower(&v_value)?)? {
            if (rt::eq_str(&rt::lower(&v_value)?, "then") && rt::truthy(&rt::slice(&v_words, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)) {
                let _ = rt::method(&v_kept, "append", &[rt::add(&rt::index(&v_parts, &rt::mul(&V::Int(2), &v_i)?)?, &if rt::lt(&rt::add(&rt::mul(&V::Int(2), &v_i)?, &V::Int(1))?, &V::int(rt::len(&v_parts)?))? { rt::index(&v_parts, &rt::add(&rt::mul(&V::Int(2), &v_i)?, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() })?], &[])?;
                continue 'l8;
            }
            break 'l8;
        }
        let _ = rt::method(&v_kept, "append", &[rt::add(&rt::index(&v_parts, &rt::mul(&V::Int(2), &v_i)?)?, &if rt::lt(&rt::add(&rt::mul(&V::Int(2), &v_i)?, &V::Int(1))?, &V::int(rt::len(&v_parts)?))? { rt::index(&v_parts, &rt::add(&rt::mul(&V::Int(2), &v_i)?, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() })?], &[])?;
    }
    v_out = rt::method(&rt::method(rt::k(K + 2 /*  */), "join", &[v_kept.clone()], &[])?, "strip", &[rt::k(K + 6 /*  ,;: */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::lower(&v_out)?, "endswith", &[rt::k(K + 7 /*  then */).clone()], &[])?) {
        v_out = rt::method(&rt::slice(&v_out, &V::None, &V::Int(-5), &V::None)?, "rstrip", &[rt::k(K + 6 /*  ,;: */).clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__fact_value: rt::Sig = rt::Sig { name: "_fact_value", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when what follows "grew up in" names a place, so "care" and "a council estate" do not.
///
/// The ack side reads the same phrase ("i grew up in care" must not come back as *Care - what's
/// it like there?*), so the reading is shared rather than written twice.
pub fn grown_up_in_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    return Ok(self::_grown_up_in_a_place(&[v_phrase.clone(), rt::k(K + 2 /*  */).clone()])?);
}
static SIG_grown_up_in_a_place: rt::Sig = rt::Sig { name: "grown_up_in_a_place", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// True when what follows "grew up in" is the name of a place and not a way of growing up.
pub fn _grown_up_in_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    let mut v_near = V::Undef;
    v_words = rt::split(&rt::str(&{ let o10 = v_phrase.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_low = V::list({ let mut l11: Vec<V> = Vec::new();
    for x12 in rt::iter(&v_words)? {
    let v_word = x12;
    l11.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?);
    }
l11 });
    if { let mut r13 = false;
    'g13: for x14 in rt::iter(&v_low)? {
    let v_word = x14;
    if rt::contains(&rt::g(n::G_GROWN_NOT_PLACE), &v_word)? { r13 = true; break 'g13; }
    }
r13 } {
        return Ok(V::Bool(false));
    }
    v_near = rt::method(&rt::g(n::G_GROWN_NEAR), "search", &[rt::str(&{ let o15 = v_phrase.clone(); if rt::truthy(&o15) { o15 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    if (rt::truthy(&v_near) && rt::truthy(&self::_place_name(&[rt::method(&v_near, "group", &[V::Int(1)], &[])?])?)) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_GROWN_ARTICLE), &rt::index(&v_low, &V::Int(0))?)? {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::index(&v_low, &V::Int(0))?, "the") {
        return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_low)?), &V::Int(1))? && rt::contains(&rt::g(n::G_COUNTRY_ARTICLE), &rt::index(&v_low, &V::Int(1))?)?)));
    }
    return Ok(V::Bool(true));
}
static SIG__grown_up_in_a_place: rt::Sig = rt::Sig { name: "_grown_up_in_a_place", params: &["phrase", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether the word is one of the language's own, so it is not part of a place's name.
///
/// The name after a naming word is a name because it is not a word the person would have used
/// on its own: "sri lanka" and "new york" are names, "great lengths" and "new job" are not.
/// The plural is looked at too, because a place is not named for a heap of something: "new
/// heights" is not a place and "athens" is.
pub fn _an_everyday_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_tail = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o16 = v_word.clone(); if rt::truthy(&o16) { o16 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(crate::understanding::normalize::n::G_LEXICON), &v_low)? {
        return Ok(V::Bool(true));
    }
    'l18: for x17 in rt::iter(rt::k(K + 10))? {
        v_tail = x17;
        if (rt::truthy(&rt::method(&v_low, "endswith", &[v_tail.clone()], &[])?) && rt::gt(&rt::sub(&V::int(rt::len(&v_low)?), &V::int(rt::len(&v_tail)?))?, &V::Int(2))? && rt::contains(&rt::g(crate::understanding::normalize::n::G_LEXICON), &rt::slice(&v_low, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_everyday_word: rt::Sig = rt::Sig { name: "_an_everyday_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// What the line says they do not drink, as the word a diet says "no" to, or "".
///
/// "i dont drink" names no drink and means alcohol - that is the idiom - and so does a drink
/// given up ("ive given up drinking", "im teetotal"). A named drink counts only when it is one
/// of the drinks a person gives up on purpose, so a shortfall about water stays a shortfall.
pub fn _the_drink_they_do_not_take(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_drank = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o19 = v_text.clone(); if rt::truthy(&o19) { o19 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_DRINKING), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_GAVE_UP_DRINK), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NO_DRINK), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 11 /* alcohol */).clone());
    }
    'l21: for x20 in rt::iter(&V::tuple(vec![rt::g(n::G_NO_DRINK_THING), rt::g(n::G_GAVE_UP_DRINK_THING)]))? {
        v_pattern = x20;
        v_drank = rt::method(&v_pattern, "search", &[v_low.clone()], &[])?;
        if rt::truthy(&v_drank) {
            v_thing = self::_finish(&[rt::method(&v_drank, "group", &[rt::k(K + 12 /* thing */).clone()], &[])?])?;
            v_words = V::list({ let mut l22: Vec<V> = Vec::new();
            for x23 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 13 /* [ ,]+ */).clone(), rt::lower(&v_thing)?], &[])?)? {
            let v_word = x23;
            if !!rt::contains(rt::k(K + 14), &v_word)? { continue; }
            l22.push(v_word.clone());
            }
l22 });
            if (rt::truthy(&v_words) && { let mut r24 = true;
            'g24: for x25 in rt::iter(&v_words)? {
            let v_word = x25;
            if !rt::contains(&rt::g(n::G_DRINK), &v_word)? { r24 = false; break 'g24; }
            }
r24 }) {
                return Ok(v_thing.clone());
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_drink_they_do_not_take: rt::Sig = rt::Sig { name: "_the_drink_they_do_not_take", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the animal in the line is one they are getting, not one they have.
pub fn _coming_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_window = V::Undef;
    let mut v_cue = V::Undef;
    let mut v_between = V::Undef;
    v_window = rt::index(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "split", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(60))?], &[])?, &v_start, &V::None)?], &[])?, &V::Int(-1))?;
    'l27: for x26 in rt::iter(&rt::method(&rt::g(n::G_COMING_HOME), "finditer", &[v_window.clone()], &[])?)? {
        v_cue = x26;
        v_between = rt::slice(&v_window, &rt::method(&v_cue, "end", &[], &[])?, &V::None, &V::None)?;
        if !rt::truthy(&rt::method(&rt::g(n::G_ON_ITS_WAY_BETWEEN), "match", &[v_between.clone()], &[])?) {
            continue 'l27;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__coming_home: rt::Sig = rt::Sig { name: "_coming_home", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// True when the animal is one they want, dislike or had once, not one they have.
///
/// "i dont want a dog" and "i hate cats" name an animal the person does not have; "im thinking
/// about getting a dog" and "i had a dog growing up" name one they may have later or had once.
/// Storing either one answers "You've got a dog" to the next ask, which is the store claiming a
/// pet for them, and it is also what let a take-back hand back an animal nobody mentioned.
pub fn _only_wanted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_window = V::Undef;
    let mut v_cue = V::Undef;
    v_window = rt::index(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "split", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(60))?], &[])?, &v_start, &V::None)?], &[])?, &V::Int(-1))?;
    'l29: for x28 in rt::iter(&rt::method(&rt::g(n::G_NOT_THEIRS), "finditer", &[v_window.clone()], &[])?)? {
        v_cue = x28;
        if rt::truthy(&rt::method(&rt::g(n::G_THEIRS_WORD), "search", &[rt::slice(&v_window, &rt::method(&v_cue, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l29;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NOT_THEIRS_AFTER), "match", &[rt::slice(&v_text, &v_end, &rt::add(&v_end, &V::Int(30))?, &V::None)?], &[])?)));
}
static SIG__only_wanted: rt::Sig = rt::Sig { name: "_only_wanted", params: &["text", "start", "end"], positional: 3, vararg: false, kwarg: false };

/// The record for an animal the person does not have, marked, and a wish marked as a wish.
pub fn _not_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animal = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_start = a[2].clone();
    let mut v_end = a[3].clone();
    let mut v_record = V::Undef;
    v_record = { let mut d30 = rt::Dict::default();
rt::dict_put(&mut d30, rt::k(K + 15 /* animal */).clone(), v_animal.clone())?;
rt::dict_put(&mut d30, rt::k(K + 16 /* name */).clone(), V::None)?;
rt::dict_put(&mut d30, rt::k(K + 17 /* not_theirs */).clone(), V::Bool(true))?;
V::dict(d30) };
    if rt::truthy(&self::_a_wish_for(&[v_text.clone(), v_start.clone()])?) {
        let w31 = V::Bool(true);
        rt::set_index(&v_record, rt::k(K + 18 /* wanted */), w31)?;
    }
    return Ok(v_record.clone());
}
static SIG__not_theirs: rt::Sig = rt::Sig { name: "_not_theirs", params: &["animal", "text", "start", "end"], positional: 4, vararg: false, kwarg: false };

/// True when the animal is one they would like rather than one taken away.
///
/// "i want a labrador", "im thinking about getting a cat" and "i might get a greyhound" all put
/// no animal in the house, and none of them takes one away either. `_only_wanted` reads them
/// together with "not the dog" and "forget the cat", and the modules that answer a take-back
/// ("Right - no dog, then") need the two told apart.
pub fn _a_wish_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_window = V::Undef;
    v_window = rt::index(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "split", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(60))?], &[])?, &v_start, &V::None)?], &[])?, &V::Int(-1))?;
    if rt::truthy(&rt::method(&rt::g(n::G_THEIRS_WORD), "search", &[v_window.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_WISH), "search", &[v_window.clone()], &[])?)));
}
static SIG__a_wish_for: rt::Sig = rt::Sig { name: "_a_wish_for", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The food a phrase about eating names, or "" when the words are not something to eat.
///
/// "sugar" and "red meat" are food, "work" and "the shopping" are not, and the phrase stops at
/// the first filler: "dairy for a month" is the dairy. One reader for both the diet a person
/// names ("im cutting out dairy") and the one they take back ("im back on dairy").
pub fn _the_food_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_raw = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_two = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::split(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o32 = v_raw.clone(); if rt::truthy(&o32) { o32 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_two = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(2), &V::None)?], &[])?;
    if (!rt::contains(&rt::g(n::G_DIET_WHAT), &rt::index(&v_words, &V::Int(0))?)? && !rt::contains(&rt::g(n::G_DIET_WHAT_TWO), &v_two)?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_kept = V::list(vec![]);
    'l34: for x33 in rt::iter(&v_words)? {
        v_word = x33;
        if rt::contains(&rt::g(n::G_DIET_STOP_A_WAY_OF_EATING), &v_word)? {
            break 'l34;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_kept.clone()], &[])?);
}
static SIG__the_food_named: rt::Sig = rt::Sig { name: "_the_food_named", params: &["raw"], positional: 1, vararg: false, kwarg: false };

/// The way of eating a line says with a verb, as they said it, or "".
///
/// "im cutting out dairy" -> "cutting out dairy". Only a food word behind the verb counts, so
/// the shape is never read from "im off work" or "im doing the shopping".
pub fn _a_way_of_eating_said_with_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_food = V::Undef;
    let mut v_what = V::Undef;
    let mut v_doing = V::Undef;
    'l36: for x35 in rt::iter(&rt::method(&rt::g(n::G_DIET_DOING), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x35;
        v_food = self::_the_food_named(&[rt::method(&v_match, "group", &[rt::k(K + 19 /* what */).clone()], &[])?])?;
        if !rt::truthy(&v_food) {
            continue 'l36;
        }
        return Ok(rt::add(&rt::add(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 20 /* doing */).clone()], &[])?)?, rt::k(K + 1 /*   */))?, &v_food)?);
    }
    'l38: for x37 in rt::iter(&rt::method(&rt::g(n::G_DIET_QUIT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x37;
        v_what = rt::split(&rt::method(&v_match, "group", &[rt::k(K + 19 /* what */).clone()], &[])?)?;
        v_food = self::_the_food_named(&[rt::method(rt::k(K + 1 /*   */), "join", &[v_what.clone()], &[])?])?;
        if (!rt::truthy(&v_food) && rt::contains(&rt::g(n::G_EATING_VERB), &rt::index(&v_what, &V::Int(0))?)?) {
            v_food = self::_the_food_named(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_what, &V::Int(1), &V::None, &V::None)?], &[])?])?;
        }
        if !rt::truthy(&v_food) {
            continue 'l38;
        }
        v_doing = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 20 /* doing */).clone()], &[])?)?;
        return Ok(rt::add(&rt::add(&rt::method(&rt::g(n::G_QUIT_AS_DOING), "get", &[v_doing.clone(), v_doing.clone()], &[])?, rt::k(K + 1 /*   */))?, &v_food)?);
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__a_way_of_eating_said_with_a_verb: rt::Sig = rt::Sig { name: "_a_way_of_eating_said_with_a_verb", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The name a "called"/"named" match gives, with its title kept: "Mr Whiskers", "Lady Grey".
pub fn _with_title(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_title = V::Undef;
    let mut v_name = V::Undef;
    v_title = rt::method(&v_match, "group", &[rt::k(K + 21 /* title */).clone()], &[])?;
    v_name = rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
    if !rt::truthy(&v_title) {
        return Ok(v_name.clone());
    }
    if (rt::contains(&rt::g(n::G_NOT_A_NAME), &rt::lower(&v_name)?)? && !rt::contains(&rt::g(n::G_NAME_AFTER_TITLE), &rt::lower(&v_name)?)?) {
        return Ok(rt::method(&v_title, "rstrip", &[rt::k(K + 22 /* . */).clone()], &[])?);
    }
    return Ok(if { let mut r39 = false;
    'g39: for x40 in rt::iter(&rt::add(&v_title, &v_name)?)? {
    let v_char = x40;
    if rt::truthy(&rt::method(&v_char, "isupper", &[], &[])?) { r39 = true; break 'g39; }
    }
r39 } { rt::add(&rt::add(&v_title, rt::k(K + 1 /*   */))?, &v_name)? } else { rt::join(rt::k(K + 1 /*   */), { let mut l41: Vec<V> = Vec::new();
    for x42 in rt::iter(&rt::split(&rt::add(&rt::add(&v_title, rt::k(K + 1 /*   */))?, &v_name)?)?)? {
    let v_word = x42;
    l41.push(rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?);
    }
l41 })? });
}
static SIG__with_title: rt::Sig = rt::Sig { name: "_with_title", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// Where a "called" match names the animal: the title, when there is one, comes first.
pub fn _name_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    return Ok(if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 21 /* title */).clone()], &[])?) { rt::method(&v_match, "start", &[rt::k(K + 21 /* title */).clone()], &[])? } else { rt::method(&v_match, "start", &[rt::k(K + 16 /* name */).clone()], &[])? });
}
static SIG__name_at: rt::Sig = rt::Sig { name: "_name_at", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// A second, different kind of animal in the same line, or "".
///
/// "i have a cat and a dog" names two animals, and the reply it got was "A cat - good to know.
/// What's its name?", which quietly dropped the dog. Which animal a line is about is the wrong
/// question when it is about two, so a reader that would answer for one of them asks this first.
/// Two words for one animal are one animal: "i have two cats" and "a cat and a kitten" are not
/// pairs, so the kinds are compared rather than the words.
pub fn another_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_animal = a[1].clone();
    let mut v_kind = V::Undef;
    let mut v_word = V::Undef;
    let mut v_other = V::Undef;
    v_kind = rt::method(&rt::g(n::G_ANIMAL_KINDS), "get", &[rt::lower(&rt::strip(&rt::str(&{ let o43 = v_animal.clone(); if rt::truthy(&o43) { o43 } else { rt::k(K + 2 /*  */).clone() } }))?)?, rt::k(K + 2 /*  */).clone()], &[])?;
    if !rt::truthy(&v_kind) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l46: for x44 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 23 /* [a-z]+ */).clone(), rt::lower(&rt::str(&{ let o45 = v_text.clone(); if rt::truthy(&o45) { o45 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)? {
        v_word = x44;
        v_other = rt::method(&rt::g(n::G_ANIMAL_KINDS), "get", &[v_word.clone(), rt::k(K + 2 /*  */).clone()], &[])?;
        if (rt::truthy(&v_other) && !rt::eq(&v_other, &v_kind)) {
            return Ok(v_other.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_another_animal: rt::Sig = rt::Sig { name: "another_animal", params: &["text", "animal"], positional: 2, vararg: false, kwarg: false };

/// The word a pet's name was given as, or None when the word only comments on the name.
pub fn _a_name_for_the_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_strict_ly = a[1].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o47 = v_word.clone(); if rt::truthy(&o47) { o47 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if (!rt::truthy(&v_word) || rt::truthy(&self::_not_a_name(&[v_word.clone(), v_strict_ly.clone()])?) || rt::contains(&rt::g(n::G_A_COMMENT_ON_THE_NAME), &v_low)?) {
        return Ok(V::None);
    }
    return Ok(v_word.clone());
}
static SIG__a_name_for_the_pet: rt::Sig = rt::Sig { name: "_a_name_for_the_pet", params: &["word", "strict_ly"], positional: 2, vararg: false, kwarg: false };

/// Whether a word on its own names a thing rather than a person.
///
/// The "im Jess" rules will read any word as a name, and the answer to "what's your name" can
/// be anything at all: "london", "monday", "teacher" and "thirty" all came back as the person's
/// name and then stuck ("You're Wednesday."). The lists the store already keeps decide it - the
/// days, the months, the countries, a number - and the knowledge base's own city and trade
/// lists for the rest, read here so a large module is only loaded when a name is being taken.
pub fn _names_something_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_DAYS), &v_low)? || rt::contains(&rt::g(n::G_MONTHS), &v_low)? || rt::contains(&rt::g(n::G_COUNTRIES), &v_low)? || rt::contains(&rt::g(n::G_NOT_PLACES), &v_low)? || rt::contains(&rt::g(n::G_NUMBER_WORDS), &v_low)? || rt::contains(&rt::g(n::G_JOB_WORDS), &v_low)?) {
        return Ok(V::Bool(true));
    }
    let r48: Result<(), rt::Exc> = 't48: {
        let _ = rt::tr!('t48, rt::import_from(crate::knowledge::ID, "costs"));
        let _ = rt::tr!('t48, rt::import_from(crate::knowledge::ID, "travel"));
        if (rt::tr!('t48, rt::contains(&rt::g(crate::knowledge::travel::n::G_CITIES), &v_low)) || rt::tr!('t48, rt::contains(&rt::g(crate::knowledge::costs::n::G_JOBS), &v_low))) {
            return Ok(V::Bool(true));
        }
        Ok(())
    };
    if let Err(e48) = r48 {
        {
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_something_else: rt::Sig = rt::Sig { name: "_names_something_else", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// Whether a word on its own, in answer to a name question, is what a person is called.
///
/// The rules that read "im Jess" decide it, so a word that says how something is ("its cold",
/// "this is tired") never becomes a name. Returns the name in its spelled form, or None.
pub fn reads_as_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    if !rt::truthy(&self::bare_name(&[v_word.clone()])?) {
        return Ok(V::None);
    }
    v_low = self::_finish(&[rt::str(&{ let o49 = v_word.clone(); if rt::truthy(&o49) { o49 } else { rt::k(K + 2 /*  */).clone() } })])?;
    if (!rt::truthy(&v_low) || rt::contains(&rt::g(n::G_NOT_A_NAME_THING), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_TRAIT), &v_low)? || rt::truthy(&self::_names_something_else(&[v_low.clone()])?)) {
        return Ok(V::None);
    }
    v_name = self::_name(&[rt::add(rt::k(K + 24 /* im  */), &v_low)?])?;
    if (rt::truthy(&v_name) && rt::eq(&self::_finish(&[v_name.clone()])?, &v_low)) {
        return Ok(v_name.clone());
    }
    return Ok(V::None);
}
static SIG_reads_as_a_name: rt::Sig = rt::Sig { name: "reads_as_a_name", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The limit a line states with no figure in it, as the store says it back: "nothing too
/// pricey" -> "not too expensive", "something cheap" -> "cheap". None when the line is not a
/// limit ("the tickets were cheap" is about what they bought).
pub fn vague_budget(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    v_match = rt::method(&rt::g(n::G_VAGUE_BUDGET), "match", &[{ let o50 = v_text.clone(); if rt::truthy(&o50) { o50 } else { rt::k(K + 2 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)?], &[])?, "strip", &[rt::k(K + 25 /*  .,;:! */).clone()], &[])?;
    if (rt::contains(&v_said, rt::k(K + 26 /* cheap */))? && rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 27 /* on  */).clone()], &[])?)) {
        return Ok(rt::k(K + 28 /* on the cheap */).clone());
    }
    if (rt::contains(&v_said, rt::k(K + 26 /* cheap */))? || rt::contains(&v_said, rt::k(K + 29 /* reasonable */))?) {
        return Ok(rt::k(K + 26 /* cheap */).clone());
    }
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 30 /* budget */).clone()], &[])?) {
        return Ok(v_said.clone());
    }
    return Ok(rt::k(K + 31 /* not too expensive */).clone());
}
static SIG_vague_budget: rt::Sig = rt::Sig { name: "vague_budget", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with an age said in words written as figures, so the age readers can read it.
pub fn _the_numbers_in_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_figure = V::Undef;
    if (!rt::truthy(&v_text) || !{ let mut r51 = false;
    'g51: for x52 in rt::iter(&rt::g(n::G__NUMBER_IN_WORDS))? {
    let v_word = x52;
    if rt::contains(&rt::lower(&v_text)?, &v_word)? { r51 = true; break 'g51; }
    }
r51 }) {
        return Ok(v_text.clone());
    }
    v_figure = { static SIG: rt::Sig = rt::Sig { name: "figure", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_text = v_text.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_after = V::Undef;
    let mut v_total = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_BEFORE_A_FIGURE), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    v_after = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_YEARS_AFTER), "match", &[v_after.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_AFTER_A_FIGURE), "match", &[v_after.clone()], &[])?)) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    v_total = rt::b(B::sum, &[rt::generator({ let mut l53: Vec<V> = Vec::new();
    for x54 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 32 /* [-\\s]+ */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 33 /* words */).clone()], &[])?)?], &[])?)? {
    let v_part = x54;
    l53.push(rt::method(&rt::g(n::G__NUMBER_IN_WORDS), "get", &[v_part.clone(), V::Int(0)], &[])?);
    }
l53 })], &[])?;
    return Ok(if rt::truthy(&v_total) { rt::str(&v_total) } else { rt::method(&v_match, "group", &[V::Int(0)], &[])? });
}) };
    return Ok(rt::method(&rt::g(n::G_AGE_IN_WORDS), "sub", &[v_figure.clone(), v_text.clone()], &[])?);
}
static SIG__the_numbers_in_words: rt::Sig = rt::Sig { name: "_the_numbers_in_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The height a line states as the words to say it back in, or "".
///
/// Only the shapes that name a height: a bare "im 5" is not one, and the inches have to be real
/// ones, so "5 foot 14" is not a reading of anything.
pub fn _how_tall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_inches = V::Undef;
    v_match = rt::method(&rt::g(n::G_HEIGHT_CM), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_match) {
        return Ok(rt::add(&rt::method(&v_match, "group", &[rt::k(K + 34 /* cm */).clone()], &[])?, rt::k(K + 34 /* cm */))?);
    }
    v_match = { let o55 = rt::method(&rt::g(n::G_HEIGHT_FEET), "search", &[v_text.clone()], &[])?; if rt::truthy(&o55) { o55 } else { rt::method(&rt::g(n::G_HEIGHT_BARE), "match", &[v_text.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_inches = rt::method(&rt::g(n::G_INCH_WORDS), "get", &[rt::lower(&{ let o56 = rt::method(&v_match, "group", &[rt::k(K + 35 /* inches */).clone()], &[])?; if rt::truthy(&o56) { o56 } else { rt::k(K + 2 /*  */).clone() } })?, { let o57 = rt::method(&v_match, "group", &[rt::k(K + 35 /* inches */).clone()], &[])?; if rt::truthy(&o57) { o57 } else { rt::k(K + 2 /*  */).clone() } }], &[])?;
    if (rt::truthy(&v_inches) && !rt::truthy(&rt::method(&v_inches, "isdigit", &[], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&v_inches) && rt::ge(&rt::b(B::int, &[v_inches.clone()], &[])?, &V::Int(12))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::add(&rt::add(&rt::method(&v_match, "group", &[rt::k(K + 36 /* feet */).clone()], &[])?, rt::k(K + 37 /*  foot */))?, &if rt::truthy(&v_inches) { rt::add(rt::k(K + 1 /*   */), &rt::str(&rt::b(B::int, &[v_inches.clone()], &[])?))? } else { rt::k(K + 2 /*  */).clone() })?);
}
static SIG__how_tall: rt::Sig = rt::Sig { name: "_how_tall", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The date as far as the clause it is said in goes: "may and my sons is in july" -> "may".
pub fn _the_date_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_date = a[0].clone();
    return Ok(rt::index(&rt::method(&rt::g(n::G_A_DATE_CLAUSE_ENDS), "split", &[rt::str(&{ let o58 = v_date.clone(); if rt::truthy(&o58) { o58 } else { rt::k(K + 2 /*  */).clone() } })], &[])?, &V::Int(0))?);
}
static SIG__the_date_clause: rt::Sig = rt::Sig { name: "_the_date_clause", params: &["date"], positional: 1, vararg: false, kwarg: false };

/// The date words of a birthday clause, or "" when they name no date at all.
///
/// A birthday is the one fact kept as a date, so the words after it have to look like one - a
/// month or a figure - and a line that goes on about the day ("my birthday is going to be
/// quiet", "my birthday is a big one this year") names no date.
pub fn _a_birthday_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_date = V::Undef;
    let mut v_looks_like_a_date = V::Undef;
    v_date = rt::strip(&self::_the_date_clause(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o59 = v_after.clone(); if rt::truthy(&o59) { o59 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?])?)?;
    v_date = rt::method(&v_date, "rstrip", &[rt::k(K + 38 /*  .,;: */).clone()], &[])?;
    v_date = rt::b(B::re_sub, &[rt::k(K + 39 /* ^(?:in|on)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_date.clone()], &[])?;
    v_looks_like_a_date = { let o60 = V::Bool({ let mut r61 = false;
    'g61: for x62 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 41 /* [^a-z0-9]+ */).clone(), v_date.clone()], &[])?)? {
    let v_word = x62;
    if rt::contains(&rt::g(n::G_MONTHS), &v_word)? { r61 = true; break 'g61; }
    }
r61 }); if rt::truthy(&o60) { o60 } else { rt::b(B::re_search, &[rt::k(K + 40 /* \\d */).clone(), v_date.clone()], &[])? } };
    if (!rt::truthy(&v_date) || !rt::truthy(&v_looks_like_a_date)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 42).clone(), v_date.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(v_date.clone());
}
static SIG__a_birthday_date: rt::Sig = rt::Sig { name: "_a_birthday_date", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// The unit a weight was said in, however they pluralised it.
///
/// "12 stones" is the same weight as "12 stone", and people write both; the store keeps one
/// spelling for each unit, so the plural is looked up as its singular rather than listed twice.
pub fn _weight_unit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_unit = V::Undef;
    v_word = rt::lower(&rt::str(&{ let o63 = v_word.clone(); if rt::truthy(&o63) { o63 } else { rt::k(K + 2 /*  */).clone() } }))?;
    v_unit = rt::get(&rt::g(n::G_WEIGH_UNITS), &v_word)?;
    if (rt::is_none(&v_unit) && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?)) {
        v_unit = rt::get(&rt::g(n::G_WEIGH_UNITS), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?;
    }
    return Ok(v_unit.clone());
}
static SIG__weight_unit: rt::Sig = rt::Sig { name: "_weight_unit", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a person's word names an in-law: "brother in law", "mother-in-law", "inlaws".
pub fn an_in_law(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_IN_LAW_WORD), "match", &[rt::strip(&rt::str(&{ let o64 = v_word.clone(); if rt::truthy(&o64) { o64 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)));
}
static SIG_an_in_law: rt::Sig = rt::Sig { name: "an_in_law", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// "partner's mum" for "my partners mum", or "" when the line names no pair of people.
pub fn a_chained_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_first = V::Undef;
    v_found = rt::method(&rt::g(n::G_CHAINED_PERSON), "search", &[rt::str(&{ let o65 = v_text.clone(); if rt::truthy(&o65) { o65 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_first = rt::b(B::re_sub, &[rt::k(K + 44 /* (?:'s|\\u2019s|s)$ */).clone(), rt::k(K + 2 /*  */).clone(), rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 45 /* first */).clone()], &[])?)?], &[])?;
    return Ok(rt::add(&rt::add(&v_first, rt::k(K + 46 /* 's  */))?, &rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 47 /* second */).clone()], &[])?)?)?);
}
static SIG_a_chained_person: rt::Sig = rt::Sig { name: "a_chained_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The number a person wrote as a word or a digit, or None when it says no number at all.
pub fn a_stated_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_total = V::Undef;
    v_said = rt::lower(&rt::strip(&rt::str(&{ let o66 = v_word.clone(); if rt::truthy(&o66) { o66 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_said.clone()], &[])?);
    }
    v_total = rt::b(B::sum, &[rt::generator({ let mut l67: Vec<V> = Vec::new();
    for x68 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 32 /* [-\\s]+ */).clone(), v_said.clone()], &[])?)? {
    let v_part = x68;
    l67.push(rt::method(&rt::g(n::G__NUMBER_IN_WORDS), "get", &[v_part.clone(), V::Int(0)], &[])?);
    }
l67 })], &[])?;
    return Ok({ let o69 = v_total.clone(); if rt::truthy(&o69) { o69 } else { V::None } });
}
static SIG_a_stated_number: rt::Sig = rt::Sig { name: "a_stated_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A person's word said plainly: "brother in law" and "brother-in-law" are one person.
///
/// The store keeps one entry per person, and the pronoun that fits her is one word: "my
/// brother-in-law" and "my brother in law" are the same brother in law, said two ways.
pub fn a_person_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    v_plain = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::b(B::re_sub, &[rt::k(K + 48 /* [ \\t]*-[ \\t]* */).clone(), rt::k(K + 1 /*   */).clone(), rt::lower(&rt::strip(&rt::str(&{ let o70 = v_word.clone(); if rt::truthy(&o70) { o70 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?)?], &[])?;
    return Ok(rt::b(B::re_sub, &[rt::k(K + 49 /* \\bin laws$ */).clone(), rt::k(K + 50 /* in law */).clone(), v_plain.clone()], &[])?);
}
static SIG_a_person_word: rt::Sig = rt::Sig { name: "a_person_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The entry for one person, when the word for the relation can be more than one of them.
///
/// "my son jack is 6 and my son sam is 9" is two sons, so the word "son" alone does not say
/// which of them an age belongs to: the name in the clause does. A fact with no name of its own
/// ("he is 9", "my son is 9") still goes on the person the chat just named, so an entry with no
/// name is a match for anything.
pub fn _the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_who = a[1].clone();
    let mut v_name = a[2].clone();
    let mut v_one = V::Undef;
    v_who = self::a_person_word(&[v_who.clone()])?;
    'l72: for x71 in rt::iter(&v_found)? {
        v_one = x71;
        if !rt::eq(&rt::get(&v_one, rt::k(K + 51 /* who */))?, &v_who) {
            continue 'l72;
        }
        if (rt::truthy(&v_name) && rt::truthy(&rt::get(&v_one, rt::k(K + 16 /* name */))?) && !rt::eq(&rt::lower(&rt::str(&rt::index(&v_one, rt::k(K + 16 /* name */))?))?, &rt::lower(&rt::str(&v_name))?)) {
            continue 'l72;
        }
        return Ok(v_one.clone());
    }
    return Ok(V::None);
}
static SIG__the_person: rt::Sig = rt::Sig { name: "_the_person", params: &["found", "who", "name"], positional: 3, vararg: false, kwarg: false };

/// A relation's own name and age: [{"who": "mum", "name": "Janet", "age": "72"}].
pub fn _relation_facts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_match = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_name = V::Undef;
    let mut v_names = V::Undef;
    let mut v_who1 = V::Undef;
    let mut v_who2 = V::Undef;
    let mut v_said = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_named = V::Undef;
    let mut v_age = V::Undef;
    let mut v_made = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_months = V::Undef;
    let mut v_known = V::Undef;
    let mut v_tasted = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_key = V::Undef;
    let mut v_held = V::Undef;
    let mut v_date = V::Undef;
    let mut v_said_who = V::Undef;
    let mut v_said_pronoun = V::Undef;
    let mut v_pronoun_word = V::Undef;
    let mut v_person = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_same_breath = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_word = V::Undef;
    v_found = V::list(vec![]);
    v_text = self::stated_not_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(v_found.clone());
    }
    v_entry = { static SIG: rt::Sig = rt::Sig { name: "entry", params: &["who", "name"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![V::Undef, rt::k(K + 2 /*  */).clone()]; let v_found = v_found.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_made = V::Undef;
    v_who = self::a_person_word(&[v_who.clone()])?;
    'l74: for x73 in rt::iter(&v_found)? {
        v_known = x73;
        if !rt::eq(&rt::get(&v_known, rt::k(K + 51 /* who */))?, &v_who) {
            continue 'l74;
        }
        if (rt::truthy(&v_name) && rt::truthy(&rt::get(&v_known, rt::k(K + 16 /* name */))?) && !rt::eq(&rt::lower(&rt::str(&rt::index(&v_known, rt::k(K + 16 /* name */))?))?, &rt::lower(&rt::str(&v_name))?)) {
            continue 'l74;
        }
        return Ok(v_known.clone());
    }
    v_made = { let mut d75 = rt::Dict::default();
rt::dict_put(&mut d75, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
V::dict(d75) };
    let _ = rt::method(&v_found, "append", &[v_made.clone()], &[])?;
    return Ok(v_made.clone());
}) };
    'l77: for x76 in rt::iter(&rt::method(&rt::g(n::G_RELATION_POSSESSIVE_AGE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x76;
        let w78 = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
        rt::set_index(&rt::call(&v_entry.clone(), &[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?], &[])?, rt::k(K + 52 /* age */), w78)?;
    }
    'l80: for x79 in rt::iter(&V::tuple(vec![rt::g(n::G_RELATION_NAME), rt::g(n::G_RELATION_POSSESSIVE_NAME), rt::g(n::G_RELATION_NAMED_AGE), rt::g(n::G_RELATION_HAVE_NAME)]))? {
        v_pattern = x79;
        'l82: for x81 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x81;
            v_name = self::_finish(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?])?;
            if (!rt::truthy(&v_name) || rt::truthy(&self::_not_a_name(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?, V::Bool(false)])?)) {
                continue 'l82;
            }
            if !rt::truthy(&self::_name_after_a_title(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?])?) {
                continue 'l82;
            }
            if rt::contains(&rt::g(n::G__A_WORD_FOR_A_PERSON), &rt::lower(&rt::str(&rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?))?)? {
                continue 'l82;
            }
            let _ = rt::method(&rt::call(&v_entry.clone(), &[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?, self::_tidy(&[v_name.clone()])?], &[])?, "setdefault", &[rt::k(K + 16 /* name */).clone(), self::_tidy_a_titled_name(&[v_name.clone()])?], &[])?;
        }
    }
    'l84: for x83 in rt::iter(&rt::method(&rt::g(n::G_RELATION_BARE_NAME), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x83;
        v_name = self::_bare_name(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?, V::Bool(false)])?;
        if rt::truthy(&v_name) {
            let _ = rt::method(&rt::call(&v_entry.clone(), &[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?, v_name.clone()], &[])?, "setdefault", &[rt::k(K + 16 /* name */).clone(), v_name.clone()], &[])?;
        }
    }
    'l86: for x85 in rt::iter(&rt::method(&rt::g(n::G_RELATION_PAIR_NAMES), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x85;
        v_names = V::list(vec![self::_bare_name(&[rt::method(&v_match, "group", &[rt::k(K + 53 /* name1 */).clone()], &[])?, V::Bool(true)])?, self::_bare_name(&[rt::method(&v_match, "group", &[rt::k(K + 54 /* name2 */).clone()], &[])?, V::Bool(true)])?]);
        if rt::truthy(&rt::b(B::all, &[v_names.clone()], &[])?) {
            v_who1 = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 55 /* who1 */).clone()], &[])?)?;
            v_who2 = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 56 /* who2 */).clone()], &[])?)?;
            let _ = rt::method(&v_found, "append", &[{ let mut d87 = rt::Dict::default();
rt::dict_put(&mut d87, rt::k(K + 51 /* who */).clone(), rt::add(&rt::add(&v_who1, rt::k(K + 57 /*  and  */))?, &v_who2)?)?;
rt::dict_put(&mut d87, rt::k(K + 58 /* names */).clone(), v_names.clone())?;
V::dict(d87) }], &[])?;
        }
    }
    'l89: for x88 in rt::iter(&rt::method(&rt::g(n::G_GROUP_NAMED_NAMES), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x88;
        v_said = V::list({ let mut l90: Vec<V> = Vec::new();
        for x91 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 59 /* \\s*(?:,|and)\\s* */).clone(), rt::method(&v_match, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?], &[])?)? {
        let v_word = x91;
        if !rt::truthy(&v_word) { continue; }
        l90.push(v_word.clone());
        }
l90 });
        v_names = V::list({ let mut l92: Vec<V> = Vec::new();
        for x93 in rt::iter(&v_said)? {
        let v_word = x93;
        l92.push(self::_bare_name(&[v_word.clone(), V::Bool(true)])?);
        }
l92 });
        if (rt::lt(&V::int(rt::len(&v_names)?), &V::Int(2))? || !rt::truthy(&rt::b(B::all, &[v_names.clone()], &[])?)) {
            continue 'l89;
        }
        v_who = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?;
        if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 56 /* who2 */).clone()], &[])?) {
            v_who = rt::add(&rt::add(&v_who, rt::k(K + 57 /*  and  */))?, &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 56 /* who2 */).clone()], &[])?)?)?;
        }
        let _ = rt::method(&v_found, "append", &[{ let mut d94 = rt::Dict::default();
rt::dict_put(&mut d94, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d94, rt::k(K + 58 /* names */).clone(), v_names.clone())?;
V::dict(d94) }], &[])?;
    }
    'l96: for x95 in rt::iter(&rt::method(&rt::g(n::G_GROUP_NAMED_AGES), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x95;
        v_pair = rt::b(B::re_findall, &[rt::k(K + 61 /* ([A-Za-z][A-Za-z'-]{1,19})\\s+(\\d{1,3}) */).clone(), rt::method(&v_match, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?], &[])?;
        if rt::lt(&V::int(rt::len(&v_pair)?), &V::Int(2))? {
            continue 'l96;
        }
        v_named = V::list({ let mut l97: Vec<V> = Vec::new();
        for x98 in rt::iter(&v_pair)? {
        let u99 = rt::unpack(&x98, 2)?;
        let v_said = u99[0].clone();
        let v_age = u99[1].clone();
        l97.push(V::tuple(vec![v_said.clone(), self::_bare_name(&[v_said.clone(), V::Bool(true)])?, v_age.clone()]));
        }
l97 });
        if !{ let mut r100 = true;
        'g100: for x101 in rt::iter(&v_named)? {
        let u102 = rt::unpack(&x101, 3)?;
        let v__ = u102[0].clone();
        let v_name = u102[1].clone();
        let v__ = u102[2].clone();
        if !rt::truthy(&v_name) { r100 = false; break 'g100; }
        }
r100 } {
            continue 'l96;
        }
        'l104: for x103 in rt::iter(&v_named)? {
            let w105 = x103;
            let u105 = rt::unpack(&w105, 3)?;
            v_who = u105[0].clone();
            v_name = u105[1].clone();
            v_age = u105[2].clone();
            v_made = { let mut d106 = rt::Dict::default();
rt::dict_put(&mut d106, rt::k(K + 51 /* who */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?)?;
rt::dict_put(&mut d106, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
rt::dict_put(&mut d106, rt::k(K + 52 /* age */).clone(), rt::b(B::int, &[v_age.clone()], &[])?)?;
V::dict(d106) };
            if !rt::contains(&v_found, &v_made)? {
                let _ = rt::method(&v_found, "append", &[v_made.clone()], &[])?;
            }
        }
    }
    'l108: for x107 in rt::iter(&rt::method(&rt::g(n::G_BABY_AGE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x107;
        v_made = rt::call(&v_entry.clone(), &[rt::lower(&rt::str(&{ let o110 = rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?; if rt::truthy(&o110) { o110 } else { { let o109 = rt::method(&v_match, "group", &[rt::k(K + 63 /* little */).clone()], &[])?; if rt::truthy(&o109) { o109 } else { rt::k(K + 62 /* baby */).clone() } } } }))?], &[])?;
        if rt::truthy(&rt::method(&rt::lower(&rt::str(&rt::method(&v_match, "group", &[rt::k(K + 64 /* unit */).clone()], &[])?))?, "startswith", &[rt::k(K + 65 /* month */).clone()], &[])?) {
            let _ = rt::method(&v_made, "setdefault", &[rt::k(K + 66 /* months */).clone(), rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?], &[])?;
        } else {
            let _ = rt::method(&v_made, "setdefault", &[rt::k(K + 52 /* age */).clone(), rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?], &[])?;
        }
    }
    'l112: for x111 in rt::iter(&rt::method(&rt::g(n::G_MONTH_OLD_BABY), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x111;
        let _ = rt::method(&rt::call(&v_entry.clone(), &[rt::k(K + 62 /* baby */).clone()], &[])?, "setdefault", &[rt::k(K + 66 /* months */).clone(), rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?], &[])?;
    }
    'l114: for x113 in rt::iter(&V::tuple(vec![rt::g(n::G_RELATION_AGE), rt::g(n::G_THE_PLACE_AGE), rt::g(n::G_RELATION_NAMED_AGE), rt::g(n::G_RELATION_WHOS_AGE)]))? {
        v_pattern = x113;
        v_clause = V::Bool(rt::is(&v_pattern, &rt::g(n::G_RELATION_WHOS_AGE)));
        'l116: for x115 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x115;
            v_rest = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
            v_months = self::_month_age_after(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?;
            if rt::truthy(&v_months) {
                let _ = rt::method(&rt::call(&v_entry.clone(), &[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?], &[])?, "setdefault", &[rt::k(K + 66 /* months */).clone(), rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?], &[])?;
                continue 'l116;
            }
            if !(rt::truthy(&v_clause) || rt::truthy(&rt::method(&rt::g(n::G_AGE_TAIL), "match", &[v_rest.clone()], &[])?)) {
                continue 'l116;
            }
            v_named = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 16 /* name */))?;
            v_known = if rt::truthy(&v_named) { rt::call(&v_entry.clone(), &[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?, self::_tidy(&[v_named.clone()])?], &[])? } else { rt::call(&v_entry.clone(), &[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?], &[])? };
            let _ = rt::method(&v_known, "setdefault", &[rt::k(K + 52 /* age */).clone(), rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?], &[])?;
        }
    }
    'l118: for x117 in rt::iter(&crate::memory::taste::read_other(&[v_text.clone()])?)? {
        v_tasted = x117;
        v_thing = rt::get(&v_tasted, rt::k(K + 12 /* thing */))?;
        if !rt::truthy(&v_thing) {
            continue 'l118;
        }
        v_key = if rt::eq_str(&rt::get(&v_tasted, rt::k(K + 68 /* how */))?, "yes") { rt::k(K + 69 /* likes */).clone() } else { rt::k(K + 70 /* dislikes */).clone() };
        if (rt::truthy(&rt::get(&v_tasted, rt::k(K + 71 /* eaten */))?) && rt::meets(&rt::b(B::set, &[rt::split(&rt::str(&v_thing))?], &[])?, &rt::g(n::G_DIET_GROUP))?) {
            continue 'l118;
        }
        v_who = rt::get(&v_tasted, rt::k(K + 51 /* who */))?;
        if rt::truthy(&v_who) {
            v_known = rt::call(&v_entry.clone(), &[v_who.clone()], &[])?;
        } else {
            v_known = 'n119: {             for x120 in rt::iter(&v_found)? {
            let v_made = x120;
            if !(rt::eq(&rt::get(&v_made, rt::k(K + 72 /* pronoun */))?, &rt::get(&v_tasted, rt::k(K + 72 /* pronoun */))?) && !rt::truthy(&rt::get(&v_made, rt::k(K + 51 /* who */))?)) { continue; }
            break 'n119 v_made.clone();
            }
V::None };
            if rt::is_none(&v_known) {
                v_known = { let mut d121 = rt::Dict::default();
rt::dict_put(&mut d121, rt::k(K + 72 /* pronoun */).clone(), { let o122 = rt::get(&v_tasted, rt::k(K + 72 /* pronoun */))?; if rt::truthy(&o122) { o122 } else { rt::k(K + 2 /*  */).clone() } })?;
V::dict(d121) };
                let _ = rt::method(&v_found, "append", &[v_known.clone()], &[])?;
            }
        }
        v_held = rt::method(&v_known, "setdefault", &[v_key.clone(), V::list(vec![])], &[])?;
        if !rt::contains(&v_held, &v_thing)? {
            let _ = rt::method(&v_held, "append", &[v_thing.clone()], &[])?;
        }
    }
    'l124: for x123 in rt::iter(&rt::method(&rt::g(n::G_OTHER_BIRTHDAY), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x123;
        v_date = self::_a_birthday_date(&[rt::method(&v_match, "group", &[rt::k(K + 73 /* date */).clone()], &[])?])?;
        if !rt::truthy(&v_date) {
            continue 'l124;
        }
        v_said_who = rt::lower(&{ let o125 = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 51 /* who */))?; if rt::truthy(&o125) { o125 } else { rt::k(K + 2 /*  */).clone() } })?;
        v_said_pronoun = rt::lower(&{ let o126 = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 72 /* pronoun */))?; if rt::truthy(&o126) { o126 } else { rt::k(K + 2 /*  */).clone() } })?;
        if rt::truthy(&v_said_who) {
            v_known = rt::call(&v_entry.clone(), &[v_said_who.clone()], &[])?;
        } else {
            v_pronoun_word = rt::method(&rt::g(n::G_BIRTHDAY_PRONOUN), "get", &[v_said_pronoun.clone(), v_said_pronoun.clone()], &[])?;
            v_person = self::_the_person_the_pronoun_is(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?, v_pronoun_word.clone()])?;
            if rt::truthy(&v_person) {
                v_known = rt::call(&v_entry.clone(), &[v_person.clone()], &[])?;
            } else {
                v_known = 'n127: {                 for x128 in rt::iter(&v_found)? {
                let v_made = x128;
                if !(rt::eq(&rt::get(&v_made, rt::k(K + 72 /* pronoun */))?, &v_pronoun_word) && !rt::truthy(&rt::get(&v_made, rt::k(K + 51 /* who */))?)) { continue; }
                break 'n127 v_made.clone();
                }
V::None };
                if rt::is_none(&v_known) {
                    v_known = { let mut d129 = rt::Dict::default();
rt::dict_put(&mut d129, rt::k(K + 72 /* pronoun */).clone(), v_pronoun_word.clone())?;
V::dict(d129) };
                    let _ = rt::method(&v_found, "append", &[v_known.clone()], &[])?;
                }
            }
        }
        let _ = rt::method(&v_known, "setdefault", &[rt::k(K + 74 /* birthday */).clone(), v_date.clone()], &[])?;
    }
    v_pronoun = rt::method(&rt::g(n::G_PRONOUN_AGE), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_pronoun) && rt::is_none(&self::a_stated_number(&[rt::method(&v_pronoun, "group", &[rt::k(K + 52 /* age */).clone()], &[])?])?)) {
        v_pronoun = V::None;
    }
    if (rt::truthy(&v_pronoun) && rt::truthy(&rt::method(&v_pronoun, "group", &[rt::k(K + 75 /* come */).clone()], &[])?)) {
        v_same_breath = rt::index(&rt::b(B::re_split, &[rt::k(K + 76 /* [.!?] */).clone(), rt::slice(&v_text, &rt::method(&v_pronoun, "end", &[], &[])?, &V::None, &V::None)?, V::Int(1)], &[])?, &V::Int(0))?;
        if rt::truthy(&rt::method(&rt::g(n::G_HOW_THEY_FEEL), "search", &[v_same_breath.clone()], &[])?) {
            v_pronoun = V::None;
        }
    }
    if (rt::truthy(&v_pronoun) && rt::truthy(&self::_month_age_after(&[v_text.clone(), rt::method(&v_pronoun, "end", &[], &[])?])?)) {
        v_fits = if rt::eq_str(&rt::lower(&rt::method(&v_pronoun, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?, "she") { rt::g(n::G_SHE) } else { rt::g(n::G_HE) };
        let mut else131 = true;
        'l131: for x130 in rt::iter(&v_found)? {
            v_known = x130;
            if (!rt::contains(&v_known, rt::k(K + 52 /* age */))? && !rt::contains(&v_known, rt::k(K + 66 /* months */))? && rt::contains(&v_fits, &rt::get(&v_known, rt::k(K + 51 /* who */))?)?) {
                let w132 = self::a_stated_number(&[rt::method(&v_pronoun, "group", &[rt::k(K + 52 /* age */).clone()], &[])?])?;
                rt::set_index(&v_known, rt::k(K + 66 /* months */), w132)?;
                else131 = false;
                break 'l131;
            }
        }
        if else131 {
            if !{ let mut r133 = false;
            'g133: for x134 in rt::iter(&v_found)? {
            let v_made = x134;
            if rt::contains(&v_made, rt::k(K + 66 /* months */))? { r133 = true; break 'g133; }
            }
r133 } {
                let _ = rt::method(&v_found, "append", &[{ let mut d135 = rt::Dict::default();
rt::dict_put(&mut d135, rt::k(K + 66 /* months */).clone(), self::a_stated_number(&[rt::method(&v_pronoun, "group", &[rt::k(K + 52 /* age */).clone()], &[])?])?)?;
rt::dict_put(&mut d135, rt::k(K + 72 /* pronoun */).clone(), rt::lower(&rt::method(&v_pronoun, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?)?;
V::dict(d135) }], &[])?;
            }
        }
    } else {
        if (rt::truthy(&v_pronoun) && rt::truthy(&rt::method(&rt::g(n::G_AGE_TAIL), "match", &[rt::slice(&v_text, &rt::method(&v_pronoun, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            v_word = rt::lower(&rt::method(&v_pronoun, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?;
            v_fits = if rt::eq_str(&v_word, "she") { rt::g(n::G_SHE) } else { if rt::eq_str(&v_word, "he") { rt::g(n::G_HE) } else { rt::b(B::frozenset, &[], &[])? } };
            'l137: for x136 in rt::iter(&v_found)? {
                v_known = x136;
                if (!rt::contains(&v_known, rt::k(K + 52 /* age */))? && rt::contains(&v_fits, &rt::get(&v_known, rt::k(K + 51 /* who */))?)?) {
                    let w138 = self::a_stated_number(&[rt::method(&v_pronoun, "group", &[rt::k(K + 52 /* age */).clone()], &[])?])?;
                    rt::set_index(&v_known, rt::k(K + 52 /* age */), w138)?;
                    break 'l137;
                }
            }
            if !{ let mut r139 = false;
            'g139: for x140 in rt::iter(&v_found)? {
            let v_made = x140;
            if rt::contains(&v_made, rt::k(K + 52 /* age */))? { r139 = true; break 'g139; }
            }
r139 } {
                v_word = rt::lower(&rt::method(&v_pronoun, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?;
                v_person = self::_the_person_the_pronoun_is(&[v_text.clone(), rt::method(&v_pronoun, "start", &[], &[])?, v_word.clone()])?;
                if rt::truthy(&v_person) {
                    let _ = rt::method(&v_found, "append", &[{ let mut d141 = rt::Dict::default();
rt::dict_put(&mut d141, rt::k(K + 51 /* who */).clone(), v_person.clone())?;
rt::dict_put(&mut d141, rt::k(K + 52 /* age */).clone(), self::a_stated_number(&[rt::method(&v_pronoun, "group", &[rt::k(K + 52 /* age */).clone()], &[])?])?)?;
V::dict(d141) }], &[])?;
                } else {
                    let _ = rt::method(&v_found, "append", &[{ let mut d142 = rt::Dict::default();
rt::dict_put(&mut d142, rt::k(K + 52 /* age */).clone(), self::a_stated_number(&[rt::method(&v_pronoun, "group", &[rt::k(K + 52 /* age */).clone()], &[])?])?)?;
rt::dict_put(&mut d142, rt::k(K + 72 /* pronoun */).clone(), v_word.clone())?;
V::dict(d142) }], &[])?;
                }
            }
        }
    }
    return Ok(V::list({ let mut l143: Vec<V> = Vec::new();
    for x144 in rt::iter(&v_found)? {
    let v_known = x144;
    if !(rt::gt(&V::int(rt::len(&v_known)?), &V::Int(1))? || !rt::contains(&v_known, rt::k(K + 51 /* who */))?) { continue; }
    l143.push(v_known.clone());
    }
l143 }));
}
static SIG__relation_facts: rt::Sig = rt::Sig { name: "_relation_facts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The relation inside a step- or grand-word, so the pronoun it takes can be read from it.
pub fn _kin_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_prefix = V::Undef;
    'l146: for x145 in rt::iter(rt::k(K + 79))? {
        v_prefix = x145;
        if (rt::truthy(&rt::method(&v_word, "startswith", &[v_prefix.clone()], &[])?) && rt::contains(&rt::bit_or(&rt::g(n::G__SHE_SAID), &rt::g(n::G__HE_SAID))?, &rt::slice(&v_word, &V::int(rt::len(&v_prefix)?), &V::None, &V::None)?)?) {
            return Ok(rt::slice(&v_word, &V::int(rt::len(&v_prefix)?), &V::None, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__kin_pronoun: rt::Sig = rt::Sig { name: "_kin_pronoun", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The pronoun a word for a person names from inside it: "she", "he", or "" for neither.
///
/// Read from the word rather than listed again: a goddaughter is a daughter and a nanna a nan, so
/// the relation a longer word is built from decides it, where the words written out by hand above
/// only ever knew the ones somebody had thought of. A word that names no gender of its own gets
/// nothing, because these sets are also what a reply reads to say "her" or "him": a stepchild
/// given both would be called "her" by a bot that should have said "them".
pub fn _sided(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_inside = V::Undef;
    let mut v_gendered = V::Undef;
    v_inside = self::_kin_pronoun(&[v_word.clone()])?;
    'l148: for x147 in rt::iter(&rt::b(B::sorted, &[rt::bit_or(&rt::g(n::G__SHE_SAID), &rt::g(n::G__HE_SAID))?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_gendered = x147;
        if (rt::truthy(&rt::method(&v_inside, "startswith", &[v_gendered.clone()], &[])?) || rt::truthy(&rt::method(&v_inside, "endswith", &[v_gendered.clone()], &[])?)) {
            return Ok(if rt::contains(&rt::g(n::G__SHE_SAID), &v_gendered)? { rt::k(K + 77 /* she */).clone() } else { rt::k(K + 78 /* he */).clone() });
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__sided: rt::Sig = rt::Sig { name: "_sided", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the speaker's own body complaining, read by the pool that owns it.
///
/// `bot/compose/badnews.py` already has the reading ("my knee hurts", "i have a bad back", and
/// not "she has a bad chest"), so it is asked rather than a second list kept here. Imported
/// inside the call because badnews is a composer module and the store is read before it exists.
pub fn _own_body_is_the_trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let r149: Result<(), rt::Exc> = 't149: {
        let _ = rt::tr!('t149, rt::import_from(crate::compose::badnews::ID, "reads_like_a_symptom"));
        Ok(())
    };
    if let Err(e149) = r149 {
        {
            return Ok(V::Bool(false));
        }
    }
    let r150: Result<(), rt::Exc> = 't150: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t150, crate::compose::badnews::reads_like_a_symptom(&[v_clean.clone()])))));
        Ok(())
    };
    if let Err(e150) = r150 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__own_body_is_the_trouble: rt::Sig = rt::Sig { name: "_own_body_is_the_trouble", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The limit a line puts on a plan - the feet, the money, or some other thing to avoid.
///
/// "nothing too tiring", "no long walks", "my sister cant walk far", "we need to keep it
/// cheap": the person is saying what to leave out of the plan, never how they are. The reading
/// is here because the plan reader would otherwise file one as a plan, and the mood readers ask
/// it too, so it has to be one reading both can ask. None when the line puts no limit on anything.
pub fn a_limit_on_the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_match = V::Undef;
    let mut v_hit = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_clean = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    if (!rt::truthy(&v_clean) || rt::contains(&v_clean, rt::k(K + 80 /* ? */))?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_A_LIMIT), "search", &[v_clean.clone()], &[])?;
    if rt::is_none(&v_match) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_own_body_is_the_trouble(&[v_clean.clone()])?) {
        return Ok(V::None);
    }
    v_hit = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
    if (rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 81 /* move */).clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 82).clone(), v_hit.clone()], &[])?)) {
        return Ok(rt::k(K + 81 /* move */).clone());
    }
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G_MONEY_LIMIT), "search", &[v_hit.clone()], &[])?) { rt::k(K + 83 /* money */).clone() } else { rt::k(K + 84 /* other */).clone() });
}
static SIG_a_limit_on_the_plan: rt::Sig = rt::Sig { name: "a_limit_on_the_plan", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the clause reports something the person has already done.
///
/// Only the verb right after the person is read, so "im excited about my holiday next week"
/// (the verb is "am") and "my daughter's party is next saturday" (the verb is "is") are still
/// plans, and a past verb that names an arrangement made for later is not a report.
pub fn a_deed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_PAST_DEED), "match", &[{ let o151 = v_clause.clone(); if rt::truthy(&o151) { o151 } else { rt::k(K + 2 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if rt::contains(&rt::g(n::G_PAST_ARRANGED), &v_word)? {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_PAST_VERBS), &v_word)? {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 85 /* ed */).clone()], &[])?) && rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? && !rt::contains(&rt::g(n::G_PAST_STATES), &v_word)?) {
        return Ok(V::Bool(!rt::contains(&rt::g(n::G_INTENTION_AFTER), &rt::lower(&{ let o152 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o152) { o152 } else { rt::k(K + 2 /*  */).clone() } })?)?));
    }
    return Ok(V::Bool(false));
}
static SIG_a_deed: rt::Sig = rt::Sig { name: "a_deed", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The clock time a phrase is, said the way the person said it ("2pm", "noon"), or "".
///
/// Only a time nothing else can read as counts. A bare figure is not a clock ("make it 8" has
/// no am or pm on it and may be any number a plan holds), and neither is a price: "8.30" is a
/// minute on the clock only when an hour and a whole minute are written against each other and
/// am or pm says which half of the day it is in.
pub fn a_clock_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_CLOCK_VALUE), "match", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o153 = v_phrase.clone(); if rt::truthy(&o153) { o153 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?], &[])?;
    return Ok(if rt::truthy(&v_match) { rt::method(&v_match, "group", &[V::Int(1)], &[])? } else { rt::k(K + 2 /*  */).clone() });
}
static SIG_a_clock_time: rt::Sig = rt::Sig { name: "a_clock_time", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The clock a plan says, as the match to replace, or None.
pub fn the_clock_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_CLOCK_IN_PLAN), "search", &[rt::str(&{ let o154 = v_text.clone(); if rt::truthy(&o154) { o154 } else { rt::k(K + 2 /*  */).clone() } })], &[])?);
}
static SIG_the_clock_in: rt::Sig = rt::Sig { name: "the_clock_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a phrase is a time a plan can be moved to: a day, a month, a date or a clock.
///
/// A thing can be moved to something that is not a time - "they changed it to a cheaper
/// tariff", "its now on the table" - and that is a fact about the thing, not a time taken back.
/// Only the three shapes a time is said in make the line a correction of a plan.
pub fn a_moved_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l155: Vec<V> = Vec::new();
    for x156 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 41 /* [^a-z0-9]+ */).clone(), rt::lower(&rt::str(&{ let o157 = v_phrase.clone(); if rt::truthy(&o157) { o157 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)? {
    let v_word = x156;
    if !rt::truthy(&v_word) { continue; }
    l155.push(v_word.clone());
    }
l155 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    if { let mut r158 = false;
    'g158: for x159 in rt::iter(&v_words)? {
    let v_word = x159;
    if (rt::contains(&rt::g(n::G_MONTHS), &v_word)? || rt::contains(&rt::g(n::G_DAYS), &v_word)?) { r158 = true; break 'g158; }
    }
r158 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::a_clock_time(&[v_phrase.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_DATE_VALUE), "fullmatch", &[rt::strip(&rt::str(&{ let o161 = v_phrase.clone(); if rt::truthy(&o161) { o161 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?) || rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 86 /* (?:the\\s+)?\\d{1,2}(?:st|nd|rd|th)? */).clone(), rt::strip(&rt::str(&{ let o162 = v_phrase.clone(); if rt::truthy(&o162) { o162 } else { rt::k(K + 2 /*  */).clone() } }))?, V::Int(2)], &[])?))));
}
static SIG_a_moved_time: rt::Sig = rt::Sig { name: "a_moved_time", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The day the line puts right, as a correction: "sorry saturday i got the day wrong".
///
/// The value is the day, which is what the shapes for a moved time carry, so the store puts a
/// plan's day to it rather than filing a plan of its own.
pub fn _a_day_taken_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok({ let o163 = rt::method(&rt::g(n::G_A_DAY_TAKEN_BACK), "search", &[v_text.clone()], &[])?; if rt::truthy(&o163) { o163 } else { rt::method(&rt::g(n::G_A_DAY_I_MEANT), "search", &[v_text.clone()], &[])? } });
}
static SIG__a_day_taken_back: rt::Sig = rt::Sig { name: "_a_day_taken_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The moved-time correction in the line, when what it moves to is a time.
///
/// The shape says something was moved; only the value says it was moved to a time, and that is
/// what makes the line a correction of a plan. `a_moved_time` is the value's side of it.
pub fn _a_moved_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_moved = V::Undef;
    'l165: for x164 in rt::iter(&rt::method(&rt::g(n::G_CORRECTION_MOVED), "finditer", &[v_text.clone()], &[])?)? {
        v_moved = x164;
        if rt::truthy(&self::a_moved_time(&[rt::method(&v_moved, "group", &[V::Int(1)], &[])?])?) {
            return Ok(v_moved.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_moved_time: rt::Sig = rt::Sig { name: "_a_moved_time", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line denies a name rather than giving one: "no hes not called max".
///
/// The tense is the tell: "no hes not called max" is about the name it had, and "no hes called
/// max" is the name it has now. Only the denying frame is read here, so the second line is left
/// to the rename route that already reads it.
pub fn a_name_is_taken_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_denial = V::Undef;
    v_denial = rt::method(&rt::g(n::G_DENIAL_OF_A_VALUE), "match", &[rt::strip(&rt::str(&{ let o166 = v_text.clone(); if rt::truthy(&o166) { o166 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_denial) && rt::truthy(&rt::method(&v_denial, "group", &[rt::k(K + 87 /* value */).clone()], &[])?) && rt::contains(&rt::g(n::G_A_NAME_IS_TAKEN_BACK), &rt::lower(&rt::strip(&{ let o167 = rt::method(&v_denial, "group", &[rt::k(K + 88 /* says */).clone()], &[])?; if rt::truthy(&o167) { o167 } else { rt::k(K + 2 /*  */).clone() } })?)?)? && !rt::truthy(&rt::method(&v_denial, "group", &[rt::k(K + 89 /* wrong */).clone()], &[])?))));
}
static SIG_a_name_is_taken_back: rt::Sig = rt::Sig { name: "a_name_is_taken_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether a word names the same person as a name on record: "kay" is "Kay Smith".
pub fn _the_same_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_left = a[0].clone();
    let mut v_right = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_known = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o168 = v_left.clone(); if rt::truthy(&o168) { o168 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 22 /* . */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?;
    v_known = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o169 = v_right.clone(); if rt::truthy(&o169) { o169 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 22 /* . */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&v_known)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::eq(&v_said, &v_known) || rt::contains(&rt::split(&v_known)?, &v_said)? || rt::contains(&rt::split(&v_said)?, &v_known)?)));
}
static SIG__the_same_name: rt::Sig = rt::Sig { name: "_the_same_name", params: &["left", "right"], positional: 2, vararg: false, kwarg: false };

/// The name on record a line takes back, "" when it denies the name without saying which,
/// or None when the line does not take the name back at all.
///
/// Read against the name the store holds, so the denial is never a guess: "im not kay" only
/// denies a name when Kay is the one the bot was told, and every other use of the same words
/// ("im not sure" being the commonest line in any chat) is left to the readers that know it.
pub fn the_name_they_take_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_stored = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_said = V::Undef;
    let mut v_denial = V::Undef;
    let mut v_named = V::Undef;
    let mut v_group = V::Undef;
    v_known = rt::strip(&rt::str(&{ let o170 = v_stored.clone(); if rt::truthy(&o170) { o170 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_known) {
        return Ok(V::None);
    }
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o171 = v_text.clone(); if rt::truthy(&o171) { o171 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    let _ = rt::import_from(crate::memory::ID, "filler")?;
    v_denial = rt::method(&rt::g(n::G_NAME_TAKEN_BACK), "match", &[crate::memory::filler::without_filler(&[v_said.clone()])?], &[])?;
    if !rt::truthy(&v_denial) {
        return Ok(V::None);
    }
    v_named = rt::k(K + 2 /*  */).clone();
    'l173: for x172 in rt::iter(rt::k(K + 90))? {
        v_group = x172;
        v_named = { let o175 = v_named.clone(); if rt::truthy(&o175) { o175 } else { rt::strip(&{ let o174 = rt::method(&v_denial, "group", &[v_group.clone()], &[])?; if rt::truthy(&o174) { o174 } else { rt::k(K + 2 /*  */).clone() } })? } };
    }
    if (rt::truthy(&v_named) && !rt::truthy(&self::_the_same_name(&[v_named.clone(), v_known.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_known.clone());
}
static SIG_the_name_they_take_back: rt::Sig = rt::Sig { name: "the_name_they_take_back", params: &["text", "stored"], positional: 2, vararg: false, kwarg: false };

/// The line with a correction word moved from its end to its front, or None.
///
/// "its the 4th actually" is "actually its the 4th". Only the word moves: what follows is read by
/// the readers that already know the shape, so a date, a figure, a count and a name all come back
/// the same way they do with the marker in front.
///
/// The line left behind has to be a value and nothing else. "my mum is 70 actually" states the
/// mother's age, and moving the word would file the 70 a second time as the correction of some
/// other fact; "my son is jack actually" would correct the son's name to the name he was just
/// given. So a head that says anything of its own is a statement with the word on the end, and a
/// statement is not a correction.
pub fn _the_marker_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_end = V::Undef;
    let mut v_head = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o176 = v_text.clone(); if rt::truthy(&o176) { o176 } else { rt::k(K + 2 /*  */).clone() } }))?;
    v_end = rt::method(&rt::g(n::G_A_MARKER_ON_THE_END), "search", &[v_said.clone()], &[])?;
    if rt::is_none(&v_end) {
        return Ok(V::None);
    }
    v_head = rt::strip(&rt::slice(&v_said, &V::None, &rt::method(&v_end, "start", &[], &[])?, &V::None)?)?;
    if (!rt::truthy(&v_head) || rt::gt(&V::int(rt::len(&rt::split(&v_head)?)?), &V::Int(8))?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_extract(&[v_head.clone(), v_question.clone()])?) {
        return Ok(V::None);
    }
    return Ok(rt::add(rt::k(K + 91 /* actually  */), &v_head)?);
}
static SIG__the_marker_in_front: rt::Sig = rt::Sig { name: "_the_marker_in_front", params: &["text", "question"], positional: 2, vararg: false, kwarg: false };

/// `pattern` with a run of the words that name nothing allowed after its value.
///
/// Every reader here finishes at the end of the line, so the run goes on the end: the value is
/// what the reader already knows how to find, and what follows the value is said around it -
/// `then` is what may come between the value and the run.
pub fn _a_tail_hangs_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pattern = a[0].clone();
    let mut v_then = a[1].clone();
    if !rt::truthy(&rt::method(&rt::method(&v_pattern, "rstrip", &[], &[])?, "endswith", &[rt::k(K + 92 /* $ */).clone()], &[])?) {
        return Ok(v_pattern.clone());
    }
    return Ok(rt::add(&rt::add(&rt::slice(&rt::method(&v_pattern, "rstrip", &[], &[])?, &V::None, &V::Int(-1), &V::None)?, &v_then)?, &rt::g(n::G_CORRECTION_TAIL))?);
}
static SIG__a_tail_hangs_off: rt::Sig = rt::Sig { name: "_a_tail_hangs_off", params: &["pattern", "then"], positional: 2, vararg: false, kwarg: false };

/// True when a phrase reads as a value (a name, a place, a number), not as a clause.
///
/// Two things can go wrong. A clause ("no, i am not on shift") is a sentence, not a value, and is
/// refused by its opener. A phrase that only points at something ("the other one", "nothing",
/// "three of them") has no thing in it to keep, so it is refused by what it is made of: if none
/// of its words names anything, there is nothing here to remember.
pub fn a_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_names = V::Undef;
    v_parts = rt::b(B::re_findall, &[rt::k(K + 93 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o177 = v_phrase.clone(); if rt::truthy(&o177) { o177 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_parts) {
        return Ok(V::Bool(false));
    }
    if (rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(3))? && !rt::truthy(&rt::method(&rt::g(n::G_DATE_VALUE), "fullmatch", &[rt::strip(&rt::str(&{ let o178 = v_phrase.clone(); if rt::truthy(&o178) { o178 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_CLAUSE_OPENERS), &rt::index(&v_parts, &V::Int(0))?)? || rt::contains(&rt::g(n::G_NOT_A_VALUE), &rt::index(&v_parts, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if { let mut r179 = false;
    'g179: for x180 in rt::iter(&rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?)? {
    let v_word = x180;
    if rt::contains(&rt::g(n::G_POINTING_AT), &v_word)? { r179 = true; break 'g179; }
    }
r179 } {
        return Ok(V::Bool(false));
    }
    v_names = V::list({ let mut l181: Vec<V> = Vec::new();
    for x182 in rt::iter(&v_parts)? {
    let v_word = x182;
    if !!rt::contains(&rt::g(n::G_ARTICLES), &v_word)? { continue; }
    l181.push(v_word.clone());
    }
l181 });
    return Ok(V::Bool({ let mut r183 = false;
    'g183: for x184 in rt::iter(&v_names)? {
    let v_word = x184;
    if (!rt::contains(&rt::g(n::G_NOT_A_VALUE), &v_word)? && !rt::contains(&rt::g(n::G_CLAUSE_OPENERS), &v_word)?) { r183 = true; break 'g183; }
    }
r183 }));
}
static SIG_a_value: rt::Sig = rt::Sig { name: "a_value", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The facts a corrected value states when it is read in the shape that key arrives in.
pub fn reread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_shape = V::Undef;
    let mut v_found = V::Undef;
    v_shape = rt::get(&rt::g(n::G_CORRECTION_SHAPE), &v_key)?;
    v_value = rt::b(B::re_sub, &[rt::k(K + 94 /* ^(?:a|an|the)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), rt::strip(&rt::str(&{ let o185 = v_value.clone(); if rt::truthy(&o185) { o185 } else { rt::k(K + 2 /*  */).clone() } }))?], &[("flags", V::Int(2))])?;
    if (!rt::truthy(&v_shape) || !rt::truthy(&v_value)) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_found = self::extract(&[rt::method(&v_shape, "format", &[v_value.clone()], &[])?, V::Bool(false)])?;
    let _ = rt::method(&v_found, "pop", &[rt::k(K + 95 /* correction */).clone(), V::None], &[])?;
    return Ok(v_found.clone());
}
static SIG_reread: rt::Sig = rt::Sig { name: "reread", params: &["value", "key"], positional: 2, vararg: false, kwarg: false };

/// Whether the words after "at"/"with" name somewhere a person works.
///
/// "i got a job at tesco" names an employer. "i got a job at christmas" (a date), "at the
/// weekend" (a shift), "at my old firm" (the person's own words) and "with a start date in may"
/// (the paperwork) name no employer, so they are left to the readers that quote the line.
pub fn a_place_that_employs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    v_words = rt::split(&rt::method(&rt::str(&{ let o187 = v_phrase.clone(); if rt::truthy(&o187) { o187 } else { rt::k(K + 2 /*  */).clone() } }), "strip", &[rt::k(K + 96 /*  .!?, */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_JOB_GOT_POSSESSIVE), "match", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_JOB_GOT_NOT_A_PLACE), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? && !rt::contains(&rt::g(n::G_JOB_GOT_AN_EMPLOYER), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_a_place_that_employs: rt::Sig = rt::Sig { name: "a_place_that_employs", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is the speaker judging themselves, not telling a fact about the world.
///
/// "im a bad mum" is not news about a mum, "im an idiot" is not a job, and neither is something
/// the store should say back to them as a fact ("you said you are a bad mum" agrees with them).
/// The chat answers these as feelings (bot/modules/chat.py, OWN_HARSH): this is the one reading
/// the other parts share, so a judgement is never filed and never recalled as one.
pub fn is_a_judgement(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_about = V::Undef;
    let mut v_noun = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::method(&rt::lower(&rt::str(&{ let o188 = v_text.clone(); if rt::truthy(&o188) { o188 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 97 /* ’ */).clone(), rt::k(K + 98 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?)?], &[])?;
    v_about = rt::method(&rt::g(n::G_SELF_JUDGEMENT_ABOUT_A_NOUN), "search", &[v_low.clone()], &[])?;
    if rt::truthy(&v_about) {
        v_noun = rt::method(&v_about, "group", &[rt::k(K + 99 /* next */).clone()], &[])?;
        if rt::contains(&rt::g(n::G_JUDGEMENT_TAIL), &v_noun)? {
            return Ok(V::Bool((rt::contains(&rt::g(n::G_SELF_JUDGEMENT), &rt::method(&v_about, "group", &[rt::k(K + 100 /* judged */).clone()], &[])?)? || rt::contains(&rt::g(n::G_ROLE_YOU_CAN_FAIL), &rt::method(&v_about, "group", &[rt::k(K + 100 /* judged */).clone()], &[])?)?)));
        }
        return Ok(V::Bool((rt::contains(&rt::g(n::G_ROLE_YOU_CAN_FAIL), &v_noun)? || rt::contains(&rt::g(n::G_SELF_JUDGEMENT), &v_noun)? || rt::contains(&rt::g(n::G_JUDGEMENT_NOUNS), &v_noun)?)));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SELF_JUDGEMENT_SAID), "search", &[v_low.clone()], &[])?)));
}
static SIG_is_a_judgement: rt::Sig = rt::Sig { name: "is_a_judgement", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The phrase up to the words that take it back, with a qualifier's own words left in.
///
/// "i live in york not leeds" is York, and "i live in leeds not far from the station" is the
/// whole phrase: the second says where Leeds is rather than naming another place, so cutting at
/// it would throw away what the person told us.
pub fn take_back_cut(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    v_text = rt::str(&{ let o189 = v_phrase.clone(); if rt::truthy(&o189) { o189 } else { rt::k(K + 2 /*  */).clone() } });
    'l191: for x190 in rt::iter(&rt::method(&rt::g(n::G_TAKE_BACK_SPLIT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x190;
        v_after = rt::split(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
        if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G_QUALIFYING), &rt::method(&rt::lower(&rt::index(&v_after, &V::Int(0))?)?, "strip", &[rt::k(K + 101 /* .,;:!? */).clone()], &[])?)?) {
            continue 'l191;
        }
        return Ok(rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?);
    }
    return Ok(v_text.clone());
}
static SIG_take_back_cut: rt::Sig = rt::Sig { name: "take_back_cut", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The qualifier said after a value ("not far from the station"), or "".
///
/// The words are the person's own, so a reply can say them back: "Leeds, not far from the
/// station" is the answer they gave, not just the name.
pub fn qualified_by(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_said = V::Undef;
    v_text = rt::str(&{ let o192 = v_phrase.clone(); if rt::truthy(&o192) { o192 } else { rt::k(K + 2 /*  */).clone() } });
    'l194: for x193 in rt::iter(&rt::method(&rt::g(n::G_TAKE_BACK_SPLIT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x193;
        v_after = rt::split(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
        if (!rt::truthy(&v_after) || !rt::contains(&rt::g(n::G_QUALIFYING), &rt::method(&rt::lower(&rt::index(&v_after, &V::Int(0))?)?, "strip", &[rt::k(K + 101 /* .,;:!? */).clone()], &[])?)?) {
            continue 'l194;
        }
        v_said = rt::method(&rt::slice(&v_text, &rt::method(&v_match, "start", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 102 /*  ,.;:-' */).clone()], &[])?;
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_qualified_by: rt::Sig = rt::Sig { name: "qualified_by", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The role in the first words of a phrase, with a joining word left off its end.
///
/// "im a nurse on a ward" kept "nurse on a" - three words cut into the place phrase - and the
/// store said that back as a job ("You're a nurse on a") which reads as a sentence cut in half. A
/// role is a noun and its qualifiers ("primary school teacher", "head of sales"), so a tail of
/// prepositions, articles and conjunctions is dropped rather than kept.
pub fn _the_role(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    v_words = rt::b(B::list, &[rt::slice(&v_words, &V::None, &V::Int(3), &V::None)?], &[])?;
    'l195: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_JOB_DANGLING), &rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 103 /* .,!? */).clone()], &[])?)?) { break 'l195; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    return Ok(rt::join(rt::k(K + 1 /*   */), { let mut l196: Vec<V> = Vec::new();
    for x197 in rt::iter(&v_words)? {
    let v_word = x197;
    l196.push(rt::lower(&v_word)?);
    }
l196 })?);
}
static SIG__the_role: rt::Sig = rt::Sig { name: "_the_role", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether the frame says where they work rather than what they do.
///
/// "i work in a school" is a place told with a preposition; "i work as a nurse" and "im a
/// teacher" are the work itself. `facts.extract` writes the frame, so the two are told apart
/// without looking at the word: a school, an office and a bakery are all places, and what is
/// inside the question "what do you do" is the role beside them.
pub fn is_a_place_of_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_frame = a[0].clone();
    let mut v_preposition = V::Undef;
    v_preposition = rt::lower(&rt::index(&rt::method(&rt::strip(&rt::str(&{ let o198 = v_frame.clone(); if rt::truthy(&o198) { o198 } else { rt::k(K + 2 /*  */).clone() } }))?, "split", &[rt::k(K + 1 /*   */).clone()], &[])?, &V::Int(0))?)?;
    return Ok(V::Bool(rt::contains(rt::k(K + 104), &v_preposition)?));
}
static SIG_is_a_place_of_work: rt::Sig = rt::Sig { name: "is_a_place_of_work", params: &["frame"], positional: 1, vararg: false, kwarg: false };

/// Whether what a line says about their work is only when or where it is, not what it is.
///
/// "i work nights" says when, "i work in a school" says where; "im a nurse" says what. The
/// store keeps all three, but only the what is the job, so a shift or a place never takes the
/// place of a role: after "im a nurse" and "i work nights" the job is still nurse, and after
/// "im a teacher" and "i work in a school" it is still teacher.
pub fn is_a_work_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_frame = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_meaningful = V::Undef;
    if rt::truthy(&self::is_a_place_of_work(&[v_frame.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_words = rt::b(B::re_findall, &[rt::k(K + 105 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o199 = v_value.clone(); if rt::truthy(&o199) { o199 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    v_meaningful = V::list({ let mut l200: Vec<V> = Vec::new();
    for x201 in rt::iter(&v_words)? {
    let v_word = x201;
    if !!rt::contains(&rt::g(n::G_WORK_DETAIL_FILLER), &v_word)? { continue; }
    l200.push(v_word.clone());
    }
l200 });
    if !rt::truthy(&v_meaningful) {
        return Ok(V::Bool(rt::truthy(&v_words)));
    }
    return Ok(V::Bool({ let mut r202 = true;
    'g202: for x203 in rt::iter(&v_meaningful)? {
    let v_word = x203;
    if !(rt::contains(&rt::g(n::G_WORK_DETAIL), &v_word)? || rt::eq_str(&v_word, "job") || rt::eq_str(&v_word, "jobs")) { r202 = false; break 'g202; }
    }
r202 }));
}
static SIG_is_a_work_detail: rt::Sig = rt::Sig { name: "is_a_work_detail", params: &["value", "frame"], positional: 2, vararg: false, kwarg: false };

/// How much a line about their work says: 3 for the role, 2 for a place, 1 for a shift.
///
/// A role is what they do, a place is where, a shift is when, and a fuller answer never loses
/// to a thinner one: "i work in a bakery" keeps the bakery when "i work nights" comes after it,
/// and "im a teacher" keeps the teacher when either comes after it.
pub fn work_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_frame = a[1].clone();
    if !rt::truthy(&self::is_a_work_detail(&[v_value.clone(), v_frame.clone()])?) {
        return Ok(V::Int(3));
    }
    return Ok(if rt::truthy(&self::is_a_place_of_work(&[v_frame.clone()])?) { V::Int(2) } else { V::Int(1) });
}
static SIG_work_weight: rt::Sig = rt::Sig { name: "work_weight", params: &["value", "frame"], positional: 2, vararg: false, kwarg: false };

pub fn _finish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::lower(&rt::method(&rt::strip(&v_word)?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?)?);
}
static SIG__finish: rt::Sig = rt::Sig { name: "_finish", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The same words with the moment they were said in taken off the end.
///
/// Only the end is touched, so "a chef in a kitchen now" keeps its kitchen, and a name that is
/// nothing but the moment ("now") comes back empty for the caller to drop.
pub fn without_the_moment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_cut = V::Undef;
    let mut v_span = V::Undef;
    v_words = V::list({ let mut l204: Vec<V> = Vec::new();
    for x205 in rt::iter(&v_words)? {
    let v_word = x205;
    if !rt::truthy(&rt::strip(&rt::str(&{ let o206 = v_word.clone(); if rt::truthy(&o206) { o206 } else { rt::k(K + 2 /*  */).clone() } }))?) { continue; }
    l204.push(v_word.clone());
    }
l204 });
    'l207: loop {
        if !rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { break 'l207; }
        v_cut = V::Int(0);
        'l209: for x208 in rt::iter(rt::k(K + 108))? {
            v_span = x208;
            if (rt::ge(&V::int(rt::len(&v_words)?), &v_span)? && rt::contains(&rt::g(n::G_THE_MOMENT), &self::_finish(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &rt::neg(&v_span)?, &V::None, &V::None)?], &[])?])?)?) {
                v_cut = v_span.clone();
                break 'l209;
            }
        }
        if !rt::truthy(&v_cut) {
            break 'l207;
        }
        v_words = rt::slice(&v_words, &V::None, &rt::neg(&v_cut)?, &V::None)?;
    }
    if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) && rt::contains(&rt::g(n::G_THE_MOMENT), &self::_finish(&[rt::index(&v_words, &V::Int(0))?])?)?) {
        return Ok(V::list(vec![]));
    }
    return Ok(v_words.clone());
}
static SIG_without_the_moment: rt::Sig = rt::Sig { name: "without_the_moment", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether the last word of a sentence can be the end of it ("may" is the month or the modal).
pub fn _can_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_last = V::Undef;
    let mut v_before = V::Undef;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_last = rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-1))?)?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?;
    if !rt::contains(&rt::g(n::G_NOT_AN_END), &v_last)? {
        return Ok(V::Bool(true));
    }
    if (rt::eq_str(&v_last, "may") && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))?) {
        v_before = rt::method(&rt::lower(&rt::index(&v_words, &V::Int(-2))?)?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?;
        return Ok(V::Bool((rt::contains(&rt::g(n::G_MAY_AS_A_MONTH), &v_before)? || rt::truthy(&rt::method(&rt::g(n::G_DAY_OF_A_MONTH), "match", &[v_before.clone()], &[])?))));
    }
    return Ok(V::Bool(false));
}
static SIG__can_end: rt::Sig = rt::Sig { name: "_can_end", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The same words with the tone words people leave at the end taken off.
///
/// Only the end is touched, so "i actually work in a bakery" keeps its shape, and a value that
/// is nothing but tone ("haha") becomes "" so the caller can drop it.
pub fn no_tone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v__ = V::Undef;
    let mut v_low = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_left = V::Undef;
    let mut v_words = V::Undef;
    v_out = rt::strip(&rt::str(&{ let o210 = v_text.clone(); if rt::truthy(&o210) { o210 } else { rt::k(K + 2 /*  */).clone() } }))?;
    'l212: for x211 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x211;
        v_low = rt::method(&rt::lower(&v_out)?, "rstrip", &[rt::k(K + 110 /*  .,!?;: */).clone()], &[])?;
        v_cut = 'n213: {         for x214 in rt::iter(&rt::g(n::G_TONE_TAIL))? {
        let v_phrase = x214;
        if !(rt::truthy(&rt::method(&v_low, "endswith", &[rt::add(rt::k(K + 1 /*   */), &v_phrase)?], &[])?) || rt::eq(&v_low, &v_phrase)) { continue; }
        break 'n213 v_phrase.clone();
        }
V::None };
        if !rt::truthy(&v_cut) {
            break 'l212;
        }
        v_left = rt::method(&rt::slice(&v_out, &V::None, &rt::sub(&V::int(rt::len(&v_low)?), &V::int(rt::len(&v_cut)?))?, &V::None)?, "rstrip", &[rt::k(K + 111 /*  ,;:-.) */).clone()], &[])?;
        v_words = rt::split(&v_left)?;
        if (rt::truthy(&rt::method(&v_cut, "startswith", &[rt::k(K + 112 /* to  */).clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_INFINITIVE), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?], &[])?)) {
            break 'l212;
        }
        if (rt::truthy(&v_words) && !rt::truthy(&self::_can_end(&[v_words.clone()])?)) {
            break 'l212;
        }
        v_out = v_left.clone();
    }
    return Ok(if rt::truthy(&rt::method(&v_out, "strip", &[rt::k(K + 113 /*  ,;:-. */).clone()], &[])?) { v_out.clone() } else { rt::k(K + 2 /*  */).clone() });
}
static SIG_no_tone: rt::Sig = rt::Sig { name: "no_tone", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The date a plan is moved to, or None: "we moved it to july", "it's july now".
///
/// Only a month or a day is read, because that is what a plan carries: "put it to one side"
/// moves nothing. A question is not a change, so "can we move it to july?" leaves the plan
/// where it is until they say they have moved it.
pub fn _date_change(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_group = V::Undef;
    v_line = rt::str(&{ let o215 = v_text.clone(); if rt::truthy(&o215) { o215 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::contains(&v_line, rt::k(K + 80 /* ? */))? {
        return Ok(V::None);
    }
    'l217: for x216 in rt::iter(&V::tuple(vec![rt::g(n::G_CHANGED_TO), rt::g(n::G_CHANGED_BARE), rt::g(n::G_CHANGED_NOW), rt::g(n::G_CORRECTION_A_DATE), rt::g(n::G_A_TIME_INSTEAD), rt::g(n::G_MOVED_BY_ITS_OWN_VERB)]))? {
        v_pattern = x216;
        v_found = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
        if rt::is_none(&v_found) {
            continue 'l217;
        }
        'l219: for x218 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
            v_group = x218;
            if (rt::truthy(&v_group) && rt::truthy(&self::_a_date(&[v_group.clone()])?)) {
                return Ok(self::_tidy(&[v_group.clone()])?);
            }
        }
    }
    return Ok(V::None);
}
static SIG__date_change: rt::Sig = rt::Sig { name: "_date_change", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The place a line moves a plan to: "no we changed it to devon" -> "Devon", else "".
///
/// A plan's destination is put right the way its date is ("we moved it to july"), so the line is
/// a correction of the plan the store already holds and not a place of its own. Whether the words
/// name a place is the module's own question, asked of the same reader that reads a place said
/// out loud, so "we changed it to a cottage" and "i changed it to the other one" name nothing
/// here either. A question is not a change, and a date is the date reader's.
pub fn a_moved_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_places = V::Undef;
    let mut v__home = V::Undef;
    let mut v__said = V::Undef;
    let mut v_place = V::Undef;
    v_line = rt::str(&{ let o220 = v_text.clone(); if rt::truthy(&o220) { o220 } else { rt::k(K + 2 /*  */).clone() } });
    if (!rt::truthy(&v_line) || rt::contains(&v_line, rt::k(K + 80 /* ? */))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l222: for x221 in rt::iter(&V::tuple(vec![rt::g(n::G_MOVED_PLACE_TO), rt::g(n::G_MOVED_PLACE_PASSIVE)]))? {
        v_pattern = x221;
        'l224: for x223 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_line.clone()], &[])?)? {
            v_found = x223;
            let w225 = self::_places(&[rt::add(rt::k(K + 114 /* we are going to  */), &rt::method(&v_found, "group", &[V::Int(1)], &[])?)?])?;
            let u225 = rt::unpack(&w225, 3)?;
            v_places = u225[0].clone();
            v__home = u225[1].clone();
            v__said = u225[2].clone();
            'l227: for x226 in rt::iter(&v_places)? {
                v_place = x226;
                if (rt::truthy(&self::_a_date(&[v_place.clone()])?) || rt::truthy(&self::a_moved_time(&[v_place.clone()])?)) {
                    continue 'l227;
                }
                if rt::contains(&rt::g(n::G_NOT_A_PLACE_NAME), &rt::lower(&v_place)?)? {
                    continue 'l227;
                }
                return Ok(v_place.clone());
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_a_moved_place: rt::Sig = rt::Sig { name: "a_moved_place", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line is only a date put right, with no subject of its own.
///
/// "sorry, it's the 4th" and "its the 4th instead" say what the date is and nothing else about
/// it, so the date belongs to the thing already in the air. A line that also names something of
/// its own - "my exam is on the 4th" - is a date of its own and is read as one.
pub fn a_date_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::str(&{ let o228 = v_text.clone(); if rt::truthy(&o228) { o228 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::contains(&v_line, rt::k(K + 80 /* ? */))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_CORRECTION_A_DATE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DAY_TAKEN_BACK), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_DAY_I_MEANT), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_TIME_INSTEAD), "search", &[v_line.clone()], &[])?))));
}
static SIG_a_date_put_right: rt::Sig = rt::Sig { name: "a_date_put_right", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The date the line puts right: "sorry, it's the 4th" -> "the 4th", else "".
pub fn the_date_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_group = V::Undef;
    v_line = rt::str(&{ let o229 = v_text.clone(); if rt::truthy(&o229) { o229 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::contains(&v_line, rt::k(K + 80 /* ? */))? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l231: for x230 in rt::iter(&V::tuple(vec![rt::g(n::G_CORRECTION_A_DATE), rt::g(n::G_A_DAY_TAKEN_BACK), rt::g(n::G_A_DAY_I_MEANT), rt::g(n::G_A_TIME_INSTEAD)]))? {
        v_pattern = x230;
        v_found = rt::method(&v_pattern, "search", &[v_line.clone()], &[])?;
        if !rt::is_none(&v_found) {
            'l233: for x232 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
                v_group = x232;
                if (rt::truthy(&v_group) && rt::truthy(&self::_a_date(&[v_group.clone()])?)) {
                    return Ok(rt::method(&v_group, "strip", &[rt::k(K + 115 /*  ., */).clone()], &[])?);
                }
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_the_date_put_right: rt::Sig = rt::Sig { name: "the_date_put_right", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The date a trip is moved to by a line that says how they travel, or "".
///
/// "im going to spain in june" / "actually we fly in september" is the plan they already gave
/// us, with its month put right. The line is not a plan of its own, so the store is the only
/// one that can read it: it knows whether there is a trip on record to move. A question is not
/// a change, so "do we fly in september?" leaves the plan where it is.
pub fn a_trip_date_put_right(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_group = V::Undef;
    v_line = rt::str(&{ let o234 = v_text.clone(); if rt::truthy(&o234) { o234 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::contains(&v_line, rt::k(K + 80 /* ? */))? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_found = rt::method(&rt::g(n::G_TRIP_DATE_MOVED), "search", &[v_line.clone()], &[])?;
    if rt::is_none(&v_found) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l236: for x235 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
        v_group = x235;
        if (rt::truthy(&v_group) && rt::truthy(&self::_a_date(&[v_group.clone()])?)) {
            return Ok(self::_tidy(&[v_group.clone()])?);
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_a_trip_date_put_right: rt::Sig = rt::Sig { name: "a_trip_date_put_right", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A month or a day: the only values a plan carries, so the only ones a change can name.
///
/// A date is read word by word, so every way of saying one lands here: a month, a weekday, "the
/// 4th", "the 4th of june", "12 june". The words of a date are only those - a month or a day
/// word, an ordinal day, or the "of" that joins them - so "put it to one side" and "it went to
/// london" name no date and move nothing.
pub fn _a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_a_month = V::Undef;
    let mut v_a_plain_number = V::Undef;
    let mut v_piece = V::Undef;
    v_phrase = rt::strip(&rt::str(&{ let o237 = v_word.clone(); if rt::truthy(&o237) { o237 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_phrase) {
        return Ok(V::Bool(false));
    }
    v_seen = V::Bool(false);
    v_a_month = V::Bool(false);
    v_a_plain_number = V::Bool(false);
    'l239: for x238 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 116 /* \\s+ */).clone(), rt::lower(&v_phrase)?], &[])?)? {
        v_piece = x238;
        if rt::contains(rt::k(K + 117), &v_piece)? {
            continue 'l239;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_ORDINAL_DAY), "fullmatch", &[v_piece.clone()], &[])?) || rt::contains(&rt::g(n::G_A_DATE_WORD), &v_piece)?) {
            v_seen = V::Bool(true);
            v_a_month = { let o240 = v_a_month.clone(); if rt::truthy(&o240) { o240 } else { V::Bool(rt::contains(&rt::g(n::G_MONTHS), &v_piece)?) } };
            continue 'l239;
        }
        if (rt::truthy(&rt::method(&v_piece, "isdigit", &[], &[])?) && rt::le(&V::int(rt::len(&v_piece)?), &V::Int(2))? && !rt::truthy(&v_a_plain_number)) {
            v_a_plain_number = V::Bool(true);
            continue 'l239;
        }
        return Ok(V::Bool(false));
    }
    return Ok({ let o242 = v_seen.clone(); if rt::truthy(&o242) { o242 } else { { let o241 = v_a_plain_number.clone(); if !rt::truthy(&o241) { o241 } else { v_a_month.clone() } } } });
}
static SIG__a_date: rt::Sig = rt::Sig { name: "_a_date", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _tidy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::method(&rt::strip(&v_word)?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?;
    return Ok(if rt::truthy(&v_word) { rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)? } else { v_word.clone() });
}
static SIG__tidy: rt::Sig = rt::Sig { name: "_tidy", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A name that starts with a title is written the way a name is: "mr smith" -> "Mr Smith".
///
/// Only the title was capitalised in "my landlord is called mr smith", so the store said the
/// surname back the way it was typed and the reply had to repair it. Repairing it here means the
/// name is stored the way it is said back.
pub fn _tidy_a_titled_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o243 = v_word.clone(); if rt::truthy(&o243) { o243 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_TITLE_WORDS), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 22 /* . */).clone()], &[])?)?)?) {
        return Ok(rt::join(rt::k(K + 1 /*   */), { let mut l244: Vec<V> = Vec::new();
        for x245 in rt::iter(&v_words)? {
        let v_part = x245;
        l244.push(self::_tidy(&[v_part.clone()])?);
        }
l244 })?);
    }
    return Ok(self::_tidy(&[v_word.clone()])?);
}
static SIG__tidy_a_titled_name: rt::Sig = rt::Sig { name: "_tidy_a_titled_name", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// `phrase` without the word of apology, the shrug, or the preposition around a value.
///
/// "no bristol sorry" names Bristol and says sorry for it, and the value on its own is what the
/// store wants: left on, the apology went into the city ("Bristol sorry") and the plan read it
/// back that way. Only the words that name nothing come off, and the phrase is handed back as it
/// is when they are all it has ("no thanks" names nothing either way).
///
/// The preposition in front goes the same way ("no, to rome instead" names Rome) when what is
/// left of it is still a thing, and stays when it is only an idiom ("no, in fact").
pub fn _the_value_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o246 = v_phrase.clone(); if rt::truthy(&o246) { o246 } else { rt::k(K + 2 /*  */).clone() } }))?;
    'l247: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_CORRECTION_TAIL_WORDS), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?)?)?) { break 'l247; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? && rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 118 /* i */).clone(), rt::k(K + 119 /* mean */).clone()]), V::list(vec![rt::k(K + 118 /* i */).clone(), rt::k(K + 120 /* meant */).clone()])]), &V::list({ let mut l248: Vec<V> = Vec::new();
    for x249 in rt::iter(&rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?)? {
    let v_w = x249;
    l248.push(rt::lower(&v_w)?);
    }
l248 }))?) {
        v_words = rt::slice(&v_words, &V::None, &V::Int(-2), &V::None)?;
    }
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_A_LEAD_PREPOSITION), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? && rt::contains(&rt::g(n::G_A_LEAD_IDIOM), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(1))?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?)?)?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_A_LEAD_PREPOSITION), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 121 /* [a-z] */).clone(), rt::index(&v_words, &V::Int(1))?, V::Int(2)], &[])?) && !(rt::eq_str(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "for") && rt::truthy(&rt::method(&rt::lower(&rt::index(&v_words, &V::Int(1))?)?, "endswith", &[rt::k(K + 123 /* ing */).clone()], &[])?))) {
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__the_value_alone: rt::Sig = rt::Sig { name: "_the_value_alone", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The old value said beside the new one. An article in front of it stays lower case, because
/// the pair is said as one sentence - "the 12th, not the 5th" - and only a name is a capital.
pub fn _tidy_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_first = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    v_word = rt::method(&rt::strip(&v_word)?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?;
    let w250 = rt::method(&v_word, "partition", &[rt::k(K + 1 /*   */).clone()], &[])?;
    let u250 = rt::unpack(&w250, 3)?;
    v_first = u250[0].clone();
    v__ = u250[1].clone();
    v_rest = u250[2].clone();
    if rt::contains(&rt::g(n::G_ARTICLES), &rt::lower(&v_first)?)? {
        return Ok(rt::strip(&rt::add(&rt::lower(&v_first)?, &if rt::truthy(&v_rest) { rt::add(rt::k(K + 1 /*   */), &v_rest)? } else { rt::k(K + 2 /*  */).clone() })?)?);
    }
    return Ok(if rt::truthy(&v_word) { rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)? } else { v_word.clone() });
}
static SIG__tidy_apart: rt::Sig = rt::Sig { name: "_tidy_apart", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A name written without a capital only passes if its clause reads as an introduction:
/// "hi im alex", a bare "im alex", "sorry i forgot to say, im alex". "im cold" and "im
/// caught outside" are sentences about how they are, not introductions.
pub fn _lowercase_name_fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_mark = V::Undef;
    let mut v_at = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_left = V::Undef;
    v_head = rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[V::Int(1)], &[])?, &V::None)?;
    'l252: for x251 in rt::iter(rt::k(K + 124 /* .!?; */))? {
        v_mark = x251;
        v_at = rt::method(&v_head, "rfind", &[v_mark.clone()], &[])?;
        if !rt::eq(&v_at, &V::Int(-1)) {
            v_head = rt::slice(&v_head, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?;
        }
    }
    v_head = rt::method(&rt::lower(&v_head)?, "replace", &[rt::k(K + 97 /* ’ */).clone(), rt::k(K + 98 /* ' */).clone()], &[])?;
    'l254: for x253 in rt::iter(&rt::g(n::G_NAME_FILLER_PHRASES))? {
        v_phrase = x253;
        v_head = rt::method(&v_head, "replace", &[v_phrase.clone(), rt::k(K + 1 /*   */).clone()], &[])?;
    }
    v_words = V::list({ let mut l255: Vec<V> = Vec::new();
    for x256 in rt::iter(&rt::split(&v_head)?)? {
    let v_word = x256;
    l255.push(rt::method(&v_word, "strip", &[rt::k(K + 125 /* ,.!?;:'\"() */).clone()], &[])?);
    }
l255 });
    v_left = V::list({ let mut l257: Vec<V> = Vec::new();
    for x258 in rt::iter(&v_words)? {
    let v_word = x258;
    if !(rt::truthy(&v_word) && !rt::truthy(&self::_filler_or_intro(&[v_word.clone()])?)) { continue; }
    l257.push(v_word.clone());
    }
l257 });
    return Ok(V::Bool(rt::contains(&rt::g(n::G_NAME_FRAMES), &rt::method(rt::k(K + 1 /*   */), "join", &[v_left.clone()], &[])?)?));
}
static SIG__lowercase_name_fits: rt::Sig = rt::Sig { name: "_lowercase_name_fits", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether a word in front of a name is filler or the greeting that opens a line.
///
/// People stretch a greeting when they are pleased to be there: "hii im dan", "heyy im
/// jo", "hellooo im sam" are the same introduction as "hi im dan". The letters held are
/// settled here as well, so the greeting still counts as one and the name is kept.
pub fn _filler_or_intro(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_settled = V::Undef;
    if (rt::contains(&rt::g(n::G_NAME_FILLER), &v_word)? || rt::contains(&rt::g(n::G_INTRO_WORDS), &v_word)?) {
        return Ok(V::Bool(true));
    }
    v_settled = rt::b(B::re_sub, &[rt::k(K + 126 /* (.)\\1+ */).clone(), rt::k(K + 127 /* \\1 */).clone(), v_word.clone()], &[])?;
    if rt::eq(&v_settled, &v_word) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&rt::g(n::G_NAME_FILLER), &v_settled)? || rt::contains(&rt::g(n::G_INTRO_WORDS), &v_settled)? || rt::contains(&rt::g(n::G__SQUEEZED_INTROS), &self::_squeezed(&[v_word.clone()])?)?)));
}
static SIG__filler_or_intro: rt::Sig = rt::Sig { name: "_filler_or_intro", params: &["word"], positional: 1, vararg: false, kwarg: false };

pub fn _squeezed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::b(B::re_sub, &[rt::k(K + 126 /* (.)\\1+ */).clone(), rt::k(K + 127 /* \\1 */).clone(), v_word.clone()], &[])?);
}
static SIG__squeezed: rt::Sig = rt::Sig { name: "_squeezed", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a clause says something, rather than being the object of the word before it.
///
/// The verbs an introduction carries are the ones a person says about themselves: "im dan my
/// daughter is 6", and the body that hurts ("im justin my back hurts"), the thing that broke
/// ("im robin my car broke down") and the day that went wrong ("im justin my boss shouted at
/// me"). A guess from the ending is not safe the way it is for a name: "im packin my bags" ends
/// in an s too, and the bags are what is being packed, not something the line says about the
/// person. So an -s word has to be one of the verbs named here, and the -ed ending has to be
/// four letters and more, because "my old shed" and "my bed" end the same way.
pub fn _tail_has_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    'l260: for x259 in rt::iter(&v_words)? {
        v_word = x259;
        v_low = rt::lower(&v_word)?;
        if (rt::contains(&rt::g(n::G_SAYS_SOMETHING_VERBS), &v_low)? || rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 128 /* 's */).clone()], &[])?) || rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 129 /* ’s */).clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
        if rt::contains(&rt::g(n::G_SAYS_SOMETHING_ELSE), &v_low)? {
            return Ok(V::Bool(true));
        }
        if (rt::gt(&V::int(rt::len(&v_low)?), &V::Int(4))? && rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 85 /* ed */).clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__tail_has_a_verb: rt::Sig = rt::Sig { name: "_tail_has_a_verb", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether the line goes on with the rest of an introduction after a name typed without
/// a capital.
///
/// An introduction ends where the name ends. "im jess" and "jess and im 34" are
/// introductions; "im caught outside" and "im sat in the car" are sentences, and the word
/// after the name is what says so. A new clause after a comma is not a tail, though: in
/// "im sam, we are moving in june" the name ends at the comma. A capitalised name needs no such
/// test: typing it with a capital is the person saying it is a name.
pub fn _followers_fit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_name_word = a[2].clone();
    let mut v_tail = V::Undef;
    let mut v_found = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    v_tail = rt::index(&rt::b(B::re_split, &[rt::k(K + 130 /* [.!?;,] */).clone(), rt::slice(&v_text, &v_end, &V::None, &V::None)?, V::Int(1)], &[])?, &V::Int(0))?;
    v_tail = self::_without_asides(&[v_tail.clone()])?;
    v_found = rt::b(B::re_findall, &[rt::k(K + 131 /* [A-Za-z0-9']+ */).clone(), v_tail.clone()], &[])?;
    v_at = V::Int(0);
    'l261: loop {
        if !rt::lt(&v_at, &V::int(rt::len(&v_found)?))? { break 'l261; }
        v_word = rt::index(&v_found, &v_at)?;
        v_low = rt::lower(&v_word)?;
        let z262 = V::Int(1);
        rt::iadd(&mut v_at, &z262)?;
        if (rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) || rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?)) {
            continue 'l261;
        }
        if rt::contains(&rt::g(n::G_NAME_SAYS_ABOUT_ME), &v_low)? {
            if (rt::truthy(&v_name_word) && rt::truthy(&rt::method(&rt::g(n::G_VERB_ISH), "match", &[rt::str(&v_name_word)], &[])?) && rt::contains(&rt::g(n::G_TAIL_DETERMINERS), &v_low)? && !rt::truthy(&self::_tail_has_a_verb(&[rt::slice(&v_found, &v_at, &V::None, &V::None)?])?)) {
                return Ok(V::Bool(false));
            }
            return Ok(V::Bool(true));
        }
        if rt::contains(&rt::g(n::G_NAME_FOLLOWERS), &v_low)? {
            continue 'l261;
        }
        if rt::contains(&rt::g(n::G_NAME_PLACE_WORDS), &v_low)? {
            if (rt::lt(&v_at, &V::int(rt::len(&v_found)?))? && rt::contains(&rt::g(n::G_PLACE_JOIN), &rt::lower(&rt::index(&v_found, &v_at)?)?)?) {
                let z263 = V::Int(1);
                rt::iadd(&mut v_at, &z263)?;
            }
            if rt::ge(&v_at, &V::int(rt::len(&v_found)?))? {
                return Ok(V::Bool(false));
            }
            let z264 = V::Int(1);
            rt::iadd(&mut v_at, &z264)?;
            continue 'l261;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__followers_fit: rt::Sig = rt::Sig { name: "_followers_fit", params: &["text", "end", "name_word"], positional: 3, vararg: false, kwarg: false };

/// The tail of an introduction with a trailing hedge taken off: "and my daughter is 6 tbh"
/// keeps the clause and drops the "tbh", and " to be honest" leaves nothing at all.
///
/// Only an aside that ends the tail is removed, so the same words inside a clause about the
/// person are left alone: "im sam, i think i need a new bike" is not cut.
pub fn _without_asides(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tail = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_aside = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_cut = V::Undef;
    v_low = rt::method(&rt::method(&rt::lower(&v_tail)?, "replace", &[rt::k(K + 97 /* ’ */).clone(), rt::k(K + 98 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?;
    v_changed = V::Bool(true);
    'l265: loop {
        if !(rt::truthy(&v_changed) && rt::truthy(&rt::strip(&v_low)?)) { break 'l265; }
        v_changed = V::Bool(false);
        'l267: for x266 in rt::iter(&rt::g(n::G_NAME_ASIDES))? {
            v_aside = x266;
            v_aside = rt::method(&v_aside, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?;
            v_stripped = rt::method(&v_low, "rstrip", &[rt::k(K + 132 /*  ,.!? */).clone()], &[])?;
            if rt::truthy(&rt::method(&v_stripped, "endswith", &[v_aside.clone()], &[])?) {
                v_cut = rt::method(&rt::slice(&v_stripped, &V::None, &rt::neg(&V::int(rt::len(&v_aside)?))?, &V::None)?, "rstrip", &[rt::k(K + 133 /*  , */).clone()], &[])?;
                v_low = v_cut.clone();
                v_tail = v_cut.clone();
                v_changed = V::Bool(true);
                break 'l267;
            }
        }
    }
    return Ok(v_tail.clone());
}
static SIG__without_asides: rt::Sig = rt::Sig { name: "_without_asides", params: &["tail"], positional: 1, vararg: false, kwarg: false };

/// Whether the word on its own is one of the states a person describes themselves with.
pub fn _a_state_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    return Ok(V::Bool((rt::contains(&rt::g(n::G_NOT_NAMES), &v_low)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_FEELING), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_ILLNESS), &v_low)? || rt::contains(&rt::g(n::G_DIET_WORDS), &v_low)? || rt::contains(&rt::g(n::G_SOBER_WORDS), &v_low)?)));
}
static SIG__a_state_word: rt::Sig = rt::Sig { name: "_a_state_word", params: &["low"], positional: 1, vararg: false, kwarg: false };

pub fn _a_degree_of_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_ending = V::Undef;
    let mut v_restore = V::Undef;
    let mut v_stem = V::Undef;
    'l269: for x268 in rt::iter(&rt::g(n::G_STATE_DEGREES))? {
        let w270 = x268;
        let u270 = rt::unpack(&w270, 2)?;
        v_ending = u270[0].clone();
        v_restore = u270[1].clone();
        if (!rt::truthy(&rt::method(&v_low, "endswith", &[v_ending.clone()], &[])?) || rt::le(&V::int(rt::len(&v_low)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)?) {
            continue 'l269;
        }
        v_stem = rt::add(&rt::slice(&v_low, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?, &v_restore)?;
        if rt::truthy(&self::_a_state_word(&[v_stem.clone()])?) {
            return Ok(V::Bool(true));
        }
        if (rt::ge(&V::int(rt::len(&v_stem)?), &V::Int(3))? && rt::eq(&rt::index(&v_stem, &V::Int(-1))?, &rt::index(&v_stem, &V::Int(-2))?) && rt::truthy(&self::_a_state_word(&[rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_degree_of_a_state: rt::Sig = rt::Sig { name: "_a_degree_of_a_state", params: &["low"], positional: 1, vararg: false, kwarg: false };

pub fn _a_letter_too_many(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    if (rt::lt(&V::int(rt::len(&v_low)?), &V::Int(5))? || !rt::eq(&rt::index(&v_low, &V::Int(-1))?, &rt::index(&v_low, &V::Int(-2))?)) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_a_state_word(&[rt::slice(&v_low, &V::None, &V::Int(-1), &V::None)?])?);
}
static SIG__a_letter_too_many: rt::Sig = rt::Sig { name: "_a_letter_too_many", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// Whether a lower-case word after "im" describes the person rather than naming them.
pub fn _sounds_like_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_tail = V::Undef;
    let mut v_shortest = V::Undef;
    if rt::contains(&rt::g(n::G_NAMES_THAT_LOOK_LIKE_STATES), &v_low)? {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_a_degree_of_a_state(&[v_low.clone()])?) || rt::truthy(&self::_a_letter_too_many(&[v_low.clone()])?)) {
        return Ok(V::Bool(true));
    }
    'l272: for x271 in rt::iter(&rt::method(&rt::g(n::G_NAME_TAIL_MIN), "items", &[], &[])?)? {
        let w273 = x271;
        let u273 = rt::unpack(&w273, 2)?;
        v_tail = u273[0].clone();
        v_shortest = u273[1].clone();
        if (rt::ge(&V::int(rt::len(&v_low)?), &v_shortest)? && rt::truthy(&rt::method(&v_low, "endswith", &[v_tail.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__sounds_like_a_state: rt::Sig = rt::Sig { name: "_sounds_like_a_state", params: &["low"], positional: 1, vararg: false, kwarg: false };

pub fn _a_word_that_is_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok({ let o274 = V::Bool(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(3))?); if !rt::truthy(&o274) { o274 } else { V::Bool((rt::contains(&rt::g(n::G_NOT_A_NAME_STATE), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_FEELINGS), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_A_STATE), &v_word)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_word)?)) } });
}
static SIG__a_word_that_is_a_state: rt::Sig = rt::Sig { name: "_a_word_that_is_a_state", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a word after "is" says how somebody is rather than what they are called.
///
/// A name put right is read from the word after "is" ("she is rosie"), and that is also how a
/// person says everything else about somebody: "she is blonde", "she is twelve", "she is
/// tired", "she is married". Without this the correction reader kept Blonde as a person's name
/// and said "Blonde, not Amy - got it", the same open class as "im blonde" was for the
/// introduction reader. The colours and the numbers written out have no ending to catch them,
/// so they are listed; the states, the conditions and the nationalities are the ones the
/// introduction reader already knows by their ending or by name.
pub fn _a_word_not_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    return Ok({ let o277 = V::Bool(rt::contains(&rt::g(n::G_LOOKS_WORDS), &v_low)?); if rt::truthy(&o277) { o277 } else { { let o276 = V::Bool(rt::contains(&rt::g(n::G_NUMBER_WORDS), &v_low)?); if rt::truthy(&o276) { o276 } else { { let o275 = self::_sounds_like_a_state(&[v_low.clone()])?; if rt::truthy(&o275) { o275 } else { self::_a_word_that_is_a_state(&[v_low.clone()])? } } } } } });
}
static SIG__a_word_not_a_name: rt::Sig = rt::Sig { name: "_a_word_not_a_name", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The state a comparison is written in, or None: "happier" is happy, "sadder" is sad.
///
/// The endings table has no room for -er and -est: it answers what a word is built with, and
/// "er" is Peter's ending as much as it is a comparison's, so nothing in the name reader could
/// tell "im happier" from an introduction and each of them was welcomed by name (agile-jay).
/// Only a stem that is a state counts, which is what keeps "im peter" and "im heather" names.
/// "happier" keeps the y it lost as an i, and "sadder" carries the doubled consonant English
/// puts in front of -er, so both are put back before the stem is asked about.
pub fn _the_state_compared(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    let mut v_shortest = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_state = V::Undef;
    'l279: for x278 in rt::iter(&rt::g(n::G_COMPARED))? {
        let w280 = x278;
        let u280 = rt::unpack(&w280, 2)?;
        v_ending = u280[0].clone();
        v_shortest = u280[1].clone();
        if (rt::lt(&V::int(rt::len(&v_word)?), &v_shortest)? || !rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?)) {
            continue 'l279;
        }
        v_stem = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
        if !rt::truthy(&v_stem) {
            continue 'l279;
        }
        'l283: for x281 in rt::iter(&V::tuple({ let mut i282: Vec<V> = Vec::new();
i282.push(v_stem.clone());
i282.push(self::_with_its_y_back(&[v_stem.clone()])?);
i282.push(rt::add(&v_stem, rt::k(K + 134 /* y */))?);
i282.push(rt::add(&v_stem, rt::k(K + 135 /* e */))?);
i282.extend(rt::collect(&self::_a_letter_off_each_run(&[v_stem.clone()])?)?); i282 }))? {
            v_state = x281;
            if (rt::truthy(&v_state) && rt::truthy(&self::_a_word_that_is_a_state(&[v_state.clone()])?)) {
                return Ok(v_state.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_state_compared: rt::Sig = rt::Sig { name: "_the_state_compared", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The y a comparison turned into an i: "happi" is "happy", "angri" is "angry".
///
/// English writes -ier and -iest on a state that ends in y (happy, happier, happiest), so the
/// stem of the comparison is one letter off the word it was made from. Only an i is put back,
/// because that is the only letter the ending ever changes.
pub fn _with_its_y_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stem = a[0].clone();
    if rt::truthy(&rt::method(&v_stem, "endswith", &[rt::k(K + 118 /* i */).clone()], &[])?) {
        return Ok(rt::add(&rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 134 /* y */))?);
    }
    return Ok(V::None);
}
static SIG__with_its_y_back: rt::Sig = rt::Sig { name: "_with_its_y_back", params: &["stem"], positional: 1, vararg: false, kwarg: false };

/// The word with one letter taken out of each run of the same letter: "stuckk" gives "stuck".
///
/// A held key repeats one letter, so a word typed that way is one letter too long where the key
/// stuck, and every run is a place that can happen: "im stuckk", "im worrried", "im sleeeepy"
/// are how they are, and each of them was answered "Nice to meet you, ...". One letter off a
/// run at a time, not a run cut to one letter, because a state carries a real doubled letter of
/// its own ("happy", "worried") and cutting every run would leave "hapy". A word with no run of
/// two letters gives nothing back, so no name is bent by this ("im matt" is still Matt).
pub fn _a_letter_off_each_run(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_at = V::Undef;
    let mut v_end = V::Undef;
    v_out = V::list(vec![]);
    v_at = V::Int(0);
    'l284: loop {
        if !rt::lt(&v_at, &V::int(rt::len(&v_word)?))? { break 'l284; }
        v_end = v_at.clone();
        'l285: loop {
            if !(rt::lt(&rt::add(&v_end, &V::Int(1))?, &V::int(rt::len(&v_word)?))? && rt::eq(&rt::index(&v_word, &rt::add(&v_end, &V::Int(1))?)?, &rt::index(&v_word, &v_at)?)) { break 'l285; }
            let z286 = V::Int(1);
            rt::iadd(&mut v_end, &z286)?;
        }
        if rt::gt(&v_end, &v_at)? {
            let _ = rt::method(&v_out, "append", &[rt::add(&rt::slice(&v_word, &V::None, &v_end, &V::None)?, &rt::slice(&v_word, &rt::add(&v_end, &V::Int(1))?, &V::None, &V::None)?)?], &[])?;
        }
        v_at = rt::add(&v_end, &V::Int(1))?;
    }
    return Ok(rt::b(B::tuple, &[v_out.clone()], &[])?);
}
static SIG__a_letter_off_each_run: rt::Sig = rt::Sig { name: "_a_letter_off_each_run", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether this word is how they are, in a shape the endings table and the fixer both miss.
///
/// `normalize.reads_as_a_feeling` asks the tables and the one-edit fixer, which between them
/// see a feeling and a slip of one. Two shapes of the same word are outside both: the
/// comparison ("im happier", "im saddest") and the word typed with a letter held down ("im
/// stuckk"). "Nice to meet you, Happier" is the worst of them, because the false name is kept
/// for the rest of the conversation and "whats my name" then answers Happier.
pub fn _a_state_written_as_a_comparison_or_a_double(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_cut = V::Undef;
    if (rt::truthy(&crate::understanding::normalize::reads_as_a_feeling(&[v_low.clone()])?) || rt::truthy(&self::_the_state_compared(&[v_low.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&crate::understanding::normalize::the_feeling_two_letters_are_gone_from(&[v_low.clone()])?) {
        return Ok(V::Bool(true));
    }
    'l288: for x287 in rt::iter(&self::_a_letter_off_each_run(&[v_low.clone()])?)? {
        v_cut = x287;
        if (rt::truthy(&self::_a_word_that_is_a_state(&[v_cut.clone()])?) || rt::truthy(&self::_the_state_compared(&[v_cut.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_state_written_as_a_comparison_or_a_double: rt::Sig = rt::Sig { name: "_a_state_written_as_a_comparison_or_a_double", params: &["low"], positional: 1, vararg: false, kwarg: false };

pub fn _name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_went_by = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_name = V::Undef;
    v_went_by = self::_name_from(&[rt::g(n::G_GOES_BY_NAME), v_text.clone(), V::Bool(true)])?;
    if (!rt::truthy(&v_went_by) && rt::truthy(&rt::method(&rt::g(n::G_GOES_BY_NAME), "search", &[v_text.clone()], &[])?)) {
        'l290: for x289 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_SPLIT), "split", &[v_text.clone()], &[])?)? {
            v_clause = x289;
            if !rt::truthy(&rt::method(&rt::g(n::G_GOES_BY_NAME), "search", &[v_clause.clone()], &[])?) {
                continue 'l290;
            }
            v_went_by = self::_name_from(&[rt::g(n::G_GOES_BY_NAME), v_clause.clone(), V::Bool(true)])?;
            if rt::truthy(&v_went_by) {
                break 'l290;
            }
        }
    }
    'l292: for x291 in rt::iter(&rt::g(n::G_ANNOUNCED_NAME_PATTERNS))? {
        v_pattern = x291;
        v_name = self::_name_from(&[v_pattern.clone(), v_text.clone(), V::Bool(false)])?;
        if rt::truthy(&v_name) {
            if (rt::truthy(&v_went_by) && !rt::eq(&rt::lower(&v_went_by)?, &rt::lower(&v_name)?)) {
                return Ok(v_went_by.clone());
            }
            return Ok(v_name.clone());
        }
    }
    'l294: for x293 in rt::iter(&rt::g(n::G_GUESSED_NAME_PATTERNS))? {
        v_pattern = x293;
        v_name = self::_name_from(&[v_pattern.clone(), v_text.clone(), V::Bool(true)])?;
        if rt::truthy(&v_name) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__name: rt::Sig = rt::Sig { name: "_name", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _a_judgement_on_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_ending = V::Undef;
    let mut v_stem = V::Undef;
    if rt::contains(&rt::g(n::G_SELF_JUDGEMENT), &v_low)? {
        return Ok(V::Bool(true));
    }
    'l296: for x295 in rt::iter(rt::k(K + 136))? {
        v_ending = x295;
        if (!rt::truthy(&rt::method(&v_low, "endswith", &[v_ending.clone()], &[])?) || rt::le(&V::int(rt::len(&v_low)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)?) {
            continue 'l296;
        }
        v_stem = rt::slice(&v_low, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
        if rt::contains(&rt::g(n::G_SELF_JUDGEMENT), &v_stem)? {
            return Ok(V::Bool(true));
        }
        if (rt::eq(&rt::index(&v_stem, &V::Int(-1))?, &rt::index(&v_stem, &V::Int(-2))?) && rt::contains(&rt::g(n::G_SELF_JUDGEMENT), &rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_judgement_on_themselves: rt::Sig = rt::Sig { name: "_a_judgement_on_themselves", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// The first word this pattern offers that could be a name, or None.
pub fn _name_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pattern = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_guessed = a[2].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    let mut v_spelled = V::Undef;
    let mut v_repaired = V::Undef;
    'l298: for x297 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
        v_match = x297;
        v_word = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        v_low = self::_finish(&[v_word.clone()])?;
        if (rt::contains(&rt::g(n::G_NOT_NAMES), &v_low)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_low)? || rt::contains(&rt::g(n::G_GO_BY_WAYS), &v_low)? || rt::contains(&rt::g(n::G_DIET_WORDS), &v_low)? || rt::contains(&rt::g(n::G_SOBER_WORDS), &v_low)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_JOINED_WORDS), &v_low)? || rt::lt(&V::int(rt::len(&v_low)?), &V::Int(2))?) {
            continue 'l298;
        }
        if (!rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && (rt::contains(&rt::g(n::G_NOT_A_NAME_STATE), &v_low)? || rt::truthy(&self::_a_judgement_on_themselves(&[v_low.clone()])?) || rt::contains(&rt::g(n::G_NOT_A_NAME_LAUGH), &v_low)? || rt::truthy(&crate::understanding::lexicon::is_a_laugh(&[v_low.clone()])?))) {
            continue 'l298;
        }
        v_spelled = crate::understanding::normalize::spelled(&[v_low.clone()])?;
        if (!rt::contains(&rt::g(n::G_NAMES_THAT_LOOK_LIKE_STATES), &v_low)? && { let mut r299 = false;
        'g299: for x300 in rt::iter(&v_spelled)? {
        let v_one = x300;
        if !!rt::eq(&v_one, &v_low) { continue; }
        if (rt::contains(&rt::g(n::G_NOT_NAMES), &v_one)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_one)? || rt::contains(&rt::g(n::G_NOT_A_NAME_STATE), &v_one)?) { r299 = true; break 'g299; }
        }
r299 }) {
            continue 'l298;
        }
        if rt::contains(&rt::g(n::G_NUMBER_WORDS), &v_low)? {
            continue 'l298;
        }
        v_repaired = crate::understanding::normalize::repaired_tokens(&[v_low.clone()])?;
        if (!rt::contains(&rt::g(n::G_NAMES_THAT_LOOK_LIKE_STATES), &v_low)? && { let mut r301 = false;
        'g301: for x302 in rt::iter(&v_repaired)? {
        let v_one = x302;
        if !(!rt::eq(&v_one, &v_low) && rt::ge(&V::int(rt::len(&v_one)?), &V::int(rt::len(&v_low)?))?) { continue; }
        if (rt::contains(&rt::g(n::G_NOT_NAMES), &v_one)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_one)? || rt::contains(&rt::g(n::G_NOT_A_NAME_STATE), &v_one)?) { r301 = true; break 'g301; }
        }
r301 }) {
            continue 'l298;
        }
        if (rt::truthy(&v_guessed) && !rt::contains(&rt::g(n::G_NAMES_THAT_LOOK_LIKE_STATES), &v_low)? && rt::truthy(&self::_describes_them(&[v_low.clone()])?)) {
            continue 'l298;
        }
        if (rt::truthy(&v_guessed) && !rt::contains(&rt::g(n::G_NAMES_THAT_LOOK_LIKE_STATES), &v_low)? && { let mut r303 = false;
        'g303: for x304 in rt::iter(&v_repaired)? {
        let v_one = x304;
        if (!rt::eq(&v_one, &v_low) && rt::ge(&V::int(rt::len(&v_one)?), &V::int(rt::len(&v_low)?))? && rt::truthy(&self::_sounds_like_a_state(&[v_one.clone()])?)) { r303 = true; break 'g303; }
        }
r303 }) {
            continue 'l298;
        }
        if (rt::truthy(&self::_a_state_written_as_a_comparison_or_a_double(&[v_low.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SAYS_A_NAME), "search", &[v_text.clone()], &[])?)) {
            continue 'l298;
        }
        if (rt::truthy(&crate::understanding::normalize::reads_as_a_sound(&[v_low.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SAYS_A_NAME), "search", &[v_text.clone()], &[])?)) {
            continue 'l298;
        }
        if !rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) {
            if (rt::truthy(&self::_sounds_like_a_state(&[v_low.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_SAYS_A_NAME), "search", &[v_text.clone()], &[])?)) {
                continue 'l298;
            }
            if (rt::truthy(&v_guessed) && (!rt::truthy(&self::_lowercase_name_fits(&[v_text.clone(), v_match.clone()])?) || !rt::truthy(&self::_followers_fit(&[v_text.clone(), rt::method(&v_match, "end", &[V::Int(1)], &[])?, v_word.clone()])?))) {
                continue 'l298;
            }
        }
        return Ok(rt::add(&rt::method(&rt::index(&v_word, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(V::None);
}
static SIG__name_from: rt::Sig = rt::Sig { name: "_name_from", params: &["pattern", "text", "guessed"], positional: 3, vararg: false, kwarg: false };

/// The earliest place the job phrase stops: its position and the word it stops on.
///
/// The order the tails are listed in says nothing about the order they come in the line, so
/// "I'm a nurse and I live in Leeds" has to stop at "and", not at the "in" that follows it,
/// or the job is kept as "nurse and i".
pub fn _first_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_tails = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_at = V::Undef;
    v_found = V::None;
    'l306: for x305 in rt::iter(&v_tails)? {
        v_tail = x305;
        v_at = rt::method(&v_phrase, "find", &[v_tail.clone()], &[])?;
        if (!rt::eq(&v_at, &V::Int(-1)) && (rt::is_none(&v_found) || rt::lt(&v_at, &rt::index(&v_found, &V::Int(0))?)?)) {
            v_found = V::tuple(vec![v_at.clone(), v_tail.clone()]);
        }
    }
    return Ok(v_found.clone());
}
static SIG__first_tail: rt::Sig = rt::Sig { name: "_first_tail", params: &["phrase", "tails"], positional: 2, vararg: false, kwarg: false };

/// The "job as a ..." lines that name the speaker's own job, as their matches.
///
/// "i got a new job as a nurse" says what they do, while "my brother got a job as a chef" is
/// his job and "i want a job as a teacher" is one they have not got: only a clause that opens
/// in their own voice, with no wanting in it and nobody else named, files a job.
pub fn _job_as_a(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_clause = V::Undef;
    v_found = V::list(vec![]);
    'l308: for x307 in rt::iter(&rt::method(&rt::g(n::G_JOB_AS_A), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x307;
        v_clause = rt::index(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "split", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?, &V::Int(-1))?;
        if (rt::truthy(&rt::method(&rt::g(n::G_JOB_WANTED), "search", &[v_clause.clone()], &[])?) || rt::truthy(&self::_people(&[v_clause.clone()])?)) {
            continue 'l308;
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G_JOB_OWN_VOICE), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_JOB_MINE), "search", &[v_clause.clone()], &[])?)) {
            continue 'l308;
        }
        let _ = rt::method(&v_found, "append", &[v_match.clone()], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__job_as_a: rt::Sig = rt::Sig { name: "_job_as_a", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether "im a <judgement noun> ..." judges the person rather than naming what they do.
///
/// "im a doormat" and "im an idiot sometimes" are what the person thinks of themselves and must
/// never be kept as their job. "im a problem solver" uses the noun to describe a job, so the
/// phrase is only a judgement when nothing but when or how often comes after the noun.
pub fn _is_a_judgement_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G_JUDGEMENT_NOUNS), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) || rt::contains(&rt::g(n::G_JUDGEMENT_AFTER), &rt::lower(&rt::index(&v_words, &V::Int(1))?)?)?)));
}
static SIG__is_a_judgement_phrase: rt::Sig = rt::Sig { name: "_is_a_judgement_phrase", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the words in front of a comma name nobody, only the way a correction opens.
pub fn _only_discourse_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 105 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o309 = v_before.clone(); if rt::truthy(&o309) { o309 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?;
    return Ok(V::Bool({ let mut r310 = true;
    'g310: for x311 in rt::iter(&v_words)? {
    let v_word = x311;
    if !rt::contains(&rt::g(n::G_CORRECTION_OPENER_WORDS), &v_word)? { r310 = false; break 'g310; }
    }
r310 }));
}
static SIG__only_discourse_before: rt::Sig = rt::Sig { name: "_only_discourse_before", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// True when the noun after a correction opens the line and names a thing, not a person.
///
/// "no, a cat" and "no, a fiesta" come after the correction's "no" and name a thing the pet and
/// car readers already have; filed as a job they came back as "You told me you're a cat". A
/// person comes the same way, so a noun the job lexicon knows is still their job: "what do you
/// do" then "actually, a teacher" is a job, and so is "no, a nurse" after one.
pub fn _the_correction_named_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_groups = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    if !rt::truthy(&self::_only_discourse_before(&[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?])?) {
        return Ok(V::Bool(false));
    }
    v_groups = rt::method(&v_match, "groups", &[], &[])?;
    v_phrase = rt::lower(&rt::strip(&{ let o312 = if rt::gt(&V::int(rt::len(&v_groups)?), &V::Int(2))? { rt::index(&v_groups, &V::Int(-1))? } else { rt::index(&v_groups, &V::Int(0))? }; if rt::truthy(&o312) { o312 } else { rt::k(K + 2 /*  */).clone() } })?)?;
    v_words = rt::split(&v_phrase)?;
    return Ok(V::Bool((rt::truthy(&v_words) && !rt::contains(&rt::g(n::G_JOB_WORDS), &rt::index(&v_words, &V::Int(0))?)?)));
}
static SIG__the_correction_named_a_thing: rt::Sig = rt::Sig { name: "_the_correction_named_a_thing", params: &["text", "match"], positional: 2, vararg: false, kwarg: false };

/// Whether a phrase said after "i was" names what they did, not how they were.
///
/// "i was a nurse" and "i was head chef at the pub" are roles. "we were flat out", "i was eight
/// weeks pregnant" and "i was born in leeds" are a state, a length and a birth, and read as roles
/// they came back late in a chat as "You were a flat out". What a role is said with is an article
/// in front of it ("a nurse", "an electrician"), or a word the job lexicon knows ("head chef",
/// "student"), or an ending only a role has ("a plumber", "a barrister"). A participle is a verb
/// ("i was managing a shop") and a state word is how they were ("flat out", "retired"), so
/// neither is a role however noun-like the line looks.
pub fn _was_names_a_role(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_article = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_head = V::Undef;
    let mut v_single = V::Undef;
    v_low = V::list({ let mut l313: Vec<V> = Vec::new();
    for x314 in rt::iter(&rt::split(&rt::str(&{ let o315 = v_phrase.clone(); if rt::truthy(&o315) { o315 } else { rt::k(K + 2 /*  */).clone() } }))?)? {
    let v_word = x314;
    if !rt::truthy(&rt::strip(&v_word)?) { continue; }
    l313.push(rt::method(&rt::lower(&v_word)?, "strip", &[rt::k(K + 137 /* .,!?;: */).clone()], &[])?);
    }
l313 });
    'l316: loop {
        if !(rt::truthy(&v_low) && rt::contains(rt::k(K + 138), &rt::index(&v_low, &V::Int(0))?)?) { break 'l316; }
        let _ = rt::method(&v_low, "pop", &[V::Int(0)], &[])?;
    }
    v_low = rt::slice(&v_low, &V::None, &V::Int(3), &V::None)?;
    if (rt::truthy(&v_article) && rt::truthy(&v_low)) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if { let mut r317 = false;
    'g317: for x318 in rt::iter(&v_low)? {
    let v_word = x318;
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 139).clone()], &[])?)) { r317 = true; break 'g317; }
    }
r317 } {
        return Ok(V::Bool(false));
    }
    v_head = rt::index(&v_low, &V::Int(-1))?;
    if (rt::contains(&rt::g(n::G_STATE_WORDS), &v_head)? || rt::contains(&rt::g(n::G_PAST_STATES), &v_head)? || rt::contains(&rt::g(n::G_PREGNANCY_STATES), &v_head)?) {
        return Ok(V::Bool(false));
    }
    v_single = V::list({ let mut l319: Vec<V> = Vec::new();
    for x320 in rt::iter(&v_low)? {
    let v_word = x320;
    l319.push(if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && !rt::contains(&rt::g(n::G_JOB_WORDS), &v_word)?) { rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)? } else { v_word.clone() });
    }
l319 });
    if { let mut r321 = false;
    'g321: for x322 in rt::iter(&rt::add(&v_low, &v_single)?)? {
    let v_word = x322;
    if rt::contains(&rt::g(n::G_JOB_WORDS), &v_word)? { r321 = true; break 'g321; }
    }
r321 } {
        return Ok(V::Bool(true));
    }
    return Ok({ let o323 = V::Bool(rt::gt(&V::int(rt::len(&v_head)?), &V::Int(4))?); if !rt::truthy(&o323) { o323 } else { rt::method(&v_head, "endswith", &[rt::g(n::G_ROLE_ENDING)], &[])? } });
}
static SIG__was_names_a_role: rt::Sig = rt::Sig { name: "_was_names_a_role", params: &["phrase", "article"], positional: 2, vararg: false, kwarg: false };

pub fn _job_and_city(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = a[1].clone();
    let mut v_question = a[2].clone();
    let mut v_job = V::Undef;
    let mut v_city = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_at = V::Undef;
    let mut v_matches = V::Undef;
    let mut v_match = V::Undef;
    let mut v_groups = V::Undef;
    let mut v_was_working = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_place_job = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_place = V::Undef;
    let mut v_words = V::Undef;
    let mut v_article = V::Undef;
    let q324 = V::None;
    v_job = q324.clone();
    v_city = q324.clone();
    v_frame = rt::k(K + 2 /*  */).clone();
    if rt::truthy(&v_name) {
        v_at = rt::method(&rt::lower(&v_text)?, "find", &[rt::lower(&v_name)?], &[])?;
        if !rt::eq(&v_at, &V::Int(-1)) {
            v_text = rt::slice(&v_text, &rt::add(&v_at, &V::int(rt::len(&v_name)?))?, &V::None, &V::None)?;
        }
    }
    v_matches = { let o329 = rt::b(B::list, &[rt::method(&rt::g(n::G_JOB_AFTER), "finditer", &[v_text.clone()], &[])?], &[])?; if rt::truthy(&o329) { o329 } else { { let o328 = rt::b(B::list, &[rt::method(&rt::g(n::G_JOB_BECOME), "finditer", &[v_text.clone()], &[])?], &[])?; if rt::truthy(&o328) { o328 } else { { let o327 = rt::b(B::list, &[rt::method(&rt::g(n::G_JOB_WORK), "finditer", &[v_text.clone()], &[])?], &[])?; if rt::truthy(&o327) { o327 } else { { let o326 = rt::b(B::list, &[rt::method(&rt::g(n::G_JOB_WAS), "finditer", &[v_text.clone()], &[])?], &[])?; if rt::truthy(&o326) { o326 } else { { let o325 = self::_job_as_a(&[v_text.clone()])?; if rt::truthy(&o325) { o325 } else { rt::b(B::list, &[rt::method(&rt::g(n::G_JOB_GOT_AT), "finditer", &[v_text.clone()], &[])?], &[])? } } } } } } } } } };
    if (!rt::truthy(&v_matches) && !rt::truthy(&rt::method(&rt::g(n::G_POSSESSION), "search", &[v_text.clone()], &[])?)) {
        v_matches = V::list({ let mut l330: Vec<V> = Vec::new();
        for x331 in rt::iter(&rt::method(&rt::g(n::G_JOB_APPOSITIVE), "finditer", &[v_text.clone()], &[])?)? {
        let v_match = x331;
        if !!rt::truthy(&self::_the_correction_named_a_thing(&[v_text.clone(), v_match.clone()])?) { continue; }
        l330.push(v_match.clone());
        }
l330 });
        if rt::truthy(&v_question) {
            v_matches = V::list({ let mut l332: Vec<V> = Vec::new();
            for x333 in rt::iter(&v_matches)? {
            let v_match = x333;
            if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 140 /* \\bi(?:'m|m| am)\\b */).clone(), rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, V::Int(2)], &[])?) { continue; }
            l332.push(v_match.clone());
            }
l332 });
        }
    }
    if !rt::truthy(&v_matches) {
        return Ok(V::tuple(vec![v_job.clone(), v_city.clone(), v_frame.clone()]));
    }
    'l335: for x334 in rt::iter(&v_matches)? {
        v_match = x334;
        v_groups = rt::method(&v_match, "groups", &[], &[])?;
        v_was_working = V::Bool(rt::gt(&V::int(rt::len(&v_groups)?), &V::Int(2))?);
        v_phrase = rt::strip(&if rt::truthy(&v_was_working) { rt::index(&v_groups, &V::Int(-1))? } else { rt::index(&v_groups, &V::Int(0))? })?;
        v_place_job = { let o337 = { let o339 = v_was_working.clone(); if !rt::truthy(&o339) { o339 } else { V::Bool(rt::contains(rt::k(K + 141), &rt::lower(&{ let o338 = rt::index(&v_groups, &V::Int(0))?; if rt::truthy(&o338) { o338 } else { rt::k(K + 2 /*  */).clone() } })?)?) } }; if rt::truthy(&o337) { o337 } else { { let o336 = V::Bool(rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_JOB_AS_A))); if rt::truthy(&o336) { o336 } else { V::Bool(rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_JOB_GOT_AT))) } } } };
        v_cut = self::_first_tail(&[v_phrase.clone(), rt::default(n::G__first_tail, 1)])?;
        if (rt::truthy(&v_place_job) && !rt::truthy(&v_cut)) {
            v_cut = self::_first_tail(&[v_phrase.clone(), rt::g(n::G_JOB_TAIL_PLACE)])?;
        }
        if rt::truthy(&v_cut) {
            let w340 = v_cut.clone();
            let u340 = rt::unpack(&w340, 2)?;
            v_at = u340[0].clone();
            v_tail = u340[1].clone();
            v_rest = rt::slice(&v_phrase, &rt::add(&v_at, &V::int(rt::len(&v_tail)?))?, &V::None, &V::None)?;
            if (rt::contains(rt::k(K + 142), &rt::strip(&v_tail)?)? && !rt::truthy(&v_city)) {
                v_place = rt::b(B::re_match, &[rt::k(K + 143 /* ([A-Z][a-z]+(?: [A-Z][a-z]+)?) */).clone(), rt::strip(&v_rest)?], &[])?;
                if (rt::truthy(&v_place) && !rt::contains(&rt::g(n::G_NOT_PLACES), &rt::lower(&rt::index(&rt::split(&rt::method(&v_place, "group", &[V::Int(1)], &[])?)?, &V::Int(0))?)?)?) {
                    v_city = rt::method(&v_place, "group", &[V::Int(1)], &[])?;
                }
            }
            v_phrase = rt::slice(&v_phrase, &V::None, &v_at, &V::None)?;
        }
        if rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_JOB_GOT_AT)) {
            if (rt::eq_str(&rt::lower(&{ let o341 = rt::index(&v_groups, &V::Int(0))?; if rt::truthy(&o341) { o341 } else { rt::k(K + 2 /*  */).clone() } })?, "in") && !rt::truthy(&rt::strip(&{ let o342 = rt::index(&v_groups, &V::Int(1))?; if rt::truthy(&o342) { o342 } else { rt::k(K + 2 /*  */).clone() } })?)) {
                continue 'l335;
            }
            if !rt::truthy(&self::a_place_that_employs(&[v_phrase.clone()])?) {
                continue 'l335;
            }
        }
        v_words = self::without_the_moment(&[rt::split(&v_phrase)?])?;
        if (rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_JOB_WAS)) && rt::truthy(&v_words) && rt::contains(&rt::g(n::G_WAS_NOT_A_JOB), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
            continue 'l335;
        }
        if (rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_JOB_WAS)) && !rt::truthy(&self::_was_names_a_role(&[v_phrase.clone(), { let o343 = V::Bool(rt::gt(&V::int(rt::len(&v_groups)?), &V::Int(1))?); if !rt::truthy(&o343) { o343 } else { rt::index(&v_groups, &V::Int(1))? } }])?)) {
            continue 'l335;
        }
        if (!rt::truthy(&v_words) || rt::contains(&rt::g(n::G_JOB_STOP), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? || rt::contains(&rt::g(n::G_NOT_NAMES), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? || rt::truthy(&self::_is_a_judgement_phrase(&[v_words.clone()])?)) {
            continue 'l335;
        }
        if (rt::truthy(&v_name) && rt::eq(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, &rt::lower(&v_name)?)) {
            continue 'l335;
        }
        if (rt::truthy(&rt::method(&rt::slice(&rt::index(&v_words, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1))) {
            continue 'l335;
        }
        if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 145 /* \\s*\\d */).clone(), rt::slice(&v_text, &rt::method(&v_match, "end", &[{ let o344 = rt::getattr(&v_match, "lastindex")?; if rt::truthy(&o344) { o344 } else { V::Int(1) } }], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l335;
        }
        if rt::contains(rt::k(K + 146), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? {
            continue 'l335;
        }
        if rt::contains(rt::k(K + 147), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? {
            continue 'l335;
        }
        if rt::contains(&rt::g(n::G_SELF_JUDGEMENT), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? {
            continue 'l335;
        }
        v_job = self::_the_role(&[v_words.clone()])?;
        if (rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_JOB_AS_A)) && !rt::truthy(&v_was_working)) {
            v_article = rt::b(B::re_search, &[rt::k(K + 148 /* \\bas\\s+(an?)\\b */).clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?, V::Int(2)], &[])?;
            v_frame = rt::add(rt::k(K + 149 /* as  */), &if rt::truthy(&v_article) { rt::lower(&rt::method(&v_article, "group", &[V::Int(1)], &[])?)? } else { rt::k(K + 150 /* a */).clone() })?;
        } else {
            if rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_JOB_WAS)) {
                v_frame = rt::k(K + 151 /* was */).clone();
            } else {
                if (rt::truthy(&v_was_working) && !rt::truthy(&rt::strip(&{ let o345 = rt::index(&v_groups, &V::Int(0))?; if rt::truthy(&o345) { o345 } else { rt::k(K + 2 /*  */).clone() } })?)) {
                    v_frame = rt::k(K + 152 /* work */).clone();
                } else {
                    if (rt::truthy(&v_was_working) && rt::contains(&rt::bit_or(&rt::g(n::G_JOB_FRAME), &rt::g(n::G_JOB_GOT_FRAME))?, &rt::lower(&{ let o346 = rt::index(&v_groups, &V::Int(0))?; if rt::truthy(&o346) { o346 } else { rt::k(K + 2 /*  */).clone() } })?)?) {
                        v_frame = rt::join(rt::k(K + 1 /*   */), { let mut l347: Vec<V> = Vec::new();
                        for x348 in rt::iter(&rt::slice(&v_groups, &V::None, &V::Int(2), &V::None)?)? {
                        let v_part = x348;
                        if !(rt::truthy(&v_part) && rt::truthy(&rt::strip(&v_part)?)) { continue; }
                        l347.push(rt::strip(&v_part)?);
                        }
l347 })?;
                        if (rt::is(&rt::getattr(&v_match, "re")?, &rt::g(n::G_JOB_GOT_AT)) && rt::eq(&V::int(rt::len(&rt::split(&v_frame)?)?), &V::Int(1)) && rt::contains(&rt::g(n::G_JOB_GOT_AN_EMPLOYER), &rt::lower(&v_job)?)?) {
                            let z349 = rt::k(K + 153 /*  a */).clone();
                            rt::iadd(&mut v_frame, &z349)?;
                        }
                    }
                }
            }
        }
        break 'l335;
    }
    return Ok(V::tuple(vec![v_job.clone(), v_city.clone(), v_frame.clone()]));
}
static SIG__job_and_city: rt::Sig = rt::Sig { name: "_job_and_city", params: &["text", "name", "question"], positional: 3, vararg: false, kwarg: false };

/// The place a corrected value names, or "" when the value is not a place at all.
///
/// One word is a place ("leeds", "porto"). Two words only when the first is a naming word
/// ("new york", "saint malo"): a place fact is what the last line stated, and "tree nuts" is a
/// food, not a city, however much the line before was about where the person lives.
pub fn place_value(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::str(&{ let o350 = v_phrase.clone(); if rt::truthy(&o350) { o350 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && !rt::contains(&rt::g(n::G_PLACE_MIDDLE), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(self::_place_name(&[v_phrase.clone()])?);
}
static SIG_place_value: rt::Sig = rt::Sig { name: "place_value", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The car name the phrase starts with, or "" when the words name no car.
pub fn _the_car_name_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_name = V::Undef;
    if !rt::truthy(&rt::g(n::G__CAR_NAMES)) {
        let _ = rt::import_from(crate::knowledge::cars::ID, "MODELS")?;
        let _ = rt::method(&rt::g(n::G__CAR_NAMES), "extend", &[rt::b(B::sorted, &[rt::b(B::set, &[rt::g(crate::knowledge::cars::n::G_MODELS)], &[])?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?;
    }
    v_flat = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&rt::str(&{ let o351 = v_phrase.clone(); if rt::truthy(&o351) { o351 } else { rt::k(K + 2 /*  */).clone() } }), "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?)?)?], &[])?;
    'l353: for x352 in rt::iter(&rt::g(n::G__CAR_NAMES))? {
        v_name = x352;
        if (rt::eq(&v_flat, &v_name) || rt::truthy(&rt::method(&v_flat, "startswith", &[rt::add(&v_name, rt::k(K + 1 /*   */))?], &[])?)) {
            return Ok(v_name.clone());
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_car_name_in: rt::Sig = rt::Sig { name: "_the_car_name_in", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The car a line names without the verb, or None.
pub fn _car_named_in_passing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_past = V::Undef;
    let mut v_match = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_name = V::Undef;
    v_past = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CAR_IN_THE_PAST), "search", &[v_text.clone()], &[])?));
    'l355: for x354 in rt::iter(&rt::method(&rt::g(n::G_CAR_NAMED), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x354;
        v_mine = rt::method(&v_match, "group", &[rt::k(K + 154 /* mine */).clone()], &[])?;
        if (rt::truthy(&v_mine) && rt::truthy(&v_past)) {
            continue 'l355;
        }
        v_name = self::_the_car_name_in(&[{ let o356 = rt::method(&v_match, "group", &[rt::k(K + 19 /* what */).clone()], &[])?; if rt::truthy(&o356) { o356 } else { v_mine.clone() } }])?;
        if rt::truthy(&v_name) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__car_named_in_passing: rt::Sig = rt::Sig { name: "_car_named_in_passing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The car a line says they drive, or None when the verb is not about a car.
pub fn _car(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_article = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_words = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_CAR_ASKED), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    'l358: for x357 in rt::iter(&rt::method(&rt::g(n::G_I_DRIVE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x357;
        v_phrase = self::_finish(&[rt::method(&v_match, "group", &[rt::k(K + 19 /* what */).clone()], &[])?])?;
        v_article = rt::lower(&rt::strip(&{ let o359 = rt::method(&v_match, "group", &[rt::k(K + 155 /* art */).clone()], &[])?; if rt::truthy(&o359) { o359 } else { rt::k(K + 2 /*  */).clone() } })?)?;
        'l361: for x360 in rt::iter(&rt::g(n::G_TONE_TAIL))? {
            v_tail = x360;
            if rt::truthy(&rt::method(&v_phrase, "endswith", &[rt::add(rt::k(K + 1 /*   */), &v_tail)?], &[])?) {
                v_phrase = rt::strip(&rt::slice(&v_phrase, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?)?;
            }
        }
        v_words = rt::split(&v_phrase)?;
        'l362: loop {
            if !(rt::truthy(&v_words) && rt::truthy(&rt::method(&rt::index(&v_words, &V::Int(0))?, "isdigit", &[], &[])?)) { break 'l362; }
            v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        }
        v_phrase = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
        if !rt::truthy(&v_words) {
            continue 'l358;
        }
        if ({ let mut r363 = false;
        'g363: for x364 in rt::iter(&v_words)? {
        let v_word = x364;
        if rt::contains(&rt::g(n::G_NOT_A_CAR), &v_word)? { r363 = true; break 'g363; }
        }
r363 } || rt::contains(&rt::g(n::G_MEASURED), &rt::index(&v_words, &V::Int(-1))?)?) {
            continue 'l358;
        }
        if (!rt::truthy(&v_article) && rt::truthy(&rt::method(&rt::index(&v_words, &V::Int(-1))?, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?)) {
            continue 'l358;
        }
        return Ok(v_phrase.clone());
    }
    return Ok(self::_car_named_in_passing(&[v_text.clone()])?);
}
static SIG__car: rt::Sig = rt::Sig { name: "_car", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the word after a naming word is the plural of something, so not part of a name.
///
/// "new heights", "old ways": the noun after an adjective that also starts place names is a heap
/// of something rather than a name. The places it must not cost are the ones said in the
/// singular ("new york"), which is the trade this makes: a lower-case "new orleans" is read as
/// no place at all rather than as a heap of orleans.
pub fn _reads_as_a_plural(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name_word = a[0].clone();
    let mut v_first = a[1].clone();
    let mut v_word = V::Undef;
    v_word = rt::lower(&rt::str(&{ let o365 = v_name_word.clone(); if rt::truthy(&o365) { o365 } else { rt::k(K + 2 /*  */).clone() } }))?;
    return Ok({ let o367 = V::Bool(rt::contains(&rt::g(n::G_ADJECTIVE_NAMING), &v_first)?); if !rt::truthy(&o367) { o367 } else { { let o366 = rt::method(&v_word, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?; if !rt::truthy(&o366) { o366 } else { V::Bool(!rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 156 /* ss */).clone()], &[])?)) } } } });
}
static SIG__reads_as_a_plural: rt::Sig = rt::Sig { name: "_reads_as_a_plural", params: &["name_word", "first"], positional: 2, vararg: false, kwarg: false };

/// The name a place phrase really names, in title case, or "".
///
/// A two-word place ends at the first word that is not part of a name: "leeds and work in
/// york" is Leeds, "preston last year" is Preston, "staying in tonight" is nothing at all.
pub fn _place_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_the = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    v_words = rt::split(&rt::method(&rt::str(&{ let o368 = v_phrase.clone(); if rt::truthy(&o368) { o368 } else { rt::k(K + 2 /*  */).clone() } }), "replace", &[rt::k(K + 157 /* - */).clone(), rt::k(K + 158 /*  -  */).clone()], &[])?)?;
    v_the = rt::k(K + 2 /*  */).clone();
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::eq_str(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "the") && rt::contains(&rt::g(n::G_COUNTRY_ARTICLE), &rt::lower(&rt::index(&v_words, &V::Int(1))?)?)?) {
        let p369_0 = rt::k(K + 159 /* the  */).clone();
        let p369_1 = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        v_the = p369_0;
        v_words = p369_1;
    }
    v_kept = V::list(vec![]);
    'l371: for x370 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w372 = x370;
        let u372 = rt::unpack(&w372, 2)?;
        v_i = u372[0].clone();
        v_word = u372[1].clone();
        if rt::truthy(&v_the) {
            let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
            break 'l371;
        }
        v_low = rt::lower(&v_word)?;
        if (rt::eq(&v_i, &V::Int(0)) && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_PLACE_MIDDLE), &v_low)?) {
            if rt::contains(&rt::g(n::G_DETERMINERS), &rt::lower(&rt::index(&v_words, &V::Int(1))?)?)? {
                return Ok(rt::k(K + 2 /*  */).clone());
            }
            if (rt::truthy(&self::_an_everyday_word(&[rt::index(&v_words, &V::Int(1))?])?) || rt::truthy(&self::_reads_as_a_plural(&[rt::index(&v_words, &V::Int(1))?, v_low.clone()])?)) {
                return Ok(rt::k(K + 2 /*  */).clone());
            }
            let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
            continue 'l371;
        }
        if (rt::contains(&rt::g(n::G_HOME_STOP), &v_low)? || rt::contains(&rt::g(n::G_NOT_PLACES), &v_low)? || rt::contains(&rt::g(n::G_PLACE_VERBS), &v_low)? || rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 160 /* ly */).clone()], &[])?) || rt::contains(&rt::g(n::G_TAKES_ONE_BACK), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_PLACE_WORD), &v_low)? || rt::eq_str(&v_word, "-")) {
            break 'l371;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    if !rt::truthy(&v_kept) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(1)) && rt::contains(&rt::g(n::G_PLACE_MIDDLE), &rt::lower(&rt::index(&v_kept, &V::Int(0))?)?)?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_name = rt::method(rt::k(K + 1 /*   */), "join", &[v_kept.clone()], &[])?;
    if (rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(1)) && rt::contains(&rt::g(n::G_COUNTRY_CAPS), &rt::lower(&v_name)?)?) {
        return Ok(rt::add(&v_the, &rt::index(&rt::g(n::G_COUNTRY_CAPS), &rt::lower(&v_name)?)?)?);
    }
    return Ok(rt::add(&v_the, &rt::join(rt::k(K + 1 /*   */), { let mut l373: Vec<V> = Vec::new();
    for x374 in rt::iter(&rt::split(&v_name)?)? {
    let v_w = x374;
    l373.push(if rt::truthy(&rt::method(&v_w, "islower", &[], &[])?) { rt::add(&rt::method(&rt::slice(&v_w, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_w, &V::Int(1), &V::None, &V::None)?)? } else { v_w.clone() });
    }
l373 })?)?);
}
static SIG__place_name: rt::Sig = rt::Sig { name: "_place_name", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The place they were born, when the line says it, or None.
///
/// Only the person's own birth counts, so "my husband was born in cork" is his. A birth place is
/// kept apart from where they are from: "i was born in lagos but i grew up in ibadan" is from
/// Ibadan and born in Lagos, and both questions have an answer.
pub fn _born_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_born = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_name = V::Undef;
    v_born = V::list(vec![]);
    'l376: for x375 in rt::iter(&V::tuple(vec![rt::g(n::G_FROM_PLACE), rt::g(n::G_FROM_GROWN)]))? {
        v_pattern = x375;
        'l378: for x377 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x377;
            if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 161 /* \\bborn\\b */).clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?, V::Int(2)], &[])?) {
                continue 'l378;
            }
            v_name = self::_place_name(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            if rt::truthy(&v_name) {
                let _ = rt::method(&v_born, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, v_name.clone()])], &[])?;
            }
        }
    }
    return Ok(if rt::truthy(&v_born) { rt::index(&rt::b(B::max, &[v_born.clone()], &[])?, &V::Int(1))? } else { V::None });
}
static SIG__born_place: rt::Sig = rt::Sig { name: "_born_place", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the clause in front of a move verb has the person themselves as its subject.
pub fn _the_person_moved(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_clause = V::Undef;
    v_clause = rt::index(&rt::b(B::re_split, &[rt::k(K + 162 /* [.;!?,]|\\band\\b|\\bbut\\b|\\bso\\b */).clone(), rt::str(&{ let o379 = v_before.clone(); if rt::truthy(&o379) { o379 } else { rt::k(K + 2 /*  */).clone() } })], &[])?, &V::Int(-1))?;
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_match, &[rt::k(K + 163 /* \\s*(?:i|im|i'm|ive|i've|id|we|were|we're|weve|we've|we'd)\\b */).clone(), v_clause.clone(), V::Int(2)], &[])?)));
}
static SIG__the_person_moved: rt::Sig = rt::Sig { name: "_the_person_moved", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// The place they say they are from, when the line says where that is.
///
/// What they say about where they are from beats where they were born, and the last of those
/// wins, because that is the one the person settled on: "im from leeds, originally from
/// bradford though" is Bradford, and "i was born in lagos but i grew up in ibadan" is Ibadan.
/// Only the person's own history counts, so "my mum grew up in kerala" names nothing about them.
pub fn _from_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_born = V::Undef;
    let mut v_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_name = V::Undef;
    v_born = V::list(vec![]);
    v_said = V::list(vec![]);
    'l381: for x380 in rt::iter(&V::tuple(vec![rt::g(n::G_FROM_PLACE), rt::g(n::G_FROM_MORE), rt::g(n::G_FROM_GROWN), rt::g(n::G_FROM_A_MOVE)]))? {
        v_pattern = x380;
        'l383: for x382 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x382;
            if (rt::is(&v_pattern, &rt::g(n::G_FROM_A_MOVE)) && !rt::truthy(&self::_the_person_moved(&[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?])?)) {
                continue 'l383;
            }
            v_phrase = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
            if (rt::is(&v_pattern, &rt::g(n::G_FROM_GROWN)) && !rt::truthy(&self::_grown_up_in_a_place(&[v_phrase.clone(), v_text.clone()])?)) {
                continue 'l383;
            }
            v_name = self::_place_name(&[v_phrase.clone()])?;
            if !rt::truthy(&v_name) {
                continue 'l383;
            }
            if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 164 /* \\bborn\\s+in\\b */).clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?, V::Int(2)], &[])?) {
                let _ = rt::method(&v_born, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, v_name.clone()])], &[])?;
            } else {
                let _ = rt::method(&v_said, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[], &[])?, v_name.clone()])], &[])?;
            }
        }
    }
    if rt::truthy(&v_said) {
        return Ok(rt::index(&rt::b(B::max, &[v_said.clone()], &[])?, &V::Int(1))?);
    }
    if !rt::truthy(&v_born) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::b(B::max, &[v_born.clone()], &[])?, &V::Int(1))?);
}
static SIG__from_place: rt::Sig = rt::Sig { name: "_from_place", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Places the line named, and the one they live in if it says where that is.
pub fn _places(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_places = V::Undef;
    let mut v_home = V::Undef;
    let mut v_home_said = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_ahead = V::Undef;
    let mut v_said_with = V::Undef;
    let mut v_first = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_low = V::Undef;
    v_places = V::list(vec![]);
    v_home = V::None;
    v_home_said = rt::k(K + 2 /*  */).clone();
    'l385: for x384 in rt::iter(&V::tuple(vec![rt::g(n::G_HOME_DWELL), rt::g(n::G_HOME_PLACE)]))? {
        v_pattern = x384;
        'l387: for x386 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x386;
            v_word = self::_place_name(&[rt::method(&v_match, "group", &[rt::k(K + 165 /* place */).clone()], &[])?])?;
            if !rt::truthy(&v_word) {
                continue 'l387;
            }
            if !{ let mut r388 = false;
            'g388: for x389 in rt::iter(&v_places)? {
            let v_p = x389;
            if rt::eq(&rt::lower(&v_word)?, &rt::lower(&v_p)?) { r388 = true; break 'g388; }
            }
r388 } {
                let _ = rt::method(&v_places, "append", &[v_word.clone()], &[])?;
            }
            v_ahead = { let o390 = rt::method(&v_match, "group", &[rt::k(K + 166 /* planned */).clone()], &[])?; if !rt::truthy(&o390) { o390 } else { rt::method(&rt::g(n::G_FUTURE), "search", &[v_text.clone()], &[])? } };
            if (rt::is_none(&v_home) && !rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 167 /* stay */).clone()], &[])?) && !rt::truthy(&v_ahead)) {
                v_home = v_word.clone();
                v_said_with = rt::method(&rt::g(n::G_A_HOME_BEFORE), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[rt::k(K + 165 /* place */).clone()], &[])?, &V::None)?], &[])?;
                if rt::truthy(&v_said_with) {
                    v_home_said = rt::add(&rt::add(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_said_with, "group", &[V::Int(0)], &[])?)?], &[])?, rt::k(K + 1 /*   */))?, &v_word)?;
                }
            }
            break 'l387;
        }
        if rt::truthy(&v_home) {
            break 'l385;
        }
    }
    if rt::is_none(&v_home) {
        'l392: for x391 in rt::iter(&rt::method(&rt::g(n::G_A_MOVE_FROM_THEN_TO), "finditer", &[v_text.clone()], &[])?)? {
            v_match = x391;
            if !rt::truthy(&self::_the_person_moved(&[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?])?) {
                continue 'l392;
            }
            v_word = self::_place_name(&[rt::method(&v_match, "group", &[rt::k(K + 165 /* place */).clone()], &[])?])?;
            if !rt::truthy(&v_word) {
                continue 'l392;
            }
            if !{ let mut r393 = false;
            'g393: for x394 in rt::iter(&v_places)? {
            let v_p = x394;
            if rt::eq(&rt::lower(&v_word)?, &rt::lower(&v_p)?) { r393 = true; break 'g393; }
            }
r393 } {
                let _ = rt::method(&v_places, "append", &[v_word.clone()], &[])?;
            }
            if !rt::truthy(&rt::method(&rt::g(n::G_FUTURE), "search", &[v_text.clone()], &[])?) {
                v_home = v_word.clone();
            }
            break 'l392;
        }
    }
    'l396: for x395 in rt::iter(&rt::method(&rt::g(n::G_PLACE_AFTER), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x395;
        v_word = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
        v_first = rt::lower(&rt::index(&rt::split(&v_word)?, &V::Int(0))?)?;
        if (rt::contains(&rt::g(n::G_NOT_PLACES), &v_first)? || rt::contains(&rt::g(n::G_NOT_PLACES), &rt::lower(&v_word)?)?) {
            continue 'l396;
        }
        if rt::contains(&rt::g(n::G_PLACE_MIDDLE), &v_first)? {
            v_pair = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&rt::split(&rt::slice(&v_text, &rt::method(&v_match, "start", &[V::Int(1)], &[])?, &V::None, &V::None)?)?, &V::None, &V::Int(2), &V::None)?], &[])?;
            v_word = self::_place_name(&[v_pair.clone()])?;
            if !rt::truthy(&v_word) {
                continue 'l396;
            }
        }
        if !rt::contains(&v_places, &v_word)? {
            let _ = rt::method(&v_places, "append", &[v_word.clone()], &[])?;
        }
    }
    'l398: for x397 in rt::iter(&rt::method(&rt::g(n::G_PLACE_LOWER_NAMED), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x397;
        if rt::truthy(&self::_an_everyday_word(&[rt::method(&v_match, "group", &[V::Int(2)], &[])?])?) {
            continue 'l398;
        }
        v_word = self::_place_name(&[rt::add(&rt::add(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 1 /*   */))?, &rt::method(&v_match, "group", &[V::Int(2)], &[])?)?])?;
        if (rt::truthy(&v_word) && !{ let mut r399 = false;
        'g399: for x400 in rt::iter(&v_places)? {
        let v_p = x400;
        if rt::eq(&rt::lower(&v_word)?, &rt::lower(&v_p)?) { r399 = true; break 'g399; }
        }
r399 }) {
            let _ = rt::method(&v_places, "append", &[v_word.clone()], &[])?;
        }
    }
    'l402: for x401 in rt::iter(&rt::method(&rt::g(n::G_PLACE_LOWER), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x401;
        v_word = self::_finish(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        v_low = rt::lower(&v_word)?;
        if (!rt::truthy(&v_word) || rt::contains(&rt::g(n::G_NOT_PLACES), &v_low)? || rt::contains(&rt::g(n::G_PLACE_VERBS), &v_low)?) {
            continue 'l402;
        }
        if rt::contains(&rt::g(n::G_PLACE_MIDDLE), &v_low)? {
            continue 'l402;
        }
        if (rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::contains(&v_places, &v_word)?) {
            continue 'l402;
        }
        if { let mut r403 = false;
        'g403: for x404 in rt::iter(&v_places)? {
        let v_p = x404;
        if rt::truthy(&rt::method(&rt::lower(&v_p)?, "startswith", &[rt::add(&v_low, rt::k(K + 1 /*   */))?], &[])?) { r403 = true; break 'g403; }
        }
r403 } {
            continue 'l402;
        }
        if !{ let mut r405 = false;
        'g405: for x406 in rt::iter(&v_places)? {
        let v_p = x406;
        if rt::eq(&rt::lower(&v_word)?, &rt::lower(&v_p)?) { r405 = true; break 'g405; }
        }
r405 } {
            let _ = rt::method(&v_places, "append", &[rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?], &[])?;
        }
    }
    if (!rt::truthy(&v_places) && rt::truthy(&rt::method(&rt::g(n::G_SHORT_LIST), "match", &[rt::strip(&v_text)?], &[])?)) {
        'l408: for x407 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 168 /* [A-Z][a-z]+ */).clone(), v_text.clone()], &[])?)? {
            v_word = x407;
            if (!rt::contains(&rt::g(n::G_NOT_PLACES), &rt::lower(&v_word)?)? && !rt::contains(&v_places, &v_word)?) {
                let _ = rt::method(&v_places, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(V::tuple(vec![v_places.clone(), v_home.clone(), v_home_said.clone()]));
}
static SIG__places: rt::Sig = rt::Sig { name: "_places", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The part of a yes/no question that states something, or "" when it only asks.
///
/// A question about somebody states nothing about them, and the readers below file what they
/// find as a fact about that person: "is she vegan" after "my mum is called ann" filed a vegan
/// diet against the mum and the store then answered the question as if it were a fact ("Your mum
/// is vegan."). The ask is dropped and only the clauses that state something are read.
pub fn stated_not_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o409 = v_text.clone(); if rt::truthy(&o409) { o409 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_said) || !rt::truthy(&rt::method(&rt::g(n::G_QUESTION_OPEN), "match", &[v_said.clone()], &[])?)) {
        return Ok(v_said.clone());
    }
    v_kept = V::list({ let mut l410: Vec<V> = Vec::new();
    for x411 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_JOIN), "split", &[v_said.clone()], &[])?)? {
    let v_part = x411;
    l410.push(rt::method(&v_part, "strip", &[rt::k(K + 169 /*  ,.;:!? */).clone()], &[])?);
    }
l410 });
    v_kept = V::list({ let mut l412: Vec<V> = Vec::new();
    for x413 in rt::iter(&v_kept)? {
    let v_part = x413;
    if !(rt::truthy(&v_part) && !rt::truthy(&rt::method(&rt::g(n::G_QUESTION_OPEN), "match", &[v_part.clone()], &[])?)) { continue; }
    l412.push(v_part.clone());
    }
l412 });
    return Ok(rt::method(rt::k(K + 170 /* ,  */), "join", &[v_kept.clone()], &[])?);
}
static SIG_stated_not_asked: rt::Sig = rt::Sig { name: "stated_not_asked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the clause says the thing is about the person as well as somebody else.
pub fn _the_person_is_in_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_ME_WITH_SOMEONE), "search", &[v_clause.clone()], &[])?)));
}
static SIG__the_person_is_in_it: rt::Sig = rt::Sig { name: "_the_person_is_in_it", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// Who the clause that ends at pos is about: (kind, who).
///
/// kind is "user", "other", or "" when the line never says; who is the person named
/// ("son", "husband"), or "" for a bare pronoun. "I'm allergic to nuts" is the user's,
/// "my son is allergic to nuts" and "he's allergic to nuts" are not: a fact belongs to the
/// person it is about, and only the first can be recalled as something the user told us
/// about themselves.
pub fn subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_match = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_bare_who = V::Undef;
    let mut v_bare_name = V::Undef;
    v_start = V::Int(0);
    'l415: for x414 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_BREAK), "finditer", &[v_text.clone(), V::Int(0), v_pos.clone()], &[])?)? {
        v_match = x414;
        v_start = rt::method(&v_match, "end", &[], &[])?;
    }
    v_clause = rt::slice(&v_text, &v_start, &v_pos, &V::None)?;
    let p416_0 = rt::k(K + 2 /*  */).clone();
    let p416_1 = rt::k(K + 2 /*  */).clone();
    v_kind = p416_0;
    v_who = p416_1;
    'l418: for x417 in rt::iter(&rt::method(&rt::g(n::G_SUBJECT), "finditer", &[v_clause.clone()], &[])?)? {
        v_match = x417;
        if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 171 /* rel */).clone()], &[])?) {
            v_kind = rt::k(K + 84 /* other */).clone();
            v_who = rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::add(&rt::method(&v_match, "group", &[rt::k(K + 171 /* rel */).clone()], &[])?, &{ let o419 = rt::method(&v_match, "group", &[rt::k(K + 172 /* inlaw */).clone()], &[])?; if rt::truthy(&o419) { o419 } else { rt::k(K + 2 /*  */).clone() } })?)?], &[])?)?;
            v_who = rt::method(&rt::g(n::G_SPOKEN_RELATION), "get", &[v_who.clone(), v_who.clone()], &[])?;
        } else {
            if (rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 173 /* pron */).clone()], &[])?) || rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 174 /* her */).clone()], &[])?)) {
                let p420_0 = rt::k(K + 84 /* other */).clone();
                let p420_1 = rt::k(K + 2 /*  */).clone();
                v_kind = p420_0;
                v_who = p420_1;
            } else {
                let p421_0 = rt::k(K + 175 /* user */).clone();
                let p421_1 = rt::k(K + 2 /*  */).clone();
                v_kind = p421_0;
                v_who = p421_1;
            }
        }
    }
    if (rt::eq_str(&v_kind, "other") && rt::truthy(&v_who) && rt::truthy(&self::_the_person_is_in_it(&[v_clause.clone()])?)) {
        v_kind = rt::k(K + 175 /* user */).clone();
    }
    if (rt::eq_str(&v_kind, "other") && rt::truthy(&v_who)) {
        v_pair = self::a_chained_person(&[v_clause.clone()])?;
        if (rt::truthy(&v_pair) && rt::eq(&rt::index(&rt::method(&v_pair, "split", &[rt::k(K + 46 /* 's  */).clone()], &[])?, &V::Int(0))?, &v_who)) {
            v_who = v_pair.clone();
        }
    }
    if rt::eq_str(&v_kind, "") {
        let w422 = self::_the_person_without_a_relation(&[v_clause.clone()])?;
        let u422 = rt::unpack(&w422, 2)?;
        v_bare_who = u422[0].clone();
        v_bare_name = u422[1].clone();
        if (rt::truthy(&v_bare_who) || rt::truthy(&v_bare_name)) {
            let p423_0 = rt::k(K + 84 /* other */).clone();
            let p423_1 = v_bare_who.clone();
            v_kind = p423_0;
            v_who = p423_1;
            v_pair = self::a_chained_person(&[v_clause.clone()])?;
            if (rt::truthy(&v_pair) && rt::eq(&rt::index(&rt::method(&v_pair, "split", &[rt::k(K + 46 /* 's  */).clone()], &[])?, &V::Int(0))?, &v_who)) {
                v_who = v_pair.clone();
            }
        }
    }
    return Ok(V::tuple(vec![v_kind.clone(), v_who.clone()]));
}
static SIG_subject: rt::Sig = rt::Sig { name: "subject", params: &["text", "pos"], positional: 2, vararg: false, kwarg: false };

/// A word the way a person says it, so "i'm", "im" and "I’m" are one word.
pub fn _a_person_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::method(&rt::method(&rt::lower(&rt::method(&rt::strip(&rt::str(&{ let o424 = v_word.clone(); if rt::truthy(&o424) { o424 } else { rt::k(K + 2 /*  */).clone() } }))?, "strip", &[rt::k(K + 176 /* .,!?;:\"' */).clone()], &[])?)?, "replace", &[rt::k(K + 97 /* ’ */).clone(), rt::k(K + 98 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?);
}
static SIG__a_person_word: rt::Sig = rt::Sig { name: "_a_person_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// (who, name) for a person the clause names without a "my": ("mum", ""), ("", "Tom").
pub fn _the_person_without_a_relation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l425: Vec<V> = Vec::new();
    for x426 in rt::iter(&rt::split(&v_clause)?)? {
    let v_word = x426;
    l425.push(rt::method(&rt::method(&v_word, "strip", &[rt::k(K + 169 /*  ,.;:!? */).clone()], &[])?, "strip", &[rt::k(K + 98 /* ' */).clone()], &[])?);
    }
l425 });
    v_words = V::list({ let mut l427: Vec<V> = Vec::new();
    for x428 in rt::iter(&v_words)? {
    let v_word = x428;
    if !rt::truthy(&v_word) { continue; }
    l427.push(v_word.clone());
    }
l427 });
    'l429: loop {
        if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 177), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) { break 'l429; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    'l430: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_BETWEEN_PERSON_AND_FACT), &rt::lower(&rt::index(&v_words, &V::Int(-1))?)?)?) { break 'l430; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(3))?) {
        return Ok(rt::k(K + 178).clone());
    }
    if ({ let mut r431 = false;
    'g431: for x432 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?)? {
    let v_word = x432;
    if rt::contains(&rt::g(n::G_NOT_A_BARE_PERSON_AHEAD), &rt::lower(&v_word)?)? { r431 = true; break 'g431; }
    }
r431 } || rt::contains(&rt::g(n::G_NOT_A_BARE_PERSON_AHEAD), &rt::lower(&rt::index(&v_words, &V::Int(-1))?)?)?) {
        return Ok(rt::k(K + 178).clone());
    }
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    v_found = rt::method(&rt::g(n::G_BARE_RELATION), "search", &[v_said.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_who = rt::add(&rt::method(&v_found, "group", &[rt::k(K + 171 /* rel */).clone()], &[])?, &{ let o433 = rt::method(&v_found, "group", &[rt::k(K + 172 /* inlaw */).clone()], &[])?; if rt::truthy(&o433) { o433 } else { rt::k(K + 2 /*  */).clone() } })?;
        v_who = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_who)?)?], &[])?;
        if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
            v_who = rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?;
        }
        return Ok(V::tuple(vec![rt::method(&rt::g(n::G_SPOKEN_RELATION), "get", &[v_who.clone(), v_who.clone()], &[])?, rt::k(K + 2 /*  */).clone()]));
    }
    if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) {
        v_word = rt::index(&v_words, &V::Int(0))?;
        if (rt::contains(&rt::g(n::G_NOT_A_PERSON_WORD), &self::_a_person_word(&[v_word.clone()])?)? || rt::contains(&rt::g(n::G_DIET_GROUP), &self::_a_person_word(&[v_word.clone()])?)? || rt::contains(&rt::g(n::G_RELATIONS), &self::_a_person_word(&[v_word.clone()])?)? || rt::contains(&rt::g(n::G_A_PRONOUN_NOT_A_NAME), &self::_a_person_word(&[v_word.clone()])?)?) {
            return Ok(rt::k(K + 178).clone());
        }
        if (rt::truthy(&self::_may_be_a_name(&[v_word.clone()])?) && rt::truthy(&self::_name_after_a_title(&[v_word.clone()])?)) {
            return Ok(V::tuple(vec![rt::k(K + 2 /*  */).clone(), v_word.clone()]));
        }
    }
    return Ok(rt::k(K + 178).clone());
}
static SIG__the_person_without_a_relation: rt::Sig = rt::Sig { name: "_the_person_without_a_relation", params: &["clause"], positional: 1, vararg: false, kwarg: false };

pub fn _trim_filler(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_cut = V::Undef;
    v_words = rt::split(&v_text)?;
    'l434: loop {
        'l435: loop {
            if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_FILLER_TAIL), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?)?)?) { break 'l435; }
            let _ = rt::method(&v_words, "pop", &[], &[])?;
        }
        v_tail = rt::lower(&rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::Int(-3), &V::None, &V::None)?], &[])?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?)?;
        v_cut = 'n436: {         for x437 in rt::iter(&rt::g(n::G_FILLER_TAIL_PHRASES))? {
        let v_phrase = x437;
        if !rt::truthy(&rt::method(&v_tail, "endswith", &[v_phrase.clone()], &[])?) { continue; }
        break 'n436 v_phrase.clone();
        }
V::None };
        if !rt::truthy(&v_cut) {
            break 'l434;
        }
        v_words = rt::split(&rt::slice(&rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?, &V::None, &rt::neg(&V::int(rt::len(&v_cut)?))?, &V::None)?)?;
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__trim_filler: rt::Sig = rt::Sig { name: "_trim_filler", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The food off the front of a time: "chilli after 6" is chilli, "dairy before work" dairy.
pub fn _trim_time_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_last = V::Undef;
    v_words = rt::split(&v_item)?;
    'l438: loop {
        if !rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { break 'l438; }
        v_last = rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_NOT_A_FOOD_IN_IT), &v_last)? || rt::truthy(&rt::method(&v_last, "isdigit", &[], &[])?) || rt::contains(rt::k(K + 179), &v_last)?) {
            let _ = rt::method(&v_words, "pop", &[], &[])?;
        } else {
            break 'l438;
        }
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?);
}
static SIG__trim_time_tail: rt::Sig = rt::Sig { name: "_trim_time_tail", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing said is a word that names it plus a generic noun: "spicy food".
pub fn _a_modifier_before_a_generic_noun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    if !rt::contains(&rt::g(n::G_A_GENERIC_FOOD), &rt::lower(&rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?)?)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&rt::b(B::set, &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?, &rt::g(n::G_ALLERGY_STOP))?));
}
static SIG__a_modifier_before_a_generic_noun: rt::Sig = rt::Sig { name: "_a_modifier_before_a_generic_noun", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether every word of a piece is one the allergy reader knows is not an allergen.
pub fn _only_stop_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&v_item)?;
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r441 = true;
    'g441: for x442 in rt::iter(&v_words)? {
    let v_word = x442;
    if !(rt::contains(&rt::g(n::G_NOT_A_FOOD), &v_word)? || rt::contains(&rt::g(n::G_ALLERGY_STOP), &v_word)?) { r441 = false; break 'g441; }
    }
r441 })));
}
static SIG__only_stop_words: rt::Sig = rt::Sig { name: "_only_stop_words", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The things in "nuts and shellfish, not peanuts": ["nuts", "shellfish"].
///
/// A "not" in the phrase is a correction, not another allergen: "im allergic to soya not
/// peanuts" is soya, and the peanuts it names are the thing being taken back (see `denials`).
pub fn _allergy_items(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_chunk = a[0].clone();
    let mut v_items = V::Undef;
    let mut v_item = V::Undef;
    v_items = V::list(vec![]);
    v_chunk = rt::index(&rt::b(B::re_split, &[rt::k(K + 180 /* \\bnot\\b|\\b(?:but|so|because|which)\\b */).clone(), v_chunk.clone()], &[])?, &V::Int(0))?;
    'l444: for x443 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 181 /* ,| and  */).clone(), v_chunk.clone()], &[])?)? {
        v_item = x443;
        v_item = self::_trim_time_tail(&[self::_trim_filler(&[self::_finish(&[v_item.clone()])?])?])?;
        if rt::truthy(&rt::method(&rt::g(n::G_QUESTION_START), "match", &[rt::lower(&v_item)?], &[])?) {
            break 'l444;
        }
        if (!rt::truthy(&v_item) || rt::lt(&V::int(rt::len(&v_item)?), &V::Int(2))?) {
            continue 'l444;
        }
        if (rt::meets(&rt::b(B::set, &[rt::split(&v_item)?], &[])?, &rt::g(n::G_ALLERGY_STOP))? && !rt::truthy(&self::_a_modifier_before_a_generic_noun(&[rt::split(&v_item)?])?)) {
            continue 'l444;
        }
        if (rt::contains(rt::k(K + 182), &v_item)? || rt::contains(&v_items, &v_item)?) {
            continue 'l444;
        }
        if (rt::meets(&rt::b(B::set, &[rt::split(&v_item)?], &[])?, &rt::g(n::G_NOT_A_FOOD_IN_IT))? && !rt::meets(&rt::b(B::set, &[rt::split(&v_item)?], &[])?, &rt::g(n::G_ONE_MORE_FOODS))?) {
            continue 'l444;
        }
        if rt::truthy(&self::_only_stop_words(&[v_item.clone()])?) {
            continue 'l444;
        }
        let _ = rt::method(&v_items, "append", &[v_item.clone()], &[])?;
    }
    return Ok(v_items.clone());
}
static SIG__allergy_items: rt::Sig = rt::Sig { name: "_allergy_items", params: &["chunk"], positional: 1, vararg: false, kwarg: false };

/// The one more thing a line names and nothing else: "and milk too" -> ["milk"].
///
/// A follow-up that adds to a fact already on record names the thing and no fact of its own:
/// "im allergic to peanuts" then "and milk too", "plus cheese", "i think soya as well".
/// Read on its own such a line states nothing (no verb, no subject), which is why the store
/// threw it away and the bot could only echo "milk too" back. The lead-in is not part of the
/// thing, and neither is the "too"; what is left has to be a food, because nothing in the line
/// says what kind of fact is being added to. A line that names anything else ("and my sister
/// too", "and work is awful too", "and the weather") comes back empty and states nothing.
pub fn one_more(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_typed = V::Undef;
    let mut v__ = V::Undef;
    let mut v_before = V::Undef;
    let mut v_items = V::Undef;
    let mut v_part = V::Undef;
    let mut v_words = V::Undef;
    let mut v_head = V::Undef;
    let mut v_last = V::Undef;
    let mut v_item = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o445 = v_text.clone(); if rt::truthy(&o445) { o445 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::list(vec![]));
    }
    v_typed = v_said.clone();
    'l447: for x446 in rt::iter(&rt::b(B::range, &[V::Int(6)], &[])?)? {
        v__ = x446;
        v_before = v_said.clone();
        v_said = rt::method(&rt::method(&rt::g(n::G_ONE_MORE_HEAD), "sub", &[rt::k(K + 2 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 133 /*  , */).clone()], &[])?;
        v_said = rt::method(&rt::method(&rt::g(n::G_ONE_MORE_TAIL), "sub", &[rt::k(K + 2 /*  */).clone(), v_said.clone()], &[])?, "strip", &[rt::k(K + 132 /*  ,.!? */).clone()], &[])?;
        if rt::eq(&v_said, &v_before) {
            break 'l447;
        }
    }
    if (!rt::truthy(&v_said) || rt::eq(&v_said, &v_typed)) {
        return Ok(V::list(vec![]));
    }
    v_items = V::list(vec![]);
    'l449: for x448 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 183 /* ,| and | or  */).clone(), v_said.clone()], &[])?)? {
        v_part = x448;
        v_words = V::list({ let mut l450: Vec<V> = Vec::new();
        for x451 in rt::iter(&rt::split(&v_part)?)? {
        let v_word = x451;
        if !rt::truthy(&rt::method(&v_word, "strip", &[rt::k(K + 184 /* '’ */).clone()], &[])?) { continue; }
        l450.push(rt::method(&v_word, "strip", &[rt::k(K + 184 /* '’ */).clone()], &[])?);
        }
l450 });
        if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_NOT_AN_ADDITION), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) {
            continue 'l449;
        }
        'l452: loop {
            if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_ONE_MORE_DETERMINERS), &rt::index(&v_words, &V::Int(0))?)?) { break 'l452; }
            v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
        }
        if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))?) {
            continue 'l449;
        }
        if !rt::contains(&rt::g(n::G_ONE_MORE_FOODS), &rt::index(&v_words, &V::Int(-1))?)? {
            continue 'l449;
        }
        let p453_0 = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?;
        let p453_1 = rt::method(&rt::g(n::G_ALLERGEN_PLURALS), "get", &[rt::index(&v_words, &V::Int(-1))?, rt::index(&v_words, &V::Int(-1))?], &[])?;
        v_head = p453_0;
        v_last = p453_1;
        v_item = rt::strip(&rt::add(&rt::add(&v_head, rt::k(K + 1 /*   */))?, &v_last)?)?;
        if !rt::contains(&v_items, &v_item)? {
            let _ = rt::method(&v_items, "append", &[v_item.clone()], &[])?;
        }
    }
    return Ok(v_items.clone());
}
static SIG_one_more: rt::Sig = rt::Sig { name: "one_more", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "im too", "my son is too": the limit just said is theirs as well, and who "theirs" is.
///
/// A limit said of one person is often shared by the next line, and the line says nothing on its
/// own: "my son is allergic to nuts" then "im too" was answered "Glad to hear it." - a happy nod
/// at an allergy, with nothing filed - and the reverse "im allergic to nuts" then "my son is too"
/// was only echoed back. Both lines mean the same fact said of the other person, so they are
/// read here as who the limit belongs to: the person talking ("i"), the relation they named
/// ("son"), or the last person the chat named (@last).
///
/// What the line shares is the limit on record, which is the store's question, not this one: a
/// line read here that has no limit to share files nothing. Nothing else is a share, so "i love
/// pizza" then "me too" stays a taste and "my son is 6" then "im too" is not an age.
pub fn the_limit_they_share(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_who = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o454 = v_text.clone(); if rt::truthy(&o454) { o454 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 185 /*  !., */).clone()], &[])?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(6))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_I_SHARE_IT), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_I_SHARE_IT_SHORT), "match", &[v_said.clone()], &[])?)) {
        return Ok(rt::k(K + 118 /* i */).clone());
    }
    v_found = { let o455 = rt::method(&rt::g(n::G_SOMEONE_SHARES_IT), "match", &[v_said.clone()], &[])?; if rt::truthy(&o455) { o455 } else { rt::method(&rt::g(n::G_SOMEONE_SHARES_IT_VERB_FIRST), "match", &[v_said.clone()], &[])? } };
    if rt::truthy(&v_found) {
        v_who = rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?;
        return Ok(if rt::contains(rt::k(K + 186), &v_who)? { rt::k(K + 2 /*  */).clone() } else { v_who.clone() });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_SHARES_IT_PRONOUN), "match", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_LAST_PERSON));
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG_the_limit_they_share: rt::Sig = rt::Sig { name: "the_limit_they_share", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the words at `start` are said not to be true: "im not allergic to nuts".
pub fn denied_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_DENIAL_WORDS), "search", &[rt::slice(&rt::str(&{ let o456 = v_text.clone(); if rt::truthy(&o456) { o456 } else { rt::k(K + 2 /*  */).clone() } }), &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(40))?], &[])?, &v_start, &V::None)?], &[])?)));
}
static SIG_denied_before: rt::Sig = rt::Sig { name: "denied_before", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The words before the fact at `start`, from the nearest clause edge.
pub fn _clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_head = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_edge = V::Undef;
    v_head = rt::slice(&v_text, &V::None, &v_start, &V::None)?;
    v_cut = V::Int(0);
    'l458: for x457 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "finditer", &[v_head.clone()], &[])?)? {
        v_edge = x457;
        v_cut = rt::method(&v_edge, "end", &[], &[])?;
    }
    return Ok(rt::slice(&v_head, &v_cut, &V::None, &V::None)?);
}
static SIG__clause: rt::Sig = rt::Sig { name: "_clause", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The clause before the fact at `start`, with the clause it continues put back.
///
/// A list drops the subject: "my brother has a son and a daughter" is one clause with two
/// relations in it, and read on its own the second one looks like the person's own. So the
/// clause is read back to the nearest one that opens with a subject - "and i have a son" is
/// its own clause and stops the walk.
pub fn _the_clause_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_edges = a[2].clone();
    let mut v_parts = V::Undef;
    let mut v_last = V::Undef;
    let mut v_head = V::Undef;
    let mut v_edge = V::Undef;
    let mut v_said = V::Undef;
    let mut v_walked = V::Undef;
    let p459_0 = V::list(vec![]);
    let p459_1 = V::Int(0);
    v_parts = p459_0;
    v_last = p459_1;
    v_head = rt::slice(&v_text, &V::None, &v_start, &V::None)?;
    'l461: for x460 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "finditer", &[v_head.clone()], &[])?)? {
        v_edge = x460;
        let _ = rt::method(&v_parts, "append", &[rt::slice(&v_head, &v_last, &rt::method(&v_edge, "end", &[], &[])?, &V::None)?], &[])?;
        v_last = rt::method(&v_edge, "end", &[], &[])?;
    }
    let _ = rt::method(&v_parts, "append", &[rt::slice(&v_head, &v_last, &V::None, &V::None)?], &[])?;
    let p462_0 = rt::index(&v_parts, &V::Int(-1))?;
    let p462_1 = V::Int(0);
    v_said = p462_0;
    v_walked = p462_1;
    'l463: loop {
        if !(rt::lt(&rt::add(&v_walked, &V::Int(1))?, &V::int(rt::len(&v_parts)?))? && rt::lt(&v_walked, &v_edges)? && !rt::truthy(&self::_opens_a_subject(&[rt::index(&v_parts, &rt::sub(&V::Int(-1), &v_walked)?)?])?)) { break 'l463; }
        let z464 = V::Int(1);
        rt::iadd(&mut v_walked, &z464)?;
        v_said = rt::add(&rt::index(&v_parts, &rt::sub(&V::Int(-1), &v_walked)?)?, &v_said)?;
    }
    return Ok(v_said.clone());
}
static SIG__the_clause_before: rt::Sig = rt::Sig { name: "_the_clause_before", params: &["text", "start", "edges"], positional: 3, vararg: false, kwarg: false };

/// Whether this clause starts by naming who it is about.
pub fn _opens_a_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::split(&rt::method(&rt::str(&{ let o465 = v_clause.clone(); if rt::truthy(&o465) { o465 } else { rt::k(K + 2 /*  */).clone() } }), "replace", &[rt::k(K + 187 /* , */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_ANY_SUBJECT), &rt::b(B::re_sub, &[rt::k(K + 188 /* [^a-z'] */).clone(), rt::k(K + 2 /*  */).clone(), rt::lower(&rt::index(&v_words, &V::Int(0))?)?], &[])?)?));
}
static SIG__opens_a_subject: rt::Sig = rt::Sig { name: "_opens_a_subject", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The whole clause the words at `start` sit in, from one edge to the next.
pub fn _around(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_left = V::Undef;
    let mut v_edge = V::Undef;
    let mut v_right = V::Undef;
    v_left = V::Int(0);
    'l467: for x466 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "finditer", &[rt::slice(&v_text, &V::None, &v_start, &V::None)?], &[])?)? {
        v_edge = x466;
        v_left = rt::method(&v_edge, "end", &[], &[])?;
    }
    v_right = V::int(rt::len(&v_text)?);
    v_edge = rt::method(&rt::g(n::G_CLAUSE_EDGE), "search", &[v_text.clone(), v_start.clone()], &[])?;
    if rt::truthy(&v_edge) {
        v_right = rt::method(&v_edge, "start", &[], &[])?;
    }
    return Ok(rt::slice(&v_text, &v_left, &v_right, &V::None)?);
}
static SIG__around: rt::Sig = rt::Sig { name: "_around", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The animals the store holds whose name the line has said before `start`.
///
/// "rex died last month" names no animal kind at all - only the name the person gave it - so
/// the store's own pet list is the only thing that can hear it. A name counts only when the
/// line says it, and it is matched whole, so "rex" does not fire on "rexy".
pub fn _own_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_own = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_name = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_match = V::Undef;
    v_found = V::list(vec![]);
    v_lowered = rt::lower(&v_text)?;
    'l470: for x468 in rt::iter(&{ let o469 = v_own.clone(); if rt::truthy(&o469) { o469 } else { V::list(vec![]) } })? {
        v_pet = x468;
        v_name = rt::lower(&rt::strip(&rt::str(&{ let o471 = rt::get(&{ let o473 = v_pet.clone(); if rt::truthy(&o473) { o473 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* name */))?; if rt::truthy(&o471) { o471 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
        v_animal = rt::lower(&rt::strip(&rt::str(&{ let o474 = rt::get(&{ let o476 = v_pet.clone(); if rt::truthy(&o476) { o476 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* animal */))?; if rt::truthy(&o474) { o474 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_name) || !rt::truthy(&v_animal) || rt::lt(&V::int(rt::len(&v_name)?), &V::Int(3))?) {
            continue 'l470;
        }
        v_match = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 189 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 189 /* \\b */))?, rt::slice(&v_lowered, &V::None, &v_start, &V::None)?], &[])?;
        if rt::truthy(&v_match) {
            let _ = rt::method(&v_found, "append", &[v_animal.clone()], &[])?;
        }
    }
    return Ok(rt::b(B::list, &[rt::b(B::dict_fromkeys, &[v_found.clone()], &[])?], &[])?);
}
static SIG__own_named: rt::Sig = rt::Sig { name: "_own_named", params: &["text", "start", "own"], positional: 3, vararg: false, kwarg: false };

/// The store's pets the line says are gone by name, when it named no animal kind.
///
/// "we dont have rex any more" names no animal, only the name, so the store's own list is what
/// hears it. Only a name the line puts behind a possession denial counts, and what comes back is
/// that one record rather than its animal kind: "we gave fred away" from someone with Milly and
/// Fred takes Fred alone, where the kind took both cats off the store.
pub fn _own_in_denial(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_gone = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_name = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_match = V::Undef;
    v_gone = V::list(vec![]);
    'l479: for x477 in rt::iter(&{ let o478 = v_own.clone(); if rt::truthy(&o478) { o478 } else { V::list(vec![]) } })? {
        v_pet = x477;
        v_name = rt::strip(&rt::str(&{ let o480 = rt::get(&{ let o482 = v_pet.clone(); if rt::truthy(&o482) { o482 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* name */))?; if rt::truthy(&o480) { o480 } else { rt::k(K + 2 /*  */).clone() } }))?;
        v_animal = rt::lower(&rt::strip(&rt::str(&{ let o483 = rt::get(&{ let o485 = v_pet.clone(); if rt::truthy(&o485) { o485 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* animal */))?; if rt::truthy(&o483) { o483 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_name) || !rt::truthy(&v_animal) || rt::lt(&V::int(rt::len(&v_name)?), &V::Int(3))?) {
            continue 'l479;
        }
        'l488: for x486 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 189 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 189 /* \\b */))?, rt::str(&{ let o487 = v_text.clone(); if rt::truthy(&o487) { o487 } else { rt::k(K + 2 /*  */).clone() } }), V::Int(2)], &[])?)? {
            v_match = x486;
            if rt::truthy(&self::not_had(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
                if !rt::contains(&v_gone, &v_pet)? {
                    let _ = rt::method(&v_gone, "append", &[rt::b(B::dict, &[v_pet.clone()], &[])?], &[])?;
                }
                break 'l488;
            }
        }
    }
    return Ok(v_gone.clone());
}
static SIG__own_in_denial: rt::Sig = rt::Sig { name: "_own_in_denial", params: &["text", "own"], positional: 2, vararg: false, kwarg: false };

/// The one animal a line gives away without saying which, out of a set on the store.
///
/// "i have two cats" then "we gave one away" leaves one cat, and the store used to keep the
/// count at two and answer "You've got two cats." What comes back is the record to take one
/// from, and only when the line names no animal of its own: "we gave the cat away" is the
/// whole kind, and `denials` has it.
pub fn given_away_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kinds = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_animal = V::Undef;
    v_said = rt::str(&{ let o489 = v_text.clone(); if rt::truthy(&o489) { o489 } else { rt::k(K + 2 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_ONE_OF_THEM), "search", &[v_said.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_ONE_TAKEN), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::list(vec![]));
    }
    v_kinds = V::dict(rt::Dict::default());
    'l493: for x491 in rt::iter(&{ let o492 = v_own.clone(); if rt::truthy(&o492) { o492 } else { V::list(vec![]) } })? {
        v_pet = x491;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l493;
        }
        v_animal = rt::lower(&rt::strip(&rt::str(&{ let o494 = rt::get(&v_pet, rt::k(K + 15 /* animal */))?; if rt::truthy(&o494) { o494 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
        if (!rt::truthy(&v_animal) || rt::lt(&{ let o495 = rt::get(&v_pet, rt::k(K + 190 /* count */))?; if rt::truthy(&o495) { o495 } else { V::Int(1) } }, &V::Int(2))?) {
            continue 'l493;
        }
        let _ = rt::method(&v_kinds, "setdefault", &[v_animal.clone(), v_pet.clone()], &[])?;
    }
    if !rt::eq(&V::int(rt::len(&v_kinds)?), &V::Int(1)) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list(vec![rt::b(B::dict, &[rt::b(B::next, &[rt::b(B::iter, &[rt::method(&v_kinds, "values", &[], &[])?], &[])?], &[])?], &[])?]));
}
static SIG_given_away_one: rt::Sig = rt::Sig { name: "given_away_one", params: &["text", "own"], positional: 2, vararg: false, kwarg: false };

/// The animals a pronoun at `start` can be pointing at: the ones the line named first.
///
/// "my dog is called rex and my cat is milly, we dont have them any more" names two, so a
/// plural takes both and a singular takes the nearest: "we dont have him any more" is about
/// the cat when the cat was the last animal named. Nothing is guessed when the line never
/// named an animal at all.
pub fn _pointed_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_plural = a[2].clone();
    let mut v_named = V::Undef;
    v_named = V::list({ let mut l496: Vec<V> = Vec::new();
    for x497 in rt::iter(&rt::method(&rt::g(n::G_PETS), "finditer", &[rt::slice(&v_text, &V::None, &v_start, &V::None)?], &[])?)? {
    let v_match = x497;
    l496.push(rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?);
    }
l496 });
    v_named = rt::b(B::list, &[rt::b(B::dict_fromkeys, &[v_named.clone()], &[])?], &[])?;
    if !rt::truthy(&v_named) {
        return Ok(V::list(vec![]));
    }
    return Ok(if rt::truthy(&v_plural) { v_named.clone() } else { rt::slice(&v_named, &V::Int(-1), &V::None, &V::None)? });
}
static SIG__pointed_at: rt::Sig = rt::Sig { name: "_pointed_at", params: &["text", "start", "plural"], positional: 3, vararg: false, kwarg: false };

/// True when the line says the pet at `start` is not, or no longer, theirs.
///
/// Only possession counts. "i dont have a cat" takes the cat back; "i dont like my cat today"
/// and "i dont want a dog" are about how they feel about it, not about what lives in the house,
/// and nothing later puts a pet back, so the narrow reading is the safe one.
pub fn not_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_clause = V::Undef;
    v_clause = self::_clause(&[v_text.clone(), v_start.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_NOT_HAVE_LONGER), "search", &[v_clause.clone()], &[])?) || rt::truthy(&self::_have_none(&[rt::add(&rt::add(&v_clause, rt::k(K + 1 /*   */))?, &rt::slice(&v_text, &v_start, &V::None, &V::None)?)?])?) || rt::truthy(&rt::method(&rt::g(n::G_WITHOUT_ANIMAL), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_JUST), "search", &[v_clause.clone()], &[])?) || rt::truthy(&self::taken_back_before(&[v_text.clone(), v_start.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r498 = false;
    'g498: for x499 in rt::iter(&rt::method(&rt::g(n::G_GIVEN_AWAY), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x499;
    if { let c500_0 = rt::method(&v_match, "start", &[], &[])?; let c500_1 = v_start.clone(); rt::le(&c500_0, &c500_1)? && { let c500_2 = rt::method(&v_match, "end", &[], &[])?; rt::le(&c500_1, &c500_2)? } } { r498 = true; break 'g498; }
    }
r498 }));
}
static SIG_not_had: rt::Sig = rt::Sig { name: "not_had", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// Whether the clause says the animal is not theirs, read without a bare verb deciding it.
///
/// "i have got no dog" and "we have no pets now" name the animal as the thing that is gone, so
/// they are the take-back `NOT_HAVE` takes them for. "he has never liked it" names no animal
/// after the negation at all, and "he has no dog friends" names one that is not the dog: both
/// are things the person is saying about the animal, and neither makes it stop being theirs.
pub fn _have_none(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    'l502: for x501 in rt::iter(&rt::method(&rt::g(n::G_HAVE_NONE), "finditer", &[v_clause.clone()], &[])?)? {
        v_match = x501;
        if rt::truthy(&rt::method(&rt::g(n::G_A_COMPOUND_AFTER), "match", &[rt::slice(&v_clause, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l502;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__have_none: rt::Sig = rt::Sig { name: "_have_none", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the words in front of the animal take it back, read with the whole line.
///
/// "forget the dog" is a take-back - nothing says "have", so the animal is not one they have.
/// "never mind the dog" and "ignore the dog" are not: they ask the chat to move on and leave
/// the animal where it was, and a store that read them as a take-back deleted a dog the person
/// still had. A bare "no" counts only when the animal ends the line - "no dog" - because "no
/// dogs allowed in my flat" is a rule about the flat and "no dog food in the house" is about
/// the food.
pub fn taken_back_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::str(&{ let o503 = v_text.clone(); if rt::truthy(&o503) { o503 } else { rt::k(K + 2 /*  */).clone() } });
    v_clause = self::_clause(&[v_said.clone(), v_start.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TAKEN_BACK_BEFORE), "search", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_animal = rt::method(&rt::g(n::G_PETS), "match", &[v_said.clone(), v_start.clone()], &[])?;
    v_rest = if rt::truthy(&v_animal) { rt::slice(&v_said, &rt::method(&v_animal, "end", &[], &[])?, &V::None, &V::None)? } else { rt::slice(&v_said, &v_start, &V::None, &V::None)? };
    if rt::truthy(&rt::method(&rt::g(n::G_NO_THEN_A_THING), "match", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_BARE_NO), "match", &[v_clause.clone()], &[])?) && !rt::truthy(&rt::method(&v_rest, "strip", &[rt::k(K + 110 /*  .,!?;: */).clone()], &[])?))));
}
static SIG_taken_back_before: rt::Sig = rt::Sig { name: "taken_back_before", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The facts a line says the person does *not* have, in the shape extract() keeps them.
///
/// "im not coeliac" after "im coeliac", "i'm no longer vegetarian": the store can only stop
/// planning around a thing if it hears which thing is being taken back. A pet goes the same way,
/// but only on possession - see `not_had`. `own` is the pets the store already holds, so a
/// take-back can name the animal by the name the person gave it. A denial about somebody else
/// comes back under "theirs" (a list of {"who", "allergies"}), because it takes the item off
/// that person's list rather than the user's.
pub fn denials(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_denied = V::Undef;
    let mut v_match = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    let mut v_person = V::Undef;
    let mut v_items = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_item = V::Undef;
    let mut v_name = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_food = V::Undef;
    let mut v_animals = V::Undef;
    let mut v_others = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_pointed = V::Undef;
    v_said = rt::str(&{ let o504 = v_text.clone(); if rt::truthy(&o504) { o504 } else { rt::k(K + 2 /*  */).clone() } });
    v_denied = V::dict(rt::Dict::default());
    'l507: for x506 in rt::iter(&rt::method(&rt::g(n::G_ALLERGY), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x506;
        if !rt::truthy(&self::denied_before(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
            continue 'l507;
        }
        let w508 = self::subject(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?])?;
        let u508 = rt::unpack(&w508, 2)?;
        v_kind = u508[0].clone();
        v_who = u508[1].clone();
        if !rt::eq_str(&v_kind, "other") {
            continue 'l507;
        }
        v_person = self::_a_person(&[v_said.clone(), rt::method(&v_match, "end", &[], &[])?, v_who.clone()])?;
        v_items = V::list({ let mut l509: Vec<V> = Vec::new();
        for x510 in rt::iter(&self::_allergy_items(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?)? {
        let v_item = x510;
        l509.push(rt::method(&rt::g(n::G_ALLERGEN_PLURALS), "get", &[v_item.clone(), v_item.clone()], &[])?);
        }
l509 });
        if (!rt::truthy(&v_person) || !rt::truthy(&v_items)) {
            continue 'l507;
        }
        v_entry = 'n511: {         for x512 in rt::iter(&rt::method(&v_denied, "setdefault", &[rt::k(K + 191 /* theirs */).clone(), V::list(vec![])], &[])?)? {
        let v_seen = x512;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_person.clone()])?) { continue; }
        break 'n511 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_entry) {
            v_entry = rt::b(B::dict, &[v_person.clone()], &[("allergies", V::list(vec![]))])?;
            let _ = rt::method(&rt::index(&v_denied, rt::k(K + 191 /* theirs */))?, "append", &[v_entry.clone()], &[])?;
        }
        let _ = rt::method(&rt::index(&v_entry, rt::k(K + 192 /* allergies */))?, "extend", &[rt::generator({ let mut l513: Vec<V> = Vec::new();
        for x514 in rt::iter(&v_items)? {
        let v_item = x514;
        if !!rt::contains(&rt::index(&v_entry, rt::k(K + 192 /* allergies */))?, &v_item)? { continue; }
        l513.push(v_item.clone());
        }
l513 })], &[])?;
    }
    'l516: for x515 in rt::iter(&rt::method(&rt::g(n::G_CONTRAST), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x515;
        v_items = self::_allergy_items(&[rt::method(&v_match, "group", &[rt::k(K + 193 /* old */).clone()], &[])?])?;
        'l518: for x517 in rt::iter(&v_items)? {
            v_item = x517;
            v_name = rt::method(&rt::g(n::G_ALLERGEN_PLURALS), "get", &[v_item.clone(), v_item.clone()], &[])?;
            if !rt::contains(&rt::method(&v_denied, "setdefault", &[rt::k(K + 192 /* allergies */).clone(), V::list(vec![])], &[])?, &v_name)? {
                let _ = rt::method(&rt::index(&v_denied, rt::k(K + 192 /* allergies */))?, "append", &[v_name.clone()], &[])?;
            }
        }
    }
    'l520: for x519 in rt::iter(&rt::method(&rt::g(n::G_DENIAL_OF), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x519;
        if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 194 /* food */).clone()], &[])?) {
            v_items = self::_allergy_items(&[rt::b(B::re_sub, &[rt::k(K + 195 /* ^allergic to\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), rt::method(&v_match, "group", &[rt::k(K + 194 /* food */).clone()], &[])?], &[("flags", V::Int(2))])?])?;
            if rt::truthy(&v_items) {
                let _ = rt::method(&rt::method(&v_denied, "setdefault", &[rt::k(K + 192 /* allergies */).clone(), V::list(vec![])], &[])?, "extend", &[rt::generator({ let mut l521: Vec<V> = Vec::new();
                for x522 in rt::iter(&v_items)? {
                let v_item = x522;
                if !!rt::contains(&rt::method(&v_denied, "get", &[rt::k(K + 192 /* allergies */).clone(), V::list(vec![])], &[])?, &v_item)? { continue; }
                l521.push(v_item.clone());
                }
l521 })], &[])?;
            }
            continue 'l520;
        }
        if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 196 /* condition */).clone()], &[])?) {
            let w523 = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 196 /* condition */).clone()], &[])?)?;
            rt::set_index(&v_denied, rt::k(K + 196 /* condition */), w523)?;
            continue 'l520;
        }
        if rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 197 /* diet */).clone()], &[])?) {
            let w524 = rt::method(&rt::g(n::G_DIET_NAMES), "get", &[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 197 /* diet */).clone()], &[])?)?, rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 197 /* diet */).clone()], &[])?)?], &[])?;
            rt::set_index(&v_denied, rt::k(K + 197 /* diet */), w524)?;
        }
    }
    'l526: for x525 in rt::iter(&rt::method(&rt::g(n::G_DIET_OFF), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x525;
        v_plan = 'n527: {         for x528 in rt::iter(rt::k(K + 198))? {
        let v_name = x528;
        if !rt::truthy(&rt::method(&v_match, "group", &[v_name.clone()], &[])?) { continue; }
        break 'n527 rt::method(&v_match, "group", &[v_name.clone()], &[])?;
        }
rt::k(K + 2 /*  */).clone() };
        if !rt::truthy(&v_plan) {
            continue 'l526;
        }
        v_plan = rt::method(rt::k(K + 157 /* - */), "join", &[rt::split(&rt::method(&rt::lower(&v_plan)?, "replace", &[rt::k(K + 157 /* - */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?;
        let w529 = rt::method(&rt::g(n::G_DIET_NAMES), "get", &[v_plan.clone(), if rt::truthy(&rt::method(&v_plan, "startswith", &[rt::k(K + 197 /* diet */).clone()], &[])?) { rt::k(K + 199 /* on a diet */).clone() } else { v_plan.clone() }], &[])?;
        rt::set_index(&v_denied, rt::k(K + 197 /* diet */), w529)?;
    }
    'l531: for x530 in rt::iter(&rt::method(&rt::g(n::G_DIET_BACK), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x530;
        v_food = self::_the_food_named(&[{ let o533 = rt::method(&v_match, "group", &[rt::k(K + 201 /* back */).clone()], &[])?; if rt::truthy(&o533) { o533 } else { { let o532 = rt::method(&v_match, "group", &[rt::k(K + 200 /* eat */).clone()], &[])?; if rt::truthy(&o532) { o532 } else { rt::k(K + 2 /*  */).clone() } } } }])?;
        if rt::truthy(&v_food) {
            let w534 = v_food.clone();
            rt::set_index(&v_denied, rt::k(K + 197 /* diet */), w534)?;
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NO_PETS), "search", &[v_said.clone()], &[])?) {
        let w535 = V::list(vec![rt::g(n::G_EVERYTHING)]);
        rt::set_index(&v_denied, rt::k(K + 202 /* pets */), w535)?;
    }
    v_animals = V::list(vec![]);
    v_others = self::_someone_elses(&[v_said.clone()])?;
    'l537: for x536 in rt::iter(&rt::method(&rt::g(n::G_PETS), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x536;
        if !rt::truthy(&self::not_had(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
            continue 'l537;
        }
        if { let mut r538 = false;
        'g538: for x539 in rt::iter(&v_others)? {
        let u540 = rt::unpack(&x539, 2)?;
        let v_start = u540[0].clone();
        let v_stop = u540[1].clone();
        if { let c541_0 = v_start.clone(); let c541_1 = rt::method(&v_match, "start", &[], &[])?; rt::le(&c541_0, &c541_1)? && { let c541_2 = v_stop.clone(); rt::lt(&c541_1, &c541_2)? } } { r538 = true; break 'g538; }
        }
r538 } {
            continue 'l537;
        }
        v_animal = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        if !rt::contains(&v_animals, &v_animal)? {
            let _ = rt::method(&v_animals, "append", &[v_animal.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_animals) {
        'l543: for x542 in rt::iter(&rt::method(&rt::g(n::G_PET_PRONOUN), "finditer", &[v_said.clone()], &[])?)? {
            v_match = x542;
            if !rt::truthy(&self::not_had(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
                continue 'l543;
            }
            v_pointed = self::_the_one_they_have(&[v_said.clone(), v_match.clone(), v_own.clone()])?;
            if (!rt::truthy(&v_pointed) && !rt::truthy(&self::_names_a_relative(&[v_said.clone()])?)) {
                v_pointed = self::_only_pet(&[v_own.clone()])?;
            }
            'l545: for x544 in rt::iter(&v_pointed)? {
                v_animal = x544;
                if !rt::contains(&v_animals, &v_animal)? {
                    let _ = rt::method(&v_animals, "append", &[v_animal.clone()], &[])?;
                }
            }
            break 'l543;
        }
    }
    if !rt::truthy(&v_animals) {
        v_animals = self::_own_in_denial(&[v_said.clone(), v_own.clone()])?;
    }
    if (rt::truthy(&v_animals) && !rt::eq(&rt::get(&v_denied, rt::k(K + 202 /* pets */))?, &V::list(vec![rt::g(n::G_EVERYTHING)]))) {
        let w546 = self::_merge_pets(&[rt::method(&v_denied, "get", &[rt::k(K + 202 /* pets */).clone(), V::list(vec![])], &[])?, self::_one_of_several(&[v_animals.clone(), v_said.clone(), v_own.clone()])?])?;
        rt::set_index(&v_denied, rt::k(K + 202 /* pets */), w546)?;
    }
    return Ok(v_denied.clone());
}
static SIG_denials: rt::Sig = rt::Sig { name: "denials", params: &["text", "own"], positional: 2, vararg: false, kwarg: false };

/// A line that puts back what somebody else does not eat or does not like, if it says so.
///
/// "my son doesnt eat fish" then "actually he eats fish", "my wife hates mushrooms" then
/// "actually she loves mushrooms": the second line is the person correcting the first, and the
/// store went on answering "what does my son eat" with "Your son doesn't eat fish." What it
/// reads is what the line says the person does now - [{"who": "son", "pronoun": "", "kind":
/// "diet", "food": "fish"}] - and whether anything is on that person's record for the line to
/// lift is the store's question, because "he eats fish" on its own is a sentence about the
/// world that nobody asked to keep. "them"/"it"/"that" is kept as the pointing word it is: the
/// store knows the one thing on that person's record it points at.
pub fn their_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_marked = V::Undef;
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_food = V::Undef;
    let mut v_subj = V::Undef;
    let mut v_named = V::Undef;
    v_said = rt::str(&{ let o547 = v_text.clone(); if rt::truthy(&o547) { o547 } else { rt::k(K + 2 /*  */).clone() } });
    v_marked = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_CORRECTION), "search", &[v_said.clone()], &[])?));
    v_found = V::list(vec![]);
    'l549: for x548 in rt::iter(&rt::method(&rt::g(n::G_THEIR_BACK), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x548;
        if (!rt::truthy(&v_marked) && !rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 203 /* emph */).clone()], &[])?)) {
            continue 'l549;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_NEGATOR_IN_BETWEEN), "search", &[{ let o550 = rt::method(&v_match, "group", &[rt::k(K + 204 /* gap */).clone()], &[])?; if rt::truthy(&o550) { o550 } else { rt::k(K + 2 /*  */).clone() } }], &[])?) {
            continue 'l549;
        }
        v_verb = rt::lower(&{ let o552 = rt::method(&v_match, "group", &[rt::k(K + 203 /* emph */).clone()], &[])?; if rt::truthy(&o552) { o552 } else { { let o551 = rt::method(&v_match, "group", &[rt::k(K + 205 /* verb */).clone()], &[])?; if rt::truthy(&o551) { o551 } else { rt::k(K + 2 /*  */).clone() } } } })?;
        if !rt::truthy(&v_verb) {
            continue 'l549;
        }
        v_kind = if (rt::truthy(&rt::method(&v_verb, "startswith", &[rt::k(K + 200 /* eat */).clone()], &[])?) || rt::contains(rt::k(K + 206), &v_verb)?) { rt::k(K + 197 /* diet */).clone() } else { rt::k(K + 207 /* taste */).clone() };
        v_food = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&{ let o553 = rt::method(&v_match, "group", &[rt::k(K + 194 /* food */).clone()], &[])?; if rt::truthy(&o553) { o553 } else { rt::k(K + 2 /*  */).clone() } })?)?], &[])?;
        if !rt::truthy(&v_food) {
            continue 'l549;
        }
        v_subj = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&{ let o554 = rt::method(&v_match, "group", &[rt::k(K + 208 /* subj */).clone()], &[])?; if rt::truthy(&o554) { o554 } else { rt::k(K + 2 /*  */).clone() } })?)?], &[])?;
        v_named = rt::method(&v_subj, "startswith", &[rt::k(K + 209).clone()], &[])?;
        let _ = rt::method(&v_found, "append", &[{ let mut d555 = rt::Dict::default();
rt::dict_put(&mut d555, rt::k(K + 51 /* who */).clone(), if rt::truthy(&v_named) { rt::index(&rt::split(&v_subj)?, &V::Int(-1))? } else { rt::k(K + 2 /*  */).clone() })?;
rt::dict_put(&mut d555, rt::k(K + 72 /* pronoun */).clone(), if rt::truthy(&v_named) { rt::k(K + 2 /*  */).clone() } else { v_subj.clone() })?;
rt::dict_put(&mut d555, rt::k(K + 210 /* kind */).clone(), v_kind.clone())?;
rt::dict_put(&mut d555, rt::k(K + 194 /* food */).clone(), v_food.clone())?;
V::dict(d555) }], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG_their_back: rt::Sig = rt::Sig { name: "their_back", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A kind word takes one animal when the store holds several: "we gave the cat away".
///
/// Only the whole set is taken by a plural or by "both": "we gave the cats away", "both cats
/// went to my mum". Saying "my cat" with two cats on the store that shows one cat, so one goes.
///
/// The several can be one record with a count on it ("i have two cats" is one record, count 2)
/// as well as two named records, so the count is what decides, not how many records there are:
/// otherwise "we gave the cat away" left nobody with a cat and the store answered "Right - no
/// cat, then." to somebody who still had one.
pub fn _one_of_several(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_animals = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_own = a[2].clone();
    let mut v_one_of = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_out = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_same = V::Undef;
    let mut v_held = V::Undef;
    let mut v_plural = V::Undef;
    v_one_of = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ONE_OF_THEM), "search", &[v_said.clone()], &[])?));
    v_whole = V::Bool(((rt::truthy(&rt::method(&rt::g(n::G_ALL_OF_THEM), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 211 /* \\b(?:them|those|these)\\b */).clone(), v_said.clone(), V::Int(2)], &[])?)) && !rt::truthy(&v_one_of)));
    v_out = V::list(vec![]);
    'l557: for x556 in rt::iter(&v_animals)? {
        v_animal = x556;
        if !rt::isa(&v_animal, &[B::str]) {
            let _ = rt::method(&v_out, "append", &[v_animal.clone()], &[])?;
            continue 'l557;
        }
        v_same = V::list({ let mut l558: Vec<V> = Vec::new();
        for x559 in rt::iter(&{ let o560 = v_own.clone(); if rt::truthy(&o560) { o560 } else { V::list(vec![]) } })? {
        let v_pet = x559;
        if !(rt::isa(&v_pet, &[B::dict]) && rt::eq(&rt::lower(&rt::strip(&rt::str(&{ let o561 = rt::get(&v_pet, rt::k(K + 15 /* animal */))?; if rt::truthy(&o561) { o561 } else { rt::k(K + 2 /*  */).clone() } }))?)?, &v_animal)) { continue; }
        l558.push(v_pet.clone());
        }
l558 });
        v_held = rt::b(B::sum, &[rt::generator({ let mut l562: Vec<V> = Vec::new();
        for x563 in rt::iter(&v_same)? {
        let v_pet = x563;
        l562.push(rt::b(B::int, &[{ let o564 = rt::get(&v_pet, rt::k(K + 190 /* count */))?; if rt::truthy(&o564) { o564 } else { V::Int(1) } }], &[])?);
        }
l562 })], &[])?;
        v_plural = { let o565 = v_whole.clone(); if rt::truthy(&o565) { o565 } else { V::Bool((rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 189 /* \\b */), &rt::b(B::re_escape, &[v_animal.clone()], &[])?)?, rt::k(K + 212 /* s\\b */))?, v_said.clone(), V::Int(2)], &[])?) && !rt::truthy(&v_one_of))) } };
        if (rt::gt(&v_held, &V::Int(1))? && !rt::truthy(&v_plural)) {
            let _ = rt::method(&v_out, "append", &[rt::b(B::dict, &[rt::index(&v_same, &V::Int(-1))?], &[])?], &[])?;
        } else {
            let _ = rt::method(&v_out, "append", &[v_animal.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__one_of_several: rt::Sig = rt::Sig { name: "_one_of_several", params: &["animals", "said", "own"], positional: 3, vararg: false, kwarg: false };

/// The take-backs of one line, without saying the same one twice.
///
/// A species word ("cat") takes every cat they have; a record takes that one animal; so the two
/// kinds do not dedupe against each other and are kept apart.
pub fn _merge_pets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_had = a[0].clone();
    let mut v_more = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_words = V::Undef;
    let mut v_records = V::Undef;
    let mut v_item = V::Undef;
    v_out = rt::b(B::list, &[{ let o566 = v_had.clone(); if rt::truthy(&o566) { o566 } else { V::list(vec![]) } }], &[])?;
    v_words = V::set({ let mut t567 = rt::Set::default();
    for x568 in rt::iter(&v_out)? {
    let v_item = x568;
    if !!rt::isa(&v_item, &[B::dict]) { continue; }
    let y567 = rt::lower(&rt::strip(&rt::str(&v_item))?)?;
    rt::set_put(&mut t567, y567)?;
    }
t567 });
    v_records = V::list({ let mut l569: Vec<V> = Vec::new();
    for x570 in rt::iter(&v_out)? {
    let v_item = x570;
    if !rt::isa(&v_item, &[B::dict]) { continue; }
    l569.push(v_item.clone());
    }
l569 });
    'l573: for x571 in rt::iter(&{ let o572 = v_more.clone(); if rt::truthy(&o572) { o572 } else { V::list(vec![]) } })? {
        v_item = x571;
        if rt::isa(&v_item, &[B::dict]) {
            if !rt::contains(&v_records, &v_item)? {
                let _ = rt::method(&v_records, "append", &[v_item.clone()], &[])?;
            }
        } else {
            if !rt::contains(&v_words, &rt::lower(&rt::strip(&rt::str(&v_item))?)?)? {
                let _ = rt::method(&v_words, "add", &[rt::lower(&rt::strip(&rt::str(&v_item))?)?], &[])?;
                let _ = rt::method(&v_out, "append", &[v_item.clone()], &[])?;
            }
        }
    }
    return Ok({ let o574 = { let o577 = V::list({ let mut l578: Vec<V> = Vec::new();
    for x579 in rt::iter(&v_out)? {
    let v_item = x579;
    if !!rt::isa(&v_item, &[B::dict]) { continue; }
    l578.push(v_item.clone());
    }
l578 }); if !rt::truthy(&o577) { o577 } else { rt::add(&V::list({ let mut l575: Vec<V> = Vec::new();
    for x576 in rt::iter(&v_out)? {
    let v_item = x576;
    if !!rt::isa(&v_item, &[B::dict]) { continue; }
    l575.push(v_item.clone());
    }
l575 }), &v_records)? } }; if rt::truthy(&o574) { o574 } else { v_records.clone() } });
}
static SIG__merge_pets: rt::Sig = rt::Sig { name: "_merge_pets", params: &["had", "more"], positional: 2, vararg: false, kwarg: false };

/// The animal a bare "him"/"her" points at: one the line already named, or one the store holds.
///
/// "rex died last month, we dont have him any more" is about Rex, and the store's own list is
/// what hears a name. A plural takes them all. With nothing to point at this returns nothing;
/// `_only_pet` is the fallback and the caller decides whether it is safe.
pub fn _the_one_they_have(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_own = a[2].clone();
    return Ok({ let o581 = self::_pointed_at(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?, V::Bool(rt::contains(&rt::g(n::G_PLURAL_PRONOUN), &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 173 /* pron */).clone()], &[])?)?)?)])?; if rt::truthy(&o581) { o581 } else { { let o580 = self::_own_named(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?, v_own.clone()])?; if rt::truthy(&o580) { o580 } else { V::list(vec![]) } } } });
}
static SIG__the_one_they_have: rt::Sig = rt::Sig { name: "_the_one_they_have", params: &["said", "match", "own"], positional: 3, vararg: false, kwarg: false };

/// The one animal the store holds, when it holds exactly one.
pub fn _only_pet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_own = a[0].clone();
    let mut v_held = V::Undef;
    v_held = V::list({ let mut l582: Vec<V> = Vec::new();
    for x583 in rt::iter(&{ let o584 = v_own.clone(); if rt::truthy(&o584) { o584 } else { V::list(vec![]) } })? {
    let v_pet = x583;
    l582.push(rt::lower(&rt::strip(&rt::str(&{ let o585 = rt::get(&{ let o587 = v_pet.clone(); if rt::truthy(&o587) { o587 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* animal */))?; if rt::truthy(&o585) { o585 } else { rt::k(K + 2 /*  */).clone() } }))?)?);
    }
l582 });
    v_held = V::list({ let mut l588: Vec<V> = Vec::new();
    for x589 in rt::iter(&rt::b(B::dict_fromkeys, &[v_held.clone()], &[])?)? {
    let v_animal = x589;
    if !rt::truthy(&v_animal) { continue; }
    l588.push(v_animal.clone());
    }
l588 });
    return Ok(if rt::eq(&V::int(rt::len(&v_held)?), &V::Int(1)) { v_held.clone() } else { V::list(vec![]) });
}
static SIG__only_pet: rt::Sig = rt::Sig { name: "_only_pet", params: &["own"], positional: 1, vararg: false, kwarg: false };

pub fn _names_a_relative(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    return Ok(V::Bool({ let mut r590 = false;
    'g590: for x591 in rt::iter(&rt::g(n::G_RELATIONS))? {
    let v_word = x591;
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 189 /* \\b */), &v_word)?, rt::k(K + 189 /* \\b */))?, v_said.clone(), V::Int(2)], &[])?) { r590 = true; break 'g590; }
    }
r590 }));
}
static SIG__names_a_relative: rt::Sig = rt::Sig { name: "_names_a_relative", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether a bare "he"/"she" is the animal they keep rather than a person.
///
/// "the vet put him to sleep" is about a pet; "my dad was ill and he died" is not, and taking a
/// living pet off the store because a person died is the worst thing this reader could do. So an
/// "it" is taken, and a "he"/"she" when the words around it are about putting an animal to sleep
/// with no relative anywhere in the line. A plain "he died" is the animal only when the turn
/// before it named an animal and no person: "i have a dog" then "he died" is the dog, where "my
/// grandad was ill" then "he died" is the grandad, and a bare "he died" with no turn behind it
/// says too little to take a living animal off the store.
pub fn _may_be_an_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_match = a[1].clone();
    let mut v_own = a[2].clone();
    let mut v_said_before = a[3].clone();
    let mut v_before = V::Undef;
    if rt::contains(rt::k(K + 213), &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 173 /* pron */).clone()], &[])?)?)? {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&self::_names_a_relative(&[v_said.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_PEOPLE_WORD), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ANIMAL_DEATH), "search", &[self::_around(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?])?], &[])?) {
        return Ok(V::Bool(true));
    }
    v_before = rt::str(&{ let o592 = v_said_before.clone(); if rt::truthy(&o592) { o592 } else { rt::k(K + 2 /*  */).clone() } });
    if (!rt::truthy(&v_before) || rt::truthy(&rt::method(&rt::g(n::G_PEOPLE_WORD), "search", &[v_before.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_PETS), "search", &[v_before.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::_only_pet(&[v_own.clone()])?)));
}
static SIG__may_be_an_animal: rt::Sig = rt::Sig { name: "_may_be_an_animal", params: &["said", "match", "own", "said_before"], positional: 4, vararg: false, kwarg: false };

/// The animals a line says have died, in the shape extract() keeps pets.
///
/// "my cat died last month" is not a take-back to say out loud - the loss is answered by the
/// feelings side of the bot, and "Right - no cat, then." is the wrong reply to a bereavement.
/// The store still has to hear it, or it hands the animal back later: "what pets do i have"
/// after "my cat died" must not answer "You've got a cat called Milly."
pub fn losses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_own = a[1].clone();
    let mut v_said_before = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_animals = V::Undef;
    let mut v_others = V::Undef;
    let mut v_match = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_name = V::Undef;
    v_said = rt::str(&{ let o593 = v_text.clone(); if rt::truthy(&o593) { o593 } else { rt::k(K + 2 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_DIED), "search", &[v_said.clone()], &[])?) {
        return Ok(V::list(vec![]));
    }
    v_animals = V::list(vec![]);
    v_others = self::_someone_elses(&[v_said.clone()])?;
    'l595: for x594 in rt::iter(&rt::method(&rt::g(n::G_PETS), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x594;
        if !rt::truthy(&rt::method(&rt::g(n::G_DIED), "search", &[self::_around(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?])?], &[])?) {
            continue 'l595;
        }
        if { let mut r596 = false;
        'g596: for x597 in rt::iter(&v_others)? {
        let u598 = rt::unpack(&x597, 2)?;
        let v_start = u598[0].clone();
        let v_stop = u598[1].clone();
        if { let c599_0 = v_start.clone(); let c599_1 = rt::method(&v_match, "start", &[], &[])?; rt::le(&c599_0, &c599_1)? && { let c599_2 = v_stop.clone(); rt::lt(&c599_1, &c599_2)? } } { r596 = true; break 'g596; }
        }
r596 } {
            continue 'l595;
        }
        if rt::truthy(&self::_not_their_animal(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?])?) {
            continue 'l595;
        }
        v_animal = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
        if !rt::contains(&v_animals, &v_animal)? {
            let _ = rt::method(&v_animals, "append", &[v_animal.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_animals) {
        'l601: for x600 in rt::iter(&rt::method(&rt::g(n::G_PET_PRONOUN), "finditer", &[v_said.clone()], &[])?)? {
            v_match = x600;
            if !rt::truthy(&rt::method(&rt::g(n::G_DIED), "search", &[self::_around(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?])?], &[])?) {
                continue 'l601;
            }
            v_pointed = self::_the_one_they_have(&[v_said.clone(), v_match.clone(), v_own.clone()])?;
            if (!rt::truthy(&v_pointed) && rt::truthy(&self::_may_be_an_animal(&[v_said.clone(), v_match.clone(), v_own.clone(), v_said_before.clone()])?)) {
                v_pointed = self::_only_pet(&[v_own.clone()])?;
            }
            'l603: for x602 in rt::iter(&v_pointed)? {
                v_animal = x602;
                if !rt::contains(&v_animals, &v_animal)? {
                    let _ = rt::method(&v_animals, "append", &[v_animal.clone()], &[])?;
                }
            }
            break 'l601;
        }
    }
    if (!rt::truthy(&v_animals) && rt::truthy(&v_own)) {
        'l605: for x604 in rt::iter(&v_own)? {
            v_pet = x604;
            v_name = rt::lower(&rt::strip(&rt::str(&{ let o606 = rt::get(&{ let o608 = v_pet.clone(); if rt::truthy(&o608) { o608 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 16 /* name */))?; if rt::truthy(&o606) { o606 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
            v_animal = rt::lower(&rt::strip(&rt::str(&{ let o609 = rt::get(&{ let o611 = v_pet.clone(); if rt::truthy(&o611) { o611 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 15 /* animal */))?; if rt::truthy(&o609) { o609 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
            if !rt::truthy(&v_animal) {
                continue 'l605;
            }
            'l613: for x612 in rt::iter(&rt::method(&rt::g(n::G_DIED), "finditer", &[v_said.clone()], &[])?)? {
                v_match = x612;
                if rt::truthy(&rt::method(&rt::g(n::G_HEDGE), "search", &[self::_clause(&[v_said.clone(), rt::method(&v_match, "start", &[], &[])?])?], &[])?) {
                    continue 'l613;
                }
                if (rt::truthy(&v_name) && rt::ge(&V::int(rt::len(&v_name)?), &V::Int(3))? && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 189 /* \\b */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 189 /* \\b */))?, rt::lower(&v_said)?], &[])?)) {
                    if !rt::contains(&v_animals, &v_animal)? {
                        let _ = rt::method(&v_animals, "append", &[v_animal.clone()], &[])?;
                    }
                }
            }
        }
    }
    return Ok(v_animals.clone());
}
static SIG_losses: rt::Sig = rt::Sig { name: "losses", params: &["text", "own", "said_before"], positional: 3, vararg: false, kwarg: false };

/// (the user's allergies, the others': [{"who", "allergies"}]).
pub fn _allergies(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_mine = V::Undef;
    let mut v_others = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_items = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    let mut v_person = V::Undef;
    let mut v_entry = V::Undef;
    let p614_0 = V::list(vec![]);
    let p614_1 = V::list(vec![]);
    v_mine = p614_0;
    v_others = p614_1;
    'l616: for x615 in rt::iter(&V::tuple(vec![rt::g(n::G_ALLERGY), rt::g(n::G_CANNOT_EAT), rt::g(n::G_X_ALLERGY)]))? {
        v_pattern = x615;
        'l618: for x617 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x617;
            if (!rt::is(&v_pattern, &rt::g(n::G_CANNOT_EAT)) && rt::truthy(&self::denied_before(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?)) {
                continue 'l618;
            }
            if (rt::is(&v_pattern, &rt::g(n::G_X_ALLERGY)) && rt::contains(&rt::g(n::G_NOT_AN_ALLERGEN), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)?) {
                continue 'l618;
            }
            v_items = self::_allergy_items(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
            if !rt::truthy(&v_items) {
                continue 'l618;
            }
            if rt::is(&v_pattern, &rt::g(n::G_X_ALLERGY)) {
                v_items = V::list({ let mut l619: Vec<V> = Vec::new();
                for x620 in rt::iter(&v_items)? {
                let v_item = x620;
                l619.push(rt::method(&rt::g(n::G_ALLERGEN_PLURALS), "get", &[v_item.clone(), v_item.clone()], &[])?);
                }
l619 });
            }
            let w621 = self::subject(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?;
            let u621 = rt::unpack(&w621, 2)?;
            v_kind = u621[0].clone();
            v_who = u621[1].clone();
            if !rt::eq_str(&v_kind, "other") {
                let _ = rt::method(&v_mine, "extend", &[rt::generator({ let mut l622: Vec<V> = Vec::new();
                for x623 in rt::iter(&v_items)? {
                let v_item = x623;
                if !!rt::contains(&v_mine, &v_item)? { continue; }
                l622.push(v_item.clone());
                }
l622 })], &[])?;
                continue 'l618;
            }
            v_person = self::_a_person(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?, v_who.clone()])?;
            if !rt::truthy(&v_person) {
                continue 'l618;
            }
            v_entry = 'n624: {             for x625 in rt::iter(&v_others)? {
            let v_seen = x625;
            if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_person.clone()])?) { continue; }
            break 'n624 v_seen.clone();
            }
V::None };
            if rt::is_none(&v_entry) {
                v_entry = rt::b(B::dict, &[v_person.clone()], &[("allergies", V::list(vec![]))])?;
                let _ = rt::method(&v_others, "append", &[v_entry.clone()], &[])?;
            }
            let _ = rt::method(&rt::index(&v_entry, rt::k(K + 192 /* allergies */))?, "extend", &[rt::generator({ let mut l626: Vec<V> = Vec::new();
            for x627 in rt::iter(&v_items)? {
            let v_item = x627;
            if !!rt::contains(&rt::index(&v_entry, rt::k(K + 192 /* allergies */))?, &v_item)? { continue; }
            l626.push(v_item.clone());
            }
l626 })], &[])?;
        }
    }
    return Ok(V::tuple(vec![v_mine.clone(), v_others.clone()]));
}
static SIG__allergies: rt::Sig = rt::Sig { name: "_allergies", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words after `end` are an age in months and then the end of the fact.
pub fn _month_age_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_match = V::Undef;
    v_match = rt::method(&rt::g(n::G_AGE_MONTHS_TAIL), "match", &[rt::slice(&v_text, &v_end, &V::None, &V::None)?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_AGE_TAIL), "match", &[rt::slice(&v_text, &rt::add(&v_end, &rt::method(&v_match, "end", &[], &[])?)?, &V::None, &V::None)?], &[])?)));
}
static SIG__month_age_after: rt::Sig = rt::Sig { name: "_month_age_after", params: &["text", "end"], positional: 2, vararg: false, kwarg: false };

/// Whether the word after a name is a verb, so the word before it is the person's name.
pub fn _the_word_then_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_following = a[1].clone();
    let p628_0 = rt::lower(&{ let o629 = v_name.clone(); if rt::truthy(&o629) { o629 } else { rt::k(K + 2 /*  */).clone() } })?;
    let p628_1 = rt::lower(&{ let o630 = v_following.clone(); if rt::truthy(&o630) { o630 } else { rt::k(K + 2 /*  */).clone() } })?;
    v_name = p628_0;
    v_following = p628_1;
    if (!rt::truthy(&v_name) || !rt::truthy(&v_following) || rt::contains(&rt::g(n::G_VERB_FORMS), &v_name)?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_VERB_FORMS), &v_following)? {
        return Ok(V::Bool(true));
    }
    return Ok({ let o631 = V::Bool(rt::gt(&V::int(rt::len(&v_following)?), &V::Int(3))?); if !rt::truthy(&o631) { o631 } else { rt::method(&v_following, "endswith", &[rt::k(K + 85 /* ed */).clone()], &[])? } });
}
static SIG__the_word_then_a_verb: rt::Sig = rt::Sig { name: "_the_word_then_a_verb", params: &["name", "following"], positional: 2, vararg: false, kwarg: false };

/// Whether a word standing where a name stands can be one.
pub fn _may_be_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&v_word)?;
    return Ok({ let o633 = self::_looks_like_a_name(&[v_word.clone()])?; if !rt::truthy(&o633) { o633 } else { { let o632 = V::Bool(!rt::contains(&rt::g(n::G_NOT_A_NAME_MIDLINE), &v_low)?); if !rt::truthy(&o632) { o632 } else { V::Bool(!rt::contains(&rt::g(n::G_NOT_A_NAME_THERE), &v_low)?) } } } });
}
static SIG__may_be_a_name: rt::Sig = rt::Sig { name: "_may_be_a_name", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a word is a title with a name after it: "mr patel", "dr. kaur", "mrs smith".
pub fn a_titled_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_fullmatch, &[rt::add(&rt::add(rt::k(K + 214 /* (?: */), &rt::g(n::G_TITLE))?, rt::k(K + 215 /* )\\s+[A-Za-z][A-Za-z'\\-]{1,19} */))?, rt::strip(&rt::str(&{ let o634 = v_word.clone(); if rt::truthy(&o634) { o634 } else { rt::k(K + 2 /*  */).clone() } }))?, V::Int(2)], &[])?)));
}
static SIG_a_titled_name: rt::Sig = rt::Sig { name: "a_titled_name", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a word after a relation can be their name: not a relation, not a grammar word.
pub fn _looks_like_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&v_word)?;
    if rt::truthy(&self::a_titled_name(&[v_word.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_TITLE_WORDS), &rt::method(&v_low, "strip", &[rt::k(K + 22 /* . */).clone()], &[])?)? {
        return Ok(V::Bool(false));
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_NAME_WORD), "match", &[v_word.clone()], &[])?) || rt::contains(&rt::g(n::G_NOT_A_NAME), &v_low)? || rt::contains(&rt::g(n::G_RELATIONS), &v_low)?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::is_a_contraction(&[v_low.clone()])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) || rt::contains(&rt::g(n::G_NAMES_THAT_END_LIKE_A_VERB), &v_low)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&v_low, "endswith", &[rt::g(n::G_NOT_NAME_ENDING)], &[])?)));
}
static SIG__looks_like_a_name: rt::Sig = rt::Sig { name: "_looks_like_a_name", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a name that starts with a title is a name at all.
///
/// A title is part of the name ("Mr Smith"), and the word after it is what makes it a name: "my
/// sister is called mrs tired" names nobody, because the word after the title is one of the
/// things people say about a person. A title on its own names nobody either, which is how the
/// store came to answer "Your sister is called Mr".
pub fn _name_after_a_title(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_title = V::Undef;
    let mut v_rest = V::Undef;
    v_words = rt::split(&rt::str(&{ let o635 = v_name.clone(); if rt::truthy(&o635) { o635 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_title = rt::lower(&rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 22 /* . */).clone()], &[])?)?;
    if !rt::contains(&rt::g(n::G_TITLE_WORDS), &v_title)? {
        return Ok(V::Bool(true));
    }
    if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?], &[])?)?;
    if rt::contains(&rt::g(n::G_NAME_AFTER_TITLE), &v_rest)? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_NOT_A_NAME), &v_rest)? || rt::contains(&rt::g(n::G_NOT_NAMES), &v_rest)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_rest)? || rt::contains(&rt::g(n::G__A_WORD_FOR_A_PERSON), &v_rest)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_not_a_name(&[v_rest.clone(), V::Bool(false)])?)));
}
static SIG__name_after_a_title: rt::Sig = rt::Sig { name: "_name_after_a_title", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// {"tom's": "Tom", "sarahs": "Sarah"} for the possessive runs in a line.
///
/// The key is what the readers below capture (the name with the possessive still on it), so a
/// pass that takes "Tom's" reads the same person as the naming lines do.
pub fn _the_name_without_a_possessive(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_stems = V::Undef;
    let mut v_match = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_stem = V::Undef;
    v_stems = V::dict(rt::Dict::default());
    'l638: for x637 in rt::iter(&rt::method(&rt::g(n::G_OTHER_NAME_POSSESSIVE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x637;
        v_raw = rt::slice(&v_text, &rt::method(&v_match, "start", &[rt::k(K + 16 /* name */).clone()], &[])?, &rt::method(&v_match, "end", &[], &[])?, &V::None)?;
        v_raw = rt::lower(&rt::method(&rt::str(&v_raw), "replace", &[rt::k(K + 97 /* ’ */).clone(), rt::k(K + 98 /* ' */).clone()], &[])?)?;
        v_stem = rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
        if (rt::truthy(&v_raw) && rt::truthy(&v_stem)) {
            let w639 = v_stem.clone();
            rt::set_index(&v_stems, &v_raw, w639)?;
        }
    }
    return Ok(v_stems.clone());
}
static SIG__the_name_without_a_possessive: rt::Sig = rt::Sig { name: "_the_name_without_a_possessive", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// [{"who": "sister", "name": "meg"}] for a name the line gives to someone in the family.
pub fn _a_relations_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_without_possessive = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_match = V::Undef;
    let mut v_who = V::Undef;
    let mut v_name = V::Undef;
    v_found = V::list(vec![]);
    v_text = self::stated_not_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(v_found.clone());
    }
    v_without_possessive = self::_the_name_without_a_possessive(&[v_text.clone()])?;
    'l641: for x640 in rt::iter(&V::tuple(vec![rt::g(n::G_OTHER_CALLED), rt::g(n::G_OTHER_NAME_IS), rt::g(n::G_OTHER_NAMED_BARE)]))? {
        v_pattern = x640;
        'l643: for x642 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x642;
            v_who = self::a_person_word(&[rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?])?;
            if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
                v_who = rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?;
            }
            v_name = rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
            if (!rt::truthy(&self::_looks_like_a_name(&[v_name.clone()])?) || !rt::truthy(&self::_name_after_a_title(&[v_name.clone()])?)) {
                continue 'l643;
            }
            if rt::contains(&V::list({ let mut l644: Vec<V> = Vec::new();
            for x645 in rt::iter(&v_found)? {
            let v_entry = x645;
            l644.push(rt::index(&v_entry, rt::k(K + 51 /* who */))?);
            }
l644 }), &v_who)? {
                continue 'l643;
            }
            let _ = rt::method(&v_found, "append", &[{ let mut d646 = rt::Dict::default();
rt::dict_put(&mut d646, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d646, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
V::dict(d646) }], &[])?;
        }
    }
    'l648: for x647 in rt::iter(&rt::method(&rt::g(n::G_OTHER_NAMED_BEFORE_VERB), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x647;
        v_who = self::a_person_word(&[rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?])?;
        if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
            v_who = rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?;
        }
        v_name = rt::method(&v_without_possessive, "get", &[rt::lower(&rt::str(&rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?))?, rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?], &[])?;
        if !rt::truthy(&self::_the_word_then_a_verb(&[v_name.clone(), rt::method(&v_match, "group", &[rt::k(K + 205 /* verb */).clone()], &[])?])?) {
            continue 'l648;
        }
        if !rt::truthy(&self::_may_be_a_name(&[v_name.clone()])?) {
            continue 'l648;
        }
        if rt::contains(&V::list({ let mut l649: Vec<V> = Vec::new();
        for x650 in rt::iter(&v_found)? {
        let v_entry = x650;
        l649.push(rt::index(&v_entry, rt::k(K + 51 /* who */))?);
        }
l649 }), &v_who)? {
            continue 'l648;
        }
        let _ = rt::method(&v_found, "append", &[{ let mut d651 = rt::Dict::default();
rt::dict_put(&mut d651, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d651, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
V::dict(d651) }], &[])?;
    }
    'l653: for x652 in rt::iter(&rt::method(&rt::g(n::G_OTHER_NAMED_CAPITAL), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x652;
        v_who = self::a_person_word(&[rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?])?;
        if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
            v_who = rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?;
        }
        v_name = rt::method(&v_without_possessive, "get", &[rt::lower(&rt::str(&rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?))?, rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?], &[])?;
        if !rt::truthy(&self::_may_be_a_name(&[v_name.clone()])?) {
            continue 'l653;
        }
        if rt::contains(&V::list({ let mut l654: Vec<V> = Vec::new();
        for x655 in rt::iter(&v_found)? {
        let v_entry = x655;
        l654.push(rt::index(&v_entry, rt::k(K + 51 /* who */))?);
        }
l654 }), &v_who)? {
            continue 'l653;
        }
        let _ = rt::method(&v_found, "append", &[{ let mut d656 = rt::Dict::default();
rt::dict_put(&mut d656, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d656, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
V::dict(d656) }], &[])?;
    }
    'l658: for x657 in rt::iter(&rt::method(&rt::g(n::G_OTHER_NAMED_MIDLINE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x657;
        v_who = self::a_person_word(&[rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?])?;
        if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
            v_who = rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?;
        }
        v_name = rt::method(&v_without_possessive, "get", &[rt::lower(&rt::str(&rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?))?, rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?], &[])?;
        if !rt::truthy(&self::_may_be_a_name(&[v_name.clone()])?) {
            continue 'l658;
        }
        if rt::contains(&V::list({ let mut l659: Vec<V> = Vec::new();
        for x660 in rt::iter(&v_found)? {
        let v_entry = x660;
        l659.push(rt::index(&v_entry, rt::k(K + 51 /* who */))?);
        }
l659 }), &v_who)? {
            continue 'l658;
        }
        let _ = rt::method(&v_found, "append", &[{ let mut d661 = rt::Dict::default();
rt::dict_put(&mut d661, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d661, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
V::dict(d661) }], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__a_relations_name: rt::Sig = rt::Sig { name: "_a_relations_name", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with every figure it spells as a word written as a digit instead.
pub fn figures_as_digits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_text = rt::method(&rt::g(n::G_FIGURE_PAIR), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    Ok(rt::str(&rt::add(&V::Int(20), &rt::b(B::int, &[rt::index(&rt::g(n::G_FIGURE_WORDS), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)?], &[])?)?))
}) }, v_text.clone()], &[])?;
    return Ok(rt::method(&rt::g(n::G_FIGURE_WORD), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    Ok(rt::index(&rt::g(n::G_FIGURE_WORDS), &rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)?)
}) }, v_text.clone()], &[])?);
}
static SIG_figures_as_digits: rt::Sig = rt::Sig { name: "figures_as_digits", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The ages the line gives the children, oldest reading only, or [].
pub fn kid_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_grouped = V::Undef;
    let mut v_held = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_each = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::list(vec![]));
    }
    v_match = { let o662 = rt::method(&rt::g(n::G_KID_AGES), "search", &[self::figures_as_digits(&[v_text.clone()])?], &[])?; if rt::truthy(&o662) { o662 } else { rt::method(&rt::g(n::G_KID_AGES_AFTER_A_COMMA), "search", &[self::figures_as_digits(&[v_text.clone()])?], &[])? } };
    if rt::truthy(&v_match) {
        v_ages = V::list({ let mut l663: Vec<V> = Vec::new();
        for x664 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 216 /* \\d{1,2} */).clone(), rt::method(&v_match, "group", &[rt::k(K + 217 /* ages */).clone()], &[])?], &[])?)? {
        let v_number = x664;
        l663.push(rt::b(B::int, &[v_number.clone()], &[])?);
        }
l663 });
        return Ok(V::list({ let mut l665: Vec<V> = Vec::new();
        for x666 in rt::iter(&v_ages)? {
        let v_age = x666;
        if !{ let c667_0 = V::Int(0); let c667_1 = v_age.clone(); rt::le(&c667_0, &c667_1)? && { let c667_2 = V::Int(110); rt::le(&c667_1, &c667_2)? } } { continue; }
        l665.push(v_age.clone());
        }
l665 }));
    }
    v_counted = self::_children_by_year_old(&[self::figures_as_digits(&[v_text.clone()])?])?;
    if rt::truthy(&v_counted) {
        return Ok(self::_ages_held(&[v_counted.clone()])?);
    }
    v_grouped = V::list({ let mut l668: Vec<V> = Vec::new();
    for x669 in rt::iter(&self::_other_ages(&[v_text.clone()])?)? {
    let v_entry = x669;
    if !rt::contains(&rt::g(n::G_KID_GROUP), &rt::lower(&{ let o670 = rt::get(&v_entry, rt::k(K + 51 /* who */))?; if rt::truthy(&o670) { o670 } else { rt::k(K + 2 /*  */).clone() } })?)? { continue; }
    l668.push(v_entry.clone());
    }
l668 });
    if (rt::truthy(&v_grouped) && !{ let mut r671 = false;
    'g671: for x672 in rt::iter(&v_grouped)? {
    let v_entry = x672;
    if rt::truthy(&rt::get(&v_entry, rt::k(K + 16 /* name */))?) { r671 = true; break 'g671; }
    }
r671 }) {
        v_held = V::list(vec![]);
        'l674: for x673 in rt::iter(&v_grouped)? {
            v_entry = x673;
            let _ = rt::method(&v_held, "extend", &[rt::generator({ let mut l675: Vec<V> = Vec::new();
            for x676 in rt::iter(&self::_ages_held(&[v_entry.clone()])?)? {
            let v_age = x676;
            if !!rt::contains(&v_held, &v_age)? { continue; }
            l675.push(v_age.clone());
            }
l675 })], &[])?;
        }
        if rt::truthy(&v_held) {
            return Ok(v_held.clone());
        }
    }
    v_each = V::list({ let mut l677: Vec<V> = Vec::new();
    for x678 in rt::iter(&self::_other_ages(&[v_text.clone()])?)? {
    let v_entry = x678;
    if !rt::contains(&rt::g(n::G_KID_ONE_BY_ONE), &rt::lower(&{ let o679 = rt::get(&v_entry, rt::k(K + 51 /* who */))?; if rt::truthy(&o679) { o679 } else { rt::k(K + 2 /*  */).clone() } })?)? { continue; }
    l677.push(v_entry.clone());
    }
l677 });
    if (rt::ge(&V::int(rt::len(&v_each)?), &V::Int(2))? && !{ let mut r680 = false;
    'g680: for x681 in rt::iter(&v_each)? {
    let v_entry = x681;
    if rt::truthy(&rt::get(&v_entry, rt::k(K + 16 /* name */))?) { r680 = true; break 'g680; }
    }
r680 }) {
        v_held = V::list(vec![]);
        'l683: for x682 in rt::iter(&v_each)? {
            v_entry = x682;
            let _ = rt::method(&v_held, "extend", &[rt::generator({ let mut l684: Vec<V> = Vec::new();
            for x685 in rt::iter(&self::_ages_held(&[v_entry.clone()])?)? {
            let v_age = x685;
            if !!rt::contains(&v_held, &v_age)? { continue; }
            l684.push(v_age.clone());
            }
l684 })], &[])?;
        }
        if rt::truthy(&v_held) {
            return Ok(v_held.clone());
        }
    }
    return Ok(V::list(vec![]));
}
static SIG_kid_ages: rt::Sig = rt::Sig { name: "kid_ages", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line hands the ages out one by one ("ones 7 and ones 4", "the older one is 7").
pub fn the_ones_are_given_one_at_a_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ONES_BY_ONE), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?)?], &[])?], &[])?)));
}
static SIG_the_ones_are_given_one_at_a_time: rt::Sig = rt::Sig { name: "the_ones_are_given_one_at_a_time", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The ages a line gives a group the store counts, or [] when it gives anything else.
pub fn ages_said_one_by_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_count = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_word = V::Undef;
    let mut v_age = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_count, &[B::int]) || rt::lt(&v_count, &V::Int(2))?) {
        return Ok(V::list(vec![]));
    }
    v_flat = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&v_flat) || rt::gt(&V::int(rt::len(&rt::split(&v_flat)?)?), &V::Int(12))?) {
        return Ok(V::list(vec![]));
    }
    v_flat = self::figures_as_digits(&[rt::method(&rt::g(n::G_ONES_BY_ONE), "sub", &[rt::k(K + 218 /*  &  */).clone(), v_flat.clone()], &[])?])?;
    v_ages = V::list(vec![]);
    'l687: for x686 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 41 /* [^a-z0-9]+ */).clone(), v_flat.clone()], &[])?)? {
        v_word = x686;
        if !rt::truthy(&v_word) {
            continue 'l687;
        }
        if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
            v_age = rt::b(B::int, &[v_word.clone()], &[])?;
            if !{ let c688_0 = V::Int(0); let c688_1 = v_age.clone(); rt::lt(&c688_0, &c688_1)? && { let c688_2 = V::Int(120); rt::le(&c688_1, &c688_2)? } } {
                return Ok(V::list(vec![]));
            }
            let _ = rt::method(&v_ages, "append", &[v_age.clone()], &[])?;
        } else {
            if !rt::contains(&rt::g(n::G_AGES_ONLY_WORD), &v_word)? {
                return Ok(V::list(vec![]));
            }
        }
    }
    return Ok(if rt::eq(&V::int(rt::len(&v_ages)?), &v_count) { v_ages.clone() } else { V::list(vec![]) });
}
static SIG_ages_said_one_by_one: rt::Sig = rt::Sig { name: "ages_said_one_by_one", params: &["text", "count"], positional: 2, vararg: false, kwarg: false };

/// "i have two kids" -> 2, "i dont have any kids" -> 0: the number a line states, or None.
pub fn kid_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_none = V::Undef;
    let mut v_match = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_grouped = V::Undef;
    let mut v_held = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_each = V::Undef;
    let mut v_said = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || rt::truthy(&rt::method(&rt::g(n::G_KID_ASKING), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_none = rt::method(&rt::g(n::G_KID_NONE), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_none) && !rt::truthy(&rt::method(&rt::g(n::G_KID_NONE_NOT_AFTER_ALL), "search", &[rt::slice(&v_text, &rt::method(&v_none, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
        return Ok(V::Int(0));
    }
    v_match = { let o689 = rt::method(&rt::g(n::G_KID_COUNT), "search", &[v_text.clone()], &[])?; if rt::truthy(&o689) { o689 } else { rt::method(&rt::g(n::G_KID_COUNT_AND), "search", &[v_text.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        v_ages = self::kid_ages(&[v_text.clone()])?;
        if rt::truthy(&v_ages) {
            return Ok(V::int(rt::len(&v_ages)?));
        }
        v_counted = self::_children_by_year_old(&[self::figures_as_digits(&[v_text.clone()])?])?;
        if rt::truthy(&v_counted) {
            return Ok(V::int(rt::len(&self::_ages_held(&[v_counted.clone()])?)?));
        }
        v_grouped = V::list({ let mut l690: Vec<V> = Vec::new();
        for x691 in rt::iter(&self::_other_ages(&[v_text.clone()])?)? {
        let v_entry = x691;
        if !rt::contains(&rt::g(n::G_KID_GROUP), &rt::lower(&{ let o692 = rt::get(&v_entry, rt::k(K + 51 /* who */))?; if rt::truthy(&o692) { o692 } else { rt::k(K + 2 /*  */).clone() } })?)? { continue; }
        l690.push(v_entry.clone());
        }
l690 });
        if (rt::truthy(&v_grouped) && !{ let mut r693 = false;
        'g693: for x694 in rt::iter(&v_grouped)? {
        let v_entry = x694;
        if rt::truthy(&rt::get(&v_entry, rt::k(K + 16 /* name */))?) { r693 = true; break 'g693; }
        }
r693 }) {
            v_held = V::list(vec![]);
            'l696: for x695 in rt::iter(&v_grouped)? {
                v_entry = x695;
                let _ = rt::method(&v_held, "extend", &[rt::generator({ let mut l697: Vec<V> = Vec::new();
                for x698 in rt::iter(&self::_ages_held(&[v_entry.clone()])?)? {
                let v_age = x698;
                if !!rt::contains(&v_held, &v_age)? { continue; }
                l697.push(v_age.clone());
                }
l697 })], &[])?;
            }
            if rt::truthy(&v_held) {
                return Ok(V::int(rt::len(&v_held)?));
            }
        }
        v_each = V::list({ let mut l699: Vec<V> = Vec::new();
        for x700 in rt::iter(&self::_other_ages(&[v_text.clone()])?)? {
        let v_entry = x700;
        if !(rt::contains(&rt::g(n::G_KID_ONE_BY_ONE), &rt::lower(&{ let o701 = rt::get(&v_entry, rt::k(K + 51 /* who */))?; if rt::truthy(&o701) { o701 } else { rt::k(K + 2 /*  */).clone() } })?)? && (rt::truthy(&rt::get(&v_entry, rt::k(K + 52 /* age */))?) || rt::truthy(&self::_ages_held(&[v_entry.clone()])?))) { continue; }
        l699.push(v_entry.clone());
        }
l699 });
        if (rt::ge(&V::int(rt::len(&v_each)?), &V::Int(2))? && !{ let mut r702 = false;
        'g702: for x703 in rt::iter(&v_each)? {
        let v_entry = x703;
        if rt::truthy(&rt::get(&v_entry, rt::k(K + 16 /* name */))?) { r702 = true; break 'g702; }
        }
r702 }) {
            return Ok(V::int(rt::len(&v_each)?));
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_KID_ELSEWHERE), "search", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::None);
    }
    v_said = rt::lower(&{ let o705 = rt::method(&v_match, "group", &[rt::k(K + 220 /* n */).clone()], &[])?; if rt::truthy(&o705) { o705 } else { { let o704 = rt::method(&v_match, "group", &[rt::k(K + 219 /* m */).clone()], &[])?; if rt::truthy(&o704) { o704 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if rt::truthy(&rt::method(&v_said, "startswith", &[rt::k(K + 221 /* a couple */).clone()], &[])?) {
        return Ok(V::Int(2));
    }
    if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_said.clone()], &[])?);
    }
    return Ok(rt::get(&rt::g(n::G_KID_NUMBERS), &v_said)?);
}
static SIG_kid_count: rt::Sig = rt::Sig { name: "kid_count", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// "there are three of them" -> 3, while the group in hand is the children.
///
/// The count in front of the word ("my three kids") is `kid_count`'s to read. This is the same
/// fact said the other way round - the number, then "of them" - and it needs the store to say
/// which people it counts: the group the turn before was about, or the children the store holds.
/// "my cats are called milo, tom and otis" then "there are three of them" counts cats, and a
/// number about cats is not a number of children.
pub fn count_of_the_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || rt::truthy(&rt::method(&rt::g(n::G_KID_ASKING), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_COUNT_OF_THEM), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_said = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 220 /* n */).clone()], &[])?)?;
    v_number = if rt::truthy(&rt::method(&v_said, "isdigit", &[], &[])?) { rt::b(B::int, &[v_said.clone()], &[])? } else { rt::get(&rt::g(n::G_KID_NUMBERS), &v_said)? };
    if (!rt::truthy(&v_number) || !{ let c706_0 = V::Int(1); let c706_1 = v_number.clone(); rt::lt(&c706_0, &c706_1)? && { let c706_2 = V::Int(12); rt::le(&c706_1, &c706_2)? } }) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_COUNT_OF_THEM_ELSEWHERE), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_the_group_in_hand_is_the_children(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_number.clone());
}
static SIG_count_of_the_people: rt::Sig = rt::Sig { name: "count_of_the_people", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the children are what the chat was last on, so a bare count is theirs.
pub fn _the_group_in_hand_is_the_children(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_user_record = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    let mut v_last = V::Undef;
    let mut v_words = V::Undef;
    let mut v_others = V::Undef;
    v_user_record = rt::get(&{ let o708 = v_memory.clone(); if rt::truthy(&o708) { o708 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 175 /* user */))?;
    v_turns = rt::get(&{ let o710 = v_memory.clone(); if rt::truthy(&o710) { o710 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 222 /* turns */))?;
    v_said = rt::k(K + 2 /*  */).clone();
    if rt::isa(&v_turns, &[B::list]) {
        v_last = 'n711: {         for x712 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        let v_turn = x712;
        if !rt::isa(&v_turn, &[B::dict]) { continue; }
        break 'n711 v_turn.clone();
        }
V::None };
        v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o713 = rt::get(&{ let o715 = v_last.clone(); if rt::truthy(&o715) { o715 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 175 /* user */))?; if rt::truthy(&o713) { o713 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    }
    v_words = rt::b(B::set, &[rt::b(B::re_split, &[rt::k(K + 223 /* [^a-z']+ */).clone(), v_said.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_CHILDREN_WORDS)], &[])?)? {
        return Ok(V::Bool(true));
    }
    if (rt::isa(&v_user_record, &[B::dict]) && rt::truthy(&rt::get(&v_user_record, rt::k(K + 224 /* kids */))?)) {
        v_others = rt::bit_and(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::const_set(rt::k(K + 225), true))?;
        return Ok(V::Bool(!rt::truthy(&v_others)));
    }
    return Ok(V::Bool(false));
}
static SIG__the_group_in_hand_is_the_children: rt::Sig = rt::Sig { name: "_the_group_in_hand_is_the_children", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// [{"who", "name", "age"}] for the children given with a name and an age, or [].
pub fn _kids_named_with_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_who_word = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_pairs = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_name = V::Undef;
    let mut v_age = V::Undef;
    let mut v_low = V::Undef;
    v_found = V::list(vec![]);
    v_who_word = rt::method(rt::k(K + 226 /* | */), "join", &[rt::g(n::G_RELATIONS)], &[])?;
    'l717: for x716 in rt::iter(&rt::method(&rt::g(n::G_KID_NAME_AGES), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x716;
        v_rest = rt::method(&v_match, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_KID_AGES_NOT), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[rt::k(K + 60 /* rest */).clone()], &[])?, &V::None)?], &[])?) {
            continue 'l717;
        }
        v_pairs = rt::b(B::list, &[rt::method(&rt::g(n::G_KID_NAME_AGE), "finditer", &[v_rest.clone()], &[])?], &[])?;
        if !rt::truthy(&v_pairs) {
            continue 'l717;
        }
        if (!rt::eq(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 227 /* \\d{1,3} */).clone(), v_rest.clone()], &[])?)?), &V::int(rt::len(&v_pairs)?)) || rt::truthy(&rt::method(&rt::g(n::G_FIGURE_AFTER), "search", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
            continue 'l717;
        }
        'l719: for x718 in rt::iter(&v_pairs)? {
            v_pair = x718;
            let p720_0 = rt::method(&v_pair, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
            let p720_1 = rt::b(B::int, &[rt::method(&v_pair, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
            v_name = p720_0;
            v_age = p720_1;
            v_low = rt::lower(&v_name)?;
            if (rt::contains(&rt::g(n::G_NOT_A_NAME), &v_low)? || rt::contains(&rt::g(n::G_KIDS), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_HEDGE), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_MIDDLE), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_THING), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_STATE), &v_low)? || rt::contains(&rt::g(n::G_MONTHS), &v_low)? || rt::contains(&rt::g(n::G_DAYS), &v_low)? || !{ let c721_0 = V::Int(0); let c721_1 = v_age.clone(); rt::le(&c721_0, &c721_1)? && { let c721_2 = V::Int(120); rt::le(&c721_1, &c721_2)? } }) {
                continue 'l719;
            }
            if (rt::le(&v_age, &V::Int(2))? && !rt::truthy(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "isalpha", &[], &[])?)) {
                continue 'l719;
            }
            let _ = rt::method(&v_found, "append", &[{ let mut d722 = rt::Dict::default();
rt::dict_put(&mut d722, rt::k(K + 51 /* who */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?)?;
rt::dict_put(&mut d722, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
rt::dict_put(&mut d722, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
V::dict(d722) }], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__kids_named_with_ages: rt::Sig = rt::Sig { name: "_kids_named_with_ages", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether two readings of the people in a line are about the same person.
///
/// Two children named in one breath ("my kids are ada 7 and sam 4") share the word in front of
/// them, so the word alone is not enough to tell them apart: the name is what says which child
/// the age belongs to, and two named children are never folded into one.
pub fn _the_same_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    if !rt::eq(&{ let o724 = rt::get(&v_one, rt::k(K + 51 /* who */))?; if rt::truthy(&o724) { o724 } else { rt::k(K + 2 /*  */).clone() } }, &{ let o723 = rt::get(&v_other, rt::k(K + 51 /* who */))?; if rt::truthy(&o723) { o723 } else { rt::k(K + 2 /*  */).clone() } }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&rt::lower(&rt::str(&{ let o726 = rt::get(&v_one, rt::k(K + 16 /* name */))?; if rt::truthy(&o726) { o726 } else { rt::k(K + 2 /*  */).clone() } }))?, &rt::lower(&rt::str(&{ let o725 = rt::get(&v_other, rt::k(K + 16 /* name */))?; if rt::truthy(&o725) { o725 } else { rt::k(K + 2 /*  */).clone() } }))?)));
}
static SIG__the_same_person: rt::Sig = rt::Sig { name: "_the_same_person", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// {"pregnant": True, "weeks": 12} for the person themselves, or {}.
///
/// A length said with the state is part of the same fact, exactly as it is for "my wife is 8
/// weeks pregnant": the weeks date nothing, they are only true of now, so a past tense keeps
/// nothing at all.
pub fn _own_states(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_weeks = V::Undef;
    'l728: for x727 in rt::iter(&rt::method(&rt::g(n::G_OWN_STATE), "finditer", &[self::figures_as_digits(&[v_text.clone()])?], &[])?)? {
        v_match = x727;
        v_said = rt::lower(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?;
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 228 /* \\b(?:was|were|thought|maybe|might|may|hope|hoping|could)\\b */).clone(), v_said.clone()], &[])?) {
            continue 'l728;
        }
        v_found = { let mut d729 = rt::Dict::default();
rt::dict_put(&mut d729, rt::k(K + 229 /* pregnant */).clone(), V::Bool(true))?;
V::dict(d729) };
        v_weeks = rt::method(&v_match, "group", &[rt::k(K + 230 /* weeks */).clone()], &[])?;
        if (!rt::is_none(&v_weeks) && { let c730_0 = V::Int(1); let c730_1 = rt::b(B::int, &[v_weeks.clone()], &[])?; rt::le(&c730_0, &c730_1)? && { let c730_2 = rt::g(n::G_OWN_PREGNANCY_WEEKS_MAX); rt::le(&c730_1, &c730_2)? } }) {
            let w731 = rt::b(B::int, &[v_weeks.clone()], &[])?;
            rt::set_index(&v_found, rt::k(K + 230 /* weeks */), w731)?;
        }
        return Ok(v_found.clone());
    }
    return Ok(V::dict(rt::Dict::default()));
}
static SIG__own_states: rt::Sig = rt::Sig { name: "_own_states", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// [{"who", "pregnant"|"breastfeeding": True}] and [{"who", "drinks": False}] for these people.
///
/// A question is not a fact: "is my wife pregnant?" asks, and only a line that says it stores it.
/// Nor is a thing that was: "my wife was pregnant" is not a state she is in now, so a past tense
/// keeps nothing (said back in the present it told a woman whose child had arrived that a drink
/// was off the table because she was pregnant).
pub fn _other_states(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_who = V::Undef;
    let mut v_state = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_weeks = V::Undef;
    v_found = V::list(vec![]);
    'l734: for x733 in rt::iter(&rt::method(&rt::g(n::G_OTHER_STATE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x733;
        if rt::contains(rt::k(K + 231), &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 232 /* tense */).clone()], &[])?)?)? {
            continue 'l734;
        }
        v_who = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?)?], &[])?;
        v_state = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 233 /* state */).clone()], &[])?)?;
        if rt::contains(&rt::g(n::G_PREGNANCY_STATES), &v_state)? {
            v_entry = { let mut d735 = rt::Dict::default();
rt::dict_put(&mut d735, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d735, rt::k(K + 229 /* pregnant */).clone(), V::Bool(true))?;
V::dict(d735) };
            v_weeks = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 230 /* weeks */))?;
            if (rt::truthy(&v_weeks) && { let c736_0 = V::Int(1); let c736_1 = rt::b(B::int, &[v_weeks.clone()], &[])?; rt::le(&c736_0, &c736_1)? && { let c736_2 = V::Int(45); rt::le(&c736_1, &c736_2)? } }) {
                let w737 = rt::b(B::int, &[v_weeks.clone()], &[])?;
                rt::set_index(&v_entry, rt::k(K + 230 /* weeks */), w737)?;
            }
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        } else {
            let _ = rt::method(&v_found, "append", &[{ let mut d738 = rt::Dict::default();
rt::dict_put(&mut d738, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d738, rt::k(K + 234 /* breastfeeding */).clone(), V::Bool(true))?;
V::dict(d738) }], &[])?;
        }
    }
    'l740: for x739 in rt::iter(&rt::method(&rt::g(n::G_OTHER_LIMIT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x739;
        v_who = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?)?], &[])?;
        let _ = rt::method(&v_found, "append", &[{ let mut d741 = rt::Dict::default();
rt::dict_put(&mut d741, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d741, rt::k(K + 235 /* drinks */).clone(), V::Bool(false))?;
V::dict(d741) }], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__other_states: rt::Sig = rt::Sig { name: "_other_states", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether every age in years on the line belongs to a thing rather than to a child.
///
/// A line can age a person and a thing together ("my son is 4 and the dog is 6 years old"), and
/// one thing aged on it is not enough to drop the children the line counts - so every figure has
/// to be a thing's before the reading stands down.
pub fn _the_years_are_a_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_figures = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_words = V::Undef;
    let mut v_named = V::Undef;
    v_figures = rt::b(B::list, &[rt::method(&rt::g(n::G_YEAR_OLD), "finditer", &[v_text.clone()], &[])?], &[])?;
    if !rt::truthy(&v_figures) {
        return Ok(V::Bool(false));
    }
    'l743: for x742 in rt::iter(&v_figures)? {
        v_match = x742;
        v_before = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(80))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        v_words = rt::b(B::re_findall, &[rt::k(K + 105 /* [a-z']+ */).clone(), rt::lower(&v_before)?], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_PEOPLE_AGED), "intersection", &[v_words.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
        v_named = rt::method(&rt::g(n::G__A_THING_SAID_IS), "search", &[v_before.clone()], &[])?;
        if (rt::truthy(&v_named) && !rt::contains(&rt::g(n::G_PEOPLE_AGED), &rt::lower(&rt::index(&rt::split(&rt::method(&v_named, "group", &[rt::k(K + 236 /* noun */).clone()], &[])?)?, &V::Int(-1))?)?)?) {
            continue 'l743;
        }
        if rt::truthy(&rt::method(&rt::g(n::G__A_THING_POINTED_AT), "search", &[v_before.clone()], &[])?) {
            continue 'l743;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__the_years_are_a_things: rt::Sig = rt::Sig { name: "_the_years_are_a_things", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The children a line counts in years: {"who": "kids", "ages": [...]}, or None.
pub fn _children_by_year_old(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_group_named = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_before = V::Undef;
    let mut v_nearest = V::Undef;
    let mut v_found = V::Undef;
    let mut v_noun = V::Undef;
    let mut v_qualified = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_named = V::Undef;
    let mut v_after = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_YEAR_OLD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_years_are_a_things(&[v_text.clone()])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_GROUP_NAMED), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 237 /* \\bmy\\s+ */), &rt::g(n::G__A_PERSON))?, rt::k(K + 189 /* \\b */))?, v_text.clone(), V::Int(2)], &[])?)) {
        return Ok(V::None);
    }
    v_group_named = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_GROUP_NAMED), "search", &[v_text.clone()], &[])?));
    if (rt::truthy(&v_group_named) && rt::gt(&V::int(rt::len(&rt::method(&rt::g(n::G_YEAR_OLD), "findall", &[v_text.clone()], &[])?)?), &V::Int(1))?) {
        return Ok(V::None);
    }
    v_ages = V::list(vec![]);
    'l745: for x744 in rt::iter(&rt::method(&rt::g(n::G_YEAR_OLD), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x744;
        v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
        if !{ let c746_0 = V::Int(0); let c746_1 = v_age.clone(); rt::le(&c746_0, &c746_1)? && { let c746_2 = V::Int(120); rt::le(&c746_1, &c746_2)? } } {
            continue 'l745;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_OWN_AGE_BEFORE_IT), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
            continue 'l745;
        }
        if (!rt::truthy(&v_group_named) && rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_AGED), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(40))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?)) {
            continue 'l745;
        }
        if (!rt::is_none(&rt::g(n::G_YEAR_OLD_ANIMAL)) && rt::truthy(&rt::method(&rt::g(n::G_YEAR_OLD_ANIMAL), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(24))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?)) {
            continue 'l745;
        }
        v_before = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &V::Int(40))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        if rt::truthy(&rt::method(&rt::g(crate::understanding::breeds::n::G_BREED_RE), "search", &[v_before.clone()], &[])?) {
            continue 'l745;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_PEOPLE_NAMED_ANYWHERE), "search", &[v_text.clone()], &[])?) {
            v_nearest = V::None;
            'l748: for x747 in rt::iter(&rt::method(&rt::g(n::G_THING_NAMED_BACK), "finditer", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_match, "start", &[], &[])?, &rt::g(n::G_SUBJECT_REACH))?], &[])?, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?)? {
                v_found = x747;
                v_nearest = v_found.clone();
            }
            v_noun = if rt::truthy(&v_nearest) { rt::split(&{ let o749 = rt::get(&rt::method(&v_nearest, "groupdict", &[], &[])?, rt::k(K + 236 /* noun */))?; if rt::truthy(&o749) { o749 } else { rt::k(K + 2 /*  */).clone() } })? } else { V::list(vec![]) };
            if (!rt::is_none(&v_nearest) && (!rt::truthy(&v_noun) || !rt::contains(&rt::g(n::G_PEOPLE_AGED), &rt::lower(&rt::index(&v_noun, &V::Int(-1))?)?)?)) {
                continue 'l745;
            }
        }
        if (rt::truthy(&v_group_named) && rt::truthy(&rt::method(&rt::g(n::G_LIST_BEFORE_IT), "search", &[v_before.clone()], &[])?)) {
            continue 'l745;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_THING_AGED), "search", &[v_before.clone()], &[])?) {
            continue 'l745;
        }
        v_qualified = rt::method(&rt::g(n::G_THING_AGED_QUALIFIED), "search", &[v_before.clone()], &[])?;
        if rt::truthy(&v_qualified) {
            v_thing = rt::lower(&rt::method(&v_qualified, "group", &[rt::k(K + 236 /* noun */).clone()], &[])?)?;
            if (!rt::contains(&rt::g(n::G_PEOPLE_AGED), &v_thing)? && !rt::contains(&rt::g(n::G_PERSON_ELSEWHERE), &v_thing)?) {
                continue 'l745;
            }
        }
        v_named = rt::method(&rt::g(n::G_NAMED_THING_AGED), "search", &[v_before.clone()], &[])?;
        if (rt::truthy(&v_named) && !rt::contains(&rt::g(n::G_PEOPLE_AGED), &rt::lower(&rt::index(&rt::split(&rt::method(&v_named, "group", &[rt::k(K + 236 /* noun */).clone()], &[])?)?, &V::Int(-1))?)?)?) {
            continue 'l745;
        }
        v_after = rt::method(&rt::g(n::G_AFTER_YEAR_OLD), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
        if (rt::truthy(&v_after) && !rt::truthy(&v_group_named) && !rt::contains(&rt::g(n::G_AFTER_YEAR_OLD_OKAY), &rt::lower(&rt::method(&v_after, "group", &[rt::k(K + 238 /* word */).clone()], &[])?)?)?) {
            continue 'l745;
        }
        if (rt::ge(&v_age, &rt::g(n::G_CHILD_AGE_UNDER))? && !rt::truthy(&v_group_named)) {
            continue 'l745;
        }
        let _ = rt::method(&v_ages, "append", &[v_age.clone()], &[])?;
    }
    if !rt::truthy(&v_ages) {
        return Ok(V::None);
    }
    return Ok(if rt::gt(&V::int(rt::len(&v_ages)?), &V::Int(1))? { { let mut d750 = rt::Dict::default();
rt::dict_put(&mut d750, rt::k(K + 51 /* who */).clone(), rt::k(K + 224 /* kids */).clone())?;
rt::dict_put(&mut d750, rt::k(K + 217 /* ages */).clone(), v_ages.clone())?;
V::dict(d750) } } else { { let mut d751 = rt::Dict::default();
rt::dict_put(&mut d751, rt::k(K + 51 /* who */).clone(), rt::k(K + 224 /* kids */).clone())?;
rt::dict_put(&mut d751, rt::k(K + 52 /* age */).clone(), rt::index(&v_ages, &V::Int(0))?)?;
V::dict(d751) } });
}
static SIG__children_by_year_old: rt::Sig = rt::Sig { name: "_children_by_year_old", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every age an entry holds, the list and the lone one together, in the order given.
pub fn _ages_held(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_held = V::Undef;
    v_held = V::list({ let mut l752: Vec<V> = Vec::new();
    for x753 in rt::iter(&{ let o754 = rt::get(&v_entry, rt::k(K + 217 /* ages */))?; if rt::truthy(&o754) { o754 } else { V::list(vec![]) } })? {
    let v_age = x753;
    if !rt::isa(&v_age, &[B::int]) { continue; }
    l752.push(v_age.clone());
    }
l752 });
    if (rt::isa(&rt::get(&v_entry, rt::k(K + 52 /* age */))?, &[B::int]) && !rt::contains(&v_held, &rt::index(&v_entry, rt::k(K + 52 /* age */))?)?) {
        let _ = rt::method(&v_held, "append", &[rt::index(&v_entry, rt::k(K + 52 /* age */))?], &[])?;
    }
    return Ok(v_held.clone());
}
static SIG__ages_held: rt::Sig = rt::Sig { name: "_ages_held", params: &["entry"], positional: 1, vararg: false, kwarg: false };

/// Add a reading about a group of children, or fold it into the group already read.
///
/// Two readings of one line of the same children are the same fact however they were worded
/// ("my kids are 4 and 7" and "my kids are 4 and 7 years old"), and the fuller reading wins.
/// A lone age beside a list is the reading that saw one figure of the list, which is what put
/// "7" on the end of "4 and 7" and made the chat answer "Your kids are 7, 4 and 7."
pub fn _keep_the_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_entry = a[1].clone();
    let mut v_who = V::Undef;
    let mut v_known = V::Undef;
    let mut v_said = V::Undef;
    let mut v_held = V::Undef;
    v_who = rt::get(&v_entry, rt::k(K + 51 /* who */))?;
    v_known = 'n755: {     for x756 in rt::iter(&v_found)? {
    let v_one = x756;
    if !rt::eq(&rt::get(&v_one, rt::k(K + 51 /* who */))?, &v_who) { continue; }
    break 'n755 v_one.clone();
    }
V::None };
    if rt::is_none(&v_known) {
        let _ = rt::method(&v_found, "append", &[rt::b(B::dict, &[v_entry.clone()], &[])?], &[])?;
        return Ok(V::None);
    }
    let p757_0 = self::_ages_held(&[v_entry.clone()])?;
    let p757_1 = self::_ages_held(&[v_known.clone()])?;
    v_said = p757_0;
    v_held = p757_1;
    if (rt::truthy(&v_held) && rt::truthy(&v_said) && rt::ge(&V::int(rt::len(&v_held)?), &V::int(rt::len(&v_said)?))? && rt::le(&rt::b(B::set, &[v_said.clone()], &[])?, &rt::b(B::set, &[v_held.clone()], &[])?)?) {
        return Ok(V::None);
    }
    let _ = rt::method(&v_known, "pop", &[rt::k(K + 52 /* age */).clone(), V::None], &[])?;
    let w760 = if rt::gt(&V::int(rt::len(&v_said)?), &V::Int(1))? { v_said.clone() } else { rt::add(&v_held, &V::list({ let mut l758: Vec<V> = Vec::new();
    for x759 in rt::iter(&v_said)? {
    let v_age = x759;
    if !!rt::contains(&v_held, &v_age)? { continue; }
    l758.push(v_age.clone());
    }
l758 }))? };
    rt::set_index(&v_known, rt::k(K + 217 /* ages */), w760)?;
    if rt::eq(&V::int(rt::len(&rt::index(&v_known, rt::k(K + 217 /* ages */))?)?), &V::Int(1)) {
        let w761 = rt::index(&rt::method(&v_known, "pop", &[rt::k(K + 217 /* ages */).clone()], &[])?, &V::Int(0))?;
        rt::set_index(&v_known, rt::k(K + 52 /* age */), w761)?;
    }
    Ok(V::None)
}
static SIG__keep_the_ages: rt::Sig = rt::Sig { name: "_keep_the_ages", params: &["found", "entry"], positional: 2, vararg: false, kwarg: false };

/// [{"who", "age"}] for the people the line gives an age for, or [].
pub fn _other_ages(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_relations = V::Undef;
    let mut v_who_one = V::Undef;
    let mut v_group_two = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_match = V::Undef;
    let mut v_ages = V::Undef;
    let mut v_who = V::Undef;
    let mut v_age = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_kid_pattern = V::Undef;
    let mut v_first = V::Undef;
    let mut v_name = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_person = V::Undef;
    let mut v_named = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_counted = V::Undef;
    v_text = self::figures_as_digits(&[v_text.clone()])?;
    v_found = V::list(vec![]);
    v_text = self::stated_not_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(v_found.clone());
    }
    v_relations = rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g(n::G_RELATIONS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?;
    v_who_one = rt::add(&rt::add(rt::k(K + 214 /* (?: */), &v_relations)?, rt::k(K + 239 /* )(?:\\s+in\\s+laws?)? */))?;
    v_group_two = rt::k(K + 240 /* grandparents|grandchildren */).clone();
    v_pattern = rt::b(B::re_compile, &[rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 241 /* \\bmy\\s+(?:(?P<many>(?: */), &v_who_one)?, rt::k(K + 226 /* | */))?, &v_group_two)?, rt::k(K + 242 /* )s?)\\s+are|(?P<one> */))?, &v_who_one)?, rt::k(K + 243 /* )\\s*(?:'s|is|was))\\s+(?P<age>\\d{1,3})\\b */))?, V::Int(2)], &[])?;
    v_pair = rt::b(B::re_compile, &[rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 244 /* \\bmy\\s+(?P<a> */), &v_who_one)?, rt::k(K + 245 /* )\\s+and\\s+(?:my\\s+)?(?P<b> */))?, &v_who_one)?, rt::k(K + 246))?, V::Int(2)], &[])?;
    'l763: for x762 in rt::iter(&rt::method(&v_pair, "finditer", &[v_text.clone()], &[])?)? {
        v_match = x762;
        v_ages = V::list({ let mut l764: Vec<V> = Vec::new();
        for x765 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 227 /* \\d{1,3} */).clone(), rt::method(&v_match, "group", &[rt::k(K + 217 /* ages */).clone()], &[])?], &[])?)? {
        let v_number = x765;
        l764.push(rt::b(B::int, &[v_number.clone()], &[])?);
        }
l764 });
        if (!{ let mut r766 = true;
        'g766: for x767 in rt::iter(&v_ages)? {
        let v_age = x767;
        if !{ let c768_0 = V::Int(0); let c768_1 = v_age.clone(); rt::le(&c768_0, &c768_1)? && { let c768_2 = V::Int(120); rt::le(&c768_1, &c768_2)? } } { r766 = false; break 'g766; }
        }
r766 } || rt::lt(&V::int(rt::len(&v_ages)?), &V::Int(2))?) {
            continue 'l763;
        }
        'l770: for x769 in rt::iter(&rt::b(B::zip, &[V::tuple(vec![rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 150 /* a */).clone()], &[])?)?, rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 247 /* b */).clone()], &[])?)?]), v_ages.clone()], &[])?)? {
            let w771 = x769;
            let u771 = rt::unpack(&w771, 2)?;
            v_who = u771[0].clone();
            v_age = u771[1].clone();
            v_entry = 'n772: {             for x773 in rt::iter(&v_found)? {
            let v_one = x773;
            if !rt::eq(&rt::get(&v_one, rt::k(K + 51 /* who */))?, &v_who) { continue; }
            break 'n772 v_one.clone();
            }
V::None };
            if rt::is_none(&v_entry) {
                let _ = rt::method(&v_found, "append", &[{ let mut d774 = rt::Dict::default();
rt::dict_put(&mut d774, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d774, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
V::dict(d774) }], &[])?;
            } else {
                let w775 = v_age.clone();
                rt::set_index(&v_entry, rt::k(K + 52 /* age */), w775)?;
            }
        }
    }
    'l777: for x776 in rt::iter(&V::tuple(vec![rt::g(n::G_KID_GROUP_AGES_ARE), rt::g(n::G_KID_COUNT_AGES), rt::g(n::G_KID_ADULTS_AGES)]))? {
        v_kid_pattern = x776;
        'l779: for x778 in rt::iter(&rt::method(&v_kid_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x778;
            v_ages = V::list({ let mut l780: Vec<V> = Vec::new();
            for x781 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 227 /* \\d{1,3} */).clone(), rt::method(&v_match, "group", &[rt::k(K + 217 /* ages */).clone()], &[])?], &[])?)? {
            let v_number = x781;
            l780.push(rt::b(B::int, &[v_number.clone()], &[])?);
            }
l780 });
            if (!rt::truthy(&v_ages) || !{ let mut r782 = true;
            'g782: for x783 in rt::iter(&v_ages)? {
            let v_number = x783;
            if !{ let c784_0 = V::Int(0); let c784_1 = v_number.clone(); rt::le(&c784_0, &c784_1)? && { let c784_2 = V::Int(120); rt::le(&c784_1, &c784_2)? } } { r782 = false; break 'g782; }
            }
r782 }) {
                continue 'l779;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_KID_AGES_NOT), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[rt::k(K + 217 /* ages */).clone()], &[])?, &V::None)?], &[])?) {
                continue 'l779;
            }
            if !rt::truthy(&rt::method(&rt::g(n::G_AGE_TAIL), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
                continue 'l779;
            }
            v_who = rt::lower(&{ let o785 = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 51 /* who */))?; if rt::truthy(&o785) { o785 } else { rt::k(K + 2 /*  */).clone() } })?;
            if !rt::truthy(&v_who) {
                v_who = 'n786: {                 for x787 in rt::iter(&v_found)? {
                let v_one = x787;
                if !rt::contains(&rt::g(n::G_KID_GROUP), &rt::lower(&{ let o788 = rt::get(&v_one, rt::k(K + 51 /* who */))?; if rt::truthy(&o788) { o788 } else { rt::k(K + 2 /*  */).clone() } })?)? { continue; }
                break 'n786 rt::index(&v_one, rt::k(K + 51 /* who */))?;
                }
rt::k(K + 224 /* kids */).clone() };
            }
            let _ = self::_keep_the_ages(&[v_found.clone(), if rt::gt(&V::int(rt::len(&v_ages)?), &V::Int(1))? { { let mut d789 = rt::Dict::default();
rt::dict_put(&mut d789, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d789, rt::k(K + 217 /* ages */).clone(), v_ages.clone())?;
V::dict(d789) } } else { { let mut d790 = rt::Dict::default();
rt::dict_put(&mut d790, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d790, rt::k(K + 52 /* age */).clone(), rt::index(&v_ages, &V::Int(0))?)?;
V::dict(d790) } }])?;
        }
    }
    'l792: for x791 in rt::iter(&rt::method(&rt::g(n::G_CHAINED_RELATION_AGE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x791;
        v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
        if (!{ let c793_0 = V::Int(0); let c793_1 = v_age.clone(); rt::le(&c793_0, &c793_1)? && { let c793_2 = V::Int(120); rt::le(&c793_1, &c793_2)? } } || rt::truthy(&self::_month_age_after(&[v_text.clone(), rt::method(&v_match, "end", &[rt::k(K + 52 /* age */).clone()], &[])?])?)) {
            continue 'l792;
        }
        v_first = rt::b(B::re_sub, &[rt::k(K + 44 /* (?:'s|\\u2019s|s)$ */).clone(), rt::k(K + 2 /*  */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 45 /* first */).clone()], &[])?)?], &[])?;
        v_entry = { let mut d794 = rt::Dict::default();
rt::dict_put(&mut d794, rt::k(K + 51 /* who */).clone(), rt::add(&rt::add(&v_first, rt::k(K + 46 /* 's  */))?, &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 47 /* second */).clone()], &[])?)?)?)?;
rt::dict_put(&mut d794, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
V::dict(d794) };
        v_name = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 16 /* name */))?;
        if (rt::truthy(&v_name) && !rt::contains(&rt::g(n::G__A_WORD_FOR_A_PERSON), &rt::lower(&v_name)?)?) {
            let w795 = v_name.clone();
            rt::set_index(&v_entry, rt::k(K + 16 /* name */), w795)?;
        }
        let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
    }
    'l797: for x796 in rt::iter(&rt::method(&rt::g(n::G_RELATION_WHOS_AGE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x796;
        v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
        if (!{ let c798_0 = V::Int(0); let c798_1 = v_age.clone(); rt::le(&c798_0, &c798_1)? && { let c798_2 = V::Int(120); rt::le(&c798_1, &c798_2)? } } || rt::truthy(&self::_month_age_after(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?)) {
            continue 'l797;
        }
        let _ = rt::method(&v_found, "append", &[{ let mut d799 = rt::Dict::default();
rt::dict_put(&mut d799, rt::k(K + 51 /* who */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?)?;
rt::dict_put(&mut d799, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
V::dict(d799) }], &[])?;
    }
    'l801: for x800 in rt::iter(&rt::method(&rt::g(n::G_AGE_TO_COME), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x800;
        let w802 = self::subject(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?;
        let u802 = rt::unpack(&w802, 2)?;
        v_kind = u802[0].clone();
        v_who = u802[1].clone();
        if (!rt::eq_str(&v_kind, "other") || (rt::truthy(&v_who) && !rt::contains(&rt::g(n::G_RELATIONS), &v_who)?)) {
            continue 'l801;
        }
        v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        if !{ let c803_0 = V::Int(0); let c803_1 = v_age.clone(); rt::le(&c803_0, &c803_1)? && { let c803_2 = V::Int(120); rt::le(&c803_1, &c803_2)? } } {
            continue 'l801;
        }
        v_turns = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?)?], &[])?;
        if !rt::truthy(&v_who) {
            v_who = self::_relation_before(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?;
        }
        if rt::truthy(&v_who) {
            v_entry = 'n804: {             for x805 in rt::iter(&v_found)? {
            let v_one = x805;
            if !rt::eq(&rt::get(&v_one, rt::k(K + 51 /* who */))?, &v_who) { continue; }
            break 'n804 v_one.clone();
            }
V::None };
            if (!rt::is_none(&v_entry) && !rt::truthy(&rt::get(&v_entry, rt::k(K + 222 /* turns */))?)) {
                let w806 = v_turns.clone();
                rt::set_index(&v_entry, rt::k(K + 222 /* turns */), w806)?;
                if !rt::eq(&rt::get(&v_entry, rt::k(K + 52 /* age */))?, &v_age) {
                    let w807 = v_age.clone();
                    rt::set_index(&v_entry, rt::k(K + 248 /* to_come */), w807)?;
                }
                continue 'l801;
            }
            let _ = rt::method(&v_found, "append", &[{ let mut d808 = rt::Dict::default();
rt::dict_put(&mut d808, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d808, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
rt::dict_put(&mut d808, rt::k(K + 222 /* turns */).clone(), v_turns.clone())?;
V::dict(d808) }], &[])?;
        } else {
            v_pronoun = self::_the_pronoun(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?;
            if rt::truthy(&v_pronoun) {
                v_person = self::_the_person_the_pronoun_is(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?, v_pronoun.clone()])?;
                if rt::truthy(&v_person) {
                    let _ = rt::method(&v_found, "append", &[{ let mut d809 = rt::Dict::default();
rt::dict_put(&mut d809, rt::k(K + 51 /* who */).clone(), v_person.clone())?;
rt::dict_put(&mut d809, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
rt::dict_put(&mut d809, rt::k(K + 222 /* turns */).clone(), v_turns.clone())?;
V::dict(d809) }], &[])?;
                } else {
                    let _ = rt::method(&v_found, "append", &[{ let mut d810 = rt::Dict::default();
rt::dict_put(&mut d810, rt::k(K + 72 /* pronoun */).clone(), v_pronoun.clone())?;
rt::dict_put(&mut d810, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
rt::dict_put(&mut d810, rt::k(K + 222 /* turns */).clone(), v_turns.clone())?;
V::dict(d810) }], &[])?;
                }
            }
        }
    }
    v_named = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &v_relations)?, rt::k(K + 250))?, V::Int(2)], &[])?;
    'l812: for x811 in rt::iter(&rt::method(&v_named, "finditer", &[v_text.clone()], &[])?)? {
        v_match = x811;
        v_name = rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
        if !rt::truthy(&self::_may_be_a_name(&[v_name.clone()])?) {
            continue 'l812;
        }
        if !rt::truthy(&rt::method(&rt::g(n::G_AGE_TAIL), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
            continue 'l812;
        }
        v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
        if !{ let c813_0 = V::Int(0); let c813_1 = v_age.clone(); rt::le(&c813_0, &c813_1)? && { let c813_2 = V::Int(120); rt::le(&c813_1, &c813_2)? } } {
            continue 'l812;
        }
        v_who = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?)?;
        if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
            v_who = rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?;
        }
        v_kept = self::_tidy(&[v_name.clone()])?;
        v_entry = self::_the_person(&[v_found.clone(), v_who.clone(), v_kept.clone()])?;
        if rt::is_none(&v_entry) {
            let _ = rt::method(&v_found, "append", &[{ let mut d814 = rt::Dict::default();
rt::dict_put(&mut d814, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d814, rt::k(K + 16 /* name */).clone(), v_kept.clone())?;
rt::dict_put(&mut d814, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
V::dict(d814) }], &[])?;
        } else {
            let _ = rt::method(&v_entry, "setdefault", &[rt::k(K + 16 /* name */).clone(), v_kept.clone()], &[])?;
            let w815 = v_age.clone();
            rt::set_index(&v_entry, rt::k(K + 52 /* age */), w815)?;
        }
    }
    'l817: for x816 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
        v_match = x816;
        v_plural = rt::method(&v_match, "group", &[rt::k(K + 251 /* many */).clone()], &[])?;
        if rt::truthy(&v_plural) {
            v_listed = rt::method(&rt::g(n::G_A_LIST_OF_AGES), "match", &[v_text.clone(), rt::method(&v_match, "start", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
            if rt::truthy(&v_listed) {
                v_ages = V::list({ let mut l818: Vec<V> = Vec::new();
                for x819 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 227 /* \\d{1,3} */).clone(), rt::method(&v_listed, "group", &[rt::k(K + 217 /* ages */).clone()], &[])?], &[])?)? {
                let v_number = x819;
                l818.push(rt::b(B::int, &[v_number.clone()], &[])?);
                }
l818 });
                if (rt::gt(&V::int(rt::len(&v_ages)?), &V::Int(1))? && { let mut r820 = true;
                'g820: for x821 in rt::iter(&v_ages)? {
                let v_one = x821;
                if !{ let c822_0 = V::Int(0); let c822_1 = v_one.clone(); rt::le(&c822_0, &c822_1)? && { let c822_2 = V::Int(120); rt::le(&c822_1, &c822_2)? } } { r820 = false; break 'g820; }
                }
r820 } && rt::truthy(&rt::method(&rt::g(n::G_AGE_TAIL), "match", &[rt::slice(&v_text, &rt::method(&v_listed, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) {
                    let _ = self::_keep_the_ages(&[v_found.clone(), { let mut d823 = rt::Dict::default();
rt::dict_put(&mut d823, rt::k(K + 51 /* who */).clone(), rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_plural)?)?], &[])?)?;
rt::dict_put(&mut d823, rt::k(K + 217 /* ages */).clone(), v_ages.clone())?;
V::dict(d823) }])?;
                    continue 'l817;
                }
            }
        }
        v_rest = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
        if !rt::truthy(&rt::method(&rt::g(n::G_AGE_TAIL), "match", &[v_rest.clone()], &[])?) {
            continue 'l817;
        }
        v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
        if !{ let c824_0 = V::Int(0); let c824_1 = v_age.clone(); rt::le(&c824_0, &c824_1)? && { let c824_2 = V::Int(120); rt::le(&c824_1, &c824_2)? } } {
            continue 'l817;
        }
        v_who = { let o825 = rt::method(&v_match, "group", &[rt::k(K + 251 /* many */).clone()], &[])?; if rt::truthy(&o825) { o825 } else { rt::method(&v_match, "group", &[rt::k(K + 252 /* one */).clone()], &[])? } };
        v_who = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_who)?)?], &[])?;
        v_who = rt::b(B::re_sub, &[rt::k(K + 49 /* \\bin laws$ */).clone(), rt::k(K + 50 /* in law */).clone(), v_who.clone()], &[])?;
        if (rt::truthy(&rt::method(&v_who, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_RELATIONS), &rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?)?) {
            v_who = rt::slice(&v_who, &V::None, &V::Int(-1), &V::None)?;
        }
        v_entry = self::_the_person(&[v_found.clone(), v_who.clone(), rt::default(n::G__the_person, 2)])?;
        if rt::is_none(&v_entry) {
            let _ = rt::method(&v_found, "append", &[{ let mut d826 = rt::Dict::default();
rt::dict_put(&mut d826, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d826, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
V::dict(d826) }], &[])?;
        } else {
            if (rt::truthy(&rt::get(&v_entry, rt::k(K + 222 /* turns */))?) && !rt::contains(&V::tuple(vec![V::None, v_age.clone()]), &rt::get(&v_entry, rt::k(K + 52 /* age */))?)?) {
                let w827 = rt::index(&v_entry, rt::k(K + 52 /* age */))?;
                rt::set_index(&v_entry, rt::k(K + 248 /* to_come */), w827)?;
            }
            let w828 = v_age.clone();
            rt::set_index(&v_entry, rt::k(K + 52 /* age */), w828)?;
        }
    }
    v_counted = self::_children_by_year_old(&[v_text.clone()])?;
    if rt::truthy(&v_counted) {
        let _ = self::_keep_the_ages(&[v_found.clone(), v_counted.clone()])?;
    }
    'l830: for x829 in rt::iter(&self::_kids_named_with_ages(&[v_text.clone()])?)? {
        v_entry = x829;
        if !{ let mut r831 = false;
        'g831: for x832 in rt::iter(&v_found)? {
        let v_one = x832;
        if (rt::eq(&rt::index(&v_one, rt::k(K + 51 /* who */))?, &rt::index(&v_entry, rt::k(K + 51 /* who */))?) && rt::eq(&rt::get(&v_one, rt::k(K + 16 /* name */))?, &rt::index(&v_entry, rt::k(K + 16 /* name */))?)) { r831 = true; break 'g831; }
        }
r831 } {
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__other_ages: rt::Sig = rt::Sig { name: "_other_ages", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The relation the line named most recently before `pos`, or "" for none.
pub fn _relation_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_who = V::Undef;
    let mut v_match = V::Undef;
    v_who = rt::k(K + 2 /*  */).clone();
    'l834: for x833 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 253 /* \\bmy\\s+( */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g(n::G_RELATIONS)], &[])?)?, rt::k(K + 254 /* )\\b */))?, rt::slice(&v_text, &V::None, &v_pos, &V::None)?, V::Int(2)], &[])?)? {
        v_match = x833;
        v_who = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    }
    return Ok(v_who.clone());
}
static SIG__relation_before: rt::Sig = rt::Sig { name: "_relation_before", params: &["text", "pos"], positional: 2, vararg: false, kwarg: false };

/// The name given for the animal at `start` as an aside ("a rescue dog, biscuit"), or None.
pub fn pet_appositive(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_animals = V::Undef;
    let mut v_later = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_span = V::Undef;
    let mut v_match = V::Undef;
    v_animals = V::list({ let mut l835: Vec<V> = Vec::new();
    for x836 in rt::iter(&rt::method(&rt::g(n::G_PETS), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x836;
    l835.push(rt::method(&v_match, "start", &[], &[])?);
    }
l835 });
    v_later = V::list({ let mut l837: Vec<V> = Vec::new();
    for x838 in rt::iter(&v_animals)? {
    let v_position = x838;
    if !rt::ge(&v_position, &v_start)? { continue; }
    l837.push(v_position.clone());
    }
l837 });
    v_limit = if rt::gt(&V::int(rt::len(&v_later)?), &V::Int(1))? { rt::index(&v_later, &V::Int(1))? } else { V::int(rt::len(&v_text)?) };
    v_span = rt::slice(&v_text, &v_start, &v_limit, &V::None)?;
    v_match = rt::method(&rt::g(n::G_PET_APPOSITIVE), "search", &[v_span.clone()], &[])?;
    if (!rt::truthy(&v_match) || !rt::truthy(&self::_names_it_aside(&[v_match.clone(), v_span.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(rt::method(&v_match, "group", &[V::Int(1)], &[])?);
}
static SIG_pet_appositive: rt::Sig = rt::Sig { name: "pet_appositive", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The names the bot itself put in front of them on the turn before, and what they are for.
///
/// "what should i name it" is answered with three names, and the next line is one of them or a
/// name of their own. That turn is a choice, not a fact to look up, so the list is read back
/// out of the bot's own reply instead of being written down twice.
pub fn names_offered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_match = V::Undef;
    let mut v_names = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 222 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_NAMES_OFFERED), "search", &[rt::str(&{ let o839 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 255 /* bot */))?; if rt::truthy(&o839) { o839 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_names = rt::b(B::re_findall, &[rt::k(K + 256 /* [A-Za-z][a-z'-]{1,20} */).clone(), rt::method(&v_match, "group", &[rt::k(K + 257 /* list */).clone()], &[])?], &[])?;
    v_names = V::list({ let mut l840: Vec<V> = Vec::new();
    for x841 in rt::iter(&v_names)? {
    let v_word = x841;
    if !!rt::contains(rt::k(K + 14), &rt::lower(&v_word)?)? { continue; }
    l840.push(v_word.clone());
    }
l840 });
    if rt::lt(&V::int(rt::len(&v_names)?), &V::Int(2))? {
        return Ok(V::None);
    }
    return Ok({ let mut d842 = rt::Dict::default();
rt::dict_put(&mut d842, rt::k(K + 15 /* animal */).clone(), rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 15 /* animal */).clone()], &[])?)?)?;
rt::dict_put(&mut d842, rt::k(K + 58 /* names */).clone(), v_names.clone())?;
V::dict(d842) });
}
static SIG_names_offered: rt::Sig = rt::Sig { name: "names_offered", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The name given as the answer to the bot's own question or list, or None.
///
///     we got a puppy / What's its name? / biscuit
///     what should i name it / For a cat: Miso, Willow or Pepper. / milo
///     we got a kitten / what should we name her / pepper
///
/// The word alone says nothing, so it is a name only when the line before it asked for one or
/// offered some: anything longer than a word or two ("i dont know", "no idea") is not this, and
/// nor is a word the bot never asked about. That is the whole test - the caller decides what to
/// do with the name, and the answers lane stands down on it, because a person choosing a name is
/// not asking about the food the word also names ("pepper").
pub fn a_name_picked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_asked_for_one = V::Undef;
    let mut v_theirs = V::Undef;
    v_word = self::bare_name(&[v_text.clone()])?;
    if !rt::truthy(&v_word) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 222 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_asked = rt::str(&{ let o843 = rt::get(&v_last, rt::k(K + 255 /* bot */))?; if rt::truthy(&o843) { o843 } else { rt::k(K + 2 /*  */).clone() } });
    v_asked_for_one = { let o844 = rt::method(&rt::method(&rt::method(&v_asked, "rstrip", &[], &[])?, "rstrip", &[rt::k(K + 258 /* \" */).clone()], &[])?, "endswith", &[rt::k(K + 80 /* ? */).clone()], &[])?; if !rt::truthy(&o844) { o844 } else { V::Bool(rt::truthy(&rt::method(&rt::g(n::G_PET_NAME_ASKED), "search", &[v_asked.clone()], &[])?)) } };
    v_theirs = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NAME_PICK_ASK), "search", &[rt::str(&{ let o845 = rt::get(&v_last, rt::k(K + 175 /* user */))?; if rt::truthy(&o845) { o845 } else { rt::k(K + 2 /*  */).clone() } })], &[])?));
    if !(rt::truthy(&v_asked_for_one) || rt::truthy(&v_theirs) || rt::truthy(&self::names_offered(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_word.clone());
}
static SIG_a_name_picked: rt::Sig = rt::Sig { name: "a_name_picked", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The one word a line is, when the line is nothing but that word: "biscuit", "milo".
///
/// A word on its own says nothing; the question before it is what says it is a name, so this
/// only shape-checks the line and leaves the reading to the caller.
pub fn bare_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_BARE_NAME), "match", &[rt::strip(&v_text)?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_word = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    v_low = rt::lower(&v_word)?;
    if rt::truthy(&self::is_addressing(&[v_word.clone()])?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_NOT_A_BARE_NAME), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_PET_NAME), &v_low)? || rt::contains(&rt::g(n::G_PET_ANIMALS), &v_low)?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 259 /* [aeiouy] */).clone(), v_low.clone()], &[])?) || rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 260 /* \\d+ */).clone(), v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    return Ok(v_word.clone());
}
static SIG_bare_name: rt::Sig = rt::Sig { name: "bare_name", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Every food a line rules out, for the person or for somebody they named, or [].
///
/// A diet is kept as "no fish", an allergy as "fish", and a line can rule out several ("my son
/// cant eat fish and nuts"). The dictionary is what `extract` already returned, so the caller
/// does not read the line twice. A limit on a food is the only kind a reply can be built on: the
/// words after "cant eat" that name no food are already kept out by `_only_stop_words`.
pub fn foods_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_foods = V::Undef;
    let mut v_match = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_allergies = V::Undef;
    if !rt::isa(&v_found, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_foods = V::list(vec![]);
    v_match = rt::b(B::re_match, &[rt::k(K + 261 /* ^\\s*no\\s+([a-z][a-z ]{1,20}?)\\s*$ */).clone(), rt::str(&{ let o846 = rt::get(&v_found, rt::k(K + 197 /* diet */))?; if rt::truthy(&o846) { o846 } else { rt::k(K + 2 /*  */).clone() } }), V::Int(2)], &[])?;
    if rt::truthy(&v_match) {
        let _ = rt::method(&v_foods, "append", &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
    }
    v_mine = { let o847 = rt::get(&v_found, rt::k(K + 192 /* allergies */))?; if rt::truthy(&o847) { o847 } else { rt::k(K + 262).clone() } };
    if !rt::isa(&v_mine, &[B::list, B::tuple]) {
        v_mine = V::list(vec![v_mine.clone()]);
    }
    let _ = rt::method(&v_foods, "extend", &[rt::generator({ let mut l848: Vec<V> = Vec::new();
    for x849 in rt::iter(&v_mine)? {
    let v_food = x849;
    if !rt::truthy(&rt::strip(&rt::str(&v_food))?) { continue; }
    l848.push(rt::strip(&rt::str(&v_food))?);
    }
l848 })], &[])?;
    'l852: for x850 in rt::iter(&{ let o851 = rt::get(&v_found, rt::k(K + 263 /* others */))?; if rt::truthy(&o851) { o851 } else { rt::k(K + 262).clone() } })? {
        v_entry = x850;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l852;
        }
        v_match = rt::b(B::re_match, &[rt::k(K + 261 /* ^\\s*no\\s+([a-z][a-z ]{1,20}?)\\s*$ */).clone(), rt::str(&{ let o853 = rt::get(&v_entry, rt::k(K + 197 /* diet */))?; if rt::truthy(&o853) { o853 } else { rt::k(K + 2 /*  */).clone() } }), V::Int(2)], &[])?;
        if rt::truthy(&v_match) {
            let _ = rt::method(&v_foods, "append", &[rt::method(&v_match, "group", &[V::Int(1)], &[])?], &[])?;
        }
        v_allergies = { let o854 = rt::get(&v_entry, rt::k(K + 192 /* allergies */))?; if rt::truthy(&o854) { o854 } else { rt::k(K + 262).clone() } };
        if !rt::isa(&v_allergies, &[B::list, B::tuple]) {
            v_allergies = V::list(vec![v_allergies.clone()]);
        }
        let _ = rt::method(&v_foods, "extend", &[rt::generator({ let mut l855: Vec<V> = Vec::new();
        for x856 in rt::iter(&v_allergies)? {
        let v_food = x856;
        if !rt::truthy(&rt::strip(&rt::str(&v_food))?) { continue; }
        l855.push(rt::strip(&rt::str(&v_food))?);
        }
l855 })], &[])?;
    }
    return Ok(v_foods.clone());
}
static SIG_foods_ruled_out: rt::Sig = rt::Sig { name: "foods_ruled_out", params: &["found"], positional: 1, vararg: false, kwarg: false };

/// Who else in the line does not drink, as the person the store keeps: [{...}], or [].
pub fn _other_no_drink(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    let mut v_person = V::Undef;
    let mut v_entry = V::Undef;
    v_found = V::list(vec![]);
    v_text = self::stated_not_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(v_found.clone());
    }
    'l858: for x857 in rt::iter(&rt::method(&rt::g(n::G_OTHER_NO_DRINK), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x857;
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_DIET), "search", &[rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?) {
            continue 'l858;
        }
        let w859 = self::subject(&[v_text.clone(), rt::method(&v_match, "start", &[rt::k(K + 208 /* subj */).clone()], &[])?])?;
        let u859 = rt::unpack(&w859, 2)?;
        v_kind = u859[0].clone();
        v_who = u859[1].clone();
        if rt::eq_str(&v_kind, "") {
            let w860 = self::_somebody(&[rt::method(&v_match, "group", &[rt::k(K + 208 /* subj */).clone()], &[])?])?;
            let u860 = rt::unpack(&w860, 2)?;
            v_kind = u860[0].clone();
            v_who = u860[1].clone();
        }
        if (!rt::eq_str(&v_kind, "other") || rt::contains(&rt::g(n::G_ANIMALS), &v_who)? || rt::contains(rt::k(K + 264), &v_who)?) {
            continue 'l858;
        }
        v_person = self::_a_person(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?, v_who.clone()])?;
        if !rt::truthy(&v_person) {
            continue 'l858;
        }
        v_entry = 'n861: {         for x862 in rt::iter(&v_found)? {
        let v_seen = x862;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_person.clone()])?) { continue; }
        break 'n861 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_entry) {
            v_entry = rt::b(B::dict, &[v_person.clone()], &[])?;
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        }
        let _ = rt::method(&v_entry, "setdefault", &[rt::k(K + 197 /* diet */).clone(), rt::k(K + 265 /* no alcohol */).clone()], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__other_no_drink: rt::Sig = rt::Sig { name: "_other_no_drink", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Who a subject phrase names: ("other", "mum") for "my mum", ("other", "") for "shes".
pub fn _somebody(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject_text = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    v_named = rt::b(B::re_match, &[rt::k(K + 266 /* (?:my|his|her|their|our)\\s+(\\w+) */).clone(), { let o863 = v_subject_text.clone(); if rt::truthy(&o863) { o863 } else { rt::k(K + 2 /*  */).clone() } }, V::Int(2)], &[])?;
    if rt::truthy(&v_named) {
        v_word = rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?;
        return Ok(V::tuple(vec![rt::k(K + 84 /* other */).clone(), rt::method(&rt::g(n::G_SPOKEN_RELATION), "get", &[v_word.clone(), v_word.clone()], &[])?]));
    }
    return Ok(rt::k(K + 267).clone());
}
static SIG__somebody: rt::Sig = rt::Sig { name: "_somebody", params: &["subject_text"], positional: 1, vararg: false, kwarg: false };

/// What someone else in the line eats: [{"who": "mum", "diet": "no meat"}].
///
/// Only other people: the user's own diet is VEGETARIAN and NO_MEAT above, so "i dont eat meat"
/// is still their no_meat and "she doesnt eat meat" is hers. A line that names nobody in
/// particular ("they dont eat meat") keeps who "" and is still merged with the last person, the
/// same way a bare "hes allergic to nuts" is.
pub fn _other_diets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_claimed = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_food = V::Undef;
    let mut v_free = V::Undef;
    let mut v_at = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    let mut v_diet = V::Undef;
    let mut v_person = V::Undef;
    let mut v_entry = V::Undef;
    v_found = V::list(vec![]);
    v_text = self::stated_not_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(v_found.clone());
    }
    v_claimed = V::list({ let mut l864: Vec<V> = Vec::new();
    for x865 in rt::iter(&V::tuple(vec![rt::g(n::G_ALLERGY), rt::g(n::G_CANNOT_EAT), rt::g(n::G_X_ALLERGY)]))? {
    let v_pattern = x865;
    for x866 in { let mut l867: Vec<V> = Vec::new();
    for x868 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
    let v_m = x868;
    l867.push(rt::method(&v_m, "span", &[], &[])?);
    }
l867 }.into_iter() {
    let v_span = x866;
    l864.push(v_span.clone());
    }
    }
l864 });
    'l870: for x869 in rt::iter(&rt::method(&rt::g(n::G_OTHER_DIET), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x869;
        if { let mut r871 = false;
        'g871: for x872 in rt::iter(&v_claimed)? {
        let u873 = rt::unpack(&x872, 2)?;
        let v_start = u873[0].clone();
        let v_end = u873[1].clone();
        if (rt::lt(&v_start, &rt::method(&v_match, "end", &[], &[])?)? && rt::lt(&rt::method(&v_match, "start", &[], &[])?, &v_end)?) { r871 = true; break 'g871; }
        }
r871 } {
            continue 'l870;
        }
        let p874_0 = rt::method(&v_match, "group", &[rt::k(K + 238 /* word */).clone()], &[])?;
        let p874_1 = rt::method(&v_match, "group", &[rt::k(K + 194 /* food */).clone()], &[])?;
        v_word = p874_0;
        v_food = p874_1;
        v_free = rt::method(&v_match, "group", &[rt::k(K + 268 /* free */).clone()], &[])?;
        v_at = if rt::truthy(&v_word) { rt::method(&v_match, "start", &[rt::k(K + 238 /* word */).clone()], &[])? } else { if rt::truthy(&v_free) { rt::method(&v_match, "start", &[rt::k(K + 268 /* free */).clone()], &[])? } else { rt::method(&v_match, "start", &[rt::k(K + 194 /* food */).clone()], &[])? } };
        let w875 = self::subject(&[v_text.clone(), v_at.clone()])?;
        let u875 = rt::unpack(&w875, 2)?;
        v_kind = u875[0].clone();
        v_who = u875[1].clone();
        if rt::eq_str(&v_kind, "") {
            let w876 = self::_somebody(&[rt::method(&v_match, "group", &[rt::k(K + 208 /* subj */).clone()], &[])?])?;
            let u876 = rt::unpack(&w876, 2)?;
            v_kind = u876[0].clone();
            v_who = u876[1].clone();
        }
        if (!rt::eq_str(&v_kind, "other") || rt::contains(&rt::g(n::G_ANIMALS), &v_who)?) {
            continue 'l870;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_DIET), "search", &[rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?) {
            continue 'l870;
        }
        if (rt::truthy(&v_free) || rt::truthy(&v_word)) {
            v_diet = rt::method(rt::k(K + 157 /* - */), "join", &[rt::split(&rt::method(&rt::lower(&{ let o877 = v_free.clone(); if rt::truthy(&o877) { o877 } else { v_word.clone() } })?, "replace", &[rt::k(K + 157 /* - */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?;
        } else {
            v_food = self::_trim_filler(&[self::_finish(&[{ let o878 = v_food.clone(); if rt::truthy(&o878) { o878 } else { rt::k(K + 2 /*  */).clone() } }])?])?;
            if (!rt::truthy(&v_food) || rt::meets(&rt::b(B::set, &[rt::split(&v_food)?], &[])?, &rt::g(n::G_DIET_STOP))?) {
                continue 'l870;
            }
            if !rt::meets(&rt::b(B::set, &[rt::split(&v_food)?], &[])?, &rt::g(n::G_DIET_GROUP))? {
                continue 'l870;
            }
            v_diet = rt::add(rt::k(K + 269 /* no  */), &v_food)?;
        }
        v_person = self::_a_person(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?, v_who.clone()])?;
        if !rt::truthy(&v_person) {
            continue 'l870;
        }
        v_entry = 'n879: {         for x880 in rt::iter(&v_found)? {
        let v_seen = x880;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_person.clone()])?) { continue; }
        break 'n879 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_entry) {
            v_entry = rt::b(B::dict, &[v_person.clone()], &[])?;
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        }
        let _ = rt::method(&v_entry, "setdefault", &[rt::k(K + 197 /* diet */).clone(), v_diet.clone()], &[])?;
    }
    'l882: for x881 in rt::iter(&self::_other_no_drink(&[v_text.clone()])?)? {
        v_entry = x881;
        v_person = 'n883: {         for x884 in rt::iter(&v_found)? {
        let v_seen = x884;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_entry.clone()])?) { continue; }
        break 'n883 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_person) {
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        } else {
            let _ = rt::method(&v_person, "setdefault", &[rt::k(K + 197 /* diet */).clone(), rt::index(&v_entry, rt::k(K + 197 /* diet */))?], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__other_diets: rt::Sig = rt::Sig { name: "_other_diets", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What somebody else has: [{"who": "mum", "condition": "diabetic"}].
///
/// Only other people, and only the condition: "my son is coeliac and cant eat gluten" is his
/// condition here and his allergy there, and the two are kept apart the same way a diet and an
/// allergy are.
pub fn _other_conditions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    let mut v_cond = V::Undef;
    let mut v_person = V::Undef;
    let mut v_entry = V::Undef;
    v_found = V::list(vec![]);
    v_text = self::stated_not_asked(&[v_text.clone()])?;
    if !rt::truthy(&v_text) {
        return Ok(v_found.clone());
    }
    'l886: for x885 in rt::iter(&rt::method(&rt::g(n::G_OTHER_CONDITION), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x885;
        if rt::truthy(&rt::method(&rt::g(n::G_NOT_DIET), "search", &[rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?) {
            continue 'l886;
        }
        let w887 = self::subject(&[v_text.clone(), rt::method(&v_match, "start", &[rt::k(K + 270 /* cond */).clone()], &[])?])?;
        let u887 = rt::unpack(&w887, 2)?;
        v_kind = u887[0].clone();
        v_who = u887[1].clone();
        if rt::eq_str(&v_kind, "") {
            let w888 = self::_somebody(&[rt::method(&v_match, "group", &[rt::k(K + 208 /* subj */).clone()], &[])?])?;
            let u888 = rt::unpack(&w888, 2)?;
            v_kind = u888[0].clone();
            v_who = u888[1].clone();
        }
        if (!rt::eq_str(&v_kind, "other") || rt::contains(&rt::g(n::G_ANIMALS), &v_who)?) {
            continue 'l886;
        }
        v_cond = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 270 /* cond */).clone()], &[])?)?)?], &[])?;
        v_cond = rt::method(&rt::g(n::G_CONDITION_AS_A_WORD), "get", &[v_cond.clone(), v_cond.clone()], &[])?;
        v_person = self::_a_person(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?, v_who.clone()])?;
        if !rt::truthy(&v_person) {
            continue 'l886;
        }
        v_entry = 'n889: {         for x890 in rt::iter(&v_found)? {
        let v_seen = x890;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_person.clone()])?) { continue; }
        break 'n889 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_entry) {
            v_entry = rt::b(B::dict, &[v_person.clone()], &[])?;
            let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
        }
        let _ = rt::method(&v_entry, "setdefault", &[rt::k(K + 196 /* condition */).clone(), v_cond.clone()], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__other_conditions: rt::Sig = rt::Sig { name: "_other_conditions", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A job as it is said back: "nurse", "car mechanic", "primary school teacher".
///
/// The same cleaning the speaker's own job gets: the phrase stops where the line turns to
/// something else, and a word that judges the person rather than naming a role is not a job.
pub fn _the_job_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_place_job = a[1].clone();
    let mut v_cut = V::Undef;
    let mut v_words = V::Undef;
    let mut v_first = V::Undef;
    v_cut = self::_first_tail(&[v_phrase.clone(), if rt::truthy(&v_place_job) { rt::g(n::G_JOB_TAIL_PLACE) } else { rt::g(n::G_JOB_TAIL) }])?;
    if rt::truthy(&v_cut) {
        v_phrase = rt::slice(&v_phrase, &V::None, &rt::index(&v_cut, &V::Int(0))?, &V::None)?;
    }
    v_words = self::without_the_moment(&[rt::split(&v_phrase)?])?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_first = rt::lower(&rt::index(&v_words, &V::Int(0))?)?;
    if (rt::contains(&rt::g(n::G_JOB_STOP), &v_first)? || rt::contains(&rt::g(n::G_NOT_NAMES), &v_first)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_first)? || rt::contains(&rt::g(n::G_SELF_JUDGEMENT), &v_first)? || rt::truthy(&self::_is_a_judgement_phrase(&[v_words.clone()])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 40 /* \\d */).clone(), v_first.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(self::_the_role(&[v_words.clone()])?);
}
static SIG__the_job_phrase: rt::Sig = rt::Sig { name: "_the_job_phrase", params: &["phrase", "place_job"], positional: 2, vararg: false, kwarg: false };

/// What somebody else does: [{"who": "sister", "job": "nurse"}].
///
/// Only other people. "i'm a nurse" is the speaker's own job and stays the store's `job` fact,
/// and a line about somebody with no person in it ("she's a nurse" with nobody named before
/// it) keeps the pronoun, so the store can put it on the last person it heard about.
pub fn _other_jobs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_place_job = V::Undef;
    let mut v_match = V::Undef;
    let mut v_at = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_who = V::Undef;
    let mut v_job = V::Undef;
    let mut v_person = V::Undef;
    let mut v_said = V::Undef;
    let mut v_entry = V::Undef;
    v_found = V::list(vec![]);
    'l892: for x891 in rt::iter(&V::tuple(vec![V::tuple(vec![rt::g(n::G_OTHER_JOB_AS), V::Bool(true)]), V::tuple(vec![rt::g(n::G_OTHER_JOB), V::Bool(false)]), V::tuple(vec![rt::g(n::G_OTHER_JOB_NAMED), V::Bool(false)])]))? {
        let w893 = x891;
        let u893 = rt::unpack(&w893, 2)?;
        v_pattern = u893[0].clone();
        v_place_job = u893[1].clone();
        'l895: for x894 in rt::iter(&rt::method(&v_pattern, "finditer", &[v_text.clone()], &[])?)? {
            v_match = x894;
            v_at = rt::method(&v_match, "start", &[rt::k(K + 106 /* job */).clone()], &[])?;
            let w896 = self::subject(&[v_text.clone(), v_at.clone()])?;
            let u896 = rt::unpack(&w896, 2)?;
            v_kind = u896[0].clone();
            v_who = u896[1].clone();
            if !rt::eq_str(&v_kind, "other") {
                continue 'l895;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_JOB_WANTED), "search", &[rt::index(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "split", &[rt::slice(&v_text, &V::None, &v_at, &V::None)?], &[])?, &V::Int(-1))?], &[])?) {
                continue 'l895;
            }
            v_job = self::_the_job_phrase(&[rt::method(&v_match, "group", &[rt::k(K + 106 /* job */).clone()], &[])?, v_place_job.clone()])?;
            if (!rt::truthy(&v_job) || rt::contains(&rt::g(n::G_SOBER_WORDS), &v_job)?) {
                continue 'l895;
            }
            v_person = rt::b(B::dict, &[self::_a_person(&[v_text.clone(), v_at.clone(), v_who.clone()])?], &[])?;
            if !rt::truthy(&v_person) {
                continue 'l895;
            }
            v_said = rt::strip(&{ let o897 = rt::get(&rt::method(&v_match, "groupdict", &[], &[])?, rt::k(K + 16 /* name */))?; if rt::truthy(&o897) { o897 } else { rt::k(K + 2 /*  */).clone() } })?;
            if (rt::truthy(&v_said) && !rt::truthy(&self::_not_a_name(&[v_said.clone(), V::Bool(false)])?) && rt::truthy(&self::_name_after_a_title(&[v_said.clone()])?) && !rt::contains(&rt::g(n::G__A_WORD_FOR_A_PERSON), &rt::lower(&v_said)?)?) {
                let w898 = self::_tidy(&[v_said.clone()])?;
                rt::set_index(&v_person, rt::k(K + 16 /* name */), w898)?;
            }
            v_entry = 'n899: {             for x900 in rt::iter(&v_found)? {
            let v_seen = x900;
            if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_person.clone()])?) { continue; }
            break 'n899 v_seen.clone();
            }
V::None };
            if rt::is_none(&v_entry) {
                v_entry = rt::b(B::dict, &[v_person.clone()], &[])?;
                let _ = rt::method(&v_found, "append", &[v_entry.clone()], &[])?;
            }
            let _ = rt::method(&v_entry, "setdefault", &[rt::k(K + 106 /* job */).clone(), v_job.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__other_jobs: rt::Sig = rt::Sig { name: "_other_jobs", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The names a line puts between the animal and what it says about it.
///
/// "my dog max is 4" and "our cat biscuit was 12" name the animal in passing, and the word
/// between it and the verb is its name. A word that goes with the animal as a thing ("my dog
/// food is expensive") is the thing, not the name, unless the line then says a fact about the
/// animal itself ("my cat biscuit is 3").
pub fn _names_before_a_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_name = V::Undef;
    v_found = V::list(vec![]);
    'l902: for x901 in rt::iter(&rt::method(&rt::g(n::G_PET_BEFORE_FACT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x901;
        v_name = rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
        if (rt::truthy(&self::_not_a_name(&[v_name.clone(), V::Bool(false)])?) || rt::contains(&rt::g(n::G_NOT_A_NAME_MIDDLE), &rt::lower(&v_name)?)?) {
            continue 'l902;
        }
        if (rt::contains(&rt::g(n::G_PET_COMPOUND), &rt::lower(&v_name)?)? && !rt::truthy(&rt::method(&rt::g(n::G_AFTER_A_PET), "match", &[rt::slice(&v_text, &rt::method(&v_match, "end", &[rt::k(K + 16 /* name */).clone()], &[])?, &V::None, &V::None)?], &[])?)) {
            continue 'l902;
        }
        let _ = rt::method(&v_found, "append", &[V::tuple(vec![rt::method(&v_match, "start", &[rt::k(K + 16 /* name */).clone()], &[])?, v_name.clone()])], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__names_before_a_fact: rt::Sig = rt::Sig { name: "_names_before_a_fact", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The name a line gives to a pet it does not name again: "and her name is Biscuit".
///
/// `lower` also reads the name typed without a capital ("and her name is biscuit"). It is for
/// the caller that already knows there is a pet on record: there the possessive in front of
/// "name" is the whole signal, and the word after it is a name until `_not_a_name` says it is
/// not ("his name is long", "his name is the one i forget").
pub fn pet_name_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_lower = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_name = V::Undef;
    'l904: for x903 in rt::iter(&rt::method(&rt::g(n::G_PET_NAME_ONLY), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x903;
        v_name = { let o906 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o906) { o906 } else { { let o905 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o905) { o905 } else { rt::method(&v_match, "group", &[V::Int(3)], &[])? } } } };
        v_name = if rt::truthy(&v_name) { self::_a_name_for_the_pet(&[v_name.clone(), V::Bool(true)])? } else { V::None };
        if rt::truthy(&v_name) {
            return Ok(v_name.clone());
        }
    }
    if rt::truthy(&v_lower) {
        'l908: for x907 in rt::iter(&rt::method(&rt::g(n::G_PET_NAME_ONLY_LOWER), "finditer", &[v_text.clone()], &[])?)? {
            v_match = x907;
            v_name = self::_a_name_for_the_pet(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?, V::Bool(false)])?;
            if rt::truthy(&v_name) {
                return Ok(v_name.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_pet_name_only: rt::Sig = rt::Sig { name: "pet_name_only", params: &["text", "lower"], positional: 2, vararg: false, kwarg: false };

/// "two cats", "2 dogs", "a couple of rabbits": how many, or 0 when the line does not say.
pub fn _count_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    v_match = rt::method(&rt::g(n::G_PET_COUNT), "search", &[rt::slice(&v_text, &V::None, &v_start, &V::None)?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Int(0));
    }
    v_word = rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
        return Ok(rt::b(B::int, &[v_word.clone()], &[])?);
    }
    return Ok(rt::method(&rt::g(n::G_PET_COUNT_WORDS), "get", &[v_word.clone(), V::Int(0)], &[])?);
}
static SIG__count_before: rt::Sig = rt::Sig { name: "_count_before", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// The animals a corrected line counts: "3 cats", "two dogs" -> [{"animal", "count"}].
///
/// Read through the same pet reader, so "sorry, 3 cats" counts the cat the person already told
/// us about rather than making a second one.
pub fn pet_counts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = self::_pets(&[rt::add(rt::k(K + 271 /* i have  */), &rt::str(&{ let o909 = v_text.clone(); if rt::truthy(&o909) { o909 } else { rt::k(K + 2 /*  */).clone() } }))?, V::Bool(false)])?;
    return Ok(V::list({ let mut l910: Vec<V> = Vec::new();
    for x911 in rt::iter(&v_found)? {
    let v_pet = x911;
    if !rt::truthy(&rt::get(&v_pet, rt::k(K + 190 /* count */))?) { continue; }
    l910.push({ let mut d912 = rt::Dict::default();
rt::dict_put(&mut d912, rt::k(K + 15 /* animal */).clone(), rt::index(&v_pet, rt::k(K + 15 /* animal */))?)?;
rt::dict_put(&mut d912, rt::k(K + 190 /* count */).clone(), rt::index(&v_pet, rt::k(K + 190 /* count */))?)?;
V::dict(d912) });
    }
l910 }));
}
static SIG_pet_counts: rt::Sig = rt::Sig { name: "pet_counts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The names a line lists for the animals it has just counted.
///
/// "two cats, milly and tom" and "two cats called milly and tom" are both two cats; the count is
/// what makes the list a list of names, so "two dogs, a lab and a terrier" stays nameless.
///
/// `most` is for the line whose only count is a plural animal: "my cats are called tom, jerry and
/// bub" names three, and a guess of two there drops Bub - the same wrong fact as reading one name
/// off a line that lists two. So the list is read until the words run out and only the number of
/// names the line really supports is kept.
pub fn _names_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_count = a[1].clone();
    let mut v_most = a[2].clone();
    let mut v_target = V::Undef;
    let mut v_match = V::Undef;
    let mut v_names = V::Undef;
    let mut v_piece = V::Undef;
    if (rt::lt(&v_count, &V::Int(2))? && !rt::truthy(&v_most)) {
        return Ok(V::list(vec![]));
    }
    v_target = if rt::ge(&v_count, &V::Int(2))? { v_count.clone() } else { v_most.clone() };
    v_match = rt::b(B::re_match, &[rt::k(K + 272 /* \\s*(?:(?:are|is|were|was)\\s+)?(?:called|named)\\s+ */).clone(), v_rest.clone(), V::Int(2)], &[])?;
    if rt::truthy(&v_match) {
        v_rest = rt::slice(&v_rest, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
    } else {
        v_match = rt::b(B::re_match, &[rt::k(K + 273 /* \\s*[,:]\\s* */).clone(), v_rest.clone()], &[])?;
        if !rt::truthy(&v_match) {
            return Ok(V::list(vec![]));
        }
        v_rest = rt::slice(&v_rest, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
    }
    v_names = V::list(vec![]);
    'l914: for x913 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 274 /* \\s*(?:,|/|&|\\band\\b)\\s* */).clone(), v_rest.clone()], &[])?)? {
        v_piece = x913;
        v_piece = rt::method(&rt::strip(&v_piece)?, "strip", &[rt::k(K + 275 /* .!? */).clone()], &[])?;
        if (!rt::truthy(&v_piece) || !rt::eq(&V::int(rt::len(&rt::split(&v_piece)?)?), &V::Int(1))) {
            break 'l914;
        }
        if (!rt::truthy(&rt::method(&rt::g(n::G_NAME_WORD), "match", &[v_piece.clone()], &[])?) || rt::contains(&rt::g(n::G_NOT_A_NAME), &rt::lower(&v_piece)?)?) {
            break 'l914;
        }
        let _ = rt::method(&v_names, "append", &[v_piece.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_names)?), &v_target) {
            break 'l914;
        }
    }
    if rt::lt(&v_count, &V::Int(2))? {
        return Ok(if rt::ge(&V::int(rt::len(&v_names)?), &V::Int(2))? { v_names.clone() } else { V::list(vec![]) });
    }
    return Ok(if rt::eq(&V::int(rt::len(&v_names)?), &v_count) { v_names.clone() } else { V::list(vec![]) });
}
static SIG__names_after: rt::Sig = rt::Sig { name: "_names_after", params: &["rest", "count", "most"], positional: 3, vararg: false, kwarg: false };

/// True when the animal at this position belongs to somebody else, or to nobody.
pub fn _not_their_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_end = a[2].clone();
    let mut v_before = V::Undef;
    v_before = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(40))?], &[])?, &v_start, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G_KIN_OWNER), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OWN_ANIMAL), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OURS_ANOTHER), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_OWNER_OF), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWNER_OF_PLAIN), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_LIVES_ELSEWHERE), "match", &[rt::slice(&v_text, &v_end, &rt::add(&v_end, &V::Int(40))?, &V::None)?], &[])?))));
}
static SIG__not_their_animal: rt::Sig = rt::Sig { name: "_not_their_animal", params: &["text", "start", "end"], positional: 3, vararg: false, kwarg: false };

/// The parts of a line where the animal belongs to another person.
pub fn _someone_elses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_spans = V::Undef;
    let mut v_match = V::Undef;
    let mut v_end = V::Undef;
    v_spans = V::list(vec![]);
    'l916: for x915 in rt::iter(&rt::method(&rt::g(n::G_OTHER_PET), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x915;
        v_end = rt::b(B::re_search, &[rt::k(K + 276 /* [.!?;] */).clone(), rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
        let _ = rt::method(&v_spans, "append", &[V::tuple(vec![rt::method(&v_match, "end", &[], &[])?, if rt::truthy(&v_end) { rt::add(&rt::method(&v_match, "end", &[], &[])?, &rt::method(&v_end, "start", &[], &[])?)? } else { V::int(rt::len(&v_text)?) }])], &[])?;
    }
    return Ok(v_spans.clone());
}
static SIG__someone_elses: rt::Sig = rt::Sig { name: "_someone_elses", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The people this line is about. "my parents evening" is an evening, not the people in it.
///
/// A relation word names someone when it stands on its own in the clause ("my parents are
/// coming", "my son's allergy", "I saw my mum"): what gives it away is a noun straight after it.
pub fn _people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_said_possessive = V::Undef;
    let mut v_words = V::Undef;
    let mut v_next_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_inlaw = V::Undef;
    v_found = V::list(vec![]);
    'l918: for x917 in rt::iter(&rt::g(n::G_RELATIONS))? {
        v_relation = x917;
        'l920: for x919 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 189 /* \\b */), &v_relation)?, rt::k(K + 277 /* s?\\b */))?, v_text.clone(), V::Int(2)], &[])?)? {
            v_match = x919;
            v_after = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
            v_said_possessive = { let o921 = rt::method(&v_after, "startswith", &[rt::k(K + 128 /* 's */).clone()], &[])?; if rt::truthy(&o921) { o921 } else { rt::method(&v_after, "startswith", &[rt::k(K + 278 /* s' */).clone()], &[])? } };
            if rt::truthy(&v_said_possessive) {
                v_after = rt::slice(&rt::index(&rt::method(&v_after, "split", &[rt::k(K + 98 /* ' */).clone(), V::Int(1)], &[])?, &V::Int(1))?, &V::Int(1), &V::None, &V::None)?;
            }
            if rt::truthy(&rt::method(&rt::g(n::G_IN_LAW_AFTER), "match", &[v_after.clone()], &[])?) {
                let _ = rt::method(&v_found, "append", &[rt::add(&v_relation, rt::k(K + 279 /*  in law */))?], &[])?;
                break 'l920;
            }
            v_words = V::list({ let mut l922: Vec<V> = Vec::new();
            for x923 in rt::iter(&rt::split(&v_after)?)? {
            let v_word = x923;
            l922.push(rt::method(&v_word, "strip", &[rt::k(K + 280 /* .,!?;:' */).clone()], &[])?);
            }
l922 });
            v_words = V::list({ let mut l924: Vec<V> = Vec::new();
            for x925 in rt::iter(&v_words)? {
            let v_word = x925;
            if !rt::truthy(&v_word) { continue; }
            l924.push(v_word.clone());
            }
l924 });
            v_next_word = if rt::truthy(&v_words) { rt::lower(&rt::index(&v_words, &V::Int(0))?)? } else { rt::k(K + 2 /*  */).clone() };
            if rt::contains(&rt::g(n::G_COMPOUND_AFTER), &v_next_word)? {
                if !((rt::truthy(&rt::method(&rt::lower(&rt::str(&rt::method(&v_match, "group", &[V::Int(0)], &[])?))?, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) || rt::truthy(&v_said_possessive)) && rt::contains(&rt::g(n::G_COMPOUND_THAT_IS_THEIRS), &v_next_word)?) {
                    continue 'l920;
                }
            }
            v_before = self::_the_clause_before(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?, V::Int(4)])?;
            if (rt::truthy(&rt::method(&rt::g(n::G_SOMEONE_ELSE_HAS), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_RELATION_OWNED), "search", &[v_before.clone()], &[])?)) {
                continue 'l920;
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_SELF_AS_A_ROLE), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) && rt::truthy(&self::is_a_judgement(&[v_text.clone()])?)) {
                continue 'l920;
            }
            v_inlaw = rt::b(B::re_match, &[rt::k(K + 281 /* \\s+in\\s+laws?\\b */).clone(), v_after.clone(), V::Int(2)], &[])?;
            let _ = rt::method(&v_found, "append", &[rt::add(&v_relation, &if rt::truthy(&v_inlaw) { rt::add(rt::k(K + 1 /*   */), &rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_inlaw, "group", &[V::Int(0)], &[])?)?], &[])?)? } else { rt::k(K + 2 /*  */).clone() })?], &[])?;
            break 'l920;
        }
    }
    return Ok(v_found.clone());
}
static SIG__people: rt::Sig = rt::Sig { name: "_people", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks rather than tells: "what car do i drive" is not "i drive a focus".
pub fn _a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::strip(&rt::str(&{ let o926 = v_text.clone(); if rt::truthy(&o926) { o926 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G_OPENS_AN_ASK), "match", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o927 = rt::method(&v_low, "endswith", &[rt::k(K + 80 /* ? */).clone()], &[])?; if !rt::truthy(&o927) { o927 } else { V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_TELLS_ABOUT), "match", &[v_low.clone()], &[])?)) } });
}
static SIG__a_question: rt::Sig = rt::Sig { name: "_a_question", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the person says they have, by the name of the thing: {"car": "Ford Fiesta"}.
///
/// Only a line that names a thing and its make or model is read - "my car is a ford fiesta",
/// "i drive a ford focus", "i've got an iphone 13" - and only for the closed list of things
/// people name that way. A line that asks is not a statement of one, so "what car do i drive"
/// files nothing, and a word that is not a make files nothing either.
pub fn _owns(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    let mut v_value = V::Undef;
    if (!rt::truthy(&v_text) || rt::truthy(&self::_a_question(&[v_text.clone()])?)) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_found = V::dict(rt::Dict::default());
    'l931: for x930 in rt::iter(&rt::method(&rt::g(n::G_OWNED_VALUE), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x930;
        v_thing = rt::lower(&{ let o933 = rt::method(&v_match, "group", &[rt::k(K + 12 /* thing */).clone()], &[])?; if rt::truthy(&o933) { o933 } else { { let o932 = rt::method(&v_match, "group", &[rt::k(K + 282 /* thing2 */).clone()], &[])?; if rt::truthy(&o932) { o932 } else { rt::k(K + 2 /*  */).clone() } } } })?;
        v_said = { let o937 = rt::method(&v_match, "group", &[rt::k(K + 87 /* value */).clone()], &[])?; if rt::truthy(&o937) { o937 } else { { let o936 = rt::method(&v_match, "group", &[rt::k(K + 285 /* value2 */).clone()], &[])?; if rt::truthy(&o936) { o936 } else { { let o935 = rt::method(&v_match, "group", &[rt::k(K + 284 /* value3 */).clone()], &[])?; if rt::truthy(&o935) { o935 } else { { let o934 = rt::method(&v_match, "group", &[rt::k(K + 283 /* value4 */).clone()], &[])?; if rt::truthy(&o934) { o934 } else { rt::k(K + 2 /*  */).clone() } } } } } } } };
        if (!rt::truthy(&v_thing) && rt::truthy(&rt::method(&v_match, "group", &[rt::k(K + 283 /* value4 */).clone()], &[])?)) {
            v_thing = self::_the_thing_of(&[rt::method(&v_match, "group", &[rt::k(K + 283 /* value4 */).clone()], &[])?])?;
        }
        if !rt::truthy(&v_thing) {
            v_thing = rt::method(&{ let mut d938 = rt::Dict::default();
rt::dict_put(&mut d938, rt::k(K + 286 /* drive */).clone(), rt::k(K + 287 /* car */).clone())?;
rt::dict_put(&mut d938, rt::k(K + 288 /* ride */).clone(), rt::k(K + 289 /* bike */).clone())?;
V::dict(d938) }, "get", &[rt::lower(&{ let o939 = rt::method(&v_match, "group", &[rt::k(K + 205 /* verb */).clone()], &[])?; if rt::truthy(&o939) { o939 } else { rt::k(K + 2 /*  */).clone() } })?, rt::k(K + 2 /*  */).clone()], &[])?;
        }
        v_thing = rt::method(&v_thing, "replace", &[rt::k(K + 157 /* - */).clone(), rt::k(K + 1 /*   */).clone()], &[])?;
        if (!rt::contains(&rt::g(n::G_OWNED), &v_thing)? || rt::contains(&v_found, &v_thing)?) {
            continue 'l931;
        }
        v_value = self::_the_model(&[v_said.clone(), v_thing.clone()])?;
        if rt::truthy(&v_value) {
            let w940 = v_value.clone();
            rt::set_index(&v_found, &v_thing, w940)?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__owns: rt::Sig = rt::Sig { name: "_owns", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing a make belongs to: "i have a ford fiesta" names a car without saying so.
pub fn _the_thing_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_family = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 290 /* [A-Za-z0-9][A-Za-z0-9'+-]* */).clone(), rt::str(&{ let o941 = v_value.clone(); if rt::truthy(&o941) { o941 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    v_family = if rt::truthy(&v_words) { rt::index(&{ let o942 = rt::get(&rt::g(n::G_OWNED_MAKES), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?; if rt::truthy(&o942) { o942 } else { rt::k(K + 291).clone() } }, &V::Int(0))? } else { V::None };
    return Ok(rt::method(&{ let mut d943 = rt::Dict::default();
rt::dict_put(&mut d943, rt::k(K + 287 /* car */).clone(), rt::k(K + 287 /* car */).clone())?;
rt::dict_put(&mut d943, rt::k(K + 292 /* phone */).clone(), rt::k(K + 292 /* phone */).clone())?;
rt::dict_put(&mut d943, rt::k(K + 289 /* bike */).clone(), rt::k(K + 289 /* bike */).clone())?;
rt::dict_put(&mut d943, rt::k(K + 293 /* boiler */).clone(), rt::k(K + 293 /* boiler */).clone())?;
V::dict(d943) }, "get", &[v_family.clone(), rt::k(K + 2 /*  */).clone()], &[])?);
}
static SIG__the_thing_of: rt::Sig = rt::Sig { name: "_the_thing_of", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The make and model out of what followed the article, or "" when it is not one.
///
/// "a ford fiesta and a bike rack" is a Fiesta: the value stops at the word that starts the next
/// clause. "old" and "broken" are what the thing is like, not what it is, and a word that is no
/// make or model is nothing either - "a right state" and "a hard bargain" file nothing, which is
/// what stops the store answering "You drive a Hard Bargain."
pub fn _the_model(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_first = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_make = V::Undef;
    let mut v_model = V::Undef;
    v_words = V::list(vec![]);
    'l946: for x944 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 290 /* [A-Za-z0-9][A-Za-z0-9'+-]* */).clone(), rt::str(&{ let o945 = v_value.clone(); if rt::truthy(&o945) { o945 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)? {
        v_word = x944;
        if (rt::contains(&rt::g(n::G_OWNED_STOP), &rt::lower(&v_word)?)? || rt::eq(&V::int(rt::len(&v_words)?), &V::Int(4))) {
            break 'l946;
        }
        let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
    }
    v_words = self::without_the_moment(&[v_words.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_first = rt::lower(&rt::index(&v_words, &V::Int(0))?)?;
    if rt::contains(&rt::g(n::G_OWNED_NOT_A_MODEL), &v_first)? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_kind = rt::method(&rt::g(n::G_OWNED_KIND), "get", &[rt::lower(&rt::str(&{ let o947 = v_thing.clone(); if rt::truthy(&o947) { o947 } else { rt::k(K + 2 /*  */).clone() } }))?, rt::k(K + 2 /*  */).clone()], &[])?;
    v_make = rt::get(&rt::g(n::G_OWNED_MAKES), &v_first)?;
    if rt::truthy(&v_make) {
        if (rt::truthy(&v_kind) && rt::truthy(&rt::index(&v_make, &V::Int(0))?) && !rt::eq(&rt::index(&v_make, &V::Int(0))?, &v_kind)) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        return Ok(self::_spell_the_model(&[v_words.clone()])?);
    }
    v_model = rt::get(&rt::g(n::G_OWNED_MODELS), &v_first)?;
    if (!rt::truthy(&v_model) || !rt::truthy(&v_kind) || !rt::eq(&rt::index(&v_model, &V::Int(0))?, &v_kind)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(self::_spell_the_model(&[v_words.clone()])?);
}
static SIG__the_model: rt::Sig = rt::Sig { name: "_the_model", params: &["value", "thing"], positional: 2, vararg: false, kwarg: false };

/// The value written the way a name is: "ford fiesta" -> "Ford Fiesta", "bmw" -> "BMW".
pub fn _spell_the_model(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_spelled = V::Undef;
    let mut v_word = V::Undef;
    let mut v_known = V::Undef;
    v_spelled = V::list(vec![]);
    'l949: for x948 in rt::iter(&v_words)? {
        v_word = x948;
        v_known = { let o950 = rt::get(&rt::g(n::G_OWNED_MAKES), &rt::lower(&v_word)?)?; if rt::truthy(&o950) { o950 } else { rt::get(&rt::g(n::G_OWNED_MODELS), &rt::lower(&v_word)?)? } };
        let _ = rt::method(&v_spelled, "append", &[if rt::truthy(&v_known) { rt::index(&v_known, &V::Int(1))? } else { rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)? }], &[])?;
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_spelled.clone()], &[])?);
}
static SIG__spell_the_model: rt::Sig = rt::Sig { name: "_spell_the_model", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the word after "we named the cat ..." is the name and not the rest of a sentence.
///
/// A name is a word the line gives the animal: "after my grandma" is who it was named *after*,
/// "in for dinner" is where it was called, and "him" is the animal itself.
pub fn _a_name_given_by_the_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_word = rt::strip(&rt::str(&{ let o951 = v_word.clone(); if rt::truthy(&o951) { o951 } else { rt::k(K + 2 /*  */).clone() } }))?;
    v_low = rt::lower(&v_word)?;
    if (rt::contains(&rt::g(n::G_NOT_A_NAME), &v_low)? || rt::contains(&rt::g(n::G_NOT_THE_VERB_NAME), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_PRONOUN_NAME), &v_low)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NAME_WORD), "match", &[v_word.clone()], &[])?)));
}
static SIG__a_name_given_by_the_verb: rt::Sig = rt::Sig { name: "_a_name_given_by_the_verb", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether two names for a kind of animal are the same animal.
pub fn _the_same_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    return Ok(V::Bool(rt::eq(&rt::method(&rt::g(n::G_GROWN_UP), "get", &[v_one.clone(), v_one.clone()], &[])?, &rt::method(&rt::g(n::G_GROWN_UP), "get", &[v_other.clone(), v_other.clone()], &[])?)));
}
static SIG__the_same_animal: rt::Sig = rt::Sig { name: "_the_same_animal", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// The record, with the breed the line named kept beside the kind of animal it is.
///
/// The store compares one pet with another by `animal` ("my dog" and "my greyhound" are the same
/// dog), so the kind is what goes there; the breed is what lets a reply say the word they used.
pub fn _with_the_breed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pet = a[0].clone();
    let mut v_breed = a[1].clone();
    if rt::truthy(&v_breed) {
        let w952 = v_breed.clone();
        rt::set_index(&v_pet, rt::k(K + 294 /* breed */), w952)?;
    }
    return Ok(v_pet.clone());
}
static SIG__with_the_breed: rt::Sig = rt::Sig { name: "_with_the_breed", params: &["pet", "breed"], positional: 2, vararg: false, kwarg: false };

/// The animals a line introduces, with the names it gives them.
///
/// A question names no pet: "what is my dog called?" asks, and storing a second, nameless "dog"
/// from it would make the recall read "dog and dog". A question gives no name either: the
/// lowercase "again" in "what's my dog called again?" is not a name.
pub fn _pets(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_theirs = V::Undef;
    let mut v_names = V::Undef;
    let mut v_named_at = V::Undef;
    let mut v_animals = V::Undef;
    let mut v_one_of_the_group = V::Undef;
    let v_match = rt::cell(V::Undef);
    let mut v_breed = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_after = V::Undef;
    let mut v_beside = V::Undef;
    let mut v_closest = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_one_animal = V::Undef;
    let mut v_index = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_before = V::Undef;
    let mut v_second = V::Undef;
    let mut v_compound_they_have = V::Undef;
    let mut v_named = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_coming = V::Undef;
    let mut v_count = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_listed = V::Undef;
    let mut v_name = V::Undef;
    let mut v_position = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_age = V::Undef;
    v_theirs = self::_someone_elses(&[v_text.clone()])?;
    v_names = V::list({ let mut l953: Vec<V> = Vec::new();
    for x954 in rt::iter(&rt::method(&rt::g(n::G_PET_NAME), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x954;
    l953.push(V::tuple(vec![self::_name_at(&[v_match.clone()])?, self::_with_title(&[v_match.clone()])?]));
    }
l953 });
    let z955 = V::list({ let mut l956: Vec<V> = Vec::new();
    for x957 in rt::iter(&rt::method(&rt::g(n::G_PET_VERB_NAME), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x957;
    if !(rt::truthy(&self::_a_name_given_by_the_verb(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?])?) && !rt::contains(&rt::g(n::G_NOT_THEIR_DETERMINER), &rt::lower(&{ let o958 = rt::method(&v_match, "group", &[rt::k(K + 295 /* whose */).clone()], &[])?; if rt::truthy(&o958) { o958 } else { rt::k(K + 2 /*  */).clone() } })?)?) { continue; }
    l956.push(V::tuple(vec![self::_name_at(&[v_match.clone()])?, self::_with_title(&[v_match.clone()])?]));
    }
l956 });
    rt::iadd(&mut v_names, &z955)?;
    let z959 = V::list({ let mut l960: Vec<V> = Vec::new();
    for x961 in rt::iter(&rt::method(&rt::g(n::G_PET_PRONOUN_NAME), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x961;
    if !rt::truthy(&self::_a_name_given_by_the_verb(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?) { continue; }
    l960.push(V::tuple(vec![rt::method(&v_match, "start", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(1)], &[])?]));
    }
l960 });
    rt::iadd(&mut v_names, &z959)?;
    let z962 = V::list({ let mut l963: Vec<V> = Vec::new();
    for x964 in rt::iter(&self::_names_before_a_fact(&[v_text.clone()])?)? {
    let v_found = x964;
    if !!rt::contains(&V::list({ let mut l965: Vec<V> = Vec::new();
    for x966 in rt::iter(&v_names)? {
    let u967 = rt::unpack(&x966, 2)?;
    let v__ = u967[0].clone();
    let v_name = u967[1].clone();
    l965.push(v_name.clone());
    }
l965 }), &rt::index(&v_found, &V::Int(1))?)? { continue; }
    l963.push(v_found.clone());
    }
l963 });
    rt::iadd(&mut v_names, &z962)?;
    let z968 = V::list({ let mut l969: Vec<V> = Vec::new();
    for x970 in rt::iter(&rt::method(&rt::g(n::G_PET_IS_NAME), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x970;
    if !!rt::contains(&V::list({ let mut l971: Vec<V> = Vec::new();
    for x972 in rt::iter(&v_names)? {
    let u973 = rt::unpack(&x972, 2)?;
    let v__ = u973[0].clone();
    let v_name = u973[1].clone();
    l971.push(v_name.clone());
    }
l971 }), &self::_with_title(&[v_match.clone()])?)? { continue; }
    l969.push(V::tuple(vec![self::_name_at(&[v_match.clone()])?, self::_with_title(&[v_match.clone()])?]));
    }
l969 });
    rt::iadd(&mut v_names, &z968)?;
    let z974 = V::list({ let mut l975: Vec<V> = Vec::new();
    for x976 in rt::iter(&rt::method(&rt::g(n::G_PET_POSSESSIVE_NAME), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x976;
    if !(rt::truthy(&self::_a_name_for_the_pet(&[rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?, V::Bool(false)])?) && !rt::contains(&V::list({ let mut l977: Vec<V> = Vec::new();
    for x978 in rt::iter(&v_names)? {
    let u979 = rt::unpack(&x978, 2)?;
    let v__ = u979[0].clone();
    let v_name = u979[1].clone();
    l977.push(v_name.clone());
    }
l977 }), &self::_with_title(&[v_match.clone()])?)?) { continue; }
    l975.push(V::tuple(vec![rt::method(&v_match, "start", &[rt::k(K + 16 /* name */).clone()], &[])?, self::_with_title(&[v_match.clone()])?]));
    }
l975 });
    rt::iadd(&mut v_names, &z974)?;
    let z980 = V::list({ let mut l981: Vec<V> = Vec::new();
    for x982 in rt::iter(&rt::method(&rt::g(n::G_PET_APPOSITIVE), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x982;
    if !rt::truthy(&self::_names_it_aside(&[v_match.clone(), v_text.clone()])?) { continue; }
    l981.push(V::tuple(vec![rt::method(&v_match, "start", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(1)], &[])?]));
    }
l981 });
    rt::iadd(&mut v_names, &z980)?;
    v_names = V::list({ let mut l983: Vec<V> = Vec::new();
    for x984 in rt::iter(&v_names)? {
    let u985 = rt::unpack(&x984, 2)?;
    let v_position = u985[0].clone();
    let v_name = u985[1].clone();
    if !!rt::contains(&rt::g(n::G_NOT_A_NAME), &rt::lower(&v_name)?)? { continue; }
    l983.push(V::tuple(vec![v_position.clone(), v_name.clone()]));
    }
l983 });
    let _ = rt::method(&v_names, "sort", &[], &[])?;
    if rt::truthy(&v_question) {
        v_names = V::list({ let mut l986: Vec<V> = Vec::new();
        for x987 in rt::iter(&v_names)? {
        let u988 = rt::unpack(&x987, 2)?;
        let v_position = u988[0].clone();
        let v_name = u988[1].clone();
        if !rt::truthy(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { continue; }
        l986.push(V::tuple(vec![v_position.clone(), v_name.clone()]));
        }
l986 });
    }
    v_named_at = V::set({ let mut t989 = rt::Set::default();
    for x990 in rt::iter(&v_names)? {
    let u991 = rt::unpack(&x990, 2)?;
    let v_position = u991[0].clone();
    let v__ = u991[1].clone();
    let y989 = v_position.clone();
    rt::set_put(&mut t989, y989)?;
    }
t989 });
    v_animals = V::list({ let mut l992: Vec<V> = Vec::new();
    for x993 in rt::iter(&rt::method(&rt::g(n::G_PETS), "finditer", &[v_text.clone()], &[])?)? {
    let v_match = x993;
    if !(!{ let mut r994 = false;
    'g994: for x995 in rt::iter(&v_theirs)? {
    let u996 = rt::unpack(&x995, 2)?;
    let v_start = u996[0].clone();
    let v_stop = u996[1].clone();
    if { let c997_0 = v_start.clone(); let c997_1 = rt::method(&v_match, "start", &[], &[])?; rt::le(&c997_0, &c997_1)? && { let c997_2 = v_stop.clone(); rt::lt(&c997_1, &c997_2)? } } { r994 = true; break 'g994; }
    }
r994 } && !rt::contains(&v_named_at, &rt::method(&v_match, "start", &[], &[])?)?) { continue; }
    l992.push(V::list(vec![rt::method(&v_match, "start", &[], &[])?, rt::method(&v_match, "end", &[], &[])?, rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, rt::k(K + 2 /*  */).clone()]));
    }
l992 });
    v_one_of_the_group = rt::b(B::set, &[], &[])?;
    'l999: for x998 in rt::iter(&rt::method(&rt::g(crate::understanding::breeds::n::G_BREED_RE), "finditer", &[v_text.clone()], &[])?)? {
        v_match.set(x998);
        if { let mut r1000 = false;
        'g1000: for x1001 in rt::iter(&v_theirs)? {
        let u1002 = rt::unpack(&x1001, 2)?;
        let v_start = u1002[0].clone();
        let v_stop = u1002[1].clone();
        if { let c1003_0 = v_start.clone(); let c1003_1 = rt::method(&v_match.get(), "start", &[], &[])?; rt::le(&c1003_0, &c1003_1)? && { let c1003_2 = v_stop.clone(); rt::lt(&c1003_1, &c1003_2)? } } { r1000 = true; break 'g1000; }
        }
r1000 } {
            continue 'l999;
        }
        if rt::contains(&v_named_at, &rt::method(&v_match.get(), "start", &[], &[])?)? {
            continue 'l999;
        }
        v_breed = crate::understanding::breeds::the_breed_named(&[rt::method(&v_match.get(), "group", &[V::Int(0)], &[])?])?;
        v_kind = rt::method(&rt::g(crate::understanding::breeds::n::G_BREED_KIND), "get", &[v_breed.clone(), rt::k(K + 2 /*  */).clone()], &[])?;
        if !rt::truthy(&v_kind) {
            continue 'l999;
        }
        if !rt::truthy(&crate::understanding::breeds::a_frame_before(&[v_text.clone(), rt::method(&v_match.get(), "start", &[], &[])?])?) {
            continue 'l999;
        }
        v_after = rt::b(B::re_match, &[rt::k(K + 296 /* [\\s-]*([a-z]+) */).clone(), rt::slice(&v_text, &rt::method(&v_match.get(), "end", &[], &[])?, &rt::add(&rt::method(&v_match.get(), "end", &[], &[])?, &V::Int(24))?, &V::None)?], &[])?;
        if (rt::truthy(&v_after) && rt::contains(&rt::g(crate::understanding::breeds::n::G_NOT_A_CREATURE_NEXT), &rt::lower(&rt::method(&v_after, "group", &[V::Int(1)], &[])?)?)?) {
            continue 'l999;
        }
        v_beside = V::list({ let mut l1004: Vec<V> = Vec::new();
        for x1005 in rt::iter(&v_animals)? {
        let v_entry = x1005;
        if !(rt::truthy(&self::_the_same_animal(&[rt::index(&v_entry, &V::Int(2))?, v_kind.clone()])?) && rt::le(&rt::b(B::abs, &[rt::sub(&rt::index(&v_entry, &V::Int(0))?, &rt::method(&v_match.get(), "start", &[], &[])?)?], &[])?, &V::Int(40))?) { continue; }
        l1004.push(v_entry.clone());
        }
l1004 });
        if rt::truthy(&v_beside) {
            v_closest = rt::b(B::min, &[v_beside.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["entry"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_match = v_match.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
            let _depth = rt::enter()?;
            let mut v_entry = a[0].clone();
            Ok(rt::b(B::abs, &[rt::sub(&rt::index(&v_entry, &V::Int(0))?, &rt::method(&rt::bound(&v_match.get(), "match")?, "start", &[], &[])?)?], &[])?)
}) })])?;
            if !rt::truthy(&rt::index(&v_closest, &V::Int(3))?) {
                let w1006 = v_breed.clone();
                rt::set_index(&v_closest, &V::Int(3), w1006)?;
                if rt::gt(&self::_count_before(&[v_text.clone(), rt::index(&v_closest, &V::Int(0))?])?, &V::Int(1))? {
                    let _ = rt::method(&v_one_of_the_group, "add", &[rt::index(&v_closest, &V::Int(0))?], &[])?;
                }
            }
            continue 'l999;
        }
        let _ = rt::method(&v_animals, "append", &[V::list(vec![rt::method(&v_match.get(), "start", &[], &[])?, rt::method(&v_match.get(), "end", &[], &[])?, v_kind.clone(), v_breed.clone()])], &[])?;
    }
    let _ = rt::method(&v_animals, "sort", &[], &[])?;
    v_pets = V::list(vec![]);
    v_one_animal = V::Bool(rt::eq(&V::int(rt::len(&v_animals)?), &V::Int(1)));
    'l1008: for x1007 in rt::iter(&rt::b(B::enumerate, &[v_animals.clone()], &[])?)? {
        let w1009 = x1007;
        let u1009 = rt::unpack(&w1009, 2)?;
        v_index = u1009[0].clone();
        let w1010 = u1009[1].clone();
        let u1010 = rt::unpack(&w1010, 4)?;
        v_start = u1010[0].clone();
        v_end = u1010[1].clone();
        v_animal = u1010[2].clone();
        v_breed = u1010[3].clone();
        v_limit = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_animals)?))? { rt::index(&rt::index(&v_animals, &rt::add(&v_index, &V::Int(1))?)?, &V::Int(0))? } else { V::int(rt::len(&v_text)?) };
        v_before = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(60))?], &[])?, &v_start, &V::None)?;
        v_second = V::Bool((rt::truthy(&rt::method(&rt::g(n::G_ANOTHER_ANIMAL), "search", &[v_before.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ALSO_HAVE), "search", &[v_before.clone()], &[])?)));
        if rt::truthy(&rt::method(&rt::g(n::G_FOOD_BEFORE), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(30))?], &[])?, &v_start, &V::None)?], &[])?) {
            continue 'l1008;
        }
        if rt::truthy(&crate::memory::taste::said_about(&[v_text.clone(), v_start.clone()])?) {
            continue 'l1008;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_FOOD_AFTER), "match", &[rt::slice(&v_text, &v_end, &rt::add(&v_end, &V::Int(30))?, &V::None)?], &[])?) {
            continue 'l1008;
        }
        v_after = rt::b(B::re_match, &[rt::k(K + 297 /* \\s*([a-z]+)(.{0,40}) */).clone(), rt::slice(&v_text, &v_end, &V::None, &V::None)?, V::Int(16)], &[])?;
        v_compound_they_have = V::Bool(false);
        if (rt::truthy(&v_after) && rt::contains(&rt::g(n::G_PET_COMPOUND), &rt::lower(&rt::method(&v_after, "group", &[V::Int(1)], &[])?)?)?) {
            v_named = { let o1011 = rt::method(&rt::g(n::G_THEIR_ANIMAL), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(12))?], &[])?, &v_start, &V::None)?], &[])?; if !rt::truthy(&o1011) { o1011 } else { rt::method(&rt::g(n::G_AFTER_A_PET), "match", &[rt::method(&v_after, "group", &[V::Int(2)], &[])?], &[])? } };
            if !rt::truthy(&v_named) {
                if !rt::truthy(&rt::method(&rt::g(n::G_THEIR_ANIMAL), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(12))?], &[])?, &v_start, &V::None)?], &[])?) {
                    continue 'l1008;
                }
                v_compound_they_have = V::Bool(true);
            }
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NAME_BEFORE), "search", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(12))?], &[])?, &v_start, &V::None)?], &[])?) {
            continue 'l1008;
        }
        if rt::truthy(&self::_not_their_animal(&[v_text.clone(), v_start.clone(), v_end.clone()])?) {
            let _ = rt::method(&v_pets, "append", &[self::_with_the_breed(&[self::_not_theirs(&[v_animal.clone(), v_text.clone(), v_start.clone(), v_end.clone()])?, v_breed.clone()])?], &[])?;
            continue 'l1008;
        }
        v_clause = rt::index(&rt::method(&rt::g(n::G_CLAUSE_EDGE), "split", &[rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(60))?], &[])?, &v_start, &V::None)?], &[])?, &V::Int(-1))?;
        if (rt::truthy(&self::_only_wanted(&[v_text.clone(), v_start.clone(), v_end.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_HAVE), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_WITHOUT_ANIMAL), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NOT_JUST), "search", &[v_clause.clone()], &[])?) || rt::truthy(&self::taken_back_before(&[v_text.clone(), v_start.clone()])?)) {
            let _ = rt::method(&v_pets, "append", &[self::_with_the_breed(&[self::_not_theirs(&[v_animal.clone(), v_text.clone(), v_start.clone(), v_end.clone()])?, v_breed.clone()])?], &[])?;
            continue 'l1008;
        }
        v_coming = self::_coming_home(&[v_text.clone(), v_start.clone()])?;
        v_count = self::_count_before(&[v_text.clone(), v_start.clone()])?;
        v_plural = { let o1012 = V::Bool(rt::lt(&v_count, &V::Int(2))?); if !rt::truthy(&o1012) { o1012 } else { rt::method(&rt::lower(&rt::slice(&v_text, &v_start, &v_end, &V::None)?)?, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])? } };
        v_listed = self::_names_after(&[rt::slice(&v_text, &v_end, &v_limit, &V::None)?, v_count.clone(), if rt::truthy(&v_plural) { rt::g(n::G_MOST_NAMES) } else { V::None }])?;
        if rt::truthy(&v_compound_they_have) {
            v_listed = V::list(vec![]);
        }
        if rt::truthy(&v_question) {
            v_listed = V::list({ let mut l1013: Vec<V> = Vec::new();
            for x1014 in rt::iter(&v_listed)? {
            let v_name = x1014;
            if !rt::truthy(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { continue; }
            l1013.push(v_name.clone());
            }
l1013 });
        }
        if rt::truthy(&v_listed) {
            let _ = rt::method(&v_pets, "extend", &[rt::generator({ let mut l1015: Vec<V> = Vec::new();
            for x1016 in rt::iter(&v_listed)? {
            let v_name = x1016;
            l1015.push(self::_with_the_breed(&[{ let mut d1017 = rt::Dict::default();
rt::dict_put(&mut d1017, rt::k(K + 15 /* animal */).clone(), v_animal.clone())?;
rt::dict_put(&mut d1017, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
rt::dict_update(&mut d1017, &if rt::truthy(&v_coming) { { let mut d1018 = rt::Dict::default();
rt::dict_put(&mut d1018, rt::k(K + 298 /* coming */).clone(), V::Bool(true))?;
V::dict(d1018) } } else { V::dict(rt::Dict::default()) })?;
V::dict(d1017) }, v_breed.clone()])?);
            }
l1015 })], &[])?;
            'l1021: for x1020 in rt::iter(&v_listed)? {
                v_name = x1020;
                if rt::contains(&v_names, &v_name)? {
                    let _ = rt::method(&v_names, "remove", &[v_name.clone()], &[])?;
                }
            }
            continue 'l1008;
        }
        v_name = V::None;
        'l1023: for x1022 in rt::iter(&rt::b(B::list, &[v_names.clone()], &[])?)? {
            let w1024 = x1022;
            let u1024 = rt::unpack(&w1024, 2)?;
            v_position = u1024[0].clone();
            v_candidate = u1024[1].clone();
            if { let c1025_0 = v_end.clone(); let c1025_1 = v_position.clone(); rt::le(&c1025_0, &c1025_1)? && { let c1025_2 = v_limit.clone(); rt::lt(&c1025_1, &c1025_2)? } } {
                v_name = v_candidate.clone();
                let _ = rt::method(&v_names, "remove", &[V::tuple(vec![v_position.clone(), v_candidate.clone()])], &[])?;
                break 'l1023;
            }
        }
        if (rt::truthy(&v_question) && !rt::truthy(&v_name)) {
            if rt::is_none(&rt::method(&rt::g(n::G_PET_APPOSITIVE), "search", &[rt::slice(&v_text, &v_start, &v_limit, &V::None)?], &[])?) {
                continue 'l1008;
            }
        }
        if (!rt::truthy(&v_name) && rt::gt(&v_count, &V::Int(0))?) {
            v_pet = { let mut d1026 = rt::Dict::default();
rt::dict_put(&mut d1026, rt::k(K + 15 /* animal */).clone(), v_animal.clone())?;
rt::dict_put(&mut d1026, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
rt::dict_put(&mut d1026, rt::k(K + 190 /* count */).clone(), v_count.clone())?;
V::dict(d1026) };
        } else {
            v_pet = { let mut d1027 = rt::Dict::default();
rt::dict_put(&mut d1027, rt::k(K + 15 /* animal */).clone(), v_animal.clone())?;
rt::dict_put(&mut d1027, rt::k(K + 16 /* name */).clone(), v_name.clone())?;
V::dict(d1027) };
        }
        if rt::truthy(&v_coming) {
            let w1028 = V::Bool(true);
            rt::set_index(&v_pet, rt::k(K + 298 /* coming */), w1028)?;
        }
        v_age = self::_pet_age(&[rt::slice(&v_text, &v_end, &v_limit, &V::None)?])?;
        if (!rt::truthy(&v_age) && rt::truthy(&v_one_animal) && !rt::truthy(&rt::get(&v_pet, rt::k(K + 190 /* count */))?)) {
            v_age = self::_pet_age_tail(&[rt::slice(&v_text, &v_end, &v_limit, &V::None)?])?;
        }
        if rt::truthy(&v_age) {
            let w1029 = rt::index(&v_age, &V::Int(0))?;
            rt::set_index(&v_pet, rt::k(K + 52 /* age */), w1029)?;
            if rt::truthy(&rt::index(&v_age, &V::Int(1))?) {
                let w1030 = rt::index(&v_age, &V::Int(1))?;
                rt::set_index(&v_pet, rt::k(K + 64 /* unit */), w1030)?;
            }
        }
        if rt::truthy(&v_second) {
            let w1031 = V::Bool(true);
            rt::set_index(&v_pet, rt::k(K + 299 /* another */), w1031)?;
        }
        if (rt::truthy(&v_breed) && rt::contains(&v_one_of_the_group, &v_start)?) {
            let w1032 = V::Bool(true);
            rt::set_index(&v_pet, rt::k(K + 300 /* breed_of_one */), w1032)?;
        }
        let _ = rt::method(&v_pets, "append", &[self::_with_the_breed(&[v_pet.clone(), v_breed.clone()])?], &[])?;
    }
    return Ok(v_pets.clone());
}
static SIG__pets: rt::Sig = rt::Sig { name: "_pets", params: &["text", "question"], positional: 2, vararg: false, kwarg: false };

/// The age said after the animal's own description, or None: "hes a labrador, 9".
///
/// Read only where the line gave one animal (`one_animal` in `_pets`), because with two a
/// figure cannot say which one it is. `unit` is kept the way `_pet_age` keeps it, so "shes a
/// tabby, 6 months" is a kitten and not a six-year-old cat.
pub fn _pet_age_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_unit = V::Undef;
    v_match = rt::method(&rt::g(n::G_PET_AGE_TAIL), "match", &[rt::str(&{ let o1033 = v_after.clone(); if rt::truthy(&o1033) { o1033 } else { rt::k(K + 2 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
    if !{ let c1034_0 = V::Int(0); let c1034_1 = v_age.clone(); rt::lt(&c1034_0, &c1034_1)? && { let c1034_2 = V::Int(40); rt::le(&c1034_1, &c1034_2)? } } {
        return Ok(V::None);
    }
    v_unit = rt::lower(&rt::str(&{ let o1035 = rt::method(&v_match, "group", &[rt::k(K + 64 /* unit */).clone()], &[])?; if rt::truthy(&o1035) { o1035 } else { rt::k(K + 2 /*  */).clone() } }))?;
    return Ok(V::tuple(vec![v_age.clone(), if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 65 /* month */).clone()], &[])?) { rt::k(K + 66 /* months */).clone() } else { if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 301 /* week */).clone()], &[])?) { rt::k(K + 230 /* weeks */).clone() } else { rt::k(K + 2 /*  */).clone() } }]));
}
static SIG__pet_age_tail: rt::Sig = rt::Sig { name: "_pet_age_tail", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// How old the animal is, when the words right after it say so, or None.
///
/// A kitten or a puppy is often given in months, so the unit is kept: "4 months" is an age of
/// four months, and reading it as four years says something about the animal that is not true.
pub fn _pet_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_age = V::Undef;
    let mut v_unit = V::Undef;
    v_match = { let o1036 = rt::method(&rt::g(n::G_PET_AGE), "match", &[v_rest.clone()], &[])?; if rt::truthy(&o1036) { o1036 } else { rt::method(&rt::g(n::G_PET_AGE_BARE), "match", &[v_rest.clone()], &[])? } };
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
    if !{ let c1037_0 = V::Int(0); let c1037_1 = v_age.clone(); rt::lt(&c1037_0, &c1037_1)? && { let c1037_2 = V::Int(30); rt::le(&c1037_1, &c1037_2)? } } {
        return Ok(V::None);
    }
    v_unit = rt::lower(&{ let o1038 = rt::method(&v_match, "group", &[rt::k(K + 64 /* unit */).clone()], &[])?; if rt::truthy(&o1038) { o1038 } else { rt::k(K + 2 /*  */).clone() } })?;
    if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 65 /* month */).clone()], &[])?) {
        v_unit = rt::k(K + 66 /* months */).clone();
    } else {
        if rt::truthy(&rt::method(&v_unit, "startswith", &[rt::k(K + 301 /* week */).clone()], &[])?) {
            v_unit = rt::k(K + 230 /* weeks */).clone();
        } else {
            v_unit = rt::k(K + 2 /*  */).clone();
        }
    }
    return Ok(V::tuple(vec![v_age.clone(), v_unit.clone()]));
}
static SIG__pet_age: rt::Sig = rt::Sig { name: "_pet_age", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// Whether a word is how someone addresses a person ("mate", "love"), not a pet's name.
pub fn is_addressing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((rt::isa(&v_word, &[B::str]) && rt::contains(&rt::g(n::G_ADDRESSING), &rt::lower(&v_word)?)?)));
}
static SIG_is_addressing: rt::Sig = rt::Sig { name: "is_addressing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the word after the animal in commas names it.
///
/// A word that is not a name at all does not ("our dog, mate, is 4"), but one the person wrote
/// with a capital and then carried the sentence on with does: "our cat, Flower, is old" is a cat
/// called Flower, while "i got a dog, Mate" ends the line and is someone being friendly.
pub fn _names_it_aside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_word = V::Undef;
    v_word = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    if !rt::truthy(&self::_not_a_name(&[v_word.clone(), V::Bool(true)])?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o1039 = rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?; if !rt::truthy(&o1039) { o1039 } else { V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 302 /* [A-Za-z] */).clone(), rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?)) } });
}
static SIG__names_it_aside: rt::Sig = rt::Sig { name: "_names_it_aside", params: &["match", "text"], positional: 2, vararg: false, kwarg: false };

/// Whether a word says how somebody is rather than what they are called.
pub fn _describes_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::str(&{ let o1040 = v_word.clone(); if rt::truthy(&o1040) { o1040 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_low) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_STATE_WORDS), &v_low)? || rt::contains(&rt::g(n::G_DESCRIBING_WORDS), &v_low)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_A_STATE), &v_low)?) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_DIET_WORDS), &v_low)? || rt::contains(&rt::g(n::G_DIET_NAMES), &v_low)? || rt::contains(&rt::g(n::G_DIET_FREE_WORDS), &v_low)? || rt::contains(&rt::g(n::G_SOBER_WORDS), &v_low)?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_ED_NAMES), &v_low)? {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 85 /* ed */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_low)?), &V::Int(3))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r1041 = false;
    'g1041: for x1042 in rt::iter(&rt::g(n::G_DESCRIBING_ENDS))? {
    let v_end = x1042;
    if (rt::truthy(&rt::method(&v_low, "endswith", &[v_end.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_low)?), &rt::add(&V::int(rt::len(&v_end)?), &V::Int(2))?)?) { r1041 = true; break 'g1041; }
    }
r1041 }));
}
static SIG__describes_them: rt::Sig = rt::Sig { name: "_describes_them", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The name a line gives without the naming verb, or "" when the word is something else.
///
/// "my mum is sue" names the mum; "my mum is tired" and "my brother is older" say how they are,
/// and filing "Tired" as a name would be worse than holding nothing at all. The test is the
/// bot's own word list: a word it already knows is the word it is, and a word it does not know
/// - or one typed with a capital, the way a name is written - is the person's name. Tom, Rose
/// and Sam are ordinary words as well as names, so those are read only from a capital.
///
/// `pair` is for a line that gives two of them at once - "my mum and dad are dave and sue", "my
/// kids are ada 7 and sam 4". Two names side by side is the line's own sign that the words are
/// names, so a word the lexicon knows is taken as one there.
pub fn _bare_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_pair = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_low = V::Undef;
    v_said = rt::method(&rt::strip(&rt::str(&{ let o1043 = v_word.clone(); if rt::truthy(&o1043) { o1043 } else { rt::k(K + 2 /*  */).clone() } }))?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?;
    v_low = rt::lower(&v_said)?;
    if !rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 303 /* [a-z][a-z'-]{1,19} */).clone(), v_low.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&self::_not_a_name(&[v_said.clone(), V::Bool(false)])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_WORD_NUMBERS), &v_low)? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_NOT_A_NAME_WORD), &v_low)? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&self::is_a_contraction(&[v_low.clone()])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_low)? || rt::contains(&rt::g(n::G_NAMES_THAT_END_LIKE_A_VERB), &v_low)?) {
        return Ok(self::_tidy(&[self::_finish(&[v_said.clone()])?])?);
    }
    if (!rt::truthy(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && rt::truthy(&self::_describes_them(&[v_low.clone()])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (!rt::truthy(&v_pair) && rt::contains(&rt::g(crate::understanding::normalize::n::G_LEXICON), &v_low)? && !rt::truthy(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(self::_tidy(&[self::_finish(&[v_said.clone()])?])?);
}
static SIG__bare_name: rt::Sig = rt::Sig { name: "_bare_name", params: &["word", "pair"], positional: 2, vararg: false, kwarg: false };

/// Whether a single word could be somebody's name, with nothing else in the line to say so.
///
/// People put a name right with the name and no other words: "no its dave", "i meant dave",
/// "sorry, dave". Nothing in the line says the word is a name, so the word itself has to hold
/// up: one word, not a word the bot reads as language ("fine", "tired", "complicated",
/// "plumber"), and not a month or a day. A word kept as a first name wins even when it is an
/// ordinary word as well ("grace", "hope", "rob"), because that is what those names are.
pub fn a_name_could_be(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&rt::strip(&rt::str(&{ let o1044 = v_word.clone(); if rt::truthy(&o1044) { o1044 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
    if !rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 303 /* [a-z][a-z'-]{1,19} */).clone(), v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_MONTHS), &v_low)? || rt::contains(&rt::g(n::G_DAYS), &v_low)?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_low)? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_NOT_A_PET_NAME), &v_low)? || rt::contains(&rt::g(n::G_NOT_NAMES), &v_low)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_low)?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_STATE_WORDS), &v_low)? || rt::contains(&rt::g(n::G_DESCRIBING_WORDS), &v_low)?) {
        return Ok(V::Bool(false));
    }
    if (!rt::contains(&rt::g(n::G_COMMON_WORDS), &v_low)? && rt::truthy(&rt::method(&v_low, "endswith", &[rt::g(n::G_NOT_A_NAME_ENDINGS)], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_COMMON_WORDS), &v_low)?));
}
static SIG_a_name_could_be: rt::Sig = rt::Sig { name: "a_name_could_be", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a word is a verb with its "not" written on: "isnt", "arent", "didnt".
///
/// "my son isnt" filed a person called Isnt beside the son - "whats my sons name" answered "Your
/// son is called Isnt." - because the word after the relation is read as the name it gives. A
/// verb with its "not" written on is one of the things that word can never be.
pub fn is_a_contraction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_match = V::Undef;
    let mut v_stem = V::Undef;
    v_low = rt::method(&rt::lower(&rt::method(&rt::strip(&rt::str(&{ let o1045 = v_word.clone(); if rt::truthy(&o1045) { o1045 } else { rt::k(K + 2 /*  */).clone() } }))?, "strip", &[rt::k(K + 8 /* .,!?;:'\" */).clone()], &[])?)?, "replace", &[rt::k(K + 97 /* ’ */).clone(), rt::k(K + 98 /* ' */).clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_NEGATED_VERB), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_stem = rt::method(&v_match, "group", &[rt::k(K + 304 /* stem */).clone()], &[])?;
    return Ok(V::Bool((rt::contains(&rt::g(crate::understanding::normalize::n::G_LEXICON), &v_stem)? || rt::contains(&rt::g(crate::understanding::normalize::n::G_LEXICON), &rt::add(&v_stem, rt::k(K + 135 /* e */))?)?)));
}
static SIG_is_a_contraction: rt::Sig = rt::Sig { name: "is_a_contraction", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a word after the comma is one of the things people say about a pet, not a name.
///
/// A word ending in -ly is an adverb far more often than a name ("our dog, friendly, is 4"), so
/// it is turned down. That rule is only safe where the line gives no other sign that the word is
/// a name: in "my daughter Emily is 6" the relation and the verb in front of it already say so,
/// and Emily, Molly, Kelly and Lily are names. `strict_ly=False` is for those shaped lines.
pub fn _not_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_strict_ly = a[1].clone();
    let mut v_low = V::Undef;
    v_low = rt::lower(&v_word)?;
    if (rt::truthy(&self::is_addressing(&[v_word.clone()])?) || rt::contains(&rt::g(n::G_NOT_A_PET_NAME), &v_low)? || rt::contains(&rt::g(n::G_NOT_NAMES), &v_low)? || rt::contains(&rt::g(n::G_NOT_NAMES_EXTRA), &v_low)?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_NOT_A_NAME_EITHER), &v_low)? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_PET_ANIMALS), &v_low)? || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 259 /* [aeiouy] */).clone(), v_low.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_strict_ly) && rt::truthy(&rt::method(&v_low, "endswith", &[rt::k(K + 160 /* ly */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_low)?), &V::Int(4))?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_word_not_a_name(&[v_low.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_fullmatch, &[rt::k(K + 260 /* \\d+ */).clone(), v_low.clone()], &[])?)));
}
static SIG__not_a_name: rt::Sig = rt::Sig { name: "_not_a_name", params: &["word", "strict_ly"], positional: 2, vararg: false, kwarg: false };

/// The words of a plan's object, once the preposition and the article are out of the way.
pub fn _object_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l1046: Vec<V> = Vec::new();
    for x1047 in rt::iter(&rt::b(B::re_findall, &[rt::k(K + 105 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o1048 = v_rest.clone(); if rt::truthy(&o1048) { o1048 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)? {
    let v_w = x1047;
    if !!rt::contains(&rt::g(n::G_ARTICLES), &v_w)? { continue; }
    l1046.push(v_w.clone());
    }
l1046 });
    return Ok(if rt::truthy(&v_words) { V::list({ let mut l1049: Vec<V> = Vec::new();
    for x1050 in rt::iter(&v_words)? {
    let v_w = x1050;
    if !!rt::contains(&rt::g(n::G_PREPOSITIONS), &v_w)? { continue; }
    l1049.push(v_w.clone());
    }
l1049 }) } else { V::list(vec![]) });
}
static SIG__object_words: rt::Sig = rt::Sig { name: "_object_words", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// Whether the rest of a plan is one the verb has to carry.
///
/// Two things say the verb belongs in the plan. The rest opens with a preposition, so on its own
/// it says only what the verb is about: "for a bike" is what the money is for, and "You're
/// planning to for a bike" is not a sentence. Or the verb took a particle of its own ("writing
/// up", "saving up"), which leaves the object needing its verb to mean anything.
pub fn _object_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_first = V::Undef;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    v_first = rt::b(B::re_sub, &[rt::k(K + 305 /* [^a-z] */).clone(), rt::k(K + 2 /*  */).clone(), rt::lower(&rt::index(&rt::split(&v_rest)?, &V::Int(0))?)?], &[])?;
    return Ok(V::Bool(rt::contains(&rt::g(n::G_PREPOSITIONS), &v_first)?));
}
static SIG__object_plan: rt::Sig = rt::Sig { name: "_object_plan", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The verb the plan pattern stopped after, when the plan is that verb and its object.
///
/// "i'm saving up for a bike" keeps "saving up": "for a bike" on its own is what the money is
/// for, not what they are doing. A plan with a thing straight after the verb ("i'm buying a
/// bike") needs no verb, because the thing is the plan.
pub fn _plan_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_rest = a[1].clone();
    let mut v_verb = V::Undef;
    let mut v_words = V::Undef;
    v_verb = rt::method(&rt::method(&rt::g(n::G_PERSON_OPEN), "sub", &[rt::k(K + 2 /*  */).clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[("count", V::Int(1))])?, "strip", &[rt::k(K + 306 /*  . */).clone()], &[])?;
    v_words = rt::split(&v_verb)?;
    if (!rt::truthy(&v_words) || !rt::truthy(&rt::method(&rt::lower(&rt::index(&v_words, &V::Int(0))?)?, "endswith", &[rt::k(K + 123 /* ing */).clone()], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&self::_object_plan(&[v_rest.clone()])?) || rt::contains(&rt::g(n::G_PARTICLES), &rt::lower(&rt::index(&v_words, &V::Int(-1))?)?)?) {
        return Ok(rt::add(&rt::method(&rt::slice(&v_verb, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_verb, &V::Int(1), &V::None, &V::None)?)?);
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__plan_verb: rt::Sig = rt::Sig { name: "_plan_verb", params: &["match", "rest"], positional: 2, vararg: false, kwarg: false };

/// Whether the object of the verb names something, rather than pointing at it.
///
/// "saving up for a bike" names the bike; "saving up for it" and "saving up for the one i saw"
/// name nothing, so there is no plan to keep and no plan to say back.
pub fn _a_plan_has_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_words = V::Undef;
    if !rt::truthy(&self::_object_plan(&[v_rest.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_words = self::_object_words(&[v_rest.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_words) && !rt::contains(&rt::g(n::G_POINTING), &rt::index(&v_words, &V::Int(0))?)?)));
}
static SIG__a_plan_has_a_thing: rt::Sig = rt::Sig { name: "_a_plan_has_a_thing", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// Whether the plan frame at `at` sits in a question rather than in a statement.
///
/// Two ways it does. A wrapper asks for the plan before naming the frame ("remind me what im
/// saving for" was kept as "For" and said back as "You're saving for"), which ASKED_BEFORE
/// reads. Or the clause the frame is in opens with an asking word, which is how the rest of the
/// asks are worded: "how much do i need to save?" left "Save?", "do i need to book?" left
/// "Book?", and "what am i planning?" said "You're planning to save." either way.
pub fn _asks_about_the_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_clause = V::Undef;
    v_before = rt::slice(&v_text, &V::None, &v_at, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G_ASKED_BEFORE), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_clause = rt::index(&rt::method(&rt::g(n::G_PLAN_CLAUSE_BREAK), "split", &[v_before.clone()], &[])?, &V::Int(-1))?;
    v_clause = rt::strip(&rt::method(&rt::g(n::G_PLAN_CLAUSE_OPENER), "sub", &[rt::k(K + 2 /*  */).clone(), rt::strip(&v_clause)?], &[])?)?;
    return Ok(V::Bool((rt::truthy(&v_clause) && rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_clause.clone()], &[])?))));
}
static SIG__asks_about_the_plan: rt::Sig = rt::Sig { name: "_asks_about_the_plan", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// The plan itself: from the verb the pattern stopped after, to the end of its clause.
///
/// "I want to save 480 pounds in 6 months, how much should I put away" states the plan and then
/// asks a question about it: the plan is the part before the comma, and the rest is the ask.
pub fn _plan_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_rest = V::Undef;
    v_rest = rt::method(&rt::slice(&v_text, &v_start, &V::None, &V::None)?, "strip", &[rt::k(K + 307 /*  ,;:- */).clone()], &[])?;
    v_rest = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 308 /* (?<=[.!?])\\s|\\s+(?:but|and then|so)\\s+ */).clone(), v_rest.clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 307 /*  ,;:- */).clone()], &[])?;
    v_rest = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 309).clone(), v_rest.clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 307 /*  ,;:- */).clone()], &[])?;
    if !rt::truthy(&v_rest) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(if rt::truthy(&v_rest) { rt::add(&rt::method(&rt::index(&v_rest, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?)? } else { rt::k(K + 2 /*  */).clone() });
}
static SIG__plan_text: rt::Sig = rt::Sig { name: "_plan_text", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// True when the clause only says how the person is, so a date on it is not a plan.
pub fn _how_they_are(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    v_match = rt::method(&rt::g(n::G_COPULA), "match", &[v_clause.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_OFF_ABSENCE), "search", &[rt::method(&v_match, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_OFF_AHEAD), "search", &[v_clause.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?)?)?, rt::k(K + 1 /*   */))?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 310 /* [^a-z' ] */).clone(), rt::k(K + 1 /*   */).clone(), rt::method(&rt::g(n::G_FUTURE), "sub", &[rt::k(K + 1 /*   */).clone(), v_rest.clone()], &[])?], &[])?;
    v_words = V::list({ let mut l1051: Vec<V> = Vec::new();
    for x1052 in rt::iter(&rt::split(&v_rest)?)? {
    let v_word = x1052;
    if !!rt::contains(&rt::g(n::G_STATE_FILLER), &v_word)? { continue; }
    l1051.push(v_word.clone());
    }
l1051 });
    v_words = V::list({ let mut l1053: Vec<V> = Vec::new();
    for x1054 in rt::iter(&v_words)? {
    let v_word = x1054;
    if !!rt::contains(&rt::g(n::G_STATE_PARTICLE), &v_word)? { continue; }
    l1053.push(v_word.clone());
    }
l1053 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r1057 = true;
    'g1057: for x1058 in rt::iter(&v_words)? {
    let v_word = x1058;
    if !rt::contains(&rt::g(n::G_STATE_WORDS), &v_word)? { r1057 = false; break 'g1057; }
    }
r1057 })));
}
static SIG__how_they_are: rt::Sig = rt::Sig { name: "_how_they_are", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the clause only says how a thing of theirs is, so a date on it is not a plan.
pub fn _how_their_things_are(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_words = V::Undef;
    v_match = rt::method(&rt::g(n::G_THING_COPULA), "match", &[v_clause.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_raw = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?)?;
    if rt::truthy(&rt::method(&rt::g(n::G_AHEAD_OF_THE_THING), "search", &[v_raw.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::add(&rt::add(rt::k(K + 1 /*   */), &v_raw)?, rt::k(K + 1 /*   */))?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 310 /* [^a-z' ] */).clone(), rt::k(K + 1 /*   */).clone(), rt::method(&rt::g(n::G_FUTURE), "sub", &[rt::k(K + 1 /*   */).clone(), v_rest.clone()], &[])?], &[])?;
    v_words = V::list({ let mut l1059: Vec<V> = Vec::new();
    for x1060 in rt::iter(&rt::split(&v_rest)?)? {
    let v_word = x1060;
    if !!rt::contains(&rt::g(n::G_STATE_FILLER), &v_word)? { continue; }
    l1059.push(v_word.clone());
    }
l1059 });
    v_words = V::list({ let mut l1061: Vec<V> = Vec::new();
    for x1062 in rt::iter(&v_words)? {
    let v_word = x1062;
    if !!rt::contains(&rt::g(n::G_STATE_PARTICLE), &v_word)? { continue; }
    l1061.push(v_word.clone());
    }
l1061 });
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r1065 = true;
    'g1065: for x1066 in rt::iter(&v_words)? {
    let v_word = x1066;
    if !(rt::contains(&rt::g(n::G_STATE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_THING_TODAY), &v_word)?) { r1065 = false; break 'g1065; }
    }
r1065 })));
}
static SIG__how_their_things_are: rt::Sig = rt::Sig { name: "_how_their_things_are", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the thing before the day is how that day is, not something they have on it.
///
/// "hot today" and "lovely weather today" are remarks about the day, and the store that kept
/// them as plans said them back as things ahead of the person. Only a thing with no other word
/// in it is a remark: "nice meal out on friday" and "dentist today" have a thing of their own
/// after the words a day is described with are taken out.
pub fn _the_day_described(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_left = V::Undef;
    v_left = V::list({ let mut l1067: Vec<V> = Vec::new();
    for x1068 in rt::iter(&rt::split(&rt::lower(&rt::str(&{ let o1069 = v_thing.clone(); if rt::truthy(&o1069) { o1069 } else { rt::k(K + 2 /*  */).clone() } }))?)?)? {
    let v_word = x1068;
    l1067.push(rt::method(&v_word, "strip", &[rt::k(K + 311 /* ,.!;:'’ */).clone()], &[])?);
    }
l1067 });
    v_left = V::list({ let mut l1070: Vec<V> = Vec::new();
    for x1071 in rt::iter(&v_left)? {
    let v_word = x1071;
    if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_DAY_REMARK_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_DAY_REMARK_GLUE), &v_word)?) { continue; }
    l1070.push(v_word.clone());
    }
l1070 });
    return Ok(V::Bool(!rt::truthy(&v_left)));
}
static SIG__the_day_described: rt::Sig = rt::Sig { name: "_the_day_described", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// The thing named after a day said at the front of the line, "" when the rest is not a thing.
///
/// The clause tells what happens on the day in its own verb ("my course starts", "the boiler
/// service is booked"), so the thing is the clause up to that verb: what is kept is the thing and
/// the day, which is the order every other appointment is kept in.
pub fn _the_thing_said_after_the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    let mut v_day = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_thing = V::Undef;
    if rt::gt(&rt::method(&v_day, "start", &[], &[])?, &V::Int(4))? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_rest = rt::method(&rt::slice(&v_low, &rt::method(&v_day, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 307 /*  ,;:- */).clone()], &[])?;
    v_rest = rt::b(B::re_sub, &[rt::k(K + 312 /* ^(?:on|in|at)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_rest.clone()], &[])?;
    v_kept = V::list(vec![]);
    'l1073: for x1072 in rt::iter(&rt::split(&v_rest)?)? {
        v_word = x1072;
        v_bare = rt::method(&v_word, "strip", &[rt::k(K + 313 /* ,.!;: */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_APPOINTMENT_A_VERB), &v_bare)? || rt::contains(&rt::g(n::G_APPOINTMENT_A_DATE_VERB), &v_bare)?) {
            break 'l1073;
        }
        if (rt::gt(&V::int(rt::len(&v_bare)?), &V::Int(3))? && rt::truthy(&rt::method(&v_bare, "endswith", &[rt::k(K + 85 /* ed */).clone()], &[])?) && !rt::contains(&rt::g(n::G_APPOINTMENT_NOT_A_VERB), &v_bare)?) {
            break 'l1073;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    v_thing = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[v_kept.clone()], &[])?, "strip", &[rt::k(K + 307 /*  ,;:- */).clone()], &[])?;
    v_thing = rt::b(B::re_sub, &[rt::k(K + 314 /* ^(?:the|my|our|a|an)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_thing.clone()], &[])?;
    return Ok(v_thing.clone());
}
static SIG__the_thing_said_after_the_day: rt::Sig = rt::Sig { name: "_the_thing_said_after_the_day", params: &["low", "day"], positional: 2, vararg: false, kwarg: false };

/// The appointment in a line that names a thing and a time and nothing else.
///
/// "dentist at 3 on tuesday" -> "dentist at 3 on tuesday"; "" for every other line, so the
/// plan reader and the deed reader keep every line they had.
pub fn _appointment(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_low = V::Undef;
    let mut v_clock = V::Undef;
    let mut v_day = V::Undef;
    let mut v_after = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_word = V::Undef;
    let mut v_when = V::Undef;
    let mut v_day_text = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_text)?], &[])?, "strip", &[rt::k(K + 315 /*  .,!;:- */).clone()], &[])?;
    v_words = rt::split(&v_said)?;
    if (!rt::truthy(&v_words) || rt::contains(&v_said, rt::k(K + 80 /* ? */))? || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(12))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_low = rt::lower(&v_said)?;
    if rt::truthy(&rt::method(&rt::g(n::G_APPOINTMENT_OWN_SUBJECT), "match", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_APPOINTMENT_PAST), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_NEGATED), "search", &[v_low.clone()], &[])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SECOND_PERSON), "search", &[v_low.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    let p1074_0 = rt::method(&rt::g(n::G_APPOINTMENT_CLOCK), "search", &[v_low.clone()], &[])?;
    let p1074_1 = rt::method(&rt::g(n::G_APPOINTMENT_DAY), "search", &[v_low.clone()], &[])?;
    v_clock = p1074_0;
    v_day = p1074_1;
    if (rt::truthy(&v_clock) && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 316 /* for\\s */).clone(), rt::method(&v_clock, "group", &[V::Int(0)], &[])?, V::Int(2)], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_COUNT_NOT_A_CLOCK), "search", &[rt::slice(&v_low, &V::None, &rt::method(&v_clock, "start", &[], &[])?, &V::None)?], &[])?)) {
        v_clock = V::None;
    }
    if (!rt::truthy(&v_clock) && !rt::truthy(&v_day)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&v_clock) {
        v_after = rt::method(&rt::slice(&v_low, &rt::method(&v_clock, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 317 /*  ,.;:- */).clone()], &[])?;
        if (rt::truthy(&v_after) && !rt::truthy(&rt::b(B::re_match, &[rt::add(&rt::add(rt::k(K + 318 /* ^(?:on\\s+)? */), &rt::getattr(&rt::g(n::G_APPOINTMENT_DAY), "pattern")?)?, rt::k(K + 92 /* $ */))?, v_after.clone(), V::Int(2)], &[])?)) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    v_cut = rt::b(B::min, &[V::list({ let mut l1075: Vec<V> = Vec::new();
    for x1076 in rt::iter(&V::tuple(vec![v_clock.clone(), v_day.clone()]))? {
    let v_m = x1076;
    if !rt::truthy(&v_m) { continue; }
    l1075.push(rt::method(&v_m, "start", &[], &[])?);
    }
l1075 })], &[])?;
    v_thing = rt::method(&rt::slice(&v_low, &V::None, &v_cut, &V::None)?, "strip", &[rt::k(K + 307 /*  ,;:- */).clone()], &[])?;
    v_thing = rt::b(B::re_sub, &[rt::k(K + 319 /* ^(?:the|my|our)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_thing.clone()], &[])?;
    v_thing = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 320 /* \\s+(?:is|at|on|for)$ */).clone(), rt::k(K + 2 /*  */).clone(), v_thing.clone()], &[])?)?;
    if (!rt::truthy(&v_thing) && !rt::is_none(&v_day) && rt::eq(&v_cut, &rt::method(&v_day, "start", &[], &[])?)) {
        v_thing = self::_the_thing_said_after_the_day(&[v_low.clone(), v_day.clone()])?;
    }
    if (!rt::truthy(&v_thing) || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(4))?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&self::_the_day_described(&[v_thing.clone()])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TAKE_BACK_WORDS), "search", &[v_thing.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_APPOINTMENT_NOT_A_THING), &rt::index(&rt::split(&v_thing)?, &V::Int(0))?)? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_APPOINTMENT_CORRECTION), &rt::method(&rt::index(&rt::split(&v_thing)?, &V::Int(0))?, "strip", &[rt::k(K + 321 /* ,.! */).clone()], &[])?)? {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 322 /* [a-z]{3} */).clone(), v_thing.clone()], &[])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l1078: for x1077 in rt::iter(&rt::split(&v_thing)?)? {
        v_word = x1077;
        if (rt::contains(&rt::g(n::G_APPOINTMENT_PAST_VERB), &v_word)? || rt::contains(&rt::g(n::G_APPOINTMENT_A_VERB), &v_word)?) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 85 /* ed */).clone()], &[])?) && !rt::contains(&rt::g(n::G_APPOINTMENT_NOT_A_VERB), &v_word)?) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    if (!rt::is_none(&v_day) && rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 323 /* \\d| */), &rt::g(n::G_MONTH_NAMES))?, rt::method(&v_day, "group", &[V::Int(0)], &[])?, V::Int(2)], &[])?)) {
        if rt::contains(&rt::g(n::G_APPOINTMENT_A_DATE_VERB), &rt::method(&rt::index(&rt::split(&v_thing)?, &V::Int(-1))?, "strip", &[rt::k(K + 321 /* ,.! */).clone()], &[])?)? {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
    }
    v_when = V::list(vec![]);
    if rt::truthy(&v_clock) {
        let _ = rt::method(&v_when, "append", &[rt::add(rt::k(K + 324 /* at  */), &rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_clock, "group", &[V::Int(1)], &[])?)?], &[])?)?], &[])?;
    }
    if rt::truthy(&v_day) {
        v_day_text = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_day, "group", &[V::Int(0)], &[])?)?], &[])?;
        if !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 325 /* ^(?:on|this|next|today|tomorrow|tonight)\\b */).clone(), v_day_text.clone(), V::Int(2)], &[])?) {
            v_day_text = rt::add(rt::k(K + 27 /* on  */), &v_day_text)?;
        }
        let _ = rt::method(&v_when, "append", &[v_day_text.clone()], &[])?;
    }
    return Ok(rt::add(&rt::add(&v_thing, rt::k(K + 1 /*   */))?, &rt::method(rt::k(K + 1 /*   */), "join", &[v_when.clone()], &[])?)?);
}
static SIG__appointment: rt::Sig = rt::Sig { name: "_appointment", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the clause says something that is still to come.
///
/// A future word says it ("tomorrow", "on monday", "in july"), and so does a thing they have to
/// do with a clock or a day on it: "i have to pick up the kids at 3" names no future word and is
/// the rest of today.
pub fn _coming_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_RECURRENCE), "search", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FUTURE), "search", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_OBLIGATION), "search", &[v_clause.clone()], &[])?) {
        return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_APPOINTMENT_CLOCK), "search", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_APPOINTMENT_DAY), "search", &[v_clause.clone()], &[])?))));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_A_CLOCKED_EVENT), "search", &[v_clause.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_APPOINTMENT_CLOCK), "search", &[v_clause.clone()], &[])?))));
}
static SIG__coming_up: rt::Sig = rt::Sig { name: "_coming_up", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The plan in a line that puts something in the future, however it is worded.
///
/// "i start my new job on monday", "my holiday is in august" and "my daughter's party is next
/// saturday" all say what is coming up, and none of them opens with "i'm going to". The clause
/// that carries the date is the plan: it has to be the person's own business, in their own
/// voice, and not a question or something that already happened.
///
/// A clause that already happened is news rather than a plan, and it is still a fact about them
/// worth answering with the thing itself ("you paid the rent on friday - noted"), so the deed is
/// put in the list a caller passes in instead of being dropped.
pub fn _dated_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_deed = a[1].clone();
    let mut v_clause = V::Undef;
    if !rt::truthy(&self::_coming_up(&[v_text.clone()])?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    'l1080: for x1079 in rt::iter(&self::_dated_plans(&[v_text.clone(), v_deed.clone()])?)? {
        v_clause = x1079;
        return Ok(v_clause.clone());
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__dated_plan: rt::Sig = rt::Sig { name: "_dated_plan", params: &["text", "deed"], positional: 2, vararg: false, kwarg: false };

/// Where the correction opener in front of `said` ends, or 0 when it does not open with one.
pub fn _the_opener_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_lead = V::Undef;
    let mut v_front = V::Undef;
    let mut v_words = V::Undef;
    v_lead = rt::method(&rt::g(n::G_CORRECTION_LEAD_RE), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_lead) {
        return Ok(V::Int(0));
    }
    v_front = rt::method(&v_lead, "group", &[V::Int(0)], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_OPENER_PUNCTUATION), "search", &[v_front.clone()], &[])?) {
        return Ok(rt::method(&v_lead, "end", &[], &[])?);
    }
    v_words = V::list({ let mut l1081: Vec<V> = Vec::new();
    for x1082 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 223 /* [^a-z']+ */).clone(), rt::lower(&v_front)?], &[])?)? {
    let v_one = x1082;
    if !rt::truthy(&v_one) { continue; }
    l1081.push(v_one.clone());
    }
l1081 });
    v_words = V::list({ let mut l1083: Vec<V> = Vec::new();
    for x1084 in rt::iter(&v_words)? {
    let v_one = x1084;
    if !!rt::contains(&rt::g(n::G_OPENER_WORDS), &v_one)? { continue; }
    l1083.push(v_one.clone());
    }
l1083 });
    return Ok(if rt::ge(&V::int(rt::len(&v_words)?), &V::Int(2))? { rt::method(&v_lead, "end", &[], &[])? } else { V::Int(0) });
}
static SIG__the_opener_end: rt::Sig = rt::Sig { name: "_the_opener_end", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// The line after the opener that says the last thing is being said again, or "" when the
/// line does not open with one.
///
/// The opener is the person's, but it names nothing the line is about: "sorry, four brothers"
/// and "no wait, three sisters" both go back over the fact the turn before stated, and the apology
/// in front of one says only that the value is being said again. Every reader that takes a
/// subject, a thing or a key out of a line reads it here first, so a correction never arrives
/// wearing an opener that a card can match on - "sorry, three sisters" after "i have two sisters"
/// was answered by the apology row, whose ask word is "sorry"
/// (bot/knowledge/lookup.py, `_past_a_correction`; bot/memory/named.py, `about_it`).
/// Only a lead the person punctuated - or one that is two words and announces itself ("no wait",
/// "oh actually") - is taken off. "no" and "sorry" are ordinary words too: "no heat in my car",
/// "no time to cook dinner" and "sorry i snapped at her" are the line, not an opener with a value
/// behind it, and stripping the word off those took a heater, a dinner and an apology away from
/// their own answers.
pub fn without_the_correction_opener(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_end = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1085 = v_text.clone(); if rt::truthy(&o1085) { o1085 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    v_end = self::_the_opener_end(&[v_said.clone()])?;
    if !rt::truthy(&v_end) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(rt::method(&rt::slice(&v_said, &v_end, &V::None, &V::None)?, "strip", &[rt::k(K + 326 /*  ,.;:\t–— */).clone()], &[])?);
}
static SIG_without_the_correction_opener: rt::Sig = rt::Sig { name: "without_the_correction_opener", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words are nothing but the opener that announces a correction.
///
/// The words are the person's ("no wait,", "sorry,", "oh, actually,", "scratch that,"), and they
/// name nothing on their own: they say that the last thing is being said again. Read off the same
/// lead as the correction itself, so a reader that has to tell an opener from a value cannot
/// disagree with the one that reads the correction - "wait, four brothers" was said back as
/// "Got it - wait, four brothers" because the echo took "wait," for part of the value
/// (bot/memory/ack.py, `_only_the_correction_in_front`).
pub fn is_a_correction_opener(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1086 = v_text.clone(); if rt::truthy(&o1086) { o1086 } else { rt::k(K + 2 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    v_lead = rt::method(&rt::g(n::G_CORRECTION_LEAD_RE), "match", &[rt::add(&v_said, rt::k(K + 1 /*   */))?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_lead) && rt::gt(&rt::method(&v_lead, "end", &[], &[])?, &V::int(rt::len(&v_said)?))?)));
}
static SIG_is_a_correction_opener: rt::Sig = rt::Sig { name: "is_a_correction_opener", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// What the clause says about its subject, before the time or place it is nailed to:
/// "is coming" in "my sister is coming in may", and "" in "my brother in june".
pub fn _said_after_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_where = V::Undef;
    v_match = rt::method(&rt::g(n::G_CLAUSE_SUBJECT), "match", &[v_clause.clone()], &[])?;
    v_rest = if rt::truthy(&v_match) { rt::slice(&v_clause, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)? } else { v_clause.clone() };
    v_where = rt::method(&rt::g(n::G_WHEN_OR_WHERE), "search", &[v_rest.clone()], &[])?;
    return Ok(rt::method(&if rt::truthy(&v_where) { rt::slice(&v_rest, &V::None, &rt::method(&v_where, "start", &[], &[])?, &V::None)? } else { v_rest.clone() }, "strip", &[rt::k(K + 133 /*  , */).clone()], &[])?);
}
static SIG__said_after_the_subject: rt::Sig = rt::Sig { name: "_said_after_the_subject", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The lent verb agreeing with the person it now belongs to: "are going to spain" said of
/// "my mum" is "is going to spain", and said of "i" is "am going to spain".
pub fn _the_verb_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_body = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_first = V::Undef;
    let mut v_person = V::Undef;
    let mut v_plural = V::Undef;
    v_first = if rt::truthy(&rt::split(&v_body)?) { rt::lower(&rt::index(&rt::split(&v_body)?, &V::Int(0))?)? } else { rt::k(K + 2 /*  */).clone() };
    v_person = rt::lower(&rt::strip(&rt::str(&{ let o1087 = v_subject.clone(); if rt::truthy(&o1087) { o1087 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
    v_plural = V::Bool((rt::contains(rt::k(K + 327), &v_person)? || rt::contains(&v_person, rt::k(K + 57 /*  and  */))?));
    if !rt::truthy(&v_plural) {
        if rt::eq_str(&v_first, "am") {
            return Ok(rt::add(rt::k(K + 329 /* is */), &rt::slice(&v_body, &V::Int(2), &V::None, &V::None)?)?);
        }
        if rt::contains(rt::k(K + 330), &v_first)? {
            return Ok(rt::add(&if rt::eq_str(&v_first, "are") { rt::k(K + 329 /* is */).clone() } else { rt::k(K + 151 /* was */).clone() }, &rt::slice(&v_body, &V::int(rt::len(&v_first)?), &V::None, &V::None)?)?);
        }
    }
    if (rt::eq_str(&v_person, "i") && rt::eq_str(&v_first, "is")) {
        return Ok(rt::add(rt::k(K + 328 /* am */), &rt::slice(&v_body, &V::Int(2), &V::None, &V::None)?)?);
    }
    return Ok(v_body.clone());
}
static SIG__the_verb_for: rt::Sig = rt::Sig { name: "_the_verb_for", params: &["body", "subject"], positional: 2, vararg: false, kwarg: false };

/// The clause with the verb of the clause before it put back: "my brother in june" after
/// "my sister is coming in may" is "my brother is coming in june". Left alone when either
/// half says something other than this sharing, or when the clause has a verb of its own.
pub fn _with_the_verb_lent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_earlier = a[1].clone();
    let mut v_body = V::Undef;
    let mut v_match = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_rest = V::Undef;
    if (!rt::truthy(&v_clause) || !rt::truthy(&v_earlier) || rt::truthy(&self::_said_after_the_subject(&[v_clause.clone()])?)) {
        return Ok(v_clause.clone());
    }
    v_body = self::_said_after_the_subject(&[v_earlier.clone()])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_SHARED_VERB), "match", &[v_body.clone()], &[])?) {
        return Ok(v_clause.clone());
    }
    v_match = rt::method(&rt::g(n::G_CLAUSE_SUBJECT), "match", &[v_clause.clone()], &[])?;
    v_subject = if rt::truthy(&v_match) { rt::method(&v_match, "group", &[V::Int(0)], &[])? } else { rt::k(K + 2 /*  */).clone() };
    v_body = self::_the_verb_for(&[v_body.clone(), v_subject.clone()])?;
    v_rest = if rt::truthy(&v_match) { rt::method(&rt::slice(&v_clause, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "lstrip", &[], &[])? } else { v_clause.clone() };
    if !rt::truthy(&v_rest) {
        return Ok(v_clause.clone());
    }
    return Ok(rt::strip(&rt::add(&rt::add(&rt::add(&rt::add(&rt::method(&rt::slice(&v_clause, &V::None, &rt::method(&v_match, "end", &[], &[])?, &V::None)?, "rstrip", &[], &[])?, rt::k(K + 1 /*   */))?, &v_body)?, rt::k(K + 1 /*   */))?, &v_rest)?)?);
}
static SIG__with_the_verb_lent: rt::Sig = rt::Sig { name: "_with_the_verb_lent", params: &["clause", "earlier"], positional: 2, vararg: false, kwarg: false };

/// Every plan a line carries, in the order it says them.
///
/// "my sister is coming in may and my brother in june" is two things coming up, and the second
/// is said without a verb of its own: the verb of the first is lent to it ("my brother is coming
/// in june"), because that is how the person said it.
pub fn _dated_plans(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_deed = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_start = V::Undef;
    let mut v_ahead = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_opened = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_words = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    if (!rt::truthy(&rt::method(&rt::g(n::G_FUTURE), "search", &[v_text.clone()], &[])?) && !rt::truthy(&self::_coming_up(&[v_text.clone()])?)) {
        return Ok(rt::generator(yielded));
    }
    v_at = V::Int(0);
    v_earlier = rt::k(K + 2 /*  */).clone();
    'l1089: for x1088 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 332 /* (?<=[.!?])\\s+|,|;|\\s+(?:but|and|so|then)\\s+ */).clone(), v_text.clone()], &[])?)? {
        v_piece = x1088;
        v_start = if rt::truthy(&v_piece) { rt::method(&v_text, "find", &[v_piece.clone(), v_at.clone()], &[])? } else { V::Int(-1) };
        v_ahead = if !rt::eq(&v_start, &V::Int(-1)) { rt::slice(&v_text, &V::None, &v_start, &V::None)? } else { rt::k(K + 2 /*  */).clone() };
        if !rt::eq(&v_start, &V::Int(-1)) {
            v_at = rt::add(&v_start, &V::int(rt::len(&v_piece)?))?;
        }
        v_clause = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_piece)?], &[])?, "strip", &[rt::k(K + 333 /*  ,.;:-! */).clone()], &[])?;
        if !rt::truthy(&v_clause) {
            continue 'l1089;
        }
        v_opened = rt::strip(&rt::method(&rt::g(n::G_CORRECTION_LEAD_RE), "sub", &[rt::k(K + 2 /*  */).clone(), v_clause.clone()], &[("count", V::Int(1))])?)?;
        if (rt::truthy(&v_opened) && rt::truthy(&rt::method(&rt::g(n::G_OWN), "match", &[v_opened.clone()], &[])?)) {
            v_clause = v_opened.clone();
        }
        v_joined = self::_with_the_person_joined_to_the_subject(&[v_ahead.clone(), v_clause.clone()])?;
        if (!(rt::truthy(&rt::method(&rt::g(n::G_OWN), "match", &[v_joined.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_OWN), "match", &[v_clause.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_THING_HAS_A_DAY), "match", &[v_clause.clone()], &[])?)) || rt::contains(&v_joined, rt::k(K + 80 /* ? */))?) {
            continue 'l1089;
        }
        v_clause = self::_with_the_verb_lent(&[v_joined.clone(), v_earlier.clone()])?;
        if (!rt::truthy(&self::_coming_up(&[v_clause.clone()])?) || rt::truthy(&rt::method(&rt::g(n::G_PAST), "search", &[v_clause.clone()], &[])?)) {
            continue 'l1089;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_ASKING), "match", &[rt::b(B::re_sub, &[rt::k(K + 334 /* ^(?:ok(?:ay)?[, ]+|and |so |but |also |well |oh )+ */).clone(), rt::k(K + 2 /*  */).clone(), v_clause.clone()], &[("flags", V::Int(2))])?], &[])?) {
            continue 'l1089;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_SECOND_PERSON), "search", &[v_clause.clone()], &[])?) {
            continue 'l1089;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_NEGATED), "search", &[v_clause.clone()], &[])?) {
            continue 'l1089;
        }
        if (rt::truthy(&self::_how_they_are(&[v_clause.clone()])?) || rt::truthy(&self::_how_their_things_are(&[v_clause.clone()])?)) {
            continue 'l1089;
        }
        if rt::truthy(&self::a_deed(&[v_clause.clone()])?) {
            if !rt::is_none(&v_deed) {
                let _ = rt::method(&v_deed, "append", &[v_clause.clone()], &[])?;
            }
            continue 'l1089;
        }
        v_words = rt::split(&v_clause)?;
        if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(3))? || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(18))?) {
            continue 'l1089;
        }
        if !(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 335 /* \\b(?:my|our|i|we|i'm|im|me)\\b */).clone(), v_clause.clone(), V::Int(2)], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_THE_THING_HAS_A_DAY), "match", &[v_clause.clone()], &[])?)) {
            continue 'l1089;
        }
        if rt::gt(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 336 /* \\b(?:i|my|we|our)\\b */).clone(), v_clause.clone(), V::Int(2)], &[])?)?), &V::Int(3))? {
            continue 'l1089;
        }
        v_earlier = v_clause.clone();
        yielded.push(v_clause.clone());
    }
    Ok(rt::generator(yielded))
}
static SIG__dated_plans: rt::Sig = rt::Sig { name: "_dated_plans", params: &["text", "deed"], positional: 2, vararg: false, kwarg: false };

/// The clause with the person it was split from, when the split went through a subject.
///
/// "my sister and i are going to italy in june" keeps "i are going to italy in june", which is
/// neither of them and is said back as "You're planning to i are going to italy". Only a piece
/// that names a person and has no verb of its own joins, so "i'm 34 and i live in leeds" (whose
/// first half says something) and "we are going to spain and my sister is coming too" (whose
/// second half does) are split the way they were.
pub fn _with_the_person_joined_to_the_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ahead = a[0].clone();
    let mut v_clause = a[1].clone();
    let mut v_person = V::Undef;
    v_person = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&{ let o1090 = v_ahead.clone(); if rt::truthy(&o1090) { o1090 } else { rt::k(K + 2 /*  */).clone() } })?], &[])?;
    if (!rt::truthy(&v_person) || !rt::truthy(&rt::method(&rt::g(n::G_SUBJECT_JOIN), "match", &[v_person.clone()], &[])?)) {
        return Ok(v_clause.clone());
    }
    return Ok(rt::add(&rt::add(&v_person, rt::k(K + 1 /*   */))?, &v_clause)?);
}
static SIG__with_the_person_joined_to_the_subject: rt::Sig = rt::Sig { name: "_with_the_person_joined_to_the_subject", params: &["ahead", "clause"], positional: 2, vararg: false, kwarg: false };

/// The later clauses of a line about them that leave their subject out, read as their own.
pub fn _continued_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clauses = V::Undef;
    let mut v_start = V::Undef;
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_first = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_read = V::Undef;
    let p1091_0 = V::list(vec![]);
    let p1091_1 = V::Int(0);
    v_clauses = p1091_0;
    v_start = p1091_1;
    'l1093: for x1092 in rt::iter(&rt::method(&rt::g(n::G_CONTINUATION_SPLIT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x1092;
        let _ = rt::method(&v_clauses, "append", &[rt::slice(&v_text, &v_start, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?;
        v_start = rt::method(&v_match, "end", &[], &[])?;
    }
    let _ = rt::method(&v_clauses, "append", &[rt::slice(&v_text, &v_start, &V::None, &V::None)?], &[])?;
    v_words = rt::split(&rt::method(&rt::index(&v_clauses, &V::Int(0))?, "replace", &[rt::k(K + 187 /* , */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?;
    v_subject = if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_PERSON_SUBJECT), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)?) { rt::k(K + 337 /* person */).clone() } else { V::None };
    if (rt::eq_str(&v_subject, "person") && rt::truthy(&rt::method(&rt::g(n::G_WISHING), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?], &[])?)) {
        return Ok(V::list(vec![]));
    }
    v_parts = V::list(vec![]);
    'l1095: for x1094 in rt::iter(&rt::slice(&v_clauses, &V::Int(1), &V::None, &V::None)?)? {
        v_clause = x1094;
        v_clause = rt::method(&v_clause, "strip", &[rt::k(K + 96 /*  .!?, */).clone()], &[])?;
        if !rt::truthy(&v_clause) {
            continue 'l1095;
        }
        v_first = rt::method(&rt::lower(&rt::index(&rt::split(&v_clause)?, &V::Int(0))?)?, "strip", &[rt::k(K + 187 /* , */).clone()], &[])?;
        if rt::contains(&rt::g(n::G_ANY_SUBJECT), &v_first)? {
            v_subject = if rt::contains(&rt::g(n::G_PERSON_SUBJECT), &v_first)? { rt::k(K + 337 /* person */).clone() } else { rt::k(K + 84 /* other */).clone() };
            continue 'l1095;
        }
        if (!rt::eq_str(&v_subject, "person") || !rt::contains(&rt::g(n::G_CONTINUATION_VERB), &v_first)?) {
            continue 'l1095;
        }
        'l1097: for x1096 in rt::iter(rt::k(K + 338))? {
            v_lead = x1096;
            v_read = self::_extract(&[rt::add(&v_lead, &v_clause)?, V::Bool(false)])?;
            let _ = rt::method(&v_read, "pop", &[rt::k(K + 16 /* name */).clone(), V::None], &[])?;
            v_read = { let mut d1098 = rt::Dict::default();
            for x1099 in rt::iter(&rt::method(&v_read, "items", &[], &[])?)? {
            let u1100 = rt::unpack(&x1099, 2)?;
            let v_key = u1100[0].clone();
            let v_value = u1100[1].clone();
            if !rt::contains(&rt::g(n::G_CONTINUATION_KEYS), &v_key)? { continue; }
            let (a1098, b1098) = (v_key.clone(), v_value.clone());
            rt::dict_put(&mut d1098, a1098, b1098)?;
            }
V::dict(d1098) };
            if rt::truthy(&v_read) {
                let _ = rt::method(&v_parts, "append", &[v_read.clone()], &[])?;
                break 'l1097;
            }
        }
    }
    return Ok(v_parts.clone());
}
static SIG__continued_parts: rt::Sig = rt::Sig { name: "_continued_parts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The relation a clause names with "my"/"our", or None.
pub fn _the_relation_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_relation = V::Undef;
    'l1102: for x1101 in rt::iter(&rt::g(n::G_RELATIONS))? {
        v_relation = x1101;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &v_relation)?, rt::k(K + 340 /* (?:'s|s)?\\b */))?, v_clause.clone(), V::Int(2)], &[])?) {
            return Ok(v_relation.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_relation_named: rt::Sig = rt::Sig { name: "_the_relation_named", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The later clauses of a line that say more about the person the clause before named.
///
/// Only a line that names a relation is read this way: "my mum is 70 and she loves gardening" is
/// two facts about the mum, while "the cake is done and she loves it" names nobody and is left
/// alone. What the clause says has to be a fact the store keeps about a person, so a clause about
/// what they are doing tomorrow ("and she is coming on friday") adds nothing.
///
/// The pronoun belongs to the person named last, not the first one the line opened with: in "my
/// son is 7 and my daughter is 3 and she hates peas" the she is the daughter, and reading it onto
/// the son filed the daughter's dislike on him as well.
pub fn _a_clause_about_the_same_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clauses = V::Undef;
    let mut v_named = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_found = V::Undef;
    let mut v_read = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_entry = V::Undef;
    v_clauses = V::list({ let mut l1103: Vec<V> = Vec::new();
    for x1104 in rt::iter(&rt::method(&rt::g(n::G_SAME_PERSON_SPLIT), "split", &[{ let o1105 = v_text.clone(); if rt::truthy(&o1105) { o1105 } else { rt::k(K + 2 /*  */).clone() } }], &[])?)? {
    let v_part = x1104;
    if !rt::truthy(&rt::strip(&v_part)?) { continue; }
    l1103.push(v_part.clone());
    }
l1103 });
    if rt::lt(&V::int(rt::len(&v_clauses)?), &V::Int(2))? {
        return Ok(V::list(vec![]));
    }
    v_named = self::_the_relation_named(&[rt::index(&v_clauses, &V::Int(0))?])?;
    if (!rt::truthy(&v_named) && !{ let mut r1106 = false;
    'g1106: for x1107 in rt::iter(&rt::slice(&v_clauses, &V::Int(1), &V::None, &V::None)?)? {
    let v_clause = x1107;
    if rt::truthy(&self::_the_relation_named(&[v_clause.clone()])?) { r1106 = true; break 'g1106; }
    }
r1106 }) {
        return Ok(V::list(vec![]));
    }
    v_parts = V::list(vec![]);
    'l1109: for x1108 in rt::iter(&rt::slice(&v_clauses, &V::Int(1), &V::None, &V::None)?)? {
        v_clause = x1108;
        v_found = rt::method(&rt::g(n::G_SAME_PERSON_CLAUSE), "match", &[rt::strip(&v_clause)?], &[])?;
        if !rt::truthy(&v_found) {
            v_named = { let o1110 = self::_the_relation_named(&[v_clause.clone()])?; if rt::truthy(&o1110) { o1110 } else { v_named.clone() } };
            continue 'l1109;
        }
        if !rt::truthy(&v_named) {
            continue 'l1109;
        }
        v_read = self::_extract(&[rt::add(&rt::add(&rt::add(rt::k(K + 341 /* my  */), &v_named)?, rt::k(K + 1 /*   */))?, &rt::strip(&rt::method(&v_found, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?)?)?, V::Bool(false)])?;
        v_kept = V::list(vec![]);
        'l1113: for x1111 in rt::iter(&{ let o1112 = rt::get(&v_read, rt::k(K + 263 /* others */))?; if rt::truthy(&o1112) { o1112 } else { V::list(vec![]) } })? {
            v_entry = x1111;
            if !(rt::isa(&v_entry, &[B::dict]) && rt::truthy(&rt::get(&v_entry, rt::k(K + 51 /* who */))?) && rt::eq(&rt::lower(&rt::str(&rt::index(&v_entry, rt::k(K + 51 /* who */))?))?, &rt::lower(&v_named)?)) {
                continue 'l1113;
            }
            v_entry = { let mut d1114 = rt::Dict::default();
            for x1115 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
            let u1116 = rt::unpack(&x1115, 2)?;
            let v_key = u1116[0].clone();
            let v_value = u1116[1].clone();
            if !!rt::eq_str(&v_key, "name") { continue; }
            let (a1114, b1114) = (v_key.clone(), v_value.clone());
            rt::dict_put(&mut d1114, a1114, b1114)?;
            }
V::dict(d1114) };
            if { let mut r1117 = false;
            'g1117: for x1118 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
            let u1119 = rt::unpack(&x1118, 2)?;
            let v_key = u1119[0].clone();
            let v_value = u1119[1].clone();
            if !!rt::eq_str(&v_key, "who") { continue; }
            if rt::truthy(&v_value) { r1117 = true; break 'g1117; }
            }
r1117 } {
                let _ = rt::method(&v_kept, "append", &[v_entry.clone()], &[])?;
            }
        }
        if rt::truthy(&v_kept) {
            let _ = rt::method(&v_parts, "append", &[{ let mut d1120 = rt::Dict::default();
rt::dict_put(&mut d1120, rt::k(K + 263 /* others */).clone(), v_kept.clone())?;
V::dict(d1120) }], &[])?;
        }
    }
    return Ok(v_parts.clone());
}
static SIG__a_clause_about_the_same_person: rt::Sig = rt::Sig { name: "_a_clause_about_the_same_person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The list parts of a self-introduction, each read as a line of its own.
pub fn _self_intro_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_words = V::Undef;
    let mut v_leads = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_read = V::Undef;
    v_match = rt::method(&rt::g(n::G_SELF_INTRO), "match", &[rt::strip(&v_text)?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::list(vec![]));
    }
    v_parts = V::list(vec![]);
    'l1122: for x1121 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 342 /* ,|\\band\\b|; */).clone(), rt::method(&v_match, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?], &[])?)? {
        v_piece = x1121;
        v_piece = rt::method(&v_piece, "strip", &[rt::k(K + 343 /*  .!? */).clone()], &[])?;
        v_words = rt::split(&v_piece)?;
        if (!rt::truthy(&v_words) || rt::meets(&V::set({ let mut t1123 = rt::Set::default();
        for x1124 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(1), &V::None)?)? {
        let v_w = x1124;
        let y1123 = rt::lower(&v_w)?;
        rt::set_put(&mut t1123, y1123)?;
        }
t1123 }), &rt::bit_or(&rt::g(n::G_OTHER_START), &rt::g(n::G_NOT_A_PART))?)?) {
            continue 'l1122;
        }
        v_leads = if rt::contains(&rt::g(n::G_PERSON_SUBJECT), &rt::lower(&rt::index(&v_words, &V::Int(0))?)?)? { rt::k(K + 344).clone() } else { rt::k(K + 345).clone() };
        'l1126: for x1125 in rt::iter(&v_leads)? {
            v_lead = x1125;
            v_read = self::_extract(&[rt::add(&v_lead, &v_piece)?, V::Bool(false)])?;
            if rt::truthy(&v_read) {
                let _ = rt::method(&v_parts, "append", &[v_read.clone()], &[])?;
                break 'l1126;
            }
        }
    }
    return Ok(v_parts.clone());
}
static SIG__self_intro_parts: rt::Sig = rt::Sig { name: "_self_intro_parts", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The same fact under a plural: "pets" and "pet", "cats" and "cat".
pub fn _same_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    v_one = rt::strip(&rt::lower(&self::_tidy(&[rt::str(&v_one)])?)?)?;
    v_other = rt::strip(&rt::lower(&self::_tidy(&[rt::str(&v_other)])?)?)?;
    if (!rt::truthy(&v_one) || !rt::truthy(&v_other)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::eq(&v_one, &v_other) || rt::eq(&rt::method(&v_one, "rstrip", &[rt::k(K + 43 /* s */).clone()], &[])?, &rt::method(&v_other, "rstrip", &[rt::k(K + 43 /* s */).clone()], &[])?))));
}
static SIG__same_thing: rt::Sig = rt::Sig { name: "_same_thing", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// "no pets" is not a correction to something called "Pets": a line that takes a fact back
/// corrects nothing, and "Pets" is not a value anybody holds.
///
/// Only a value the line says it is denying is skipped. A line can correct and take something
/// back at once, and the correction is the half worth keeping: "im not allergic to nuts, no i
/// mean dairy" puts dairy back on the table while it takes nuts off, and the "no" in it opens
/// the correction, not the denial.
pub fn _is_only_the_take_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_gone = a[1].clone();
    let mut v_fact = V::Undef;
    let mut v_said = V::Undef;
    let mut v_item = V::Undef;
    if !rt::truthy(&v_gone) {
        return Ok(V::Bool(false));
    }
    'l1128: for x1127 in rt::iter(&rt::method(&v_gone, "items", &[], &[])?)? {
        let w1129 = x1127;
        let u1129 = rt::unpack(&w1129, 2)?;
        v_fact = u1129[0].clone();
        v_said = u1129[1].clone();
        if rt::truthy(&self::_same_thing(&[v_value.clone(), v_fact.clone()])?) {
            return Ok(V::Bool(true));
        }
        'l1131: for x1130 in rt::iter(&if rt::isa(&v_said, &[B::list]) { v_said.clone() } else { V::list(vec![v_said.clone()]) })? {
            v_item = x1130;
            if rt::isa(&v_item, &[B::dict]) {
                v_item = { let o1133 = rt::get(&v_item, rt::k(K + 15 /* animal */))?; if rt::truthy(&o1133) { o1133 } else { { let o1132 = rt::get(&v_item, rt::k(K + 16 /* name */))?; if rt::truthy(&o1132) { o1132 } else { rt::k(K + 2 /*  */).clone() } } } };
            }
            if rt::eq(&rt::str(&v_item), &rt::g(n::G_EVERYTHING)) {
                return Ok(V::Bool(true));
            }
            if rt::truthy(&self::_same_thing(&[v_value.clone(), v_item.clone()])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__is_only_the_take_back: rt::Sig = rt::Sig { name: "_is_only_the_take_back", params: &["value", "gone"], positional: 2, vararg: false, kwarg: false };

/// The name they have just given the bot, or None.
///
/// A name is theirs to give: kept, it is what the bot says when asked its name later in the chat,
/// and without it the bot claims to have no name after being named. The word after "call you" is
/// read as a name only when the line is not a question and the word is not a time or a person
/// ("i'll call you when i get there", "i'll call you back").
pub fn bot_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_more = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_BOT_NAME), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_BOT_NAME_ASKED), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BOT_NAME_TAG), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_word = rt::strip(&{ let o1135 = rt::method(&v_match, "group", &[V::Int(1)], &[])?; if rt::truthy(&o1135) { o1135 } else { { let o1134 = rt::method(&v_match, "group", &[V::Int(2)], &[])?; if rt::truthy(&o1134) { o1134 } else { rt::k(K + 2 /*  */).clone() } } } })?;
    if (!rt::truthy(&v_word) || rt::contains(&rt::g(n::G_BOT_NAME_STOP), &rt::lower(&v_word)?)? || rt::contains(&rt::g(n::G_NOT_A_NAME), &rt::lower(&v_word)?)?) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_BOT_NAME_TITLE), &rt::lower(&v_word)?)? {
        v_more = rt::b(B::re_match, &[rt::k(K + 346 /* \\s+([A-Za-z][a-z'-]{1,19})\\b */).clone(), rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?], &[])?;
        if rt::truthy(&v_more) {
            v_word = rt::add(&rt::add(&v_word, rt::k(K + 1 /*   */))?, &rt::method(&v_more, "group", &[V::Int(1)], &[])?)?;
        }
    }
    if !{ let mut r1136 = true;
    'g1136: for x1137 in rt::iter(&rt::split(&v_word)?)? {
    let v_part = x1137;
    if !rt::truthy(&rt::method(&rt::g(n::G_NAME_WORD), "match", &[v_part.clone()], &[])?) { r1136 = false; break 'g1136; }
    }
r1136 } {
        return Ok(V::None);
    }
    return Ok(if rt::truthy(&rt::method(&v_word, "islower", &[], &[])?) { rt::add(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)? } else { v_word.clone() });
}
static SIG_bot_name: rt::Sig = rt::Sig { name: "bot_name", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The fact a subject-less correction states, read with the turn before's subject put back.
pub fn a_correction_without_a_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_found = V::Undef;
    v_low = rt::lower(&rt::strip(&rt::str(&{ let o1138 = v_text.clone(); if rt::truthy(&o1138) { o1138 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
    if (!rt::truthy(&v_low) || !{ let mut r1139 = false;
    'g1139: for x1140 in rt::iter(&rt::g(n::G_TAKE_BACK))? {
    let v_word = x1140;
    if rt::contains(&v_low, &v_word)? { r1139 = true; break 'g1139; }
    }
r1139 }) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_opener = rt::method(&rt::g(n::G_CORRECTION_OPENER), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_opener) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_rest = rt::strip(&rt::slice(&v_low, &rt::method(&v_opener, "end", &[], &[])?, &V::None, &V::None)?)?;
    if (!rt::truthy(&v_rest) || !{ let mut r1143 = false;
    'g1143: for x1144 in rt::iter(&rt::g(n::G_TAKE_BACK))? {
    let v_word = x1144;
    if rt::contains(&v_rest, &v_word)? { r1143 = true; break 'g1143; }
    }
r1143 }) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_before = rt::lower(&rt::strip(&rt::str(&{ let o1146 = v_before.clone(); if rt::truthy(&o1146) { o1146 } else { rt::k(K + 2 /*  */).clone() } }))?)?;
    'l1148: for x1147 in rt::iter(&rt::g(n::G_SUBJECT_OPENERS))? {
        let w1149 = x1147;
        let u1149 = rt::unpack(&w1149, 2)?;
        v_shape = u1149[0].clone();
        v_frame = u1149[1].clone();
        if rt::truthy(&rt::method(&v_shape, "search", &[v_before.clone()], &[])?) {
            v_found = self::extract(&[rt::add(&rt::add(&v_frame, rt::k(K + 1 /*   */))?, &v_rest)?, V::Bool(false)])?;
            if rt::truthy(&v_found) {
                return Ok(v_found.clone());
            }
        }
    }
    return Ok(V::dict(rt::Dict::default()));
}
static SIG_a_correction_without_a_subject: rt::Sig = rt::Sig { name: "a_correction_without_a_subject", params: &["text", "before"], positional: 2, vararg: false, kwarg: false };

/// The thing a line reports having said, when the line is only the reporting of it.
pub fn _reported_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_text = rt::strip(&{ let o1151 = v_text.clone(); if rt::truthy(&o1151) { o1151 } else { rt::k(K + 2 /*  */).clone() } })?;
    if (!rt::truthy(&v_text) || rt::contains(&v_text, rt::k(K + 80 /* ? */))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_CORRECTION_SAID), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CORRECTION), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CORRECTION_PAIR), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CORRECTION_MAKE), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_REPORTED), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_rest = rt::method(&rt::method(&v_match, "group", &[rt::k(K + 60 /* rest */).clone()], &[])?, "strip", &[rt::k(K + 317 /*  ,.;:- */).clone()], &[])?;
    return Ok({ let o1152 = v_rest.clone(); if rt::truthy(&o1152) { o1152 } else { V::None } });
}
static SIG__reported_clause: rt::Sig = rt::Sig { name: "_reported_clause", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether a period follows the figure, with the household allowed in the gap.
///
/// "we bring home 3000 between us a month" says the same as "we bring home 3000 a month", and
/// the words in the middle name who the money is for rather than a count of something else. The
/// words are read from the short list above, so "i get 300 emails a week" is still a routine.
pub fn _paid_by_a_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_qualifier = V::Undef;
    v_qualifier = rt::method(&rt::g(n::G_INCOME_QUALIFIER), "match", &[rt::slice(&v_text, &v_end, &V::None, &V::None)?], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_INCOME_PERIOD), "match", &[v_text.clone(), rt::add(&v_end, &if rt::truthy(&v_qualifier) { rt::method(&v_qualifier, "end", &[], &[])? } else { V::Int(0) })?], &[])?)));
}
static SIG__paid_by_a_period: rt::Sig = rt::Sig { name: "_paid_by_a_period", params: &["text", "end"], positional: 2, vararg: false, kwarg: false };

/// Whether a figure with no period is a year's wage rather than a count.
///
/// "i earn 32000" and "my salary is 32k" are a year's pay and nobody says the period; "i get 300
/// emails" and "i make 2000 cookies" are counts and their period is what said so. So the figure
/// itself has to be the size of a wage: four digits, or a figure in thousands.
pub fn _a_years_pay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o1153 = v_figure.clone(); if rt::truthy(&o1153) { o1153 } else { rt::k(K + 2 /*  */).clone() } });
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 347 /* \\d[\\d,.]*\\s?(?:k|grand|thousand)\\b */).clone(), v_said.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&rt::b(B::re_sub, &[rt::k(K + 348 /* [^\\d] */).clone(), rt::k(K + 2 /*  */).clone(), v_said.clone()], &[])?)?), &V::Int(4))?));
}
static SIG__a_years_pay: rt::Sig = rt::Sig { name: "_a_years_pay", params: &["figure"], positional: 1, vararg: false, kwarg: false };

/// Facts this line states about the user (only the keys it states).
///
/// question says whether the line is a question: it can still state a fact ("I'm allergic to
/// nuts, what can I have?"), but only a statement introduces a pet.
pub fn extract(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_reported = V::Undef;
    let mut v_found = V::Undef;
    let mut v_given = V::Undef;
    let mut v_correction = V::Undef;
    let mut v_part = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_marked = V::Undef;
    let mut v_again = V::Undef;
    v_reported = self::_reported_clause(&[v_text.clone()])?;
    if rt::truthy(&v_reported) {
        if rt::truthy(&self::_extract(&[v_reported.clone(), v_question.clone()])?) {
            v_text = v_reported.clone();
        }
    }
    v_found = self::_extract(&[v_text.clone(), v_question.clone()])?;
    v_given = self::bot_name(&[v_text.clone()])?;
    if rt::truthy(&v_given) {
        let w1154 = v_given.clone();
        rt::set_index(&v_found, rt::k(K + 349 /* bot_name */), w1154)?;
    }
    if (!rt::is_none(&self::a_limit_on_the_plan(&[v_text.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_COMMITS_TO), "search", &[v_text.clone()], &[])?)) {
        let _ = rt::method(&v_found, "pop", &[rt::k(K + 350 /* plan */).clone(), V::None], &[])?;
        let _ = rt::method(&v_found, "pop", &[rt::k(K + 351 /* plans */).clone(), V::None], &[])?;
        v_correction = rt::get(&v_found, rt::k(K + 95 /* correction */))?;
        if (rt::isa(&v_correction, &[B::dict]) && !rt::truthy(&rt::get(&v_correction, rt::k(K + 352 /* from */))?)) {
            let _ = rt::method(&v_found, "pop", &[rt::k(K + 95 /* correction */).clone(), V::None], &[])?;
        }
    }
    'l1156: for x1155 in rt::iter(&rt::add(&rt::add(&self::_self_intro_parts(&[v_text.clone()])?, &self::_continued_parts(&[v_text.clone()])?)?, &self::_a_clause_about_the_same_person(&[v_text.clone()])?)?)? {
        v_part = x1155;
        'l1158: for x1157 in rt::iter(&rt::method(&v_part, "items", &[], &[])?)? {
            let w1159 = x1157;
            let u1159 = rt::unpack(&w1159, 2)?;
            v_key = u1159[0].clone();
            v_value = u1159[1].clone();
            if rt::eq_str(&v_key, "name") {
                continue 'l1158;
            }
            if rt::contains(rt::k(K + 353), &v_key)? {
                let w1160 = self::_union(&[rt::get(&v_found, &v_key)?, v_value.clone()])?;
                rt::set_index(&v_found, &v_key, w1160)?;
                if rt::eq_str(&v_key, "others") {
                    let w1161 = self::_one_entry_per_person(&[rt::index(&v_found, &v_key)?])?;
                    rt::set_index(&v_found, &v_key, w1161)?;
                }
            } else {
                if !rt::contains(&v_found, &v_key)? {
                    let w1162 = v_value.clone();
                    rt::set_index(&v_found, &v_key, w1162)?;
                }
            }
        }
    }
    if rt::truthy(&rt::get(&v_found, rt::k(K + 263 /* others */))?) {
        'l1164: for x1163 in rt::iter(&rt::index(&v_found, rt::k(K + 263 /* others */))?)? {
            v_entry = x1163;
            if (rt::isa(&v_entry, &[B::dict]) && rt::contains(&rt::g(n::G_SPOKEN_RELATION), &rt::get(&v_entry, rt::k(K + 51 /* who */))?)?) {
                let w1165 = rt::index(&rt::g(n::G_SPOKEN_RELATION), &rt::index(&v_entry, rt::k(K + 51 /* who */))?)?;
                rt::set_index(&v_entry, rt::k(K + 51 /* who */), w1165)?;
            }
        }
        let w1166 = self::_one_entry_per_person(&[rt::index(&v_found, rt::k(K + 263 /* others */))?])?;
        rt::set_index(&v_found, rt::k(K + 263 /* others */), w1166)?;
    }
    if (!rt::truthy(&rt::get(&v_found, rt::k(K + 95 /* correction */))?) && rt::is_none(&rt::get(&v_found, rt::k(K + 354 /* drop */))?)) {
        v_marked = self::_the_marker_in_front(&[v_text.clone(), v_question.clone()])?;
        if !rt::is_none(&v_marked) {
            v_again = self::_extract(&[v_marked.clone(), v_question.clone()])?;
            'l1168: for x1167 in rt::iter(rt::k(K + 355))? {
                v_key = x1167;
                if !rt::is_none(&rt::get(&v_again, &v_key)?) {
                    let w1169 = rt::index(&v_again, &v_key)?;
                    rt::set_index(&v_found, &v_key, w1169)?;
                }
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG_extract: rt::Sig = rt::Sig { name: "extract", params: &["text", "question"], positional: 2, vararg: false, kwarg: false };

/// The facts a line says about the person themselves, or None when it says none about them.
///
/// A hello in front of a fact is the fact, said by somebody who said hello first: "hi, im
/// vegetarian" keeps the diet, and the fact store is the reading that can tell that from
/// "hi, im Sam". Three shapes are not that fact. Nothing is not one ("hi there"), a name is
/// the chat module's own turn, and a plan is a request the modules that answer a want answer
/// better than a note does - the greeting at least leaves the door open to it.
pub fn about_themselves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    v_words = V::tuple({ let mut l1170: Vec<V> = Vec::new();
    for x1171 in rt::iter(&rt::split(&rt::str(&{ let o1172 = v_said.clone(); if rt::truthy(&o1172) { o1172 } else { rt::k(K + 2 /*  */).clone() } }))?)? {
    let v_word = x1171;
    l1170.push(rt::lower(&v_word)?);
    }
l1170 });
    if !{ let mut r1173 = false;
    'g1173: for x1174 in rt::iter(&rt::g(n::G_SAYS_WHAT_THEY_ARE))? {
    let v_lead = x1174;
    if rt::eq(&rt::slice(&v_words, &V::None, &V::int(rt::len(&v_lead)?), &V::None)?, &v_lead) { r1173 = true; break 'g1173; }
    }
r1173 } {
        return Ok(V::None);
    }
    v_kept = self::extract(&[v_said.clone(), V::Bool(false)])?;
    if (!rt::truthy(&v_kept) || rt::le(&rt::b(B::set, &[v_kept.clone()], &[])?, &rt::g(n::G_THEIR_NAME))? || rt::le(&rt::b(B::set, &[v_kept.clone()], &[])?, &rt::g(n::G_THEIR_PLAN))?) {
        return Ok(V::None);
    }
    return Ok(v_kept.clone());
}
static SIG_about_themselves: rt::Sig = rt::Sig { name: "about_themselves", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// One entry per person: a line that says the same thing twice is still one person.
///
/// "my mum is 72 and she is 73 next month" is read twice. The first reading has both numbers and
/// keeps them the right way round (72 now, 73 next month); the later clause is then read on its
/// own, as "my mum she is 73 next month", and cannot see the 72 in front of it, so it hands back a
/// second entry for the same woman. Two entries for one person is two mums to everything that
/// reads the store, and the age the line opened with is lost from the reply.
///
/// The fold is the store's own (`bot/memory/__init__._fold_into`): a birthday still to come sits
/// beside the age they are rather than replacing it, and an entry that only repeats the birthday
/// already kept adds nothing. Two entries are one person only when they name the same person - the
/// same word for them, and the same name if either gave one - so "my kids are ada 7 and sam 4"
/// stays two children.
pub fn _one_entry_per_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entries = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_who = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_one = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_have = V::Undef;
    v_out = V::list(vec![]);
    'l1176: for x1175 in rt::iter(&v_entries)? {
        v_entry = x1175;
        if !rt::isa(&v_entry, &[B::dict]) {
            continue 'l1176;
        }
        v_who = rt::lower(&rt::str(&{ let o1177 = rt::get(&v_entry, rt::k(K + 51 /* who */))?; if rt::truthy(&o1177) { o1177 } else { rt::k(K + 2 /*  */).clone() } }))?;
        v_kept = V::None;
        if (rt::truthy(&v_who) && !rt::truthy(&rt::get(&v_entry, rt::k(K + 72 /* pronoun */))?)) {
            'l1179: for x1178 in rt::iter(&v_out)? {
                v_one = x1178;
                if (!rt::eq(&rt::lower(&rt::str(&{ let o1180 = rt::get(&v_one, rt::k(K + 51 /* who */))?; if rt::truthy(&o1180) { o1180 } else { rt::k(K + 2 /*  */).clone() } }))?, &v_who) || rt::truthy(&rt::get(&v_one, rt::k(K + 72 /* pronoun */))?)) {
                    continue 'l1179;
                }
                v_mine = rt::lower(&rt::str(&{ let o1181 = rt::get(&v_one, rt::k(K + 16 /* name */))?; if rt::truthy(&o1181) { o1181 } else { rt::k(K + 2 /*  */).clone() } }))?;
                v_theirs = rt::lower(&rt::str(&{ let o1182 = rt::get(&v_entry, rt::k(K + 16 /* name */))?; if rt::truthy(&o1182) { o1182 } else { rt::k(K + 2 /*  */).clone() } }))?;
                if (rt::truthy(&v_mine) && rt::truthy(&v_theirs) && !rt::eq(&v_mine, &v_theirs)) {
                    continue 'l1179;
                }
                v_kept = v_one.clone();
                break 'l1179;
            }
        }
        if rt::is_none(&v_kept) {
            let _ = rt::method(&v_out, "append", &[rt::b(B::dict, &[v_entry.clone()], &[])?], &[])?;
            continue 'l1176;
        }
        'l1184: for x1183 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
            let w1185 = x1183;
            let u1185 = rt::unpack(&w1185, 2)?;
            v_key = u1185[0].clone();
            v_value = u1185[1].clone();
            if rt::contains(rt::k(K + 356), &v_key)? {
                continue 'l1184;
            }
            if rt::eq_str(&v_key, "name") {
                v_mine = rt::str(&{ let o1186 = rt::get(&rt::bound(&v_one, "one")?, rt::k(K + 16 /* name */))?; if rt::truthy(&o1186) { o1186 } else { rt::k(K + 2 /*  */).clone() } });
                if (!rt::truthy(&v_mine) || (rt::truthy(&rt::method(&rt::slice(&v_mine, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?) && rt::truthy(&rt::method(&rt::slice(&rt::str(&v_value), &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?))) {
                    let w1187 = v_value.clone();
                    rt::set_index(&rt::bound(&v_one, "one")?, rt::k(K + 16 /* name */), w1187)?;
                }
                continue 'l1184;
            }
            if rt::eq_str(&v_key, "age") {
                if rt::eq(&rt::get(&rt::bound(&v_one, "one")?, rt::k(K + 248 /* to_come */))?, &v_value) {
                    continue 'l1184;
                }
                if (rt::truthy(&rt::get(&rt::bound(&v_one, "one")?, rt::k(K + 222 /* turns */))?) && !rt::truthy(&rt::get(&rt::bound(&v_one, "one")?, rt::k(K + 52 /* age */))?)) {
                    let w1188 = v_value.clone();
                    rt::set_index(&rt::bound(&v_one, "one")?, rt::k(K + 52 /* age */), w1188)?;
                    continue 'l1184;
                }
                if (rt::isa(&rt::get(&rt::bound(&v_one, "one")?, rt::k(K + 52 /* age */))?, &[B::int]) && rt::isa(&v_value, &[B::int]) && !rt::eq(&rt::index(&rt::bound(&v_one, "one")?, rt::k(K + 52 /* age */))?, &v_value)) {
                    if !rt::truthy(&rt::get(&rt::bound(&v_one, "one")?, rt::k(K + 222 /* turns */))?) {
                        let w1189 = v_value.clone();
                        rt::set_index(&rt::bound(&v_one, "one")?, rt::k(K + 52 /* age */), w1189)?;
                    }
                    continue 'l1184;
                }
                let w1190 = v_value.clone();
                rt::set_index(&rt::bound(&v_one, "one")?, rt::k(K + 52 /* age */), w1190)?;
                continue 'l1184;
            }
            if rt::contains(rt::k(K + 357), &v_key)? {
                if !rt::truthy(&rt::get(&rt::bound(&v_one, "one")?, rt::k(K + 222 /* turns */))?) {
                    let w1191 = v_value.clone();
                    rt::set_index(&rt::bound(&v_one, "one")?, rt::k(K + 222 /* turns */), w1191)?;
                    if (rt::eq_str(&v_key, "to_come") && !rt::eq(&rt::get(&rt::bound(&v_one, "one")?, rt::k(K + 52 /* age */))?, &v_value)) {
                        let w1192 = v_value.clone();
                        rt::set_index(&rt::bound(&v_one, "one")?, rt::k(K + 248 /* to_come */), w1192)?;
                    }
                }
                continue 'l1184;
            }
            if !rt::isa(&v_value, &[B::list, B::tuple]) {
                let _ = rt::method(&rt::bound(&v_one, "one")?, "setdefault", &[v_key.clone(), v_value.clone()], &[])?;
                continue 'l1184;
            }
            v_have = rt::method(&rt::bound(&v_one, "one")?, "setdefault", &[v_key.clone(), V::list(vec![])], &[])?;
            if rt::isa(&v_have, &[B::list]) {
                let _ = rt::method(&v_have, "extend", &[rt::generator({ let mut l1193: Vec<V> = Vec::new();
                for x1194 in rt::iter(&v_value)? {
                let v_item = x1194;
                if !!rt::contains(&v_have, &v_item)? { continue; }
                l1193.push(v_item.clone());
                }
l1193 })], &[])?;
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG__one_entry_per_person: rt::Sig = rt::Sig { name: "_one_entry_per_person", params: &["entries"], positional: 1, vararg: false, kwarg: false };

pub fn _union(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_value = V::Undef;
    v_out = rt::b(B::list, &[{ let o1195 = v_one.clone(); if rt::truthy(&o1195) { o1195 } else { V::list(vec![]) } }], &[])?;
    'l1198: for x1196 in rt::iter(&{ let o1197 = v_other.clone(); if rt::truthy(&o1197) { o1197 } else { V::list(vec![]) } })? {
        v_value = x1196;
        if !rt::contains(&v_out, &v_value)? {
            let _ = rt::method(&v_out, "append", &[v_value.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__union: rt::Sig = rt::Sig { name: "_union", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// Which person a clause that names no relation is about: "she", "he", or "" for none.
pub fn _the_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_match = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_start = V::Int(0);
    'l1200: for x1199 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_BREAK), "finditer", &[v_text.clone(), V::Int(0), v_pos.clone()], &[])?)? {
        v_match = x1199;
        v_start = rt::method(&v_match, "end", &[], &[])?;
    }
    v_found = rt::method(&rt::g(n::G_PRONOUN_SUBJECT), "search", &[v_text.clone(), v_start.clone(), v_pos.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_word = rt::lower(&rt::method(&v_found, "group", &[rt::k(K + 173 /* pron */).clone()], &[])?)?;
    return Ok(rt::method(&{ let mut d1201 = rt::Dict::default();
rt::dict_put(&mut d1201, rt::k(K + 174 /* her */).clone(), rt::k(K + 77 /* she */).clone())?;
rt::dict_put(&mut d1201, rt::k(K + 358 /* him */).clone(), rt::k(K + 78 /* he */).clone())?;
rt::dict_put(&mut d1201, rt::k(K + 359 /* them */).clone(), rt::k(K + 360 /* they */).clone())?;
rt::dict_put(&mut d1201, rt::k(K + 361 /* shes */).clone(), rt::k(K + 77 /* she */).clone())?;
rt::dict_put(&mut d1201, rt::k(K + 362 /* hes */).clone(), rt::k(K + 78 /* he */).clone())?;
rt::dict_put(&mut d1201, rt::k(K + 363 /* theyre */).clone(), rt::k(K + 360 /* they */).clone())?;
V::dict(d1201) }, "get", &[v_word.clone(), v_word.clone()], &[])?);
}
static SIG__the_pronoun: rt::Sig = rt::Sig { name: "_the_pronoun", params: &["text", "pos"], positional: 2, vararg: false, kwarg: false };

/// The relation the line named before a bare pronoun, when it names exactly one.
///
/// A line can name a person and then go on about them with a pronoun: "my mum is coming on
/// sunday, shes 60", "my sister is staying, her birthday is 3 May". The clause the pronoun sits
/// in names nobody, so the fact was filed against "she" and the store put it on whoever it had
/// heard of last - a sister from an earlier line got the mum's age, and then "how old is my
/// sister" said 60 while "how old is my mum" said she had never given it. The line named one
/// person, so that is who the pronoun is.
///
/// "" when the line names nobody (the store folds the pronoun onto the person the chat is about),
/// names more than one ("my mum and my sister are coming, shes 60" is genuinely either), or names
/// somebody the pronoun does not fit ("my mum is called janet and he is 72" is somebody else's
/// 72, and a fact on the wrong person is worse than one on nobody).
pub fn _the_person_the_pronoun_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_pronoun = a[2].clone();
    let mut v_fits = V::Undef;
    let mut v_who = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_parts = V::Undef;
    v_fits = if rt::eq_str(&v_pronoun, "she") { rt::g(n::G_SHE) } else { if rt::eq_str(&v_pronoun, "he") { rt::g(n::G_HE) } else { rt::b(B::frozenset, &[], &[])? } };
    if !rt::truthy(&v_fits) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_who = rt::k(K + 2 /*  */).clone();
    'l1203: for x1202 in rt::iter(&rt::method(&rt::g(n::G_RELATION_SAID), "finditer", &[v_text.clone(), V::Int(0), v_pos.clone()], &[])?)? {
        v_match = x1202;
        v_word = self::a_person_word(&[rt::lower(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::add(&rt::method(&v_match, "group", &[rt::k(K + 51 /* who */).clone()], &[])?, &{ let o1204 = rt::method(&v_match, "group", &[rt::k(K + 172 /* inlaw */).clone()], &[])?; if rt::truthy(&o1204) { o1204 } else { rt::k(K + 2 /*  */).clone() } })?)?], &[])?)?])?;
        if (rt::truthy(&v_who) && !rt::eq(&v_word, &v_who)) {
            return Ok(rt::k(K + 2 /*  */).clone());
        }
        v_who = v_word.clone();
    }
    if !rt::truthy(&v_who) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_parts = V::list({ let mut l1205: Vec<V> = Vec::new();
    for x1206 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 32 /* [-\\s]+ */).clone(), v_who.clone()], &[])?)? {
    let v_part = x1206;
    if !rt::truthy(&v_part) { continue; }
    l1205.push(v_part.clone());
    }
l1205 });
    return Ok(if (rt::contains(&v_fits, &v_who)? || { let mut r1207 = false;
    'g1207: for x1208 in rt::iter(&v_parts)? {
    let v_part = x1208;
    if rt::contains(&v_fits, &v_part)? { r1207 = true; break 'g1207; }
    }
r1207 }) { v_who.clone() } else { rt::k(K + 2 /*  */).clone() });
}
static SIG__the_person_the_pronoun_is: rt::Sig = rt::Sig { name: "_the_person_the_pronoun_is", params: &["text", "pos", "pronoun"], positional: 3, vararg: false, kwarg: false };

/// The name a clause opens with, or "" - "tom" in "tom is allergic to nuts".
pub fn _a_name_opening_the_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    let mut v_low = V::Undef;
    v_found = rt::method(&rt::g(n::G_NAME_THEN_THE_VERB), "match", &[{ let o1209 = v_clause.clone(); if rt::truthy(&o1209) { o1209 } else { rt::k(K + 2 /*  */).clone() } }], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    v_name = rt::method(&v_found, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
    v_low = self::_a_person_word(&[v_name.clone()])?;
    if (rt::contains(&rt::g(n::G_NOT_A_PERSON_WORD), &v_low)? || rt::contains(&rt::g(n::G_RELATIONS), &v_low)? || rt::contains(&rt::g(n::G_DIET_GROUP), &v_low)? || rt::contains(&rt::g(n::G_A_PRONOUN_NOT_A_NAME), &v_low)?) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    if !(rt::truthy(&self::_may_be_a_name(&[v_name.clone()])?) && rt::truthy(&self::_name_after_a_title(&[v_name.clone()])?)) {
        return Ok(rt::k(K + 2 /*  */).clone());
    }
    return Ok(v_name.clone());
}
static SIG__a_name_opening_the_clause: rt::Sig = rt::Sig { name: "_a_name_opening_the_clause", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The name of the person the clause ending at pos names, or "".
///
/// "tom is allergic to nuts" names Tom and nobody else, and "my son tom is allergic to nuts"
/// names the son, who is Tom - the relation is the store's word for him, so the name is kept
/// beside it rather than instead of it.
pub fn _the_name_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_match = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_who = V::Undef;
    let mut v_name = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_found = V::Undef;
    let mut v_low = V::Undef;
    v_start = V::Int(0);
    'l1211: for x1210 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE_BREAK), "finditer", &[v_text.clone(), V::Int(0), v_pos.clone()], &[])?)? {
        v_match = x1210;
        v_start = rt::method(&v_match, "end", &[], &[])?;
    }
    v_clause = rt::slice(&v_text, &v_start, &v_pos, &V::None)?;
    let w1212 = self::_the_person_without_a_relation(&[v_clause.clone()])?;
    let u1212 = rt::unpack(&w1212, 2)?;
    v_who = u1212[0].clone();
    v_name = u1212[1].clone();
    if (rt::truthy(&v_name) && !rt::truthy(&v_who)) {
        return Ok(v_name.clone());
    }
    if !rt::truthy(&v_who) {
        v_opening = self::_a_name_opening_the_clause(&[v_clause.clone()])?;
        if rt::truthy(&v_opening) {
            return Ok(v_opening.clone());
        }
    }
    if rt::truthy(&v_who) {
        v_found = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 364 /* \\b(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g(n::G_OTHER_NOUNS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 365))?, v_clause.clone(), V::Int(2)], &[])?;
        if rt::truthy(&v_found) {
            v_name = rt::method(&v_found, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
            v_low = rt::method(&rt::lower(&v_name)?, "strip", &[rt::k(K + 98 /* ' */).clone()], &[])?;
            if (!rt::contains(&rt::g(n::G_NOT_A_PERSON_WORD), &v_low)? && !rt::contains(&rt::g(n::G_RELATIONS), &v_low)? && rt::truthy(&self::_may_be_a_name(&[v_name.clone()])?) && rt::truthy(&self::_name_after_a_title(&[v_name.clone()])?)) {
                return Ok(v_name.clone());
            }
        }
    }
    return Ok(rt::k(K + 2 /*  */).clone());
}
static SIG__the_name_in_front: rt::Sig = rt::Sig { name: "_the_name_in_front", params: &["text", "pos"], positional: 2, vararg: false, kwarg: false };

/// The person a fact about somebody else belongs to: {"who": "mum"}, {"name": "Tom"} or
/// {"pronoun": "she"}.
///
/// A line can point at somebody without naming them ("shes allergic to nuts", "hes vegetarian
/// now"), and that person is still a person: a fact filed against nobody is an entry whose
/// "who" is missing, and the next reading of the same line stumbled over it. When the line named
/// one person before the pronoun, that person is who it is. {} means the line neither names
/// anybody nor points at anybody.
pub fn _a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_who = a[2].clone();
    let mut v_named = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_person = V::Undef;
    if rt::truthy(&v_who) {
        return Ok({ let mut d1213 = rt::Dict::default();
rt::dict_put(&mut d1213, rt::k(K + 51 /* who */).clone(), v_who.clone())?;
V::dict(d1213) });
    }
    v_named = self::_the_name_in_front(&[v_text.clone(), v_pos.clone()])?;
    if rt::truthy(&v_named) {
        return Ok({ let mut d1214 = rt::Dict::default();
rt::dict_put(&mut d1214, rt::k(K + 16 /* name */).clone(), v_named.clone())?;
V::dict(d1214) });
    }
    v_pronoun = self::_the_pronoun(&[v_text.clone(), v_pos.clone()])?;
    if !rt::truthy(&v_pronoun) {
        return Ok(V::dict(rt::Dict::default()));
    }
    v_person = self::_the_person_the_pronoun_is(&[v_text.clone(), v_pos.clone(), v_pronoun.clone()])?;
    if rt::truthy(&v_person) {
        return Ok({ let mut d1216 = rt::Dict::default();
rt::dict_put(&mut d1216, rt::k(K + 51 /* who */).clone(), v_person.clone())?;
V::dict(d1216) });
    }
    return Ok({ let mut d1217 = rt::Dict::default();
rt::dict_put(&mut d1217, rt::k(K + 72 /* pronoun */).clone(), v_pronoun.clone())?;
V::dict(d1217) });
}
static SIG__a_person: rt::Sig = rt::Sig { name: "_a_person", params: &["text", "pos", "who"], positional: 3, vararg: false, kwarg: false };

/// Whether two readings of one line are about the same person.
///
/// A reading that names the relation ("my son") and one that only has the pronoun ("she is 7")
/// are the same person only when the line named nobody else, so a named reading matches another
/// reading with that name and a pronoun reading matches the same pronoun. Merging a "she" into
/// "my son" would put somebody else's birthday on the son.
pub fn _same_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_seen = a[0].clone();
    let mut v_entry = a[1].clone();
    let mut v_who = V::Undef;
    let mut v_other = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    v_who = { let o1218 = rt::get(&v_seen, rt::k(K + 51 /* who */))?; if rt::truthy(&o1218) { o1218 } else { rt::k(K + 2 /*  */).clone() } };
    v_other = { let o1219 = rt::get(&v_entry, rt::k(K + 51 /* who */))?; if rt::truthy(&o1219) { o1219 } else { rt::k(K + 2 /*  */).clone() } };
    if (rt::truthy(&v_who) || rt::truthy(&v_other)) {
        v_mine = rt::lower(&rt::str(&{ let o1220 = rt::get(&v_seen, rt::k(K + 16 /* name */))?; if rt::truthy(&o1220) { o1220 } else { rt::k(K + 2 /*  */).clone() } }))?;
        v_theirs = rt::lower(&rt::str(&{ let o1221 = rt::get(&v_entry, rt::k(K + 16 /* name */))?; if rt::truthy(&o1221) { o1221 } else { rt::k(K + 2 /*  */).clone() } }))?;
        return Ok({ let o1222 = V::Bool(rt::eq(&v_who, &v_other)); if !rt::truthy(&o1222) { o1222 } else { V::Bool((!rt::truthy(&v_mine) || !rt::truthy(&v_theirs) || rt::eq(&v_mine, &v_theirs))) } });
    }
    return Ok(V::Bool((rt::truthy(&rt::get(&v_seen, rt::k(K + 72 /* pronoun */))?) && rt::eq(&rt::get(&v_seen, rt::k(K + 72 /* pronoun */))?, &rt::get(&v_entry, rt::k(K + 72 /* pronoun */))?))));
}
static SIG__same_person: rt::Sig = rt::Sig { name: "_same_person", params: &["seen", "entry"], positional: 2, vararg: false, kwarg: false };

/// {"name": "Ada", "age": 8} for "ada is 8", "no sam is 5", "ada's 8 now" - or None.
///
/// A whole line only, so "ada is 8 and sam is 4" is left to the relation readers and a clause
/// inside a longer sentence is not taken for a fact about anybody.
pub fn _a_name_and_a_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_name = V::Undef;
    let mut v_low = V::Undef;
    let mut v_age = V::Undef;
    let mut v_shown = V::Undef;
    v_match = rt::method(&rt::g(n::G_NAME_AND_A_FIGURE), "match", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::str(&{ let o1223 = v_text.clone(); if rt::truthy(&o1223) { o1223 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_name = rt::method(&v_match, "group", &[rt::k(K + 16 /* name */).clone()], &[])?;
    v_low = rt::lower(&v_name)?;
    if (rt::contains(&rt::g(n::G_NOT_A_NAME_FIGURE), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_THING), &v_low)? || rt::contains(&rt::g(n::G_NOT_A_NAME_STATE), &v_low)? || rt::contains(&rt::g(n::G_MONTHS), &v_low)? || rt::contains(&rt::g(n::G_DAYS), &v_low)?) {
        return Ok(V::None);
    }
    v_age = rt::b(B::int, &[rt::method(&v_match, "group", &[rt::k(K + 52 /* age */).clone()], &[])?], &[])?;
    if !{ let c1224_0 = V::Int(0); let c1224_1 = v_age.clone(); rt::lt(&c1224_0, &c1224_1)? && { let c1224_2 = V::Int(120); rt::le(&c1224_1, &c1224_2)? } } {
        return Ok(V::None);
    }
    v_shown = rt::add(&rt::method(&rt::slice(&v_name, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_name, &V::Int(1), &V::None, &V::None)?)?;
    return Ok({ let mut d1225 = rt::Dict::default();
rt::dict_put(&mut d1225, rt::k(K + 16 /* name */).clone(), v_shown.clone())?;
rt::dict_put(&mut d1225, rt::k(K + 52 /* age */).clone(), v_age.clone())?;
V::dict(d1225) });
}
static SIG__a_name_and_a_figure: rt::Sig = rt::Sig { name: "_a_name_and_a_figure", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the line ties the part to the person typing it, or only talks about parts.
///
/// A question about a part names one with nothing that makes it theirs, and reading it as a
/// complaint is the worst thing this reader can do: "who has a sore hip" filed a sore hip on the
/// person who asked, and the store then answered "what did i say was hurting" with a hip they had
/// never mentioned. Miss a bare "knee hurts" and nothing is lost; assert a complaint they did not
/// make and the store lies to them.
pub fn _tied_to_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_clause = V::Undef;
    v_before = rt::slice(&v_low, &V::None, &rt::method(&v_part, "start", &[], &[])?, &V::None)?;
    v_after = rt::slice(&v_low, &rt::method(&v_part, "end", &[], &[])?, &V::None, &V::None)?;
    if rt::truthy(&rt::method(&rt::g(n::G_MY_OWN_PART), "search", &[v_before.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_THE_PART_HURTS), "match", &[v_after.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_clause = rt::index(&rt::b(B::re_split, &[rt::k(K + 366 /* [,;.!?]|\\s+(?:and|but|so|then)\\s+ */).clone(), v_before.clone()], &[])?, &V::Int(-1))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_THE_PERSON_SAYS), "match", &[rt::strip(&v_clause)?], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BODY_HURTS), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_PLACE_ON_IT), "match", &[v_low.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_BODY_PLACE), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__tied_to_them: rt::Sig = rt::Sig { name: "_tied_to_them", params: &["part", "low"], positional: 2, vararg: false, kwarg: false };

/// Whether the part at this place in the line is the speaker's own body.
///
/// A part belongs to somebody else when a person word comes between them and it ("my mum has a
/// sore hip", "my son's back"), and when the line hands it to another body with his, her, their
/// or its ("my son hurt his arm"). Filing one of those as theirs put their mother's hip on them.
/// A part the line only talks about, with no owner at all, is nobody's: it is a question.
pub fn _theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_low = a[1].clone();
    let mut v_part_at = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_found = V::Undef;
    let mut v_between = V::Undef;
    let mut v_other = V::Undef;
    v_part_at = rt::method(&v_part, "start", &[], &[])?;
    v_owner = V::None;
    'l1227: for x1226 in rt::iter(&rt::method(&rt::g(n::G_SOMEONE_ELSE), "finditer", &[v_low.clone()], &[])?)? {
        v_found = x1226;
        if rt::lt(&rt::method(&v_found, "start", &[], &[])?, &v_part_at)? {
            v_owner = v_found.clone();
        }
    }
    if !rt::is_none(&v_owner) {
        v_between = rt::slice(&v_low, &rt::method(&v_owner, "end", &[], &[])?, &v_part_at, &V::None)?;
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 367 /* \\b(?:my|our|i|me|mine|myself)\\b */).clone(), v_between.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    'l1229: for x1228 in rt::iter(&rt::method(&rt::g(n::G_A_PART_HANDED_OVER), "finditer", &[v_low.clone()], &[])?)? {
        v_other = x1228;
        if (rt::le(&rt::method(&v_other, "end", &[], &[])?, &rt::add(&v_part_at, &V::Int(1))?)? && rt::lt(&rt::method(&v_other, "start", &[], &[])?, &v_part_at)?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(self::_tied_to_them(&[v_part.clone(), v_low.clone()])?);
}
static SIG__theirs: rt::Sig = rt::Sig { name: "_theirs", params: &["part", "low"], positional: 2, vararg: false, kwarg: false };

/// The part of them that is sore, and where on it, or None.
///
/// Filed as one record because it is one fact: the part, the side they gave ("left", "right",
/// "both"), the place on it ("outside", "lower"), and the line as they said it, so the store can
/// hand the words back instead of describing them. Read this way because nothing filed it at
/// all: "its on the outside of the knee" left the store holding no fact, and eight turns later
/// "and which knee was it" was answered with a hedge.
pub fn the_part_it_hurts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_part = V::Undef;
    let mut v_found = V::Undef;
    let mut v_lateral = V::Undef;
    let mut v_place = V::Undef;
    let mut v_held = V::Undef;
    if !rt::isa(&v_text, &[B::str]) {
        return Ok(V::None);
    }
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    v_part = V::None;
    'l1231: for x1230 in rt::iter(&rt::method(&rt::g(n::G_BODY_PART), "finditer", &[v_low.clone()], &[])?)? {
        v_found = x1230;
        if rt::truthy(&self::_theirs(&[v_found.clone(), v_low.clone()])?) {
            v_part = v_found.clone();
            break 'l1231;
        }
    }
    if rt::is_none(&v_part) {
        return Ok(V::None);
    }
    v_lateral = rt::method(&rt::g(n::G_BODY_LATERAL), "search", &[v_low.clone()], &[])?;
    v_place = rt::method(&rt::g(n::G_BODY_PLACE), "search", &[v_low.clone()], &[])?;
    if !(rt::truthy(&rt::method(&rt::g(n::G_BODY_HURTS), "search", &[v_low.clone()], &[])?) || rt::truthy(&v_lateral) || rt::truthy(&v_place)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 368 /* \\b(?:no|not|never)\\b[^.]{0,20} */), &rt::b(B::re_escape, &[rt::method(&v_part, "group", &[V::Int(1)], &[])?], &[])?)?, rt::k(K + 189 /* \\b */))?, v_low.clone()], &[])?) {
        return Ok(V::None);
    }
    if (!rt::truthy(&v_lateral) && !rt::truthy(&v_place) && rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 189 /* \\b */), &rt::b(B::re_escape, &[rt::method(&v_part, "group", &[V::Int(1)], &[])?], &[])?)?, rt::k(K + 369))?, v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_held = { let mut d1232 = rt::Dict::default();
rt::dict_put(&mut d1232, rt::k(K + 370 /* part */).clone(), rt::lower(&rt::method(&v_part, "group", &[V::Int(1)], &[])?)?)?;
rt::dict_put(&mut d1232, rt::k(K + 371 /* said */).clone(), rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&v_text)?], &[])?)?;
V::dict(d1232) };
    if rt::truthy(&v_lateral) {
        let w1233 = rt::lower(&rt::method(&v_lateral, "group", &[V::Int(1)], &[])?)?;
        rt::set_index(&v_held, rt::k(K + 372 /* side */), w1233)?;
    }
    if rt::truthy(&v_place) {
        let w1234 = rt::lower(&rt::method(&v_place, "group", &[V::Int(1)], &[])?)?;
        rt::set_index(&v_held, rt::k(K + 165 /* place */), w1234)?;
    }
    return Ok(v_held.clone());
}
static SIG_the_part_it_hurts: rt::Sig = rt::Sig { name: "the_part_it_hurts", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _extract(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_question = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_hurt = V::Undef;
    let mut v_diet = V::Undef;
    let mut v_name = V::Undef;
    let mut v_job = V::Undef;
    let mut v_city = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_place = V::Undef;
    let mut v_car = V::Undef;
    let mut v_places = V::Undef;
    let mut v_home = V::Undef;
    let mut v_home_said = V::Undef;
    let mut v_near = V::Undef;
    let mut v_origin = V::Undef;
    let mut v_born = V::Undef;
    let mut v_own = V::Undef;
    let mut v_allergies = V::Undef;
    let mut v_others = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_known = V::Undef;
    let mut v_key = V::Undef;
    let mut v_value = V::Undef;
    let mut v_merged = V::Undef;
    let mut v_held = V::Undef;
    let mut v_who = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_seen_who = V::Undef;
    let mut v_eating = V::Undef;
    let mut v_named = V::Undef;
    let mut v_underway = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_meat = V::Undef;
    let mut v_avoided = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_drank = V::Undef;
    let mut v_condition = V::Undef;
    let mut v_pets = V::Undef;
    let mut v_owned = V::Undef;
    let mut v_tastes = V::Undef;
    let mut v_budget = V::Undef;
    let mut v_money = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_a_year = V::Undef;
    let mut v_year = V::Undef;
    let mut v_said_budget = V::Undef;
    let mut v_kids = V::Undef;
    let mut v_age = V::Undef;
    let mut v_tall = V::Undef;
    let mut v_birthday = V::Undef;
    let mut v_date = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_relations = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_plan_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_first_word = V::Undef;
    let mut v_after_an_infinitive = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_deed = V::Undef;
    let mut v_several = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_correction = V::Undef;
    let mut v_made = V::Undef;
    let mut v_hedged = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_before = V::Undef;
    let mut v_wrong = V::Undef;
    let mut v_without_it = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_right = V::Undef;
    let mut v_denial = V::Undef;
    let mut v_said = V::Undef;
    let mut v_from_wrong = V::Undef;
    let mut v_paired = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_cleaned = V::Undef;
    v_found = V::dict(rt::Dict::default());
    v_hurt = self::the_part_it_hurts(&[v_text.clone()])?;
    if rt::truthy(&v_hurt) {
        let w1236 = v_hurt.clone();
        rt::set_index(&v_found, rt::k(K + 373 /* hurts */), w1236)?;
    }
    v_text = self::_the_numbers_in_words(&[v_text.clone()])?;
    v_diet = rt::method(&rt::g(n::G_VEGETARIAN), "search", &[v_text.clone()], &[])?;
    v_name = self::_name(&[v_text.clone()])?;
    if (rt::truthy(&v_name) && rt::truthy(&v_diet) && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 374 /* (?:i|we) */).clone(), rt::lower(&rt::method(&v_diet, "group", &[V::Int(1)], &[])?)?], &[])?)) {
        if rt::truthy(&rt::method(&rt::method(&rt::lower(&rt::method(&v_diet, "group", &[V::Int(2)], &[])?)?, "replace", &[rt::k(K + 157 /* - */).clone(), rt::k(K + 1 /*   */).clone()], &[])?, "startswith", &[rt::add(&self::_finish(&[v_name.clone()])?, rt::k(K + 1 /*   */))?], &[])?) {
            v_name = V::None;
        }
    }
    if rt::truthy(&v_name) {
        let w1237 = v_name.clone();
        rt::set_index(&v_found, rt::k(K + 16 /* name */), w1237)?;
    }
    let w1238 = self::_job_and_city(&[v_text.clone(), v_name.clone(), v_question.clone()])?;
    let u1238 = rt::unpack(&w1238, 3)?;
    v_job = u1238[0].clone();
    v_city = u1238[1].clone();
    v_frame = u1238[2].clone();
    if (!rt::truthy(&v_job) && rt::truthy(&rt::method(&rt::g(n::G_CHANGED_WORK), "search", &[v_text.clone()], &[])?)) {
        v_moved = rt::method(&rt::g(n::G_WORK_NOW), "search", &[v_text.clone()], &[])?;
        if rt::truthy(&v_moved) {
            v_place = self::_finish(&[rt::method(&v_moved, "group", &[V::Int(3)], &[])?])?;
            if (rt::truthy(&v_place) && !rt::contains(&rt::g(n::G_JOB_STOP), &v_place)? && rt::le(&V::int(rt::len(&rt::split(&v_place)?)?), &V::Int(3))?) {
                v_job = v_place.clone();
                v_frame = rt::join(rt::k(K + 1 /*   */), { let mut l1239: Vec<V> = Vec::new();
                for x1240 in rt::iter(&V::tuple(vec![rt::method(&v_moved, "group", &[V::Int(1)], &[])?, rt::method(&v_moved, "group", &[V::Int(2)], &[])?]))? {
                let v_part = x1240;
                if !rt::truthy(&v_part) { continue; }
                l1239.push(v_part.clone());
                }
l1239 })?;
            }
        }
    }
    if rt::truthy(&v_job) {
        let w1241 = v_job.clone();
        rt::set_index(&v_found, rt::k(K + 106 /* job */), w1241)?;
        if rt::truthy(&v_frame) {
            let w1242 = v_frame.clone();
            rt::set_index(&v_found, rt::k(K + 375 /* job_frame */), w1242)?;
        }
    }
    v_car = self::_car(&[v_text.clone()])?;
    if rt::truthy(&v_car) {
        let w1243 = v_car.clone();
        rt::set_index(&v_found, rt::k(K + 287 /* car */), w1243)?;
    }
    let w1244 = self::_places(&[v_text.clone()])?;
    let u1244 = rt::unpack(&w1244, 3)?;
    v_places = u1244[0].clone();
    v_home = u1244[1].clone();
    v_home_said = u1244[2].clone();
    if rt::is_none(&v_home) {
        v_near = rt::method(&rt::g(n::G_HOME_LOOSE), "search", &[v_text.clone()], &[])?;
        if (rt::truthy(&v_near) && !rt::contains(&rt::g(n::G_NOT_PLACES), &rt::lower(&rt::index(&rt::split(&rt::method(&v_near, "group", &[V::Int(1)], &[])?)?, &V::Int(0))?)?)?) {
            v_home = rt::method(&v_near, "group", &[V::Int(1)], &[])?;
            if !rt::contains(&v_places, &v_home)? {
                let _ = rt::method(&v_places, "append", &[v_home.clone()], &[])?;
            }
        }
    }
    v_origin = self::_from_place(&[v_text.clone()])?;
    if rt::truthy(&v_origin) {
        let w1245 = v_origin.clone();
        rt::set_index(&v_found, rt::k(K + 352 /* from */), w1245)?;
        if (!rt::truthy(&v_home) && !rt::contains(&v_places, &v_origin)?) {
            let _ = rt::method(&v_places, "append", &[v_origin.clone()], &[])?;
        }
    }
    v_born = self::_born_place(&[v_text.clone()])?;
    if rt::truthy(&v_born) {
        let w1246 = v_born.clone();
        rt::set_index(&v_found, rt::k(K + 376 /* born */), w1246)?;
    }
    'l1248: for x1247 in rt::iter(&v_places)? {
        v_place = x1247;
        let _ = rt::method(&rt::method(&v_found, "setdefault", &[rt::k(K + 377 /* places */).clone(), V::list(vec![])], &[])?, "append", &[v_place.clone()], &[])?;
    }
    if (rt::truthy(&v_home) && !rt::truthy(&v_city)) {
        v_city = v_home.clone();
        let w1250 = { let o1249 = v_home_said.clone(); if rt::truthy(&o1249) { o1249 } else { V::Bool(true) } };
        rt::set_index(&v_found, rt::k(K + 378 /* home */), w1250)?;
    }
    if (rt::truthy(&v_city) && !rt::contains(&rt::method(&v_found, "get", &[rt::k(K + 377 /* places */).clone(), V::list(vec![])], &[])?, &v_city)?) {
        let _ = rt::method(&rt::method(&v_found, "setdefault", &[rt::k(K + 377 /* places */).clone(), V::list(vec![])], &[])?, "append", &[v_city.clone()], &[])?;
    }
    if rt::truthy(&v_city) {
        let w1251 = v_city.clone();
        rt::set_index(&v_found, rt::k(K + 379 /* city */), w1251)?;
    }
    v_own = self::_own_states(&[v_text.clone()])?;
    if rt::truthy(&v_own) {
        let _ = rt::method(&v_found, "update", &[v_own.clone()], &[])?;
    }
    let w1252 = self::_allergies(&[v_text.clone()])?;
    let u1252 = rt::unpack(&w1252, 2)?;
    v_allergies = u1252[0].clone();
    v_others = u1252[1].clone();
    if rt::truthy(&v_allergies) {
        let w1253 = v_allergies.clone();
        rt::set_index(&v_found, rt::k(K + 192 /* allergies */), w1253)?;
    }
    'l1255: for x1254 in rt::iter(&self::_other_diets(&[v_text.clone()])?)? {
        v_entry = x1254;
        v_known = 'n1256: {         for x1257 in rt::iter(&v_others)? {
        let v_seen = x1257;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_entry.clone()])?) { continue; }
        break 'n1256 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_known) {
            let _ = rt::method(&v_others, "append", &[v_entry.clone()], &[])?;
        } else {
            let _ = rt::method(&v_known, "setdefault", &[rt::k(K + 197 /* diet */).clone(), rt::index(&v_entry, rt::k(K + 197 /* diet */))?], &[])?;
        }
    }
    'l1259: for x1258 in rt::iter(&self::_other_conditions(&[v_text.clone()])?)? {
        v_entry = x1258;
        v_known = 'n1260: {         for x1261 in rt::iter(&v_others)? {
        let v_seen = x1261;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_entry.clone()])?) { continue; }
        break 'n1260 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_known) {
            let _ = rt::method(&v_others, "append", &[v_entry.clone()], &[])?;
        } else {
            let _ = rt::method(&v_known, "setdefault", &[rt::k(K + 196 /* condition */).clone(), rt::index(&v_entry, rt::k(K + 196 /* condition */))?], &[])?;
        }
    }
    'l1263: for x1262 in rt::iter(&self::_other_jobs(&[v_text.clone()])?)? {
        v_entry = x1262;
        v_known = 'n1264: {         for x1265 in rt::iter(&v_others)? {
        let v_seen = x1265;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_entry.clone()])?) { continue; }
        break 'n1264 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_known) {
            let _ = rt::method(&v_others, "append", &[rt::b(B::dict, &[v_entry.clone()], &[])?], &[])?;
        } else {
            let _ = rt::method(&v_known, "setdefault", &[rt::k(K + 106 /* job */).clone(), rt::index(&v_entry, rt::k(K + 106 /* job */))?], &[])?;
        }
    }
    'l1267: for x1266 in rt::iter(&self::_other_states(&[v_text.clone()])?)? {
        v_entry = x1266;
        v_known = if (rt::truthy(&v_others) && rt::eq(&rt::index(&rt::index(&v_others, &V::Int(-1))?, rt::k(K + 51 /* who */))?, &rt::index(&v_entry, rt::k(K + 51 /* who */))?)) { rt::index(&v_others, &V::Int(-1))? } else { V::None };
        if rt::is_none(&v_known) {
            let _ = rt::method(&v_others, "append", &[rt::b(B::dict, &[v_entry.clone()], &[])?], &[])?;
        } else {
            'l1269: for x1268 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
                let w1270 = x1268;
                let u1270 = rt::unpack(&w1270, 2)?;
                v_key = u1270[0].clone();
                v_value = u1270[1].clone();
                let w1271 = v_value.clone();
                rt::set_index(&v_known, &v_key, w1271)?;
            }
        }
    }
    'l1273: for x1272 in rt::iter(&self::_other_ages(&[v_text.clone()])?)? {
        v_entry = x1272;
        v_known = 'n1274: {         for x1275 in rt::iter(&v_others)? {
        let v_seen = x1275;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_entry.clone()])?) { continue; }
        break 'n1274 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_known) {
            let _ = rt::method(&v_others, "append", &[rt::b(B::dict, &[v_entry.clone()], &[])?], &[])?;
        } else {
            if (rt::truthy(&rt::get(&v_entry, rt::k(K + 217 /* ages */))?) || rt::truthy(&rt::get(&v_known, rt::k(K + 217 /* ages */))?)) {
                v_merged = rt::add(&self::_ages_held(&[v_known.clone()])?, &V::list({ let mut l1276: Vec<V> = Vec::new();
                for x1277 in rt::iter(&self::_ages_held(&[v_entry.clone()])?)? {
                let v_age = x1277;
                if !!rt::contains(&self::_ages_held(&[v_known.clone()])?, &v_age)? { continue; }
                l1276.push(v_age.clone());
                }
l1276 }))?;
                v_held = self::_ages_held(&[v_entry.clone()])?;
                if (rt::truthy(&v_held) && rt::ge(&V::int(rt::len(&v_held)?), &V::int(rt::len(&self::_ages_held(&[v_known.clone()])?)?))?) {
                    v_merged = v_held.clone();
                }
                let _ = rt::method(&v_known, "pop", &[rt::k(K + 52 /* age */).clone(), V::None], &[])?;
                let w1278 = v_merged.clone();
                rt::set_index(&v_known, rt::k(K + 217 /* ages */), w1278)?;
                if rt::eq(&V::int(rt::len(&v_merged)?), &V::Int(1)) {
                    let w1279 = rt::index(&rt::method(&v_known, "pop", &[rt::k(K + 217 /* ages */).clone()], &[])?, &V::Int(0))?;
                    rt::set_index(&v_known, rt::k(K + 52 /* age */), w1279)?;
                }
            } else {
                let w1280 = rt::index(&v_entry, rt::k(K + 52 /* age */))?;
                rt::set_index(&v_known, rt::k(K + 52 /* age */), w1280)?;
                if rt::truthy(&rt::get(&v_entry, rt::k(K + 222 /* turns */))?) {
                    let w1281 = rt::index(&v_entry, rt::k(K + 222 /* turns */))?;
                    rt::set_index(&v_known, rt::k(K + 222 /* turns */), w1281)?;
                } else {
                    let _ = rt::method(&v_known, "pop", &[rt::k(K + 222 /* turns */).clone(), V::None], &[])?;
                }
            }
            if (rt::truthy(&rt::get(&v_entry, rt::k(K + 16 /* name */))?) && !rt::truthy(&rt::get(&v_known, rt::k(K + 16 /* name */))?)) {
                let w1282 = rt::index(&v_entry, rt::k(K + 16 /* name */))?;
                rt::set_index(&v_known, rt::k(K + 16 /* name */), w1282)?;
            }
        }
    }
    'l1284: for x1283 in rt::iter(&self::_a_relations_name(&[v_text.clone()])?)? {
        v_entry = x1283;
        v_known = 'n1285: {         for x1286 in rt::iter(&v_others)? {
        let v_seen = x1286;
        if !rt::truthy(&self::_same_person(&[v_seen.clone(), v_entry.clone()])?) { continue; }
        break 'n1285 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_known) {
            let _ = rt::method(&v_others, "append", &[rt::b(B::dict, &[v_entry.clone()], &[])?], &[])?;
        } else {
            let w1287 = rt::index(&v_entry, rt::k(K + 16 /* name */))?;
            rt::set_index(&v_known, rt::k(K + 16 /* name */), w1287)?;
        }
    }
    'l1289: for x1288 in rt::iter(&self::_relation_facts(&[v_text.clone()])?)? {
        v_entry = x1288;
        v_who = { let o1291 = rt::get(&v_entry, rt::k(K + 51 /* who */))?; if rt::truthy(&o1291) { o1291 } else { { let o1290 = rt::get(&v_entry, rt::k(K + 72 /* pronoun */))?; if rt::truthy(&o1290) { o1290 } else { rt::k(K + 2 /*  */).clone() } } } };
        v_known = V::None;
        'l1293: for x1292 in rt::iter(&v_others)? {
            v_seen = x1292;
            v_seen_who = { let o1295 = rt::get(&v_seen, rt::k(K + 51 /* who */))?; if rt::truthy(&o1295) { o1295 } else { { let o1294 = rt::get(&v_seen, rt::k(K + 72 /* pronoun */))?; if rt::truthy(&o1294) { o1294 } else { rt::k(K + 2 /*  */).clone() } } } };
            if (rt::truthy(&rt::get(&v_entry, rt::k(K + 16 /* name */))?) && rt::truthy(&rt::get(&v_seen, rt::k(K + 16 /* name */))?) && !rt::eq(&rt::lower(&rt::str(&rt::index(&v_entry, rt::k(K + 16 /* name */))?))?, &rt::lower(&rt::str(&rt::index(&v_seen, rt::k(K + 16 /* name */))?))?)) {
                continue 'l1293;
            }
            if (rt::truthy(&v_who) && (rt::eq(&v_seen_who, &v_who) || (!rt::truthy(&v_seen_who) && rt::truthy(&rt::get(&v_entry, rt::k(K + 72 /* pronoun */))?) && !rt::truthy(&rt::get(&v_seen, rt::k(K + 51 /* who */))?)))) {
                v_known = v_seen.clone();
                break 'l1293;
            }
        }
        if rt::is_none(&v_known) {
            let _ = rt::method(&v_others, "append", &[v_entry.clone()], &[])?;
            continue 'l1289;
        }
        'l1297: for x1296 in rt::iter(&rt::method(&v_entry, "items", &[], &[])?)? {
            let w1298 = x1296;
            let u1298 = rt::unpack(&w1298, 2)?;
            v_key = u1298[0].clone();
            v_value = u1298[1].clone();
            if rt::contains(rt::k(K + 356), &v_key)? {
                let w1300 = { let o1299 = rt::get(&v_known, &v_key)?; if rt::truthy(&o1299) { o1299 } else { v_value.clone() } };
                rt::set_index(&v_known, &v_key, w1300)?;
            } else {
                let _ = rt::method(&v_known, "setdefault", &[v_key.clone(), v_value.clone()], &[])?;
            }
        }
    }
    v_entry = self::_a_name_and_a_figure(&[v_text.clone()])?;
    if rt::truthy(&v_entry) {
        v_known = 'n1301: {         for x1302 in rt::iter(&v_others)? {
        let v_seen = x1302;
        if !rt::eq(&rt::lower(&rt::str(&{ let o1303 = rt::get(&v_seen, rt::k(K + 16 /* name */))?; if rt::truthy(&o1303) { o1303 } else { rt::k(K + 2 /*  */).clone() } }))?, &rt::lower(&rt::index(&v_entry, rt::k(K + 16 /* name */))?)?) { continue; }
        break 'n1301 v_seen.clone();
        }
V::None };
        if rt::is_none(&v_known) {
            let _ = rt::method(&v_others, "append", &[rt::b(B::dict, &[v_entry.clone()], &[])?], &[])?;
        } else {
            let w1304 = rt::index(&v_entry, rt::k(K + 52 /* age */))?;
            rt::set_index(&v_known, rt::k(K + 52 /* age */), w1304)?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 66 /* months */).clone(), V::None], &[])?;
            let _ = rt::method(&v_known, "pop", &[rt::k(K + 217 /* ages */).clone(), V::None], &[])?;
        }
    }
    if rt::truthy(&v_others) {
        'l1306: for x1305 in rt::iter(&v_others)? {
            v_entry = x1305;
            'l1308: for x1307 in rt::iter(rt::k(K + 380))? {
                v_key = x1307;
                if rt::contains(&v_entry, &v_key)? {
                    v_who = rt::get(&v_entry, rt::k(K + 51 /* who */))?;
                    if (rt::truthy(&v_who) && !rt::contains(&rt::method(&v_found, "get", &[rt::k(K + 381 /* people */).clone(), V::list(vec![])], &[])?, &v_who)?) {
                        let _ = rt::method(&rt::method(&v_found, "setdefault", &[rt::k(K + 381 /* people */).clone(), V::list(vec![])], &[])?, "append", &[v_who.clone()], &[])?;
                    }
                    break 'l1308;
                }
            }
        }
        let w1309 = v_others.clone();
        rt::set_index(&v_found, rt::k(K + 263 /* others */), w1309)?;
    }
    if (rt::truthy(&v_diet) && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 374 /* (?:i|we) */).clone(), rt::method(&v_diet, "group", &[V::Int(1)], &[])?, V::Int(2)], &[])?)) {
        v_eating = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::method(&v_diet, "group", &[V::Int(2)], &[])?)?, "replace", &[rt::k(K + 157 /* - */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?;
        let w1310 = rt::method(&rt::g(n::G_DIET_NAMES), "get", &[v_eating.clone(), v_eating.clone()], &[])?;
        rt::set_index(&v_found, rt::k(K + 197 /* diet */), w1310)?;
    }
    v_named = rt::method(&rt::g(n::G_DIET_NAMED), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_named) && !rt::contains(&v_found, rt::k(K + 197 /* diet */))?) {
        let w1311 = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?)?], &[])?, "replace", &[rt::k(K + 1 /*   */).clone(), rt::k(K + 157 /* - */).clone()], &[])?;
        rt::set_index(&v_found, rt::k(K + 197 /* diet */), w1311)?;
    }
    v_underway = rt::method(&rt::g(n::G_DIET_UNDERWAY), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_underway) && !rt::contains(&v_found, rt::k(K + 197 /* diet */))?) {
        if rt::truthy(&rt::method(&v_underway, "group", &[rt::k(K + 382 /* named */).clone()], &[])?) {
            let w1312 = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_underway, "group", &[rt::k(K + 382 /* named */).clone()], &[])?)?)?], &[])?, "replace", &[rt::k(K + 1 /*   */).clone(), rt::k(K + 157 /* - */).clone()], &[])?;
            rt::set_index(&v_found, rt::k(K + 197 /* diet */), w1312)?;
        } else {
            let w1313 = rt::k(K + 199 /* on a diet */).clone();
            rt::set_index(&v_found, rt::k(K + 197 /* diet */), w1313)?;
        }
    }
    v_doing = self::_a_way_of_eating_said_with_a_verb(&[v_text.clone()])?;
    if (rt::truthy(&v_doing) && !rt::contains(&v_found, rt::k(K + 197 /* diet */))?) {
        let w1314 = v_doing.clone();
        rt::set_index(&v_found, rt::k(K + 197 /* diet */), w1314)?;
    }
    v_bare = rt::method(&rt::g(n::G_DIET_BARE), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_bare) && !rt::contains(&v_found, rt::k(K + 197 /* diet */))?) {
        let w1315 = rt::method(rt::k(K + 157 /* - */), "join", &[rt::split(&rt::method(&rt::lower(&rt::method(&v_bare, "group", &[rt::k(K + 383 /* bare */).clone()], &[])?)?, "replace", &[rt::k(K + 157 /* - */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?;
        rt::set_index(&v_found, rt::k(K + 197 /* diet */), w1315)?;
    }
    v_meat = rt::method(&rt::g(n::G_NO_MEAT), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_meat) {
        v_avoided = self::_finish(&[rt::method(&v_meat, "group", &[V::Int(1)], &[])?])?;
        if rt::contains(&rt::g(n::G_NO_EAT_QUALIFIER), &v_avoided)? {
            v_rest = if rt::truthy(&rt::split(&rt::slice(&v_text, &rt::method(&v_meat, "end", &[], &[])?, &V::None, &V::None)?)?) { self::_finish(&[rt::index(&rt::split(&rt::slice(&v_text, &rt::method(&v_meat, "end", &[], &[])?, &V::None, &V::None)?)?, &V::Int(0))?])? } else { rt::k(K + 2 /*  */).clone() };
            if rt::contains(&rt::g(n::G_MEAT), &v_rest)? {
                v_avoided = rt::add(&rt::add(&v_avoided, rt::k(K + 1 /*   */))?, &v_rest)?;
            }
        }
        if (rt::truthy(&v_avoided) && !rt::contains(&rt::g(n::G__QUANTITY_WORDS), &rt::index(&rt::split(&rt::lower(&v_avoided)?)?, &V::Int(0))?)? && !rt::meets(&rt::b(B::set, &[rt::split(&v_avoided)?], &[])?, &rt::g(n::G_ALLERGY_STOP))?) {
            let w1316 = rt::add(rt::k(K + 269 /* no  */), &v_avoided)?;
            rt::set_index(&v_found, rt::k(K + 197 /* diet */), w1316)?;
            if rt::meets(&rt::g(n::G_MEAT), &rt::b(B::set, &[rt::split(&rt::method(&v_avoided, "replace", &[rt::k(K + 187 /* , */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?)? {
                let w1317 = V::Bool(true);
                rt::set_index(&v_found, rt::k(K + 384 /* no_meat */), w1317)?;
            }
        }
    }
    if !rt::truthy(&rt::get(&v_found, rt::k(K + 197 /* diet */))?) {
        v_drank = self::_the_drink_they_do_not_take(&[v_text.clone()])?;
        if rt::truthy(&v_drank) {
            let w1318 = rt::add(rt::k(K + 269 /* no  */), &v_drank)?;
            rt::set_index(&v_found, rt::k(K + 197 /* diet */), w1318)?;
        }
    }
    v_condition = rt::method(&rt::g(n::G_CONDITION), "search", &[v_text.clone()], &[])?;
    if rt::truthy(&v_condition) {
        let w1319 = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_condition, "group", &[V::Int(1)], &[])?)?)?], &[])?;
        rt::set_index(&v_found, rt::k(K + 196 /* condition */), w1319)?;
    }
    v_pets = self::_pets(&[v_text.clone(), v_question.clone()])?;
    if rt::truthy(&v_pets) {
        let w1320 = v_pets.clone();
        rt::set_index(&v_found, rt::k(K + 202 /* pets */), w1320)?;
    }
    v_owned = self::_owns(&[v_text.clone()])?;
    if rt::truthy(&v_owned) {
        let w1321 = v_owned.clone();
        rt::set_index(&v_found, rt::k(K + 385 /* owns */), w1321)?;
    }
    v_tastes = if rt::truthy(&rt::get(&v_found, rt::k(K + 197 /* diet */))?) { V::list(vec![]) } else { crate::memory::taste::read_all(&[v_text.clone()])? };
    if rt::truthy(&v_tastes) {
        let w1322 = v_tastes.clone();
        rt::set_index(&v_found, rt::k(K + 386 /* tastes */), w1322)?;
    }
    v_budget = { let o1334 = rt::method(&rt::g(n::G_BUDGET), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1334) { o1334 } else { { let o1333 = rt::method(&rt::g(n::G_SPEND_BUDGET), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1333) { o1333 } else { { let o1332 = rt::method(&rt::g(n::G_SPEND_FOR), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1332) { o1332 } else { { let o1331 = rt::method(&rt::g(n::G_INTENDED_SPEND), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1331) { o1331 } else { { let o1330 = rt::method(&rt::g(n::G_THE_THING_MAY_COST), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1330) { o1330 } else { { let o1329 = rt::method(&rt::g(n::G_ALL_I_CAN_DO), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1329) { o1329 } else { { let o1328 = rt::method(&rt::g(n::G_ONLY_HAVE), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1328) { o1328 } else { { let o1327 = rt::method(&rt::g(n::G_SPEND_BUDGET_NOW), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1327) { o1327 } else { { let o1326 = rt::method(&rt::g(n::G_STRETCH_BUDGET), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1326) { o1326 } else { { let o1325 = rt::method(&rt::g(n::G_BARE_BUDGET), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1325) { o1325 } else { { let o1324 = rt::method(&rt::g(n::G_BUDGET_ASKED), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1324) { o1324 } else { { let o1323 = rt::method(&rt::g(n::G_BUDGET_THOUGHT), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1323) { o1323 } else { rt::method(&rt::g(n::G_CEILING_BUDGET), "search", &[v_text.clone()], &[])? } } } } } } } } } } } } } } } } } } } } } } } };
    if !rt::truthy(&v_budget) {
        v_money = rt::method(&rt::g(n::G_INCOME), "search", &[v_text.clone()], &[])?;
        if (rt::truthy(&v_money) && !rt::truthy(&self::_paid_by_a_period(&[v_text.clone(), rt::method(&v_money, "end", &[], &[])?])?)) {
            v_money = V::None;
        }
        if !rt::truthy(&v_money) {
            v_bare = rt::method(&rt::g(n::G_INCOME_BARE), "search", &[v_text.clone()], &[])?;
            if (rt::truthy(&v_bare) && rt::truthy(&self::_paid_by_a_period(&[v_text.clone(), rt::method(&v_bare, "end", &[], &[])?])?)) {
                v_figure = rt::index(&rt::split(&rt::method(&v_bare, "group", &[V::Int(1)], &[])?)?, &V::Int(-1))?;
                if rt::ge(&rt::b(B::sum, &[rt::generator({ let mut l1335: Vec<V> = Vec::new();
                for x1336 in rt::iter(&v_figure)? {
                let v_ch = x1336;
                l1335.push(rt::method(&v_ch, "isdigit", &[], &[])?);
                }
l1335 })], &[])?, &V::Int(3))? {
                    v_money = v_bare.clone();
                }
            }
        }
        if !rt::truthy(&v_money) {
            'l1338: for x1337 in rt::iter(&rt::g(n::G_INCOME_A_YEAR))? {
                v_a_year = x1337;
                v_year = rt::method(&v_a_year, "search", &[v_text.clone()], &[])?;
                if (rt::truthy(&v_year) && rt::truthy(&self::_a_years_pay(&[rt::method(&v_year, "group", &[V::Int(1)], &[])?])?) && !rt::truthy(&rt::strip(&rt::method(&rt::slice(&v_text, &rt::method(&v_year, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 387 /*  .,;!?- */).clone()], &[])?)?)) {
                    v_money = v_year.clone();
                    break 'l1338;
                }
            }
        }
        if (rt::truthy(&v_money) && rt::truthy(&rt::method(&rt::g(n::G_INCOME_RATE), "match", &[v_text.clone(), rt::method(&v_money, "end", &[], &[])?], &[])?)) {
            v_money = V::None;
        }
        v_budget = v_money.clone();
    }
    if (rt::truthy(&v_budget) && !rt::eq_str(&rt::index(&self::subject(&[v_text.clone(), rt::method(&v_budget, "start", &[], &[])?])?, &V::Int(0))?, "other")) {
        v_said_budget = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_budget, "group", &[V::Int(1)], &[])?)?], &[])?, "rstrip", &[rt::k(K + 388 /* .,;: */).clone()], &[])?;
        if rt::is(&rt::getattr(&v_budget, "re")?, &rt::g(n::G_CEILING_BUDGET)) {
            v_said_budget = rt::add(rt::k(K + 389 /* no more than  */), &v_said_budget)?;
        }
        let w1339 = v_said_budget.clone();
        rt::set_index(&v_found, rt::k(K + 30 /* budget */), w1339)?;
    } else {
        if (!rt::truthy(&v_question) && rt::truthy(&self::vague_budget(&[v_text.clone()])?) && !rt::eq_str(&rt::index(&self::subject(&[v_text.clone(), V::Int(0)])?, &V::Int(0))?, "other")) {
            let w1340 = self::vague_budget(&[v_text.clone()])?;
            rt::set_index(&v_found, rt::k(K + 30 /* budget */), w1340)?;
        }
    }
    v_kids = self::kid_count(&[v_text.clone()])?;
    if !rt::is_none(&v_kids) {
        let w1341 = v_kids.clone();
        rt::set_index(&v_found, rt::k(K + 224 /* kids */), w1341)?;
    }
    v_age = { let o1342 = rt::method(&rt::g(n::G_AGE), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1342) { o1342 } else { rt::method(&rt::g(n::G_MY_AGE), "search", &[v_text.clone()], &[])? } };
    if rt::truthy(&v_age) {
        let w1343 = rt::b(B::int, &[rt::method(&v_age, "group", &[V::Int(1)], &[])?], &[])?;
        rt::set_index(&v_found, rt::k(K + 52 /* age */), w1343)?;
    }
    v_tall = self::_how_tall(&[v_text.clone()])?;
    if rt::truthy(&v_tall) {
        let w1344 = v_tall.clone();
        rt::set_index(&v_found, rt::k(K + 390 /* height */), w1344)?;
    }
    v_birthday = rt::method(&rt::g(n::G_BIRTHDAY), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_birthday) && !rt::eq_str(&rt::index(&self::subject(&[v_text.clone(), rt::method(&v_birthday, "start", &[], &[])?])?, &V::Int(0))?, "other")) {
        v_date = self::_a_birthday_date(&[rt::method(&v_birthday, "group", &[V::Int(1)], &[])?])?;
        if rt::truthy(&v_date) {
            let w1345 = v_date.clone();
            rt::set_index(&v_found, rt::k(K + 74 /* birthday */), w1345)?;
        }
    }
    v_weight = { let o1347 = rt::method(&rt::g(n::G_WEIGH), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1347) { o1347 } else { { let o1346 = rt::method(&rt::g(n::G_WEIGH_IM), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1346) { o1346 } else { rt::method(&rt::g(n::G_WEIGH_MY), "search", &[v_text.clone()], &[])? } } } };
    if (rt::truthy(&v_weight) && !rt::eq_str(&rt::index(&self::subject(&[v_text.clone(), rt::method(&v_weight, "start", &[], &[])?])?, &V::Int(0))?, "other")) {
        v_unit = self::_weight_unit(&[rt::method(&v_weight, "group", &[V::Int(2)], &[])?])?;
        if rt::truthy(&v_unit) {
            let w1348 = rt::add(&rt::add(&rt::method(&v_weight, "group", &[V::Int(1)], &[])?, rt::k(K + 1 /*   */))?, &v_unit)?;
            rt::set_index(&v_found, rt::k(K + 391 /* weight */), w1348)?;
            if rt::eq(&rt::str(&rt::get(&v_found, rt::k(K + 52 /* age */))?), &rt::method(&v_weight, "group", &[V::Int(1)], &[])?) {
                let _ = rt::method(&v_found, "pop", &[rt::k(K + 52 /* age */).clone(), V::None], &[])?;
            }
        }
    }
    v_relations = self::_people(&[v_text.clone()])?;
    if rt::truthy(&v_relations) {
        let w1349 = v_relations.clone();
        rt::set_index(&v_found, rt::k(K + 381 /* people */), w1349)?;
    }
    v_moved = self::_date_change(&[v_text.clone()])?;
    v_plan = rt::method(&rt::g(n::G_PLAN), "search", &[v_text.clone()], &[])?;
    if (rt::truthy(&v_plan) && rt::truthy(&self::_asks_about_the_plan(&[v_text.clone(), rt::method(&v_plan, "start", &[], &[])?])?)) {
        v_plan = V::None;
    }
    if (rt::truthy(&v_plan) && rt::truthy(&rt::method(&rt::g(n::G__GOT_A), "search", &[rt::method(&v_plan, "group", &[V::Int(0)], &[])?], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_FUTURE), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__GOT_TO), "search", &[v_text.clone()], &[])?)) {
        v_plan = V::None;
    }
    if (rt::truthy(&v_plan) && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 392 /* ^to\\s+(?:go|leave|head off|set off|get going|dash)\\b */).clone(), self::_plan_text(&[v_text.clone(), rt::method(&v_plan, "end", &[], &[])?])?, V::Int(2)], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__FAREWELL), "search", &[v_text.clone()], &[])?)) {
        v_plan = V::None;
    }
    if rt::truthy(&v_plan) {
        v_plan_text = self::_plan_text(&[v_text.clone(), rt::method(&v_plan, "end", &[], &[])?])?;
        v_words = rt::split(&rt::lower(&rt::b(B::re_sub, &[rt::k(K + 393 /* ^to\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_plan_text.clone()], &[("flags", V::Int(2))])?)?)?;
        'l1350: loop {
            if !(rt::truthy(&v_words) && rt::contains(rt::k(K + 394), &rt::index(&v_words, &V::Int(0))?)?) { break 'l1350; }
            let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
        }
        v_first_word = if rt::truthy(&v_words) { rt::index(&v_words, &V::Int(0))? } else { rt::k(K + 2 /*  */).clone() };
        v_after_an_infinitive = V::Bool((rt::truthy(&rt::b(B::re_match, &[rt::k(K + 395 /* to\\b */).clone(), v_plan_text.clone(), V::Int(2)], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_INFINITIVE_FRAME), "search", &[rt::method(&v_plan, "group", &[V::Int(0)], &[])?], &[])?)));
        if (rt::truthy(&v_plan_text) && !rt::truthy(&rt::b(B::re_match, &[rt::k(K + 396 /* (?:[£$€]|\\d) */).clone(), v_plan_text.clone()], &[])?) && !rt::contains(&rt::g(n::G_NOT_PLACES), &v_first_word)? && (rt::truthy(&v_after_an_infinitive) || (!rt::contains(&rt::g(n::G_PLACE_VERBS), &v_first_word)? && rt::truthy(&self::_a_plan_has_a_thing(&[v_plan_text.clone()])?)))) {
            v_verb = self::_plan_verb(&[v_plan.clone(), v_plan_text.clone()])?;
            if rt::truthy(&v_verb) {
                v_plan_text = rt::add(&rt::add(&rt::add(&v_verb, rt::k(K + 1 /*   */))?, &rt::lower(&rt::slice(&v_plan_text, &V::None, &V::Int(1), &V::None)?)?)?, &rt::slice(&v_plan_text, &V::Int(1), &V::None, &V::None)?)?;
            }
            let w1351 = v_plan_text.clone();
            rt::set_index(&v_found, rt::k(K + 350 /* plan */), w1351)?;
        }
    }
    if (rt::truthy(&rt::get(&v_found, rt::k(K + 350 /* plan */))?) && rt::truthy(&rt::get(&v_found, rt::k(K + 202 /* pets */))?)) {
        if rt::truthy(&rt::method(&rt::g(n::G_PETS), "search", &[rt::index(&v_found, rt::k(K + 350 /* plan */))?], &[])?) {
            rt::del_index(&v_found, rt::k(K + 350 /* plan */))?;
        }
    }
    'l1353: for x1352 in rt::iter(rt::k(K + 397))? {
        v_key = x1352;
        if rt::contains(&v_found, &v_key)? {
            v_kept = V::list({ let mut l1354: Vec<V> = Vec::new();
            for x1355 in { let mut l1356: Vec<V> = Vec::new();
            for x1357 in rt::iter(&rt::index(&v_found, &v_key)?)? {
            let v_v = x1357;
            l1356.push(self::_fact_value(&[v_v.clone()])?);
            }
l1356 }.into_iter() {
            let v_value = x1355;
            if !rt::truthy(&v_value) { continue; }
            l1354.push(v_value.clone());
            }
l1354 });
            if rt::truthy(&v_kept) {
                let w1358 = v_kept.clone();
                rt::set_index(&v_found, &v_key, w1358)?;
            } else {
                rt::del_index(&v_found, &v_key)?;
            }
        }
    }
    'l1361: for x1359 in rt::iter(&{ let o1360 = rt::get(&v_found, rt::k(K + 263 /* others */))?; if rt::truthy(&o1360) { o1360 } else { V::list(vec![]) } })? {
        v_entry = x1359;
        'l1363: for x1362 in rt::iter(rt::k(K + 398))? {
            v_key = x1362;
            if rt::contains(&v_entry, &v_key)? {
                let w1368 = V::list({ let mut l1364: Vec<V> = Vec::new();
                for x1365 in { let mut l1366: Vec<V> = Vec::new();
                for x1367 in rt::iter(&rt::index(&v_entry, &v_key)?)? {
                let v_v = x1367;
                l1366.push(self::_fact_value(&[v_v.clone()])?);
                }
l1366 }.into_iter() {
                let v_value = x1365;
                if !rt::truthy(&v_value) { continue; }
                l1364.push(v_value.clone());
                }
l1364 });
                rt::set_index(&v_entry, &v_key, w1368)?;
            }
        }
    }
    'l1370: for x1369 in rt::iter(rt::k(K + 399))? {
        v_key = x1369;
        if (rt::contains(&v_found, &v_key)? && !rt::truthy(&self::_fact_value(&[rt::index(&v_found, &v_key)?])?)) {
            rt::del_index(&v_found, &v_key)?;
        } else {
            if rt::contains(&v_found, &v_key)? {
                let w1371 = self::_fact_value(&[rt::index(&v_found, &v_key)?])?;
                rt::set_index(&v_found, &v_key, w1371)?;
            }
        }
    }
    if !rt::contains(&v_found, rt::k(K + 350 /* plan */))? {
        v_deed = V::list(vec![]);
        v_several = rt::b(B::list, &[self::_dated_plans(&[v_text.clone(), v_deed.clone()])?], &[])?;
        v_dated = { let o1372 = self::_appointment(&[v_text.clone()])?; if rt::truthy(&o1372) { o1372 } else { if rt::truthy(&v_several) { rt::index(&v_several, &V::Int(0))? } else { rt::k(K + 2 /*  */).clone() } } };
        if rt::truthy(&v_dated) {
            let w1373 = v_dated.clone();
            rt::set_index(&v_found, rt::k(K + 350 /* plan */), w1373)?;
            if rt::gt(&V::int(rt::len(&v_several)?), &V::Int(1))? {
                let w1374 = v_several.clone();
                rt::set_index(&v_found, rt::k(K + 400 /* plans_today */), w1374)?;
            }
        } else {
            if rt::truthy(&v_deed) {
                let w1375 = rt::index(&v_deed, &V::Int(0))?;
                rt::set_index(&v_found, rt::k(K + 401 /* done */), w1375)?;
            }
        }
    }
    if (rt::contains(&v_found, rt::k(K + 350 /* plan */))? && rt::is_none(&v_moved)) {
        let w1377 = { let o1376 = rt::method(&v_found, "pop", &[rt::k(K + 400 /* plans_today */).clone(), V::None], &[])?; if rt::truthy(&o1376) { o1376 } else { rt::index(&v_found, rt::k(K + 350 /* plan */))? } };
        rt::set_index(&v_found, rt::k(K + 351 /* plans */), w1377)?;
    }
    if !rt::is_none(&v_moved) {
        let _ = rt::method(&v_found, "pop", &[rt::k(K + 350 /* plan */).clone(), V::None], &[])?;
        let _ = rt::method(&v_found, "pop", &[rt::k(K + 351 /* plans */).clone(), V::None], &[])?;
    }
    v_correction = { let o1385 = rt::method(&rt::g(n::G_CORRECTION_SAID), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1385) { o1385 } else { { let o1384 = rt::method(&rt::g(n::G_CORRECTION), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1384) { o1384 } else { { let o1383 = rt::method(&rt::g(n::G_CORRECTION_PAIR), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1383) { o1383 } else { { let o1382 = rt::method(&rt::g(n::G_CORRECTION_NUMBER_PAIR), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1382) { o1382 } else { { let o1381 = self::_a_day_taken_back(&[v_text.clone()])?; if rt::truthy(&o1381) { o1381 } else { { let o1380 = self::_a_moved_time(&[v_text.clone()])?; if rt::truthy(&o1380) { o1380 } else { { let o1379 = rt::method(&rt::g(n::G_CORRECTION_CLOCK), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1379) { o1379 } else { { let o1378 = rt::method(&rt::g(n::G_CLOCK_PREFERRED), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1378) { o1378 } else { rt::method(&rt::g(n::G_CORRECTION_MAKE), "search", &[v_text.clone()], &[])? } } } } } } } } } } } } } } } };
    v_made = V::Bool((!rt::is_none(&v_correction) && rt::is(&rt::getattr(&v_correction, "re")?, &rt::g(n::G_CORRECTION_MAKE))));
    v_hedged = V::None;
    if rt::is_none(&v_correction) {
        v_dated = { let o1387 = rt::method(&rt::g(n::G_CORRECTION_DATE), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1387) { o1387 } else { { let o1386 = rt::method(&rt::g(n::G_CORRECTION_DATE_GOING), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1386) { o1386 } else { rt::method(&rt::g(n::G_CORRECTION_GOING_MOVED), "search", &[v_text.clone()], &[])? } } } };
        if !rt::is_none(&v_dated) {
            let w1389 = { let mut d1388 = rt::Dict::default();
rt::dict_put(&mut d1388, rt::k(K + 402 /* to */).clone(), self::_tidy(&[rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_dated, "group", &[rt::k(K + 73 /* date */).clone()], &[])?)?], &[])?])?)?;
rt::dict_put(&mut d1388, rt::k(K + 352 /* from */).clone(), V::None)?;
V::dict(d1388) };
            rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1389)?;
        }
    }
    if (rt::is_none(&v_correction) && !rt::contains(&v_found, rt::k(K + 95 /* correction */))?) {
        v_hedged = if !rt::is_none(&v_correction) { V::None } else { rt::method(&rt::g(n::G_CORRECTION_HEDGED), "search", &[v_text.clone()], &[])? };
        if !rt::is_none(&v_hedged) {
            v_correction = v_hedged.clone();
        }
        v_bare = if !rt::is_none(&v_correction) { V::None } else { rt::method(&rt::g(n::G_CORRECTION_BARE), "search", &[v_text.clone()], &[])? };
        if (!rt::is_none(&v_bare) && !rt::contains(&rt::g(n::G_CORRECTION_BARE_NO), &rt::lower(&rt::method(&v_bare, "group", &[V::Int(1)], &[])?)?)? && !rt::contains(&rt::g(n::G_CORRECTION_BARE_NO), &rt::lower(&rt::strip(&self::_the_value_alone(&[rt::index(&rt::method(&rt::g(n::G_COPULA_SPLIT), "split", &[rt::method(&v_bare, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(0))?])?)?)?)?) {
            v_correction = v_bare.clone();
        }
        if rt::is_none(&v_correction) {
            v_named = rt::method(&rt::g(n::G_NO_THEN_A_THING_NAMED), "search", &[v_text.clone()], &[])?;
            if (!rt::is_none(&v_named) && !rt::contains(&rt::g(n::G_ANIMALS), &rt::index(&rt::split(&rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?)?, &V::Int(0))?)?) {
                v_correction = v_named.clone();
            }
        }
    }
    if (rt::is_none(&v_correction) && !rt::is_none(&v_moved)) {
        let w1391 = { let mut d1390 = rt::Dict::default();
rt::dict_put(&mut d1390, rt::k(K + 402 /* to */).clone(), v_moved.clone())?;
rt::dict_put(&mut d1390, rt::k(K + 352 /* from */).clone(), V::None)?;
V::dict(d1390) };
        rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1391)?;
    }
    if rt::is_none(&v_correction) {
        v_amount = { let o1392 = rt::method(&rt::g(n::G_AMOUNT_CORRECTION), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1392) { o1392 } else { rt::method(&rt::g(n::G_AMOUNT_CORRECTION_BARE), "search", &[v_text.clone()], &[])? } };
        if rt::truthy(&v_amount) {
            v_before = rt::b(B::set, &[rt::slice(&rt::b(B::re_findall, &[rt::k(K + 105 /* [a-z']+ */).clone(), rt::lower(&rt::slice(&v_text, &V::None, &rt::method(&v_amount, "start", &[], &[])?, &V::None)?)?], &[])?, &V::Int(-4), &V::None, &V::None)?], &[])?;
            if !rt::meets(&v_before, &rt::g(n::G_AMOUNT_WISH))? {
                let w1394 = { let mut d1393 = rt::Dict::default();
rt::dict_put(&mut d1393, rt::k(K + 402 /* to */).clone(), rt::method(&rt::method(&v_amount, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 115 /*  ., */).clone()], &[])?)?;
rt::dict_put(&mut d1393, rt::k(K + 352 /* from */).clone(), V::None)?;
V::dict(d1393) };
                rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1394)?;
            }
        }
    }
    if (rt::truthy(&v_correction) && !rt::truthy(&self::_is_only_the_take_back(&[rt::method(&v_correction, "group", &[V::Int(1)], &[])?, self::denials(&[v_text.clone(), V::None])?])?)) {
        v_wrong = if rt::gt(&rt::getattr(&rt::getattr(&v_correction, "re")?, "groups")?, &V::Int(1))? { rt::method(&v_correction, "group", &[V::Int(2)], &[])? } else { V::None };
        v_value = self::_the_value_alone(&[rt::index(&rt::method(&rt::g(n::G_COPULA_SPLIT), "split", &[rt::method(&v_correction, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(0))?])?;
        v_without_it = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 312 /* ^(?:on|in|at)\\s+ */).clone(), rt::k(K + 2 /*  */).clone(), v_value.clone()], &[("flags", V::Int(2))])?)?;
        if (rt::truthy(&v_without_it) && rt::truthy(&self::a_value(&[v_without_it.clone()])?)) {
            v_value = v_without_it.clone();
        }
        v_value = { let o1395 = crate::memory::named::the_name_in(&[v_value.clone()])?; if rt::truthy(&o1395) { o1395 } else { v_value.clone() } };
        if (rt::truthy(&self::a_value(&[v_value.clone()])?) || !rt::is_none(&v_hedged)) {
            let w1397 = { let mut d1396 = rt::Dict::default();
rt::dict_put(&mut d1396, rt::k(K + 402 /* to */).clone(), self::_tidy(&[v_value.clone()])?)?;
rt::dict_put(&mut d1396, rt::k(K + 352 /* from */).clone(), if rt::truthy(&v_wrong) { self::_tidy_apart(&[v_wrong.clone()])? } else { V::None })?;
V::dict(d1396) };
            rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1397)?;
            if rt::truthy(&v_made) {
                let w1398 = V::Bool(true);
                rt::set_index(&rt::index(&v_found, rt::k(K + 95 /* correction */))?, rt::k(K + 403 /* make */), w1398)?;
            }
        }
    }
    if !rt::contains(&v_found, rt::k(K + 95 /* correction */))? {
        v_amount = { let o1399 = rt::method(&rt::g(n::G_AMOUNT_CORRECTION), "search", &[v_text.clone()], &[])?; if rt::truthy(&o1399) { o1399 } else { rt::method(&rt::g(n::G_AMOUNT_CORRECTION_BARE), "search", &[v_text.clone()], &[])? } };
        if rt::truthy(&v_amount) {
            v_before = rt::b(B::set, &[rt::slice(&rt::b(B::re_findall, &[rt::k(K + 105 /* [a-z']+ */).clone(), rt::lower(&rt::slice(&v_text, &V::None, &rt::method(&v_amount, "start", &[], &[])?, &V::None)?)?], &[])?, &V::Int(-4), &V::None, &V::None)?], &[])?;
            if !rt::meets(&v_before, &rt::g(n::G_AMOUNT_WISH))? {
                let w1401 = { let mut d1400 = rt::Dict::default();
rt::dict_put(&mut d1400, rt::k(K + 402 /* to */).clone(), rt::method(&rt::method(&v_amount, "group", &[V::Int(1)], &[])?, "strip", &[rt::k(K + 115 /*  ., */).clone()], &[])?)?;
rt::dict_put(&mut d1400, rt::k(K + 352 /* from */).clone(), V::None)?;
V::dict(d1400) };
                rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1401)?;
            }
        }
    }
    if (!rt::contains(&v_found, rt::k(K + 95 /* correction */))? && rt::is_none(&rt::get(&v_found, rt::k(K + 354 /* drop */))?)) {
        v_pair = rt::method(&rt::g(n::G_CORRECTION_NOT_PAIR), "search", &[v_text.clone()], &[])?;
        if !rt::is_none(&v_pair) {
            let p1402_0 = self::_tidy(&[rt::method(&v_pair, "group", &[V::Int(2)], &[])?])?;
            let p1402_1 = self::_tidy(&[rt::method(&v_pair, "group", &[V::Int(1)], &[])?])?;
            v_right = p1402_0;
            v_wrong = p1402_1;
            if (rt::truthy(&self::a_value(&[v_right.clone()])?) && rt::truthy(&self::a_value(&[v_wrong.clone()])?) && !rt::contains(&rt::g(n::G_NOT_A_DAY), &rt::lower(&v_right)?)? && !rt::contains(&rt::g(n::G_NOT_A_DAY), &rt::lower(&v_wrong)?)?) {
                let w1404 = { let mut d1403 = rt::Dict::default();
rt::dict_put(&mut d1403, rt::k(K + 402 /* to */).clone(), v_right.clone())?;
rt::dict_put(&mut d1403, rt::k(K + 352 /* from */).clone(), v_wrong.clone())?;
V::dict(d1403) };
                rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1404)?;
            }
        }
    }
    if (!rt::contains(&v_found, rt::k(K + 95 /* correction */))? && rt::is_none(&rt::get(&v_found, rt::k(K + 354 /* drop */))?)) {
        v_denial = rt::method(&rt::g(n::G_DENIAL_OF_A_VALUE), "match", &[v_text.clone()], &[])?;
        if (!rt::is_none(&v_denial) && !rt::truthy(&self::a_name_is_taken_back(&[v_text.clone()])?)) {
            let p1405_0 = rt::method(&v_denial, "group", &[rt::k(K + 87 /* value */).clone()], &[])?;
            let p1405_1 = rt::method(&v_denial, "group", &[rt::k(K + 89 /* wrong */).clone()], &[])?;
            v_said = p1405_0;
            v_wrong = p1405_1;
            if (rt::truthy(&v_said) && rt::truthy(&rt::method(&v_denial, "group", &[rt::k(K + 88 /* says */).clone()], &[])?) && rt::truthy(&self::a_value(&[v_said.clone()])?)) {
                v_from_wrong = if (rt::truthy(&v_wrong) && rt::truthy(&self::a_value(&[v_wrong.clone()])?) && !rt::eq(&rt::lower(&v_wrong)?, &rt::lower(&v_said)?)) { self::_tidy(&[v_wrong.clone()])? } else { V::None };
                let w1407 = { let mut d1406 = rt::Dict::default();
rt::dict_put(&mut d1406, rt::k(K + 402 /* to */).clone(), self::_tidy(&[v_said.clone()])?)?;
rt::dict_put(&mut d1406, rt::k(K + 352 /* from */).clone(), v_from_wrong.clone())?;
V::dict(d1406) };
                rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1407)?;
            } else {
                if (rt::truthy(&v_said) && !rt::truthy(&rt::method(&v_denial, "group", &[rt::k(K + 88 /* says */).clone()], &[])?)) {
                }
            }
        }
    }
    if (!rt::contains(&v_found, rt::k(K + 95 /* correction */))? && rt::is_none(&rt::get(&v_found, rt::k(K + 354 /* drop */))?)) {
        v_paired = rt::method(&rt::g(n::G_CORRECTION_NOT_TO), "search", &[v_text.clone()], &[])?;
        if !rt::is_none(&v_paired) {
            let p1408_0 = self::_tidy(&[rt::method(&v_paired, "group", &[V::Int(1)], &[])?])?;
            let p1408_1 = self::_tidy(&[rt::method(&v_paired, "group", &[V::Int(2)], &[])?])?;
            v_wrong = p1408_0;
            v_right = p1408_1;
            v_right = rt::b(B::re_sub, &[rt::k(K + 404 /* \\s+(?:instead|then|now)\\b\\W*$ */).clone(), rt::k(K + 2 /*  */).clone(), v_right.clone()], &[("flags", V::Int(2))])?;
            if (rt::truthy(&self::a_value(&[v_wrong.clone()])?) && rt::truthy(&self::a_value(&[v_right.clone()])?) && !rt::contains(&rt::g(n::G_NOT_A_DAY), &rt::lower(&v_wrong)?)? && !rt::contains(&rt::g(n::G_NOT_A_DAY), &rt::lower(&v_right)?)? && !rt::eq(&rt::lower(&v_wrong)?, &rt::lower(&v_right)?)) {
                let w1410 = { let mut d1409 = rt::Dict::default();
rt::dict_put(&mut d1409, rt::k(K + 402 /* to */).clone(), v_right.clone())?;
rt::dict_put(&mut d1409, rt::k(K + 352 /* from */).clone(), v_wrong.clone())?;
V::dict(d1409) };
                rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1410)?;
            }
        }
        v_gone = rt::method(&rt::g(n::G_CORRECTION_NOT), "search", &[v_text.clone()], &[])?;
        if (!rt::is_none(&v_gone) && !rt::contains(&v_found, rt::k(K + 95 /* correction */))?) {
            v_value = rt::index(&rt::method(&rt::g(n::G_COPULA_SPLIT), "split", &[rt::method(&v_gone, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(0))?;
            if (rt::truthy(&self::a_value(&[v_value.clone()])?) && !rt::contains(&rt::g(n::G_NOT_A_DAY), &rt::lower(&v_value)?)?) {
                let w1411 = self::_tidy(&[v_value.clone()])?;
                rt::set_index(&v_found, rt::k(K + 354 /* drop */), w1411)?;
            }
        }
    }
    if (!rt::truthy(&v_found) && rt::truthy(&rt::method(&rt::g(n::G_RETRACT), "match", &[rt::strip(&rt::str(&{ let o1412 = v_text.clone(); if rt::truthy(&o1412) { o1412 } else { rt::k(K + 2 /*  */).clone() } }))?], &[])?)) {
        let w1413 = V::Bool(true);
        rt::set_index(&v_found, rt::k(K + 405 /* retract */), w1413)?;
    }
    'l1415: for x1414 in rt::iter(&rt::b(B::list, &[rt::method(&v_found, "items", &[], &[])?], &[])?)? {
        let w1416 = x1414;
        let u1416 = rt::unpack(&w1416, 2)?;
        v_key = u1416[0].clone();
        v_value = u1416[1].clone();
        if (rt::isa(&v_value, &[B::str]) && rt::truthy(&v_value)) {
            v_kept = self::no_tone(&[v_value.clone()])?;
            if rt::truthy(&v_kept) {
                let w1417 = v_kept.clone();
                rt::set_index(&v_found, &v_key, w1417)?;
            } else {
                rt::del_index(&v_found, &v_key)?;
            }
        } else {
            if (rt::isa(&v_value, &[B::list]) && { let mut r1418 = true;
            'g1418: for x1419 in rt::iter(&v_value)? {
            let v_item = x1419;
            if !rt::isa(&v_item, &[B::str]) { r1418 = false; break 'g1418; }
            }
r1418 }) {
                v_cleaned = V::list({ let mut l1420: Vec<V> = Vec::new();
                for x1421 in rt::iter(&v_value)? {
                let v_item = x1421;
                l1420.push(V::tuple(vec![v_item.clone(), self::no_tone(&[v_item.clone()])?]));
                }
l1420 });
                let w1425 = V::list({ let mut l1422: Vec<V> = Vec::new();
                for x1423 in rt::iter(&v_cleaned)? {
                let u1424 = rt::unpack(&x1423, 2)?;
                let v_item = u1424[0].clone();
                let v_kept = u1424[1].clone();
                if !(rt::truthy(&v_kept) && !rt::truthy(&rt::method(&rt::g(n::G_RETRACT), "match", &[v_kept.clone()], &[])?)) { continue; }
                l1422.push(v_kept.clone());
                }
l1422 });
                rt::set_index(&v_found, &v_key, w1425)?;
                if !rt::truthy(&rt::index(&v_found, &v_key)?) {
                    rt::del_index(&v_found, &v_key)?;
                }
            }
        }
    }
    'l1428: for x1426 in rt::iter(&{ let o1427 = rt::get(&v_found, rt::k(K + 263 /* others */))?; if rt::truthy(&o1427) { o1427 } else { V::list(vec![]) } })? {
        v_entry = x1426;
        'l1430: for x1429 in rt::iter(&rt::b(B::list, &[rt::method(&v_entry, "items", &[], &[])?], &[])?)? {
            let w1431 = x1429;
            let u1431 = rt::unpack(&w1431, 2)?;
            v_key = u1431[0].clone();
            v_value = u1431[1].clone();
            if rt::eq_str(&v_key, "who") {
                continue 'l1430;
            }
            if (rt::isa(&v_value, &[B::str]) && rt::truthy(&v_value)) {
                let w1432 = self::no_tone(&[v_value.clone()])?;
                rt::set_index(&v_entry, &v_key, w1432)?;
            } else {
                if (rt::isa(&v_value, &[B::list]) && { let mut r1433 = true;
                'g1433: for x1434 in rt::iter(&v_value)? {
                let v_item = x1434;
                if !rt::isa(&v_item, &[B::str]) { r1433 = false; break 'g1433; }
                }
r1433 }) {
                    let w1439 = V::list({ let mut l1435: Vec<V> = Vec::new();
                    for x1436 in { let mut l1437: Vec<V> = Vec::new();
                    for x1438 in rt::iter(&v_value)? {
                    let v_item = x1438;
                    l1437.push(self::no_tone(&[v_item.clone()])?);
                    }
l1437 }.into_iter() {
                    let v_kept = x1436;
                    if !rt::truthy(&v_kept) { continue; }
                    l1435.push(v_kept.clone());
                    }
l1435 });
                    rt::set_index(&v_entry, &v_key, w1439)?;
                }
            }
        }
    }
    if (!rt::contains(&v_found, rt::k(K + 95 /* correction */))? && rt::truthy(&rt::method(&rt::g(n::G_CORRECTION_MARK), "search", &[v_text.clone()], &[])?)) {
        'l1441: for x1440 in rt::iter(&rt::g(n::G_CORRECT_FROM_MARK))? {
            v_key = x1440;
            v_value = rt::get(&v_found, &v_key)?;
            if rt::isa(&v_value, &[B::list]) {
                v_value = if rt::truthy(&v_value) { rt::index(&v_value, &V::Int(0))? } else { V::None };
            }
            if rt::isa(&v_value, &[B::int, B::float]) {
                v_value = rt::str(&v_value);
            }
            if (!rt::isa(&v_value, &[B::str]) || !rt::truthy(&rt::strip(&v_value)?)) {
                continue 'l1441;
            }
            if !rt::truthy(&self::a_value(&[v_value.clone()])?) {
                continue 'l1441;
            }
            let w1443 = { let mut d1442 = rt::Dict::default();
rt::dict_put(&mut d1442, rt::k(K + 402 /* to */).clone(), self::_tidy(&[v_value.clone()])?)?;
rt::dict_put(&mut d1442, rt::k(K + 352 /* from */).clone(), V::None)?;
V::dict(d1442) };
            rt::set_index(&v_found, rt::k(K + 95 /* correction */), w1443)?;
            break 'l1441;
        }
    }
    return Ok(v_found.clone());
}
static SIG__extract: rt::Sig = rt::Sig { name: "_extract", params: &["text", "question"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_breeds, rt::import_from(crate::understanding::ID, "breeds")?);
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_normalize, rt::import_from(crate::understanding::ID, "normalize")?);
    rt::gset(n::G_EMOTION_WORDS, rt::import_from(crate::understanding::kinds::ID, "EMOTION_WORDS")?);
    rt::gset(n::G_VERB_FORMS, rt::import_from(crate::understanding::kinds::ID, "VERB_FORMS")?);
    rt::gset(n::G_STRONG, rt::import_from(crate::understanding::topics::ID, "STRONG")?);
    rt::gset(n::G_PHRASES, rt::import_from(crate::understanding::topics::ID, "PHRASES")?);
    rt::gset(n::G_WORD_NUMBERS, rt::import_from(crate::understanding::topics::ID, "WORD_NUMBERS")?);
    rt::gset(n::G_CONDITIONS, rt::import_from(crate::understanding::topics::ID, "CONDITIONS")?);
    rt::gset(n::G_the_name_in, rt::import_from(crate::memory::named::ID, "the_name_in")?);
    rt::gset(n::G_taste, rt::import_from(crate::memory::ID, "taste")?);
    rt::gset(n::G_TAIL_OFF, rt::import_from(crate::memory::filler::ID, "TAIL_OFF")?);
    rt::gset(n::G_NOT_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 406))?], &[])?);
    rt::gset(n::G_NAME_TAIL_MIN, rt::k(K + 407).clone());
    rt::gset(n::G_NAMES_THAT_LOOK_LIKE_STATES, rt::b(B::frozenset, &[rt::split(rt::k(K + 408))?], &[])?);
    rt::gset(n::G_NOT_NAMES_EXTRA, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 409))?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 410))?], &[])?)?);
    rt::gset(n::G_NOT_A_NAME_FEELING, rt::freeze({ let mut t1444 = rt::Set::default();
    for x1445 in rt::iter(&rt::method(&rt::g_checked(n::G_EMOTION_WORDS, "EMOTION_WORDS")?, "values", &[], &[])?)? {
    let v_cues = x1445;
    for x1446 in rt::iter(&v_cues)? {
    let v_cue = x1446;
    for x1447 in rt::iter(&rt::split(&v_cue)?)? {
    let v_word = x1447;
    let y1444 = v_word.clone();
    rt::set_put(&mut t1444, y1444)?;
    }
    }
    }
t1444 }));
    rt::gset(n::G_NOT_A_NAME_LAUGH, rt::b(B::frozenset, &[rt::g_checked(crate::understanding::lexicon::n::G_LAUGHTER, "LAUGHTER")?], &[])?);
    rt::gset(n::G_CONDITIONS_OF_THE_MIND, rt::b(B::frozenset, &[rt::split(rt::k(K + 411))?], &[])?);
    rt::gset(n::G__health_words, rt::def(&SIG__health_words, vec![], self::_health_words));
    rt::gset(n::G_NOT_A_NAME_ILLNESS, self::_health_words(&[])?);
    rt::gset(n::G_NOT_A_NAME_TRAIT, rt::b(B::frozenset, &[rt::g_checked(crate::understanding::lexicon::n::G_TRAITS, "TRAITS")?], &[])?);
    rt::gset(n::G_NOT_A_NAME_DESCRIBING, rt::b(B::frozenset, &[rt::split(rt::k(K + 412))?], &[])?);
    rt::gset(n::G_NOT_A_NAME_CONDITION, rt::b(B::frozenset, &[rt::split(rt::k(K + 413 /* bipolar froze */))?], &[])?);
    rt::gset(n::G_NOT_A_NAME_STATE, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_NOT_A_NAME_FEELING, "NOT_A_NAME_FEELING")?, &rt::g_checked(n::G_NOT_A_NAME_ILLNESS, "NOT_A_NAME_ILLNESS")?)?, &rt::g_checked(n::G_NOT_A_NAME_TRAIT, "NOT_A_NAME_TRAIT")?)?, &rt::g_checked(n::G_NOT_A_NAME_DESCRIBING, "NOT_A_NAME_DESCRIBING")?)?, &rt::g_checked(n::G_NOT_A_NAME_CONDITION, "NOT_A_NAME_CONDITION")?)?);
    rt::gset(n::G_NAME_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 414))?], &[])?);
    rt::gset(n::G_NAME_FILLER_PHRASES, rt::k(K + 415).clone());
    rt::gset(n::G_NAME_FOLLOWERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 416))?], &[])?);
    rt::gset(n::G_NAME_PLACE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 417 /* from in near at live living moved moving */))?], &[])?);
    rt::gset(n::G_PLACE_JOIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 418 /* in near at to from round around outside */))?], &[])?);
    rt::gset(n::G_NAME_SAYS_ABOUT_ME, rt::b(B::frozenset, &[rt::split(rt::k(K + 419))?], &[])?);
    rt::gset(n::G_NAME_ASIDES, rt::k(K + 420).clone());
    rt::gset(n::G_NAME_ANSWER_HEDGES, rt::pattern(&rt::add(&rt::add(rt::k(K + 364 /* \\b(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::add(&rt::g_checked(n::G_NAME_ASIDES, "NAME_ASIDES")?, rt::k(K + 421))?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_without_the_hedges, rt::def(&SIG_without_the_hedges, vec![], self::without_the_hedges));
    rt::gset(n::G_NAME_MIDDLE, rt::k(K + 422).clone());
    rt::gset(n::G_ANNOUNCED_NAME_PATTERNS, V::tuple(vec![rt::pattern(&rt::add(&rt::add(rt::k(K + 423 /* \\bmy name(?:['\\u2019]s| is|s)\\s+ */), &rt::g_checked(n::G_NAME_MIDDLE, "NAME_MIDDLE")?)?, rt::k(K + 424 /* ([a-z][a-z'-]{1,19}) */))?, &V::Int(2))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 425 /* \\bcall me\\s+ */), &rt::g_checked(n::G_NAME_MIDDLE, "NAME_MIDDLE")?)?, rt::k(K + 424 /* ([a-z][a-z'-]{1,19}) */))?, &V::Int(2))?, rt::pattern(rt::k(K + 426 /* \\b(?:i am|i'm|im)\\s+(?:called|named)\\s+([a-z][a-z'-]{1,19}) */), &V::Int(2))?, rt::pattern(&rt::add(&rt::add(rt::k(K + 427 /* ^\\W*(?:the\\s+)?names?(?:['\\u2019]s)?\\s+(?:is\\s+)? */), &rt::g_checked(n::G_NAME_MIDDLE, "NAME_MIDDLE")?)?, rt::k(K + 428))?, &V::Int(2))?]));
    rt::gset(n::G_GOES_BY_NAME, rt::pattern(rt::k(K + 429 /* \\b(?:i|we)\\s+go(?:es)?\\s+by\\s+([a-z][a-z'-]{1,19}) */), &V::Int(2))?);
    rt::gset(n::G_CLAUSE_SPLIT, rt::pattern(rt::k(K + 430 /* \\b(?:but|and|though|although)\\b|[;,.!?] */), &V::Int(0))?);
    rt::gset(n::G_GUESSED_NAME_PATTERNS, V::tuple(vec![rt::pattern(rt::k(K + 431 /* \\b(?:i am|i'm|im|we are|we're)\\s+([A-Z][a-z'-]{1,19})\\b */), &V::Int(0))?, rt::pattern(rt::k(K + 432 /* \\b(?:i am|i'm|im|we are|we're)\\s+([a-z][a-z'-]{1,19})\\b */), &V::Int(2))?, rt::g_checked(n::G_GOES_BY_NAME, "GOES_BY_NAME")?]));
    rt::gset(n::G_GO_BY_WAYS, rt::b(B::frozenset, &[rt::split(rt::k(K + 433))?], &[])?);
    rt::gset(n::G_MONTHS, rt::b(B::frozenset, &[rt::split(rt::k(K + 434))?], &[])?);
    rt::gset(n::G_DAYS, rt::b(B::frozenset, &[rt::split(rt::k(K + 435))?], &[])?);
    rt::gset(n::G_COUNTRIES, rt::b(B::frozenset, &[rt::split(rt::k(K + 436))?], &[])?);
    rt::gset(n::G_NOT_POSITIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 437))?], &[])?);
    rt::gset(n::G_NOT_PLACES, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_MONTHS, "MONTHS")?, &rt::g_checked(n::G_DAYS, "DAYS")?)?, &rt::g_checked(n::G_NOT_NAMES, "NOT_NAMES")?)?, &rt::g_checked(n::G_NOT_POSITIONS, "NOT_POSITIONS")?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 438))?], &[])?)?);
    rt::gset(n::G_PLACE_AFTER, rt::pattern(rt::k(K + 439), &V::Int(0))?);
    rt::gset(n::G_PLACE_LOWER, rt::pattern(rt::k(K + 440), &V::Int(2))?);
    rt::gset(n::G_NOT_A_FACT, rt::b(B::frozenset, &[rt::split(rt::k(K + 441))?], &[])?);
    rt::gset(n::G_ASK_WORDS, rt::bit_or(&rt::g_checked(n::G_NOT_A_FACT, "NOT_A_FACT")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 442))?], &[])?)?);
    rt::gset(n::G_AFTER_THEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 443))?], &[])?);
    rt::gset(n::G__fact_value, rt::def(&SIG__fact_value, vec![], self::_fact_value));
    rt::gset(n::G_HOME_IN, rt::k(K + 444).clone());
    rt::gset(n::G_DWELLING, rt::k(K + 445).clone());
    rt::gset(n::G_HOME_DWELL, rt::pattern(&rt::add(&rt::add(rt::k(K + 446), &rt::g_checked(n::G_DWELLING, "DWELLING")?)?, rt::k(K + 447))?, &V::Int(2))?);
    rt::gset(n::G_HOME_PLACE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 448), &rt::g_checked(n::G_HOME_IN, "HOME_IN")?)?, rt::k(K + 449 /* )?| */))?, &rt::g_checked(n::G_HOME_IN, "HOME_IN")?)?, rt::k(K + 450))?, &V::Int(2))?);
    rt::gset(n::G_HOME_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 451))?], &[])?);
    rt::gset(n::G_FROM_PLACE, rt::pattern(rt::k(K + 452), &V::Int(2))?);
    rt::gset(n::G_FROM_MORE, rt::pattern(rt::k(K + 453), &V::Int(2))?);
    rt::gset(n::G_FROM_GROWN, rt::pattern(rt::k(K + 454), &V::Int(2))?);
    rt::gset(n::G_GROWN_NOT_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 455))?], &[])?);
    rt::gset(n::G_GROWN_ARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 456 /* a an some such every any this that these those */))?], &[])?);
    rt::gset(n::G_GROWN_NEAR, rt::pattern(rt::k(K + 457), &V::Int(2))?);
    rt::gset(n::G_grown_up_in_a_place, rt::def(&SIG_grown_up_in_a_place, vec![], self::grown_up_in_a_place));
    rt::gset(n::G__grown_up_in_a_place, rt::def(&SIG__grown_up_in_a_place, vec![], self::_grown_up_in_a_place));
    rt::gset(n::G_PLACE_MIDDLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 458))?], &[])?);
    rt::gset(n::G_PLACE_NAME_FIRST, rt::b(B::frozenset, &[rt::split(rt::k(K + 459))?], &[])?);
    rt::gset(n::G_PLACE_LOWER_NAMED, rt::pattern(&rt::add(&rt::add(rt::k(K + 460), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_PLACE_NAME_FIRST, "PLACE_NAME_FIRST")?], &[])?], &[])?)?, rt::k(K + 461 /* )\\s+([a-z][a-z]{2,})\\b */))?, &V::Int(2))?);
    rt::gset(n::G__an_everyday_word, rt::def(&SIG__an_everyday_word, vec![], self::_an_everyday_word));
    rt::gset(n::G_COUNTRY_CAPS, rt::k(K + 462).clone());
    rt::gset(n::G_COUNTRY_ARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 463))?], &[])?);
    rt::gset(n::G_PLACE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 464))?], &[])?);
    rt::gset(n::G_HOME_LOOSE, rt::pattern(rt::k(K + 465), &V::Int(0))?);
    rt::gset(n::G_SHORT_LIST, rt::pattern(rt::k(K + 466 /* ^\\W*(?:[A-Z][a-z]+)(?:\\s*(?:,|and|or)\\s*[A-Z][a-z]+)+\\W*$ */), &V::Int(0))?);
    rt::gset(n::G_DENIAL_WORDS, rt::pattern(rt::k(K + 467), &V::Int(2))?);
    rt::gset(n::G_DENIAL_OF, rt::pattern(rt::k(K + 468), &V::Int(2))?);
    rt::gset(n::G_DIET_PLANS, rt::k(K + 469).clone());
    rt::gset(n::G_DIET_PLAN_WORD, rt::k(K + 470).clone());
    rt::gset(n::G_DIET_OFF, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 471), &rt::g_checked(n::G_DIET_PLAN_WORD, "DIET_PLAN_WORD")?)?, rt::k(K + 472))?, &rt::g_checked(n::G_DIET_PLAN_WORD, "DIET_PLAN_WORD")?)?, rt::k(K + 473))?, &rt::g_checked(n::G_DIET_PLAN_WORD, "DIET_PLAN_WORD")?)?, rt::k(K + 474))?, &rt::g_checked(n::G_DIET_PLAN_WORD, "DIET_PLAN_WORD")?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_CLAUSE_EDGE, rt::pattern(rt::k(K + 475), &V::Int(2))?);
    rt::gset(n::G_NOT_HAVE, rt::pattern(rt::k(K + 476), &V::Int(2))?);
    rt::gset(n::G_NOT_HAVE_LONGER, rt::pattern(rt::k(K + 477), &V::Int(2))?);
    rt::gset(n::G_HAVE_NONE, rt::pattern(rt::k(K + 478), &V::Int(2))?);
    rt::gset(n::G_A_COMPOUND_AFTER, rt::pattern(rt::k(K + 479 /* \\s+[a-z]+s\\b */), &V::Int(2))?);
    rt::gset(n::G_WITHOUT_ANIMAL, rt::pattern(rt::k(K + 480), &V::Int(2))?);
    rt::gset(n::G_NOT_JUST, rt::pattern(rt::k(K + 481 /* \\bnot\\s+(?:(?:a|an|the|any|my|our)\\s+)?$ */), &V::Int(2))?);
    rt::gset(n::G_TAKEN_BACK_BEFORE, rt::pattern(rt::k(K + 482), &V::Int(2))?);
    rt::gset(n::G_BARE_NO, rt::pattern(rt::k(K + 483), &V::Int(2))?);
    rt::gset(n::G_NO_THEN_A_THING, rt::pattern(rt::k(K + 484), &V::Int(2))?);
    rt::gset(n::G_GIVEN_AWAY, rt::pattern(rt::k(K + 485), &V::Int(2))?);
    rt::gset(n::G_NO_PETS, rt::pattern(rt::k(K + 486), &V::Int(2))?);
    rt::gset(n::G_EVERYTHING, rt::k(K + 487 /* * */).clone());
    rt::gset(n::G_DIED, rt::pattern(rt::k(K + 488), &V::Int(2))?);
    rt::gset(n::G_ANIMAL_DEATH, rt::pattern(rt::k(K + 489), &V::Int(2))?);
    rt::gset(n::G_LOSS_ALL, rt::pattern(rt::k(K + 490), &V::Int(2))?);
    rt::gset(n::G_PET_PRONOUN, rt::pattern(rt::k(K + 491 /* \\b(?P<pron>him|her|it|them|those|they|he|she)\\b */), &V::Int(2))?);
    rt::gset(n::G_PLURAL_PRONOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 492 /* them those they */))?], &[])?);
    rt::gset(n::G_HEDGE, rt::pattern(rt::k(K + 493), &V::Int(2))?);
    rt::gset(n::G_ALLERGY, rt::pattern(rt::k(K + 494 /* \\ballergic to ([a-z]+(?:[ ,]+(?:and )?[a-z]+){0,3}) */), &V::Int(2))?);
    rt::gset(n::G_CONTRAST, rt::pattern(rt::k(K + 495), &V::Int(2))?);
    rt::gset(n::G_CANNOT_EAT, rt::pattern(rt::k(K + 496), &V::Int(2))?);
    rt::gset(n::G_X_ALLERGY, rt::pattern(rt::k(K + 497 /* \\b([a-z]+)\\s+allerg(?:y|ies)\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_AN_ALLERGEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 498))?], &[])?);
    rt::gset(n::G_VEGETARIAN, rt::pattern(rt::k(K + 499), &V::Int(2))?);
    rt::gset(n::G_NO_MEAT, rt::pattern(rt::k(K + 500), &V::Int(2))?);
    rt::gset(n::G_DRINK, rt::b(B::frozenset, &[rt::split(rt::k(K + 501))?], &[])?);
    rt::gset(n::G_NO_DRINK, rt::pattern(rt::k(K + 502), &V::Int(2))?);
    rt::gset(n::G_GAVE_UP_DRINK, rt::pattern(rt::k(K + 503), &V::Int(2))?);
    rt::gset(n::G_GAVE_UP_DRINK_THING, rt::pattern(rt::k(K + 504), &V::Int(2))?);
    rt::gset(n::G_NOT_DRINKING, rt::pattern(rt::k(K + 505), &V::Int(2))?);
    rt::gset(n::G_NO_DRINK_THING, rt::pattern(rt::k(K + 506), &V::Int(2))?);
    rt::gset(n::G__the_drink_they_do_not_take, rt::def(&SIG__the_drink_they_do_not_take, vec![], self::_the_drink_they_do_not_take));
    rt::gset(n::G_MEAT, rt::b(B::frozenset, &[rt::split(rt::k(K + 507))?], &[])?);
    rt::gset(n::G_ANIMALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 508))?], &[])?);
    rt::gset(n::G_FREE_FROM, rt::k(K + 509).clone());
    rt::gset(n::G_DIET_FREE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 510 /* dairy gluten lactose nut egg sugar soya soy wheat yeast */))?], &[])?);
    rt::gset(n::G_OTHER_DIET, rt::pattern(&rt::add(&rt::add(rt::k(K + 511), &rt::g_checked(n::G_FREE_FROM, "FREE_FROM")?)?, rt::k(K + 512))?, &V::Int(2))?);
    rt::gset(n::G_THEIR_BACK, rt::pattern(rt::k(K + 513), &V::Int(2))?);
    rt::gset(n::G_A_CORRECTION, rt::pattern(rt::k(K + 514), &V::Int(2))?);
    rt::gset(n::G_A_NEGATOR_IN_BETWEEN, rt::pattern(rt::k(K + 515 /* \\b(?:not|never|no\\s+longer|n'?t|nt)\\b|\\wnt\\b */), &V::Int(2))?);
    rt::gset(n::G_ALLERGEN_PLURALS, rt::k(K + 516).clone());
    rt::gset(n::G_ONE_MORE_FOODS, rt::b(B::frozenset, &[rt::split(rt::k(K + 517))?], &[])?);
    rt::gset(n::G_ONE_MORE_HEAD, rt::pattern(rt::k(K + 518), &V::Int(2))?);
    rt::gset(n::G_ONE_MORE_TAIL, rt::pattern(rt::k(K + 519), &V::Int(2))?);
    rt::gset(n::G_NOT_THEIRS, rt::pattern(rt::k(K + 520), &V::Int(2))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_A_WISH, rt::pattern(rt::k(K + 521), &V::Int(2))?);
    rt::gset(n::G_NOT_THEIRS_AFTER, rt::pattern(rt::k(K + 522), &V::Int(2))?);
    rt::gset(n::G_THEIRS_WORD, rt::pattern(rt::k(K + 523), &V::Int(2))?);
    rt::gset(n::G_COMING_HOME, rt::pattern(rt::k(K + 524), &V::Int(2))?);
    rt::gset(n::G_ON_ITS_WAY_BETWEEN, rt::pattern(rt::k(K + 525), &V::Int(2))?);
    rt::gset(n::G__coming_home, rt::def(&SIG__coming_home, vec![], self::_coming_home));
    rt::gset(n::G__only_wanted, rt::def(&SIG__only_wanted, vec![], self::_only_wanted));
    rt::gset(n::G__not_theirs, rt::def(&SIG__not_theirs, vec![], self::_not_theirs));
    rt::gset(n::G__a_wish_for, rt::def(&SIG__a_wish_for, vec![], self::_a_wish_for));
    rt::gset(n::G_CONDITION, rt::pattern(rt::k(K + 526), &V::Int(2))?);
    rt::gset(n::G_DIET_NAMES, rt::k(K + 527).clone());
    rt::gset(n::G_DIET_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 528))?], &[])?);
    rt::gset(n::G_SOBER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 529 /* teetotal teetotaller tee-total non-drinker nondrinker sober */))?], &[])?);
    rt::gset(n::G_DIET_NAMED, rt::pattern(&rt::add(&rt::add(rt::k(K + 530), &rt::g_checked(n::G_DIET_PLANS, "DIET_PLANS")?)?, rt::k(K + 531 /* )\\s+diet\\b */))?, &V::Int(2))?);
    rt::gset(n::G_DIET_UNDERWAY, rt::pattern(&rt::add(&rt::add(rt::k(K + 532), &rt::g_checked(n::G_DIET_PLANS, "DIET_PLANS")?)?, rt::k(K + 533 /* )\\b|(?P<diet>diet)\\b)|(?P<dieting>dieting)\\b) */))?, &V::Int(2))?);
    rt::gset(n::G_DIET_BARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 534 /* \\b(?:i'm|im|i am|i've been|ive been)\\s+(?P<bare> */), &rt::g_checked(n::G_FREE_FROM, "FREE_FROM")?)?, rt::k(K + 535))?, &V::Int(2))?);
    rt::gset(n::G_DIET_DOING, rt::pattern(rt::k(K + 536), &V::Int(2))?);
    rt::gset(n::G_DIET_WHAT, rt::b(B::frozenset, &[rt::split(rt::k(K + 537))?], &[])?);
    rt::gset(n::G_DIET_WHAT_TWO, rt::k(K + 538).clone());
    rt::gset(n::G__the_food_named, rt::def(&SIG__the_food_named, vec![], self::_the_food_named));
    rt::gset(n::G_DIET_QUIT, rt::pattern(rt::k(K + 539), &V::Int(2))?);
    rt::gset(n::G_EATING_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 540 /* eating drinking having taking */))?], &[])?);
    rt::gset(n::G_QUIT_AS_DOING, rt::k(K + 541).clone());
    rt::gset(n::G__a_way_of_eating_said_with_a_verb, rt::def(&SIG__a_way_of_eating_said_with_a_verb, vec![], self::_a_way_of_eating_said_with_a_verb));
    rt::gset(n::G_DIET_BACK, rt::pattern(rt::k(K + 542), &V::Int(2))?);
    rt::gset(n::G_DIET_STOP_A_WAY_OF_EATING, rt::b(B::frozenset, &[rt::split(rt::k(K + 543))?], &[])?);
    rt::gset(n::G_NO_EAT_QUALIFIER, rt::b(B::frozenset, &[rt::split(rt::k(K + 544 /* red white processed raw oily fatty farmed */))?], &[])?);
    rt::gset(n::G_PETS, rt::pattern(rt::k(K + 545), &V::Int(2))?);
    rt::gset(n::G_NOT_A_COUNT_GAP, rt::k(K + 546).clone());
    rt::gset(n::G_AGE_GAP_WORD, rt::k(K + 547).clone());
    rt::gset(n::G_PET_COUNT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 548), &rt::g_checked(n::G_NOT_A_COUNT_GAP, "NOT_A_COUNT_GAP")?)?, rt::k(K + 214 /* (?: */))?, &rt::g_checked(n::G_NOT_A_COUNT_GAP, "NOT_A_COUNT_GAP")?)?, &rt::g_checked(n::G_AGE_GAP_WORD, "AGE_GAP_WORD")?)?, rt::k(K + 549 /* [a-z-]+\\s+){0,2}$ */))?, &V::Int(2))?);
    rt::gset(n::G_PET_COUNT_WORDS, rt::k(K + 550).clone());
    rt::gset(n::G_NAME_WORD, rt::pattern(rt::k(K + 551 /* ^[A-Za-z][a-z'-]{1,19}$ */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 552))?], &[])?);
    rt::gset(n::G_ANOTHER_ANIMAL, rt::pattern(rt::k(K + 553), &V::Int(2))?);
    rt::gset(n::G_ALSO_HAVE, rt::pattern(rt::k(K + 554), &V::Int(2))?);
    rt::gset(n::G_NOT_THEIR_DETERMINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 555 /* his her their */))?], &[])?);
    rt::gset(n::G_PET_TITLE, rt::pattern(rt::k(K + 556), &V::Int(0))?);
    rt::gset(n::G_PET_VERB_NAME, rt::pattern(&rt::add(&rt::add(rt::k(K + 557), &rt::getattr(&rt::g_checked(n::G_PET_TITLE, "PET_TITLE")?, "pattern")?)?, rt::k(K + 558 /* )\\s+)?(?P<name>[A-Za-z][A-Za-z'-]{1,19})\\b */))?, &V::Int(0))?);
    rt::gset(n::G_PET_PRONOUN_NAME, rt::pattern(rt::k(K + 559), &V::Int(0))?);
    rt::gset(n::G_NOT_THE_VERB_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 560))?], &[])?);
    rt::gset(n::G_NOT_A_PRONOUN_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 561 /* him her it them he she they us me you */))?], &[])?);
    rt::gset(n::G_PET_NAME, rt::pattern(&rt::add(&rt::add(rt::k(K + 562 /* \\b(?:called|named)\\s+(?:(?P<title> */), &rt::getattr(&rt::g_checked(n::G_PET_TITLE, "PET_TITLE")?, "pattern")?)?, rt::k(K + 563 /* )\\s+)?(?P<name>[A-Z][a-z'-]+|[a-z][a-z'-]+)\\b */))?, &V::Int(0))?);
    rt::gset(n::G_NAME_AFTER_TITLE, rt::b(B::frozenset, &[rt::k(K + 564).clone()], &[])?);
    rt::gset(n::G__with_title, rt::def(&SIG__with_title, vec![], self::_with_title));
    rt::gset(n::G__name_at, rt::def(&SIG__name_at, vec![], self::_name_at));
    rt::gset(n::G_PET_IS_NAME, rt::pattern(&rt::add(&rt::add(rt::k(K + 565), &rt::getattr(&rt::g_checked(n::G_PET_TITLE, "PET_TITLE")?, "pattern")?)?, rt::k(K + 566 /* )s?\\s+)?(?P<name>[A-Z][a-z'-]{1,20})\\b */))?, &V::Int(0))?);
    rt::gset(n::G_PET_POSSESSIVE_NAME, rt::pattern(&rt::add(&rt::add(rt::k(K + 567), &rt::getattr(&rt::g_checked(n::G_PET_TITLE, "PET_TITLE")?, "pattern")?)?, rt::k(K + 558 /* )\\s+)?(?P<name>[A-Za-z][A-Za-z'-]{1,19})\\b */))?, &V::Int(2))?);
    rt::gset(n::G_PET_APPOSITIVE, rt::pattern(rt::k(K + 568), &V::Int(0))?);
    rt::gset(n::G_PET_BEFORE_FACT, rt::pattern(rt::k(K + 569), &V::Int(0))?);
    rt::gset(n::G_NOT_A_NAME_MIDDLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 570))?], &[])?);
    rt::gset(n::G_PET_ANIMALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 571))?], &[])?);
    rt::gset(n::G_ANIMAL_KINDS, rt::k(K + 572).clone());
    rt::gset(n::G_another_animal, rt::def(&SIG_another_animal, vec![], self::another_animal));
    rt::gset(n::G_NOT_A_PET_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 573))?], &[])?);
    rt::gset(n::G_PET_NAME_ONLY, rt::pattern(rt::k(K + 574), &V::Int(0))?);
    rt::gset(n::G_PET_NAME_ONLY_LOWER, rt::pattern(rt::k(K + 575), &V::Int(2))?);
    rt::gset(n::G_A_COMMENT_ON_THE_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 576))?], &[])?);
    rt::gset(n::G__a_name_for_the_pet, rt::def(&SIG__a_name_for_the_pet, vec![V::Undef, V::Bool(true)], self::_a_name_for_the_pet));
    rt::gset(n::G_PET_NAME_ASKED, rt::pattern(rt::k(K + 577), &V::Int(2))?);
    rt::gset(n::G_USER_NAME_ASKED, rt::pattern(rt::k(K + 578), &V::Int(2))?);
    rt::gset(n::G_NOT_A_NAME_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 579))?], &[])?);
    rt::gset(n::G_JOB_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 580))?], &[])?);
    rt::gset(n::G_NUMBER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 581))?], &[])?);
    rt::gset(n::G__names_something_else, rt::def(&SIG__names_something_else, vec![], self::_names_something_else));
    rt::gset(n::G_reads_as_a_name, rt::def(&SIG_reads_as_a_name, vec![], self::reads_as_a_name));
    rt::gset(n::G_NAME_ANSWER_ANNOUNCED, rt::pattern(rt::k(K + 582), &V::Int(2))?);
    rt::gset(n::G_NAME_ANSWER_ANNOUNCED_LAST, rt::pattern(rt::k(K + 583), &V::Int(2))?);
    rt::gset(n::G_NAMES_OFFERED, rt::pattern(rt::k(K + 584), &V::Int(2))?);
    rt::gset(n::G_NAME_PICK_ASK, rt::pattern(&rt::add(&rt::add(rt::k(K + 585), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_PET_ANIMALS, "PET_ANIMALS")?], &[])?], &[])?)?, rt::k(K + 586))?, &V::Int(2))?);
    rt::gset(n::G_BUDGET, rt::pattern(rt::k(K + 587), &V::Int(2))?);
    rt::gset(n::G_SPEND_BUDGET, rt::pattern(rt::k(K + 588), &V::Int(2))?);
    rt::gset(n::G__INTENT, rt::k(K + 589).clone());
    rt::gset(n::G__WHAT_THEY_MEAN_TO_DO, rt::k(K + 590).clone());
    rt::gset(n::G__A_CAP, rt::k(K + 591).clone());
    rt::gset(n::G__MONEY_AGAIN, rt::add(&rt::add(rt::k(K + 592 /* ((?: */), &rt::g_checked(n::G__A_CAP, "_A_CAP")?)?, rt::k(K + 593))?);
    rt::gset(n::G_INTENDED_SPEND, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 594 /* \\b(?:i|we)\\s+(?:only\\s+)? */), &rt::g_checked(n::G__INTENT, "_INTENT")?)?, rt::k(K + 595 /* \\s+(?:only\\s+)?(?:to\\s+)? */))?, &rt::g_checked(n::G__WHAT_THEY_MEAN_TO_DO, "_WHAT_THEY_MEAN_TO_DO")?)?, rt::k(K + 596 /* \\b[^.\\d]{0,24}? */))?, &rt::g_checked(n::G__MONEY_AGAIN, "_MONEY_AGAIN")?)?, &V::Int(2))?);
    rt::gset(n::G_THE_THING_MAY_COST, rt::pattern(&rt::add(rt::k(K + 597), &rt::g_checked(n::G__MONEY_AGAIN, "_MONEY_AGAIN")?)?, &V::Int(2))?);
    rt::gset(n::G_ALL_I_CAN_DO, rt::pattern(&rt::add(&rt::add(rt::k(K + 189 /* \\b */), &rt::g_checked(n::G__MONEY_AGAIN, "_MONEY_AGAIN")?)?, rt::k(K + 598))?, &V::Int(2))?);
    rt::gset(n::G_SPEND_FOR, rt::pattern(rt::k(K + 599), &V::Int(2))?);
    rt::gset(n::G_MONEY_AMOUNT, rt::k(K + 600).clone());
    rt::gset(n::G_ONLY_HAVE, rt::pattern(&rt::add(rt::k(K + 601 /* \\b(?:i|we)\\s+only\\s+(?:have|had|got)\\s+ */), &rt::g_checked(n::G_MONEY_AMOUNT, "MONEY_AMOUNT")?)?, &V::Int(2))?);
    rt::gset(n::G_SPEND_BUDGET_NOW, rt::pattern(rt::k(K + 602), &V::Int(2))?);
    rt::gset(n::G_MONEY_FIGURE, rt::k(K + 603).clone());
    rt::gset(n::G_STRETCH_BUDGET, rt::pattern(&rt::add(&rt::add(rt::k(K + 604), &rt::g_checked(n::G_MONEY_FIGURE, "MONEY_FIGURE")?)?, rt::k(K + 605))?, &V::Int(2))?);
    rt::gset(n::G_INCOME_PERIOD, rt::pattern(rt::k(K + 606 /* \\s*(?:a|per|each|every)\\s+(?:month|week|year|fortnight)\\b */), &V::Int(2))?);
    rt::gset(n::G_INCOME_QUALIFIER, rt::pattern(rt::k(K + 607), &V::Int(2))?);
    rt::gset(n::G_INCOME_RATE, rt::pattern(rt::k(K + 608), &V::Int(2))?);
    rt::gset(n::G_INCOME, rt::pattern(rt::k(K + 609), &V::Int(2))?);
    rt::gset(n::G_INCOME_BARE, rt::pattern(rt::k(K + 610), &V::Int(2))?);
    rt::gset(n::G_INCOME_A_YEAR, V::tuple(vec![rt::pattern(rt::k(K + 611), &V::Int(2))?, rt::pattern(rt::k(K + 612), &V::Int(2))?]));
    rt::gset(n::G_BARE_BUDGET_LEAD, rt::k(K + 613).clone());
    rt::gset(n::G_BARE_BUDGET, rt::pattern(&rt::add(&rt::add(rt::k(K + 614 /* ^\\W* */), &rt::g_checked(n::G_BARE_BUDGET_LEAD, "BARE_BUDGET_LEAD")?)?, rt::k(K + 615))?, &V::Int(2))?);
    rt::gset(n::G_CEILING_BUDGET, rt::pattern(&rt::add(&rt::add(rt::k(K + 614 /* ^\\W* */), &rt::g_checked(n::G_BARE_BUDGET_LEAD, "BARE_BUDGET_LEAD")?)?, rt::k(K + 616))?, &V::Int(2))?);
    rt::gset(n::G_BUDGET_THOUGHT, rt::pattern(rt::k(K + 617), &V::Int(2))?);
    rt::gset(n::G_BUDGET_ASKED, rt::pattern(rt::k(K + 618), &V::Int(2))?);
    rt::gset(n::G_vague_budget, rt::def(&SIG_vague_budget, vec![], self::vague_budget));
    rt::gset(n::G_VAGUE_BUDGET, rt::pattern(rt::k(K + 619), &V::Int(2))?);
    rt::gset(n::G_MONEY, rt::pattern(rt::k(K + 620), &V::Int(2))?);
    rt::gset(n::G_AGE_UNIT, rt::k(K + 621).clone());
    rt::gset(n::G_AGE, rt::pattern(&rt::add(&rt::add(rt::k(K + 622 /* \\bi(?:m|'m| am)\\s+(\\d{1,2})(?![\\d.,]\\d)\\b(?!\\s* */), &rt::g_checked(n::G_AGE_UNIT, "AGE_UNIT")?)?, rt::k(K + 623 /* \\b)(?!\\s*\\d) */))?, &V::Int(2))?);
    rt::gset(n::G_HEIGHT_FEET, rt::pattern(rt::k(K + 624), &V::Int(2))?);
    rt::gset(n::G_HEIGHT_BARE, rt::pattern(rt::k(K + 625), &V::Int(2))?);
    rt::gset(n::G_INCH_WORDS, rt::k(K + 626).clone());
    rt::gset(n::G_HEIGHT_CM, rt::pattern(rt::k(K + 627), &V::Int(2))?);
    rt::gset(n::G__NUMBER_IN_WORDS, rt::k(K + 628).clone());
    rt::gset(n::G__A_UNIT_WORD, rt::k(K + 629 /* (?:one|two|three|four|five|six|seven|eight|nine) */).clone());
    rt::gset(n::G__A_TEEN_WORD, rt::k(K + 630).clone());
    rt::gset(n::G__A_TEN_WORD, rt::k(K + 631 /* (?:twenty|thirty|forty|fifty|sixty|seventy|eighty|ninety) */).clone());
    rt::gset(n::G_AGE_IN_WORDS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 632 /* \\b(?P<words> */), &rt::g_checked(n::G__A_TEN_WORD, "_A_TEN_WORD")?)?, rt::k(K + 633 /* (?:[-\\s] */))?, &rt::g_checked(n::G__A_UNIT_WORD, "_A_UNIT_WORD")?)?, rt::k(K + 449 /* )?| */))?, &rt::g_checked(n::G__A_TEEN_WORD, "_A_TEEN_WORD")?)?, rt::k(K + 226 /* | */))?, &rt::g_checked(n::G__A_UNIT_WORD, "_A_UNIT_WORD")?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_BEFORE_A_FIGURE, rt::pattern(rt::k(K + 634), &V::Int(2))?);
    rt::gset(n::G_AFTER_A_FIGURE, rt::pattern(rt::k(K + 635), &V::Int(2))?);
    rt::gset(n::G_NOT_YEARS_AFTER, rt::pattern(rt::k(K + 636 /* \\s*(?:weeks?|months?|days?|hours?|o.clock)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_numbers_in_words, rt::def(&SIG__the_numbers_in_words, vec![], self::_the_numbers_in_words));
    rt::gset(n::G__how_tall, rt::def(&SIG__how_tall, vec![], self::_how_tall));
    rt::gset(n::G_MONTHS, rt::b(B::frozenset, &[rt::split(rt::k(K + 637))?], &[])?);
    rt::gset(n::G_BIRTHDAY, rt::pattern(rt::k(K + 638), &V::Int(2))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_BIRTHDAY_PRONOUN, rt::k(K + 639).clone());
    rt::gset(n::G_A_DATE_CLAUSE_ENDS, rt::pattern(rt::k(K + 640 /* \\s+(?:and|but|so)\\s+(?=(?:my|our|his|her|their)\\b) */), &V::Int(2))?);
    rt::gset(n::G__the_date_clause, rt::def(&SIG__the_date_clause, vec![], self::_the_date_clause));
    rt::gset(n::G__a_birthday_date, rt::def(&SIG__a_birthday_date, vec![], self::_a_birthday_date));
    rt::gset(n::G_WEIGH_UNITS, rt::k(K + 641).clone());
    rt::gset(n::G__weight_unit, rt::def(&SIG__weight_unit, vec![], self::_weight_unit));
    rt::gset(n::G_WEIGH, rt::pattern(rt::k(K + 642 /* \\bi\\s+weigh\\s+(\\d{2,3}(?:\\.\\d)?)\\s*([a-z]+)\\b */), &V::Int(2))?);
    rt::gset(n::G_WEIGH_IM, rt::pattern(rt::k(K + 643 /* \\bi(?:m|'m| am)\\s+(\\d{2,3}(?:\\.\\d)?)\\s*([a-z]+)\\b */), &V::Int(2))?);
    rt::gset(n::G_WEIGH_MY, rt::pattern(rt::k(K + 644), &V::Int(2))?);
    rt::gset(n::G_COMPOUND_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 645))?], &[])?);
    rt::gset(n::G_COMPOUND_THAT_IS_THEIRS, rt::sub(&rt::g_checked(n::G_COMPOUND_AFTER, "COMPOUND_AFTER")?, &rt::const_set(rt::k(K + 646), false))?);
    rt::gset(n::G_MY_AGE, rt::pattern(&rt::add(&rt::add(rt::k(K + 647 /* \\bmy ages?(?:'s|\\s+is|\\s+just)?\\s+(\\d{1,2})\\b(?!\\s*(?: */), &rt::g_checked(n::G_AGE_UNIT, "AGE_UNIT")?)?, rt::k(K + 648 /* )\\b)(?!\\s*\\d) */))?, &V::Int(2))?);
    rt::gset(n::G__STEP_OF, rt::k(K + 649).clone());
    rt::gset(n::G__GRAND_OF, rt::k(K + 650).clone());
    rt::gset(n::G__BUILT_KIN, rt::b(B::tuple, &[rt::add(&V::list({ let mut l1448: Vec<V> = Vec::new();
    for x1449 in rt::iter(&rt::g_checked(n::G__STEP_OF, "_STEP_OF")?)? {
    let v_word = x1449;
    l1448.push(rt::add(rt::k(K + 651 /* step */), &v_word)?);
    }
l1448 }), &V::list({ let mut l1450: Vec<V> = Vec::new();
    for x1451 in rt::iter(&rt::g_checked(n::G__GRAND_OF, "_GRAND_OF")?)? {
    let v_word = x1451;
    l1450.push(rt::add(rt::k(K + 652 /* grand */), &v_word)?);
    }
l1450 }))?], &[])?);
    rt::gset(n::G_RELATIONS, rt::add(&rt::add(rt::k(K + 653), &rt::g_checked(n::G__BUILT_KIN, "_BUILT_KIN")?)?, rt::k(K + 654))?);
    rt::gset(n::G_SPOKEN_RELATION, { let mut d1452 = rt::Dict::default();
    for x1453 in rt::iter(&rt::method(&rt::g_checked(crate::understanding::lexicon::n::G_CHAT, "CHAT")?, "items", &[], &[])?)? {
    let u1454 = rt::unpack(&x1453, 2)?;
    let v_said = u1454[0].clone();
    let v_full = u1454[1].clone();
    if !(rt::contains(&rt::g_checked(n::G_RELATIONS, "RELATIONS")?, &v_full)? || (rt::truthy(&rt::method(&v_full, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g_checked(n::G_RELATIONS, "RELATIONS")?, &rt::slice(&v_full, &V::None, &V::Int(-1), &V::None)?)?)) { continue; }
    let (a1452, b1452) = (v_said.clone(), v_full.clone());
    rt::dict_put(&mut d1452, a1452, b1452)?;
    }
V::dict(d1452) });
    rt::gset(n::G_SPOKEN_RELATION, { let mut d1455 = rt::Dict::default();
    for x1456 in rt::iter(&rt::method(&rt::g_checked(n::G_SPOKEN_RELATION, "SPOKEN_RELATION")?, "items", &[], &[])?)? {
    let u1457 = rt::unpack(&x1456, 2)?;
    let v_said = u1457[0].clone();
    let v_full = u1457[1].clone();
    let (a1455, b1455) = (v_said.clone(), if (rt::truthy(&rt::method(&v_full, "endswith", &[rt::k(K + 43 /* s */).clone()], &[])?) && rt::contains(&rt::g_checked(n::G_RELATIONS, "RELATIONS")?, &rt::slice(&v_full, &V::None, &V::Int(-1), &V::None)?)?) { rt::slice(&v_full, &V::None, &V::Int(-1), &V::None)? } else { v_full.clone() });
    rt::dict_put(&mut d1455, a1455, b1455)?;
    }
V::dict(d1455) });
    rt::gset(n::G_RELATIONS, rt::add(&rt::g_checked(n::G_RELATIONS, "RELATIONS")?, &V::tuple({ let mut l1458: Vec<V> = Vec::new();
    for x1459 in rt::iter(&rt::g_checked(n::G_SPOKEN_RELATION, "SPOKEN_RELATION")?)? {
    let v_word = x1459;
    if !!rt::contains(&rt::g_checked(n::G_RELATIONS, "RELATIONS")?, &v_word)? { continue; }
    l1458.push(v_word.clone());
    }
l1458 }))?);
    rt::gset(n::G_PEOPLE_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 364 /* \\b(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_RELATIONS, "RELATIONS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 655 /* )s?\\b|\\b(?P<name>(?:my|his|her|their|our)\\s+[a-z]{3,}\\b) */))?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_UNIT, rt::k(K + 656).clone());
    rt::gset(n::G_ROLE_PEOPLE, rt::k(K + 657).clone());
    rt::gset(n::G_KIN, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_RELATIONS, "RELATIONS")?, rt::k(K + 658))?, &rt::g_checked(n::G_ROLE_PEOPLE, "ROLE_PEOPLE")?)?, rt::k(K + 659))?);
    rt::gset(n::G_ALONE_PERSON, rt::k(K + 660).clone());
    rt::gset(n::G_PERSON_MODIFIER, rt::k(K + 661).clone());
    rt::gset(n::G_MODIFIER_BEFORE, rt::add(&rt::add(rt::k(K + 662 /* (?:(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_PERSON_MODIFIER, "PERSON_MODIFIER")?], &[])?)?, rt::k(K + 663 /* )\\s+)? */))?);
    rt::gset(n::G_IN_LAW, rt::k(K + 664 /* (?:[ \\t]*-?[ \\t]*in[ \\t]*-?[ \\t]*laws?)? */).clone());
    rt::gset(n::G_IN_LAW_WORD, rt::pattern(rt::k(K + 665 /* ^[a-z]+(?:[ \\t]*-?[ \\t]*in[ \\t]*-?[ \\t]*laws?)$ */), &V::Int(2))?);
    rt::gset(n::G_an_in_law, rt::def(&SIG_an_in_law, vec![], self::an_in_law));
    rt::gset(n::G_IN_LAW_AFTER, rt::pattern(rt::k(K + 666 /* [ \\t]*-?[ \\t]*in[ \\t]*-?[ \\t]*laws?\\b */), &V::Int(2))?);
    rt::gset(n::G_KIN_WORDS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::b(B::set, &[rt::g_checked(n::G_KIN, "KIN")?], &[])?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__RELATION_WORDS, rt::add(&rt::add(&rt::add(rt::k(K + 214 /* (?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_KIN_WORDS, "KIN_WORDS")?], &[])?)?, rt::k(K + 667 /* ) */))?, &rt::g_checked(n::G_IN_LAW, "IN_LAW")?)?);
    rt::gset(n::G__A_PERSON, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 214 /* (?: */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 226 /* | */))?, &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_ALONE_PERSON, "ALONE_PERSON")?], &[])?)?, rt::k(K + 667 /* ) */))?);
    rt::gset(n::G__A_WORD_FOR_A_PERSON, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_KIN, "KIN")?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(n::G_ALONE_PERSON, "ALONE_PERSON")?], &[])?)?, &rt::b(B::frozenset, &[rt::g_checked(n::G_PERSON_MODIFIER, "PERSON_MODIFIER")?], &[])?)?);
    rt::gset(n::G_TITLE, rt::k(K + 668).clone());
    rt::gset(n::G_TITLE_WORDS, rt::b(B::frozenset, &[rt::b(B::re_findall, &[rt::k(K + 23 /* [a-z]+ */).clone(), rt::g_checked(n::G_TITLE, "TITLE")?], &[])?], &[])?);
    rt::gset(n::G_TITLE_GENDER, rt::k(K + 669).clone());
    rt::gset(n::G__NAME, rt::add(&rt::add(rt::k(K + 670 /* (?P<name> */), &rt::g_checked(n::G_TITLE, "TITLE")?)?, rt::k(K + 671 /* (?:\\s+[A-Za-z][A-Za-z'\\-]{1,19})?|[A-Za-z][A-Za-z'\\-]{1,19}) */))?);
    rt::gset(n::G_RELATION_NAME, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 672 /* (?P<who> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 673 /* )(?:\\s+is\\s+|'s\\s+|s\\s+)(?:called|named)\\s+ */))?, &rt::g_checked(n::G__NAME, "_NAME")?)?, &V::Int(2))?);
    rt::gset(n::G_RELATION_HAVE_NAME, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 674), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 675 /* )s?\\s+(?:called|named)\\s+ */))?, &rt::g_checked(n::G__NAME, "_NAME")?)?, &V::Int(2))?);
    rt::gset(n::G_RELATION_POSSESSIVE_NAME, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 672 /* (?P<who> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 676 /* )(?:'s|s)?\\s+name\\s+(?:is\\s+)? */))?, &rt::g_checked(n::G__NAME, "_NAME")?)?, &V::Int(2))?);
    rt::gset(n::G__NOT_A_PERSON_NAME, rt::add(&rt::add(rt::k(K + 677 /* (?!(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G__A_WORD_FOR_A_PERSON, "_A_WORD_FOR_A_PERSON")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 678 /* )\\b) */))?);
    rt::gset(n::G_RELATION_NAMED_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 672 /* (?P<who> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 679 /* )\\s+(?P<name> */))?, &rt::g_checked(n::G__NOT_A_PERSON_NAME, "_NOT_A_PERSON_NAME")?)?, rt::k(K + 680 /* [A-Za-z][A-Za-z'-]{1,19})\\s+(?:is|'s|was)\\s+(?P<age>\\d{1,3}) */))?, &rt::g_checked(n::G_NOT_A_UNIT, "NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_RELATION_POSSESSIVE_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 672 /* (?P<who> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 681 /* )s?'?s?\\s+ages?\\s+(?:is|was|'s)\\s+(?P<age>\\d{1,3}) */))?, &rt::g_checked(n::G_NOT_A_UNIT, "NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_RELATION_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 672 /* (?P<who> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 682))?, &rt::g_checked(n::G_NOT_A_UNIT, "NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_THE_PLACE_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 683 /* \\bthe\\s+(?P<who> */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_ALONE_PERSON, "ALONE_PERSON")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 684 /* )(?:\\s+is\\s+|'s\\s+|s\\s+)(?P<age>\\d{1,3}) */))?, &rt::g_checked(n::G_NOT_A_UNIT, "NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_BABY_AGE, rt::pattern(rt::k(K + 685), &V::Int(2))?);
    rt::gset(n::G_MONTH_OLD_BABY, rt::pattern(rt::k(K + 686), &V::Int(2))?);
    rt::gset(n::G_RELATION_BARE_NAME, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 672 /* (?P<who> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 687 /* )(?:\\s+is\\s+|'s\\s+|s\\s+)(?P<name>[A-Za-z][A-Za-z'-]{1,19})\\b */))?, &V::Int(2))?);
    rt::gset(n::G_RELATION_PAIR_NAMES, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 688 /* \\b(?:my|our)\\s+(?P<who1> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 689 /* )\\s+and\\s+(?P<who2> */))?, &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 690))?, &V::Int(2))?);
    rt::gset(n::G_GROUP_NAMED_NAMES, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 691 /* \\b(?:my|our)\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 692 /* |kids?|children)(?:\\s+and\\s+(?P<who2> */))?, &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 693))?, &V::Int(2))?);
    rt::gset(n::G_GROUP_NAMED_AGES, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 672 /* (?P<who> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 694))?, &V::Int(2))?);
    rt::gset(n::G_RELATION_WHOS_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 691 /* \\b(?:my|our)\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 695 /* )\\s*,?\\s+who(?:['\\u2019]?s)?\\s+(?:is\\s+)?(?P<age>\\d{1,3})\\b */))?, &rt::g_checked(n::G_NOT_A_UNIT, "NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_CHAINED_RELATION_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 696 /* (?P<first> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 697 /* )(?:'s|\\u2019s|s)\\s+(?P<second> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 698))?, &rt::g_checked(n::G_NOT_A_UNIT, "NOT_A_UNIT")?)?, &V::Int(2))?);
    rt::gset(n::G_CHAINED_PERSON, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 339 /* \\b(?:my|our)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 696 /* (?P<first> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 697 /* )(?:'s|\\u2019s|s)\\s+(?P<second> */))?, &rt::g_checked(n::G__A_PERSON, "_A_PERSON")?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_a_chained_person, rt::def(&SIG_a_chained_person, vec![], self::a_chained_person));
    rt::gset(n::G_AGE_TO_COME_TAIL, rt::k(K + 699).clone());
    rt::gset(n::G_HOW_THEY_FEEL, rt::pattern(rt::k(K + 700), &V::Int(2))?);
    rt::gset(n::G__AN_AGE_IN_WORDS, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 214 /* (?: */), &rt::g_checked(n::G__A_TEN_WORD, "_A_TEN_WORD")?)?, rt::k(K + 633 /* (?:[-\\s] */))?, &rt::g_checked(n::G__A_UNIT_WORD, "_A_UNIT_WORD")?)?, rt::k(K + 449 /* )?| */))?, &rt::g_checked(n::G__A_TEEN_WORD, "_A_TEEN_WORD")?)?, rt::k(K + 226 /* | */))?, &rt::g_checked(n::G__A_UNIT_WORD, "_A_UNIT_WORD")?)?, rt::k(K + 667 /* ) */))?);
    rt::gset(n::G_PRONOUN_AGE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 701), &rt::g_checked(n::G__AN_AGE_IN_WORDS, "_AN_AGE_IN_WORDS")?)?, rt::k(K + 667 /* ) */))?, &rt::g_checked(n::G_NOT_A_UNIT, "NOT_A_UNIT")?)?, &rt::g_checked(n::G_AGE_TO_COME_TAIL, "AGE_TO_COME_TAIL")?)?, &V::Int(2))?);
    rt::gset(n::G_a_stated_number, rt::def(&SIG_a_stated_number, vec![], self::a_stated_number));
    rt::gset(n::G_a_person_word, rt::def(&SIG_a_person_word, vec![], self::a_person_word));
    rt::gset(n::G__the_person, rt::def(&SIG__the_person, vec![V::Undef, V::Undef, rt::k(K + 2 /*  */).clone()], self::_the_person));
    rt::gset(n::G__relation_facts, rt::def(&SIG__relation_facts, vec![], self::_relation_facts));
    rt::gset(n::G__SHE_SAID, rt::b(B::frozenset, &[rt::split(rt::k(K + 702))?], &[])?);
    rt::gset(n::G__HE_SAID, rt::b(B::frozenset, &[rt::split(rt::k(K + 703))?], &[])?);
    rt::gset(n::G__kin_pronoun, rt::def(&SIG__kin_pronoun, vec![], self::_kin_pronoun));
    rt::gset(n::G_SHE, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G__SHE_SAID, "_SHE_SAID")?, &rt::freeze({ let mut t1460 = rt::Set::default();
    for x1461 in rt::iter(&rt::g_checked(n::G__BUILT_KIN, "_BUILT_KIN")?)? {
    let v_word = x1461;
    if !rt::contains(&rt::g_checked(n::G__SHE_SAID, "_SHE_SAID")?, &self::_kin_pronoun(&[v_word.clone()])?)? { continue; }
    let y1460 = v_word.clone();
    rt::set_put(&mut t1460, y1460)?;
    }
t1460 }))?, &rt::b(B::frozenset, &[rt::k(K + 704).clone()], &[])?)?);
    rt::gset(n::G_HE, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G__HE_SAID, "_HE_SAID")?, &rt::freeze({ let mut t1462 = rt::Set::default();
    for x1463 in rt::iter(&rt::g_checked(n::G__BUILT_KIN, "_BUILT_KIN")?)? {
    let v_word = x1463;
    if !rt::contains(&rt::g_checked(n::G__HE_SAID, "_HE_SAID")?, &self::_kin_pronoun(&[v_word.clone()])?)? { continue; }
    let y1462 = v_word.clone();
    rt::set_put(&mut t1462, y1462)?;
    }
t1462 }))?, &rt::b(B::frozenset, &[rt::k(K + 705).clone()], &[])?)?);
    rt::gset(n::G__sided, rt::def(&SIG__sided, vec![], self::_sided));
    rt::gset(n::G__UNPOINTED, rt::freeze({ let mut t1464 = rt::Set::default();
    for x1465 in rt::iter(&rt::g_checked(n::G_KIN, "KIN")?)? {
    let v_word = x1465;
    if !(!rt::contains(&rt::g_checked(n::G_SHE, "SHE")?, &v_word)? && !rt::contains(&rt::g_checked(n::G_HE, "HE")?, &v_word)?) { continue; }
    let y1464 = v_word.clone();
    rt::set_put(&mut t1464, y1464)?;
    }
t1464 }));
    rt::gset(n::G_SHE, rt::bit_or(&rt::g_checked(n::G_SHE, "SHE")?, &rt::freeze({ let mut t1466 = rt::Set::default();
    for x1467 in rt::iter(&rt::g_checked(n::G__UNPOINTED, "_UNPOINTED")?)? {
    let v_word = x1467;
    if !rt::eq_str(&self::_sided(&[v_word.clone()])?, "she") { continue; }
    let y1466 = v_word.clone();
    rt::set_put(&mut t1466, y1466)?;
    }
t1466 }))?);
    rt::gset(n::G_HE, rt::bit_or(&rt::g_checked(n::G_HE, "HE")?, &rt::freeze({ let mut t1468 = rt::Set::default();
    for x1469 in rt::iter(&rt::g_checked(n::G__UNPOINTED, "_UNPOINTED")?)? {
    let v_word = x1469;
    if !rt::eq_str(&self::_sided(&[v_word.clone()])?, "he") { continue; }
    let y1468 = v_word.clone();
    rt::set_put(&mut t1468, y1468)?;
    }
t1468 }))?);
    rt::gset(n::G_A_LIMIT, rt::pattern(rt::k(K + 706), &V::Int(2))?);
    rt::gset(n::G_COMMITS_TO, rt::pattern(rt::k(K + 707), &V::Int(2))?);
    rt::gset(n::G_MONEY_LIMIT, rt::pattern(rt::k(K + 708), &V::Int(2))?);
    rt::gset(n::G__own_body_is_the_trouble, rt::def(&SIG__own_body_is_the_trouble, vec![], self::_own_body_is_the_trouble));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_a_limit_on_the_plan, rt::def(&SIG_a_limit_on_the_plan, vec![], self::a_limit_on_the_plan));
    rt::gset(n::G_PLAN, rt::pattern(rt::k(K + 709), &V::Int(2))?);
    rt::gset(n::G_PARTICLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 710 /* up out around through off */))?], &[])?);
    rt::gset(n::G_INFINITIVE_FRAME, rt::pattern(rt::k(K + 711), &V::Int(2))?);
    rt::gset(n::G_PERSON_OPEN, rt::pattern(rt::k(K + 712), &V::Int(2))?);
    rt::gset(n::G_PREPOSITIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 713 /* for to in on at with about into by from */))?], &[])?);
    rt::gset(n::G_POINTING, rt::b(B::frozenset, &[rt::split(rt::k(K + 714))?], &[])?);
    rt::gset(n::G_ARTICLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 715 /* a an the my our your his her their */))?], &[])?);
    rt::gset(n::G__FAREWELL, rt::pattern(rt::k(K + 716), &V::Int(2))?);
    rt::gset(n::G__GOT_A, rt::pattern(rt::k(K + 717 /* \\b(?:i'?ve|ive|i have)\\s+got\\b(?!\\s+to\\b) */), &V::Int(2))?);
    rt::gset(n::G__GOT_TO, rt::pattern(rt::k(K + 718 /* \\b(?:i'?ve|ive|i have)\\s+got\\s+to\\b */), &V::Int(2))?);
    rt::gset(n::G_MONTH_NAMES, rt::k(K + 719).clone());
    rt::gset(n::G_DAY_AND_MONTH, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 720 /* (?:\\d{1,2}(?:st|nd|rd|th)?\\s+(?:of\\s+)? */), &rt::g_checked(n::G_MONTH_NAMES, "MONTH_NAMES")?)?, rt::k(K + 721 /* |(?:the\\s+)?\\d{1,2}(?:st|nd|rd|th)\\s+of\\s+ */))?, &rt::g_checked(n::G_MONTH_NAMES, "MONTH_NAMES")?)?, rt::k(K + 226 /* | */))?, &rt::g_checked(n::G_MONTH_NAMES, "MONTH_NAMES")?)?, rt::k(K + 722 /* \\s+\\d{1,2}(?:st|nd|rd|th)? */))?, rt::k(K + 667 /* ) */))?);
    rt::gset(n::G_FUTURE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 723), &rt::g_checked(n::G_DAY_AND_MONTH, "DAY_AND_MONTH")?)?, rt::k(K + 724 /* |(?:is|are) (?:on )? */))?, &rt::g_checked(n::G_DAY_AND_MONTH, "DAY_AND_MONTH")?)?, rt::k(K + 725))?, &rt::g_checked(n::G_DAY_AND_MONTH, "DAY_AND_MONTH")?)?, rt::k(K + 726))?, &V::Int(2))?);
    rt::gset(n::G_PAST, rt::pattern(rt::k(K + 727), &V::Int(2))?);
    rt::gset(n::G_PAST_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 728))?], &[])?);
    rt::gset(n::G_PAST_ARRANGED, rt::b(B::frozenset, &[rt::split(rt::k(K + 729))?], &[])?);
    rt::gset(n::G_PAST_STATES, rt::b(B::frozenset, &[rt::split(rt::k(K + 730))?], &[])?);
    rt::gset(n::G_INTENTION_AFTER, rt::b(B::frozenset, &[rt::k(K + 731).clone()], &[])?);
    rt::gset(n::G_PAST_DEED, rt::pattern(rt::k(K + 732), &V::Int(2))?);
    rt::gset(n::G_a_deed, rt::def(&SIG_a_deed, vec![], self::a_deed));
    rt::gset(n::G_OWN, rt::pattern(rt::k(K + 733), &V::Int(2))?);
    rt::gset(n::G_SECOND_PERSON, rt::pattern(rt::k(K + 734 /* \\b(?:you|your|you're|u|ur|yours)\\b */), &V::Int(2))?);
    rt::gset(n::G_NEGATED, rt::pattern(rt::k(K + 735), &V::Int(2))?);
    rt::gset(n::G_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 736))?], &[])?);
    rt::gset(n::G_ASKED_BEFORE, rt::pattern(rt::k(K + 737 /* \\b(?:what|when|where|which|remind me|tell me)\\b */), &V::Int(2))?);
    rt::gset(n::G_ASKING, rt::pattern(rt::k(K + 738), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_WHY, rt::k(K + 739 /* \\s*,?\\s*(?:because|cos|coz|cuz|'cause|since)\\b[^.!?]* */).clone());
    rt::gset(n::G_CORRECTION, rt::pattern(&rt::add(&rt::add(rt::k(K + 740), &rt::g_checked(n::G_CORRECTION_WHY, "CORRECTION_WHY")?)?, rt::k(K + 741 /* )) */))?, &V::Int(2))?);
    rt::gset(n::G_TAKES_BACK_THE_VALUE, rt::k(K + 742 /* (?:not|rather\\s+than|instead\\s+of) */).clone());
    rt::gset(n::G_CORRECTION_PAIR, rt::pattern(&rt::add(&rt::add(rt::k(K + 743), &rt::g_checked(n::G_TAKES_BACK_THE_VALUE, "TAKES_BACK_THE_VALUE")?)?, rt::k(K + 744))?, &V::Int(2))?);
    rt::gset(n::G_CORRECTION_MAKE, rt::pattern(rt::k(K + 745), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_SAID, rt::pattern(rt::k(K + 746), &V::Int(2))?);
    rt::gset(n::G_MOVED_VERB, rt::k(K + 747).clone());
    rt::gset(n::G_MOVED_TO, rt::k(K + 748).clone());
    rt::gset(n::G_CORRECTION_MOVED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 749), &rt::g_checked(n::G_MOVED_VERB, "MOVED_VERB")?)?, &rt::g_checked(n::G_MOVED_TO, "MOVED_TO")?)?, rt::k(K + 750))?, &rt::g_checked(n::G_MOVED_VERB, "MOVED_VERB")?)?, rt::k(K + 751 /* (?:\\s+(?:it|that|this|them))? */))?, &rt::g_checked(n::G_MOVED_TO, "MOVED_TO")?)?, rt::k(K + 752 /* |\\b(?:they|he|she|we|i|the\\s+[a-z]+)\\s+ */))?, &rt::g_checked(n::G_MOVED_VERB, "MOVED_VERB")?)?, rt::k(K + 753 /* \\s+(?:it|that|this|them) */))?, &rt::g_checked(n::G_MOVED_TO, "MOVED_TO")?)?, rt::k(K + 754))?, &V::Int(2))?);
    rt::gset(n::G_CLOCK_SAID, rt::k(K + 755).clone());
    rt::gset(n::G_CLOCK_VALUE, rt::pattern(&rt::add(&rt::add(rt::k(K + 756 /* ^(?:the\\s+|at\\s+)?( */), &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 757 /* )$ */))?, &V::Int(2))?);
    rt::gset(n::G_CLOCK_IN_PLAN, rt::pattern(&rt::add(&rt::add(rt::k(K + 758 /* (?<![\\d.:])(?: */), &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 759 /* )|(?<=\\bat )\\d{1,2}(?![\\d:.,a-z%]) */))?, &V::Int(2))?);
    rt::gset(n::G_a_clock_time, rt::def(&SIG_a_clock_time, vec![], self::a_clock_time));
    rt::gset(n::G_the_clock_in, rt::def(&SIG_the_clock_in, vec![], self::the_clock_in));
    rt::gset(n::G_a_moved_time, rt::def(&SIG_a_moved_time, vec![], self::a_moved_time));
    rt::gset(n::G__a_day_taken_back, rt::def(&SIG__a_day_taken_back, vec![], self::_a_day_taken_back));
    rt::gset(n::G__a_moved_time, rt::def(&SIG__a_moved_time, vec![], self::_a_moved_time));
    rt::gset(n::G_CORRECTION_NUMBER_PAIR, rt::pattern(&rt::add(&rt::add(rt::k(K + 760), &rt::g_checked(n::G_TAKES_BACK_THE_VALUE, "TAKES_BACK_THE_VALUE")?)?, rt::k(K + 761 /* \\s+(\\d+(?:\\.\\d+)?(?:\\s+[a-z]+)?)(?:\\s+instead|[,.]|$) */))?, &V::Int(2))?);
    rt::gset(n::G_A_DATE_VALUE, rt::k(K + 762).clone());
    rt::gset(n::G_AFTER_THE_VALUE, rt::k(K + 763).clone());
    rt::gset(n::G_CHANGED_TO, rt::pattern(&rt::add(&rt::add(rt::k(K + 764), &rt::g_checked(n::G_A_DATE_VALUE, "A_DATE_VALUE")?)?, &rt::g_checked(n::G_AFTER_THE_VALUE, "AFTER_THE_VALUE")?)?, &V::Int(2))?);
    rt::gset(n::G_CHANGED_BARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 765), &rt::g_checked(n::G_A_DATE_VALUE, "A_DATE_VALUE")?)?, &rt::g_checked(n::G_AFTER_THE_VALUE, "AFTER_THE_VALUE")?)?, &V::Int(2))?);
    rt::gset(n::G_CHANGED_NOW, rt::pattern(rt::k(K + 766), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_A_DATE, rt::pattern(&rt::add(&rt::add(rt::k(K + 767), &rt::g_checked(n::G_A_DATE_VALUE, "A_DATE_VALUE")?)?, &rt::g_checked(n::G_AFTER_THE_VALUE, "AFTER_THE_VALUE")?)?, &V::Int(2))?);
    rt::gset(n::G_A_DAY_TAKEN_BACK, rt::pattern(rt::k(K + 768), &V::Int(2))?);
    rt::gset(n::G_A_DAY_I_MEANT, rt::pattern(rt::k(K + 769), &V::Int(2))?);
    rt::gset(n::G_A_TIME_INSTEAD, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 770 /* ^\\W*(?:it'?s|its|that'?s|thats)\\s+ */), &rt::g_checked(n::G_A_DATE_VALUE, "A_DATE_VALUE")?)?, rt::k(K + 771 /* \\s+instead\\b */))?, &rt::g_checked(n::G_AFTER_THE_VALUE, "AFTER_THE_VALUE")?)?, &V::Int(2))?);
    rt::gset(n::G_MOVED_BY_ITS_OWN_VERB, rt::pattern(&rt::add(&rt::add(rt::k(K + 772), &rt::g_checked(n::G_A_DATE_VALUE, "A_DATE_VALUE")?)?, rt::k(K + 773 /* (?:\\s+instead)?\\s*[.!]?\\s*$ */))?, &V::Int(2))?);
    rt::gset(n::G_TRIP_DATE_MOVED, rt::pattern(&rt::add(&rt::add(rt::k(K + 774), &rt::g_checked(n::G_A_DATE_VALUE, "A_DATE_VALUE")?)?, rt::k(K + 775 /* (?:\\s+(?:now|instead))?\\s*[.!]?\\s*$ */))?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_DAY, rt::b(B::frozenset, &[rt::split(rt::k(K + 776))?], &[])?);
    rt::gset(n::G_CORRECTION_NOT, rt::pattern(rt::k(K + 777), &V::Int(2))?);
    rt::gset(n::G_RETRACT, rt::pattern(rt::k(K + 778), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_NOT_TO, rt::pattern(rt::k(K + 779), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_NOT_PAIR, rt::pattern(rt::k(K + 780), &V::Int(2))?);
    rt::gset(n::G_DENIAL_OF_A_VALUE, rt::pattern(rt::k(K + 781), &V::Int(2))?);
    rt::gset(n::G_A_NAME_IS_TAKEN_BACK, rt::b(B::frozenset, &[rt::k(K + 782).clone()], &[])?);
    rt::gset(n::G_a_name_is_taken_back, rt::def(&SIG_a_name_is_taken_back, vec![], self::a_name_is_taken_back));
    rt::gset(n::G__A_SAID_NAME, rt::k(K + 783 /* [a-z][a-z'\\-]{1,19}(?:\\s+[a-z][a-z'\\-]{1,19})? */).clone());
    rt::gset(n::G_NAME_TAKEN_BACK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 784), &rt::g_checked(n::G__A_SAID_NAME, "_A_SAID_NAME")?)?, rt::k(K + 785 /* )|my\\s+name(?:'?s|\\s+is)?\\s*(?:is|was)?\\s*not\\s+(?P<said2> */))?, &rt::g_checked(n::G__A_SAID_NAME, "_A_SAID_NAME")?)?, rt::k(K + 786 /* )|my\\s+name(?:'?s)?\\s*(?:isn'?t|ain'?t|aint)\\s+(?P<said3> */))?, &rt::g_checked(n::G__A_SAID_NAME, "_A_SAID_NAME")?)?, rt::k(K + 787))?, &rt::g_checked(n::G__A_SAID_NAME, "_A_SAID_NAME")?)?, rt::k(K + 788 /* ))\\W*(?:[.!]|\\?)?$ */))?, &V::Int(2))?);
    rt::gset(n::G__the_same_name, rt::def(&SIG__the_same_name, vec![], self::_the_same_name));
    rt::gset(n::G_the_name_they_take_back, rt::def(&SIG_the_name_they_take_back, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::the_name_they_take_back));
    rt::gset(n::G_CORRECTION_STALL, rt::k(K + 789 /* (?:hold\\s+on|hold\\s+up|hang\\s+on) */).clone());
    rt::gset(n::G_NOT_A_VALUE_START, rt::k(K + 790).clone());
    rt::gset(n::G_CORRECTION_HEDGE, rt::k(K + 791 /* (?:hmm|um+|erm+|well) */).clone());
    rt::gset(n::G_CORRECTION_TAKEBACK, rt::k(K + 792).clone());
    rt::gset(n::G_CORRECTION_LEAD, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 793), &rt::g_checked(n::G_CORRECTION_STALL, "CORRECTION_STALL")?)?, rt::k(K + 226 /* | */))?, &rt::g_checked(n::G_CORRECTION_HEDGE, "CORRECTION_HEDGE")?)?, rt::k(K + 226 /* | */))?, &rt::g_checked(n::G_CORRECTION_TAKEBACK, "CORRECTION_TAKEBACK")?)?, rt::k(K + 794 /* )[,.]?\\s+){1,3}) */))?);
    rt::gset(n::G_A_MARKER_ON_THE_END, rt::pattern(rt::k(K + 795 /* \\s+(?:actually|really|honestly)\\s*[.!?]*\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__the_marker_in_front, rt::def(&SIG__the_marker_in_front, vec![V::Undef, V::Bool(false)], self::_the_marker_in_front));
    rt::gset(n::G_CORRECTION_FRAME, rt::k(K + 796).clone());
    rt::gset(n::G_CORRECTION_BARE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CORRECTION_LEAD, "CORRECTION_LEAD")?, rt::k(K + 214 /* (?: */))?, &rt::g_checked(n::G_CORRECTION_FRAME, "CORRECTION_FRAME")?)?, rt::k(K + 797))?, &rt::g_checked(n::G_NOT_A_VALUE_START, "NOT_A_VALUE_START")?)?, rt::k(K + 798))?, &V::Int(2))?);
    rt::gset(n::G_CORRECTION_HEDGED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CORRECTION_LEAD, "CORRECTION_LEAD")?, rt::k(K + 799))?, rt::k(K + 800))?, &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_NUMBER_WORDS, "NUMBER_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 801 /* )\\s*(?:now\\b)?\\s*(?:[.!?,]|$) */))?, &V::Int(2))?);
    rt::gset(n::G_CLOCK_PREFERENCE, rt::k(K + 802).clone());
    rt::gset(n::G_CORRECTION_CLOCK, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CORRECTION_LEAD, "CORRECTION_LEAD")?, rt::k(K + 214 /* (?: */))?, &rt::g_checked(n::G_CORRECTION_FRAME, "CORRECTION_FRAME")?)?, rt::k(K + 803 /* )?(?:at\\s+|for\\s+)?( */))?, &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 667 /* ) */))?, &rt::g_checked(n::G_CLOCK_PREFERENCE, "CLOCK_PREFERENCE")?)?, rt::k(K + 804 /* \\s*(?:instead|now)?\\s*[.!]?$ */))?, &V::Int(2))?);
    rt::gset(n::G_CLOCK_PREFERRED, rt::pattern(&rt::add(&rt::add(rt::k(K + 805 /* ^\\s*(?:(?:and|but|or|so)\\s+)?( */), &rt::g_checked(n::G_CLOCK_SAID, "CLOCK_SAID")?)?, rt::k(K + 806))?, &V::Int(2))?);
    rt::gset(n::G_AMOUNT_CORRECTION, rt::pattern(rt::k(K + 807), &V::Int(2))?);
    rt::gset(n::G_AMOUNT_CORRECTION_BARE, rt::pattern(rt::k(K + 808), &V::Int(2))?);
    rt::gset(n::G_AMOUNT_WISH, rt::b(B::frozenset, &[rt::split(rt::k(K + 809))?], &[])?);
    rt::gset(n::G_CORRECTION_MARK, rt::pattern(rt::k(K + 810), &V::Int(2))?);
    rt::gset(n::G_CORRECT_FROM_MARK, rt::k(K + 811).clone());
    rt::gset(n::G_CORRECTION_BARE_NO, rt::b(B::frozenset, &[rt::split(rt::k(K + 812))?], &[])?);
    rt::gset(n::G_CORRECTION_SHAPE, rt::k(K + 813).clone());
    rt::gset(n::G_CLAUSE_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 814))?], &[])?);
    rt::gset(n::G_COPULA_SPLIT, rt::pattern(rt::k(K + 815), &V::Int(2))?);
    rt::gset(n::G_NOT_A_VALUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 816))?], &[])?);
    rt::gset(n::G_POINTING_AT, rt::b(B::frozenset, &[rt::split(rt::k(K + 817 /* them they it him her us you me that this these those */))?], &[])?);
    rt::gset(n::G_ARTICLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 818 /* a an the */))?], &[])?);
    rt::gset(n::G__MONTH_ALT, rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_MONTHS, "MONTHS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G_DATE_VALUE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 819 /* (?:the\\s+)?\\d{1,2}(?:st|nd|rd|th)(?:\\s+of\\s+(?: */), &rt::g_checked(n::G__MONTH_ALT, "_MONTH_ALT")?)?, rt::k(K + 820 /* ))?|(?:the\\s+)?\\d{1,2}\\s+(?: */))?, &rt::g_checked(n::G__MONTH_ALT, "_MONTH_ALT")?)?, rt::k(K + 821 /* )|(?: */))?, &rt::g_checked(n::G__MONTH_ALT, "_MONTH_ALT")?)?, rt::k(K + 822 /* )\\s+(?:the\\s+)?\\d{1,2}(?:st|nd|rd|th)? */))?, &V::Int(2))?);
    rt::gset(n::G__DAY_NUMBER, rt::k(K + 823 /* (?:0?[1-9]|[12]\\d|3[01]) */).clone());
    rt::gset(n::G_CORRECTION_DATE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CORRECTION_LEAD, "CORRECTION_LEAD")?, rt::k(K + 214 /* (?: */))?, &rt::g_checked(n::G_CORRECTION_FRAME, "CORRECTION_FRAME")?)?, rt::k(K + 824 /* )?(?:on\\s+|in\\s+)?(?P<date>(?:the\\s+)? */))?, &rt::g_checked(n::G__DAY_NUMBER, "_DAY_NUMBER")?)?, rt::k(K + 825 /* (?:st|nd|rd|th)?(?:\\s+(?:of\\s+)?(?: */))?, &rt::g_checked(n::G__MONTH_ALT, "_MONTH_ALT")?)?, rt::k(K + 826 /* ))?|(?: */))?, &rt::g_checked(n::G__MONTH_ALT, "_MONTH_ALT")?)?, rt::k(K + 827 /* )(?:\\s+(?:the\\s+)? */))?, &rt::g_checked(n::G__DAY_NUMBER, "_DAY_NUMBER")?)?, rt::k(K + 828 /* (?:st|nd|rd|th)?)?)\\s*[.!?]?$ */))?, &V::Int(2))?);
    rt::gset(n::G__GOING_VERB, rt::k(K + 829).clone());
    rt::gset(n::G__GOING_SAID, rt::add(&rt::add(rt::k(K + 830 /* (?:(?:we|i|they|he|she)(?:'?re|'?m|'?s)?\\s+ */), &rt::g_checked(n::G__GOING_VERB, "_GOING_VERB")?)?, rt::k(K + 831))?);
    rt::gset(n::G__GOING_DATE, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 832), &rt::g_checked(n::G__MONTH_ALT, "_MONTH_ALT")?)?, rt::k(K + 826 /* ))?|(?: */))?, &rt::g_checked(n::G__MONTH_ALT, "_MONTH_ALT")?)?, rt::k(K + 827 /* )(?:\\s+(?:the\\s+)? */))?, rt::k(K + 833 /* (?:0?[1-9]|[12]\\d|3[01])(?:st|nd|rd|th)?)? */))?);
    rt::gset(n::G_CORRECTION_DATE_GOING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_CORRECTION_LEAD, "CORRECTION_LEAD")?, &rt::g_checked(n::G__GOING_SAID, "_GOING_SAID")?)?, rt::k(K + 834 /* \\s+(?:out\\s+)?(?:on\\s+|in\\s+)?(?P<date> */))?, &rt::g_checked(n::G__GOING_DATE, "_GOING_DATE")?)?, rt::k(K + 667 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G_CORRECTION_GOING_MOVED, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 835 /* ^\\s* */), &rt::g_checked(n::G__GOING_SAID, "_GOING_SAID")?)?, rt::k(K + 834 /* \\s+(?:out\\s+)?(?:on\\s+|in\\s+)?(?P<date> */))?, &rt::g_checked(n::G__GOING_DATE, "_GOING_DATE")?)?, rt::k(K + 836 /* )\\s+(?:now|instead|this\\s+time|from\\s+now\\s+on)\\b */))?, &V::Int(2))?);
    rt::gset(n::G_CORRECTION_TAIL_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 837))?], &[])?);
    rt::gset(n::G_CORRECTION_TAIL, rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 214 /* (?: */), &rt::g_checked(n::G_CORRECTION_WHY, "CORRECTION_WHY")?)?, rt::k(K + 838 /* )?(?:\\s*,?\\s*(?:i\\s+mean|i\\s+meant|i\\s+mean\\s+it|(?: */))?, &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_CORRECTION_TAIL_WORDS, "CORRECTION_TAIL_WORDS")?], &[])?], &[])?)?, rt::k(K + 839 /* )))*\\s*[.!?]?\\s*$ */))?);
    rt::gset(n::G__a_tail_hangs_off, rt::def(&SIG__a_tail_hangs_off, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::_a_tail_hangs_off));
    rt::gset(n::G_CORRECTION_TRIP_FRAME, rt::k(K + 840).clone());
    rt::gset(n::G_CORRECTION_BARE, rt::pattern(&self::_a_tail_hangs_off(&[rt::getattr(&rt::g_checked(n::G_CORRECTION_BARE, "CORRECTION_BARE")?, "pattern")?, rt::g_checked(n::G_CORRECTION_TRIP_FRAME, "CORRECTION_TRIP_FRAME")?])?, &V::Int(2))?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_CORRECTION_DATE, rt::pattern(&self::_a_tail_hangs_off(&[rt::getattr(&rt::g_checked(n::G_CORRECTION_DATE, "CORRECTION_DATE")?, "pattern")?, rt::k(K + 841 /* (?:\\s+at\\s+\\d{1,2}(?::\\d{2})?\\s*(?:am|pm|o'?clock)?)? */).clone()])?, &V::Int(2))?);
    rt::gset(n::G_AMOUNT_CORRECTION_BARE, rt::pattern(&self::_a_tail_hangs_off(&[rt::getattr(&rt::g_checked(n::G_AMOUNT_CORRECTION_BARE, "AMOUNT_CORRECTION_BARE")?, "pattern")?, rt::default(n::G__a_tail_hangs_off, 1)])?, &V::Int(2))?);
    rt::gset(n::G_a_value, rt::def(&SIG_a_value, vec![], self::a_value));
    rt::gset(n::G_reread, rt::def(&SIG_reread, vec![], self::reread));
    rt::gset(n::G_NO_THEN_A_THING_NAMED, rt::pattern(rt::k(K + 842), &V::Int(2))?);
    rt::gset(n::G_JOB_AFTER, rt::pattern(rt::k(K + 843), &V::Int(2))?);
    rt::gset(n::G_JOB_BECOME, rt::pattern(rt::k(K + 844), &V::Int(2))?);
    rt::gset(n::G_JOB_WAS, rt::pattern(rt::k(K + 845), &V::Int(2))?);
    rt::gset(n::G_WAS_NOT_A_JOB, rt::b(B::frozenset, &[rt::split(rt::k(K + 846))?], &[])?);
    rt::gset(n::G_JOB_WORK, rt::pattern(rt::k(K + 847), &V::Int(2))?);
    rt::gset(n::G_JOB_FRAME, rt::b(B::frozenset, &[rt::k(K + 141).clone()], &[])?);
    rt::gset(n::G_JOB_APPOSITIVE, rt::pattern(rt::k(K + 848 /* ,\\s*(?:a|an)\\s+([a-z][a-z '-]{2,30}) */), &V::Int(2))?);
    rt::gset(n::G_POSSESSION, rt::pattern(rt::k(K + 849), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_OPENER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 850))?], &[])?);
    rt::gset(n::G_JOB_GOT_AT, rt::pattern(rt::k(K + 851), &V::Int(2))?);
    rt::gset(n::G_JOB_GOT_FRAME, rt::b(B::frozenset, &[rt::k(K + 852).clone()], &[])?);
    rt::gset(n::G_JOB_GOT_NOT_A_PLACE, rt::bit_or(&rt::g_checked(n::G_NOT_PLACES, "NOT_PLACES")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 853))?], &[])?)?);
    rt::gset(n::G_JOB_GOT_POSSESSIVE, rt::pattern(rt::k(K + 854 /* ^(?:my|our|your|their|his|her|its|mine|ours|yours)\\b */), &V::Int(2))?);
    rt::gset(n::G_JOB_GOT_AN_EMPLOYER, rt::b(B::frozenset, &[rt::split(rt::k(K + 855))?], &[])?);
    rt::gset(n::G_a_place_that_employs, rt::def(&SIG_a_place_that_employs, vec![], self::a_place_that_employs));
    rt::gset(n::G_JOB_AS_A, rt::pattern(rt::k(K + 856 /* \\bjob\\s+as\\s+(?:an?\\s+)?([a-z][a-z '-]{2,30}) */), &V::Int(2))?);
    rt::gset(n::G_JOB_OWN_VOICE, rt::pattern(rt::k(K + 857 /* \\b(?:i|i've|ive|im|i'm)\\b */), &V::Int(2))?);
    rt::gset(n::G_JOB_MINE, rt::pattern(rt::k(K + 858 /* \\bmy\\s+(?:new\\s+|first\\s+|current\\s+)?$ */), &V::Int(2))?);
    rt::gset(n::G_JOB_WANTED, rt::pattern(rt::k(K + 859), &V::Int(2))?);
    rt::gset(n::G_JUDGEMENT_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 860))?], &[])?);
    rt::gset(n::G_JOB_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 861))?], &[])?);
    rt::gset(n::G_SELF_JUDGEMENT, rt::b(B::frozenset, &[rt::split(rt::k(K + 862))?], &[])?);
    rt::gset(n::G_ROLE_YOU_CAN_FAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 863))?], &[])?);
    rt::gset(n::G_SELF_JUDGEMENT_ROLE_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 864 /* poor */))?], &[])?);
    rt::gset(n::G_SELF_AS_A_ROLE, rt::pattern(rt::k(K + 865), &V::Int(2))?);
    rt::gset(n::G_NOT_A_JUDGEMENT_AFTER, rt::k(K + 866).clone());
    rt::gset(n::G_SELF_JUDGEMENT_SAID, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 867), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_SELF_JUDGEMENT, "SELF_JUDGEMENT")?], &[])?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &rt::g_checked(n::G_NOT_A_JUDGEMENT_AFTER, "NOT_A_JUDGEMENT_AFTER")?)?, rt::k(K + 868))?, &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_SELF_JUDGEMENT_ROLE_ONLY, "SELF_JUDGEMENT_ROLE_ONLY")?], &[])?], &[])?)?, rt::k(K + 869))?, &V::Int(2))?);
    rt::gset(n::G_SELF_JUDGEMENT_ABOUT_A_NOUN, rt::pattern(&rt::add(&rt::add(rt::k(K + 870), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::bit_or(&rt::g_checked(n::G_SELF_JUDGEMENT, "SELF_JUDGEMENT")?, &rt::g_checked(n::G_SELF_JUDGEMENT_ROLE_ONLY, "SELF_JUDGEMENT_ROLE_ONLY")?)?], &[])?], &[])?)?, rt::k(K + 871 /* )\\s+(?P<next>[a-z][a-z'-]*) */))?, &V::Int(2))?);
    rt::gset(n::G_JUDGEMENT_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 872))?], &[])?);
    rt::gset(n::G_is_a_judgement, rt::def(&SIG_is_a_judgement, vec![], self::is_a_judgement));
    rt::gset(n::G_TAKE_BACK, rt::k(K + 873).clone());
    rt::gset(n::G_TAKE_BACK_SPLIT, rt::pattern(rt::k(K + 874 /* \\s*(?:,|;)?\\s+(?:not|rather than|instead of)\\b */), &V::Int(2))?);
    rt::gset(n::G_QUALIFYING, rt::b(B::frozenset, &[rt::split(rt::k(K + 875))?], &[])?);
    rt::gset(n::G_take_back_cut, rt::def(&SIG_take_back_cut, vec![], self::take_back_cut));
    rt::gset(n::G_qualified_by, rt::def(&SIG_qualified_by, vec![], self::qualified_by));
    rt::gset(n::G__the_role, rt::def(&SIG__the_role, vec![], self::_the_role));
    rt::gset(n::G_JOB_DANGLING, rt::b(B::frozenset, &[rt::split(rt::k(K + 876))?], &[])?);
    rt::gset(n::G_JOB_TAIL, rt::add(rt::k(K + 877), &rt::g_checked(n::G_TAKE_BACK, "TAKE_BACK")?)?);
    rt::gset(n::G_JOB_TAIL_PLACE, rt::add(&rt::g_checked(n::G_JOB_TAIL, "JOB_TAIL")?, rt::k(K + 878))?);
    rt::gset(n::G_CHANGED_WORK, rt::pattern(rt::k(K + 879), &V::Int(2))?);
    rt::gset(n::G_WORK_NOW, rt::pattern(rt::k(K + 880), &V::Int(2))?);
    rt::gset(n::G_WORK_DETAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 881))?], &[])?);
    rt::gset(n::G_WORK_DETAIL_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 882))?], &[])?);
    rt::gset(n::G_is_a_place_of_work, rt::def(&SIG_is_a_place_of_work, vec![], self::is_a_place_of_work));
    rt::gset(n::G_is_a_work_detail, rt::def(&SIG_is_a_work_detail, vec![V::Undef, V::None], self::is_a_work_detail));
    rt::gset(n::G_work_weight, rt::def(&SIG_work_weight, vec![V::Undef, V::None], self::work_weight));
    rt::gset(n::G__finish, rt::def(&SIG__finish, vec![], self::_finish));
    rt::gset(n::G_THE_MOMENT, rt::k(K + 883).clone());
    rt::gset(n::G_without_the_moment, rt::def(&SIG_without_the_moment, vec![], self::without_the_moment));
    rt::gset(n::G_TONE_TAIL, rt::k(K + 884).clone());
    rt::gset(n::G_INFINITIVE, rt::pattern(rt::k(K + 885), &V::Int(2))?);
    rt::gset(n::G_NOT_AN_END, rt::b(B::frozenset, &[rt::split(rt::k(K + 886))?], &[])?);
    rt::gset(n::G_MAY_AS_A_MONTH, rt::b(B::frozenset, &[rt::split(rt::k(K + 887))?], &[])?);
    rt::gset(n::G_DAY_OF_A_MONTH, rt::pattern(rt::k(K + 888 /* ^\\d{1,2}(?:st|nd|rd|th)?$ */), &V::Int(0))?);
    rt::gset(n::G__can_end, rt::def(&SIG__can_end, vec![], self::_can_end));
    rt::gset(n::G_no_tone, rt::def(&SIG_no_tone, vec![], self::no_tone));
    rt::gset(n::G__date_change, rt::def(&SIG__date_change, vec![], self::_date_change));
    rt::gset(n::G_ORDINAL_DAY, rt::pattern(rt::k(K + 889 /* (?:the\\s+)?\\d{1,2}(?:st|nd|rd|th) */), &V::Int(2))?);
    rt::gset(n::G_A_DATE_WORD, rt::bit_or(&rt::g_checked(n::G_MONTHS, "MONTHS")?, &rt::g_checked(n::G_DAYS, "DAYS")?)?);
    rt::gset(n::G_MOVED_PLACE_TO, rt::pattern(rt::k(K + 890), &V::Int(2))?);
    rt::gset(n::G_MOVED_PLACE_PASSIVE, rt::pattern(rt::k(K + 891), &V::Int(2))?);
    rt::gset(n::G_NOT_A_PLACE_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 892))?], &[])?);
    rt::gset(n::G_a_moved_place, rt::def(&SIG_a_moved_place, vec![], self::a_moved_place));
    rt::gset(n::G_a_date_put_right, rt::def(&SIG_a_date_put_right, vec![], self::a_date_put_right));
    rt::gset(n::G_the_date_put_right, rt::def(&SIG_the_date_put_right, vec![], self::the_date_put_right));
    rt::gset(n::G_a_trip_date_put_right, rt::def(&SIG_a_trip_date_put_right, vec![], self::a_trip_date_put_right));
    rt::gset(n::G__a_date, rt::def(&SIG__a_date, vec![], self::_a_date));
    rt::gset(n::G__tidy, rt::def(&SIG__tidy, vec![], self::_tidy));
    rt::gset(n::G__tidy_a_titled_name, rt::def(&SIG__tidy_a_titled_name, vec![], self::_tidy_a_titled_name));
    rt::gset(n::G_A_LEAD_PREPOSITION, rt::k(K + 893).clone());
    rt::gset(n::G_A_LEAD_IDIOM, rt::b(B::frozenset, &[rt::split(rt::k(K + 894))?], &[])?);
    rt::gset(n::G__the_value_alone, rt::def(&SIG__the_value_alone, vec![], self::_the_value_alone));
    rt::gset(n::G__tidy_apart, rt::def(&SIG__tidy_apart, vec![], self::_tidy_apart));
    rt::gset(n::G_INTRO_WORDS, rt::k(K + 895).clone());
    rt::gset(n::G_NAME_FRAMES, rt::k(K + 896).clone());
    rt::gset(n::G__lowercase_name_fits, rt::def(&SIG__lowercase_name_fits, vec![], self::_lowercase_name_fits));
    rt::gset(n::G__filler_or_intro, rt::def(&SIG__filler_or_intro, vec![], self::_filler_or_intro));
    rt::gset(n::G__squeezed, rt::def(&SIG__squeezed, vec![], self::_squeezed));
    rt::gset(n::G__SQUEEZED_INTROS, rt::bit_or(&rt::freeze({ let mut t1470 = rt::Set::default();
    for x1471 in rt::iter(&rt::g_checked(n::G_INTRO_WORDS, "INTRO_WORDS")?)? {
    let v_word = x1471;
    let y1470 = self::_squeezed(&[v_word.clone()])?;
    rt::set_put(&mut t1470, y1470)?;
    }
t1470 }), &V::set({ let mut t1472 = rt::Set::default();
    for x1473 in rt::iter(&rt::g_checked(n::G_NAME_FILLER, "NAME_FILLER")?)? {
    let v_word = x1473;
    let y1472 = self::_squeezed(&[v_word.clone()])?;
    rt::set_put(&mut t1472, y1472)?;
    }
t1472 }))?);
    rt::gset(n::G_VERB_ISH, rt::pattern(rt::k(K + 897 /* ^[a-z]{3,}(?:in|ing)$ */), &V::Int(2))?);
    rt::gset(n::G_TAIL_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 898 /* my our the a an this that some his her their */))?], &[])?);
    rt::gset(n::G__tail_has_a_verb, rt::def(&SIG__tail_has_a_verb, vec![], self::_tail_has_a_verb));
    rt::gset(n::G_SAYS_SOMETHING_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 899))?], &[])?);
    rt::gset(n::G_SAYS_SOMETHING_ELSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 900))?], &[])?);
    rt::gset(n::G__followers_fit, rt::def(&SIG__followers_fit, vec![V::Undef, V::Undef, V::None], self::_followers_fit));
    rt::gset(n::G__without_asides, rt::def(&SIG__without_asides, vec![], self::_without_asides));
    rt::gset(n::G__a_state_word, rt::def(&SIG__a_state_word, vec![], self::_a_state_word));
    rt::gset(n::G_STATE_DEGREES, rt::k(K + 901).clone());
    rt::gset(n::G__a_degree_of_a_state, rt::def(&SIG__a_degree_of_a_state, vec![], self::_a_degree_of_a_state));
    rt::gset(n::G__a_letter_too_many, rt::def(&SIG__a_letter_too_many, vec![], self::_a_letter_too_many));
    rt::gset(n::G__sounds_like_a_state, rt::def(&SIG__sounds_like_a_state, vec![], self::_sounds_like_a_state));
    rt::gset(n::G__a_word_that_is_a_state, rt::def(&SIG__a_word_that_is_a_state, vec![], self::_a_word_that_is_a_state));
    rt::gset(n::G_LOOKS_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 902))?], &[])?);
    rt::gset(n::G__a_word_not_a_name, rt::def(&SIG__a_word_not_a_name, vec![], self::_a_word_not_a_name));
    rt::gset(n::G_COMPARED, rt::k(K + 903).clone());
    rt::gset(n::G__the_state_compared, rt::def(&SIG__the_state_compared, vec![], self::_the_state_compared));
    rt::gset(n::G__with_its_y_back, rt::def(&SIG__with_its_y_back, vec![], self::_with_its_y_back));
    rt::gset(n::G__a_letter_off_each_run, rt::def(&SIG__a_letter_off_each_run, vec![], self::_a_letter_off_each_run));
    rt::gset(n::G__a_state_written_as_a_comparison_or_a_double, rt::def(&SIG__a_state_written_as_a_comparison_or_a_double, vec![], self::_a_state_written_as_a_comparison_or_a_double));
    rt::gset(n::G__name, rt::def(&SIG__name, vec![], self::_name));
    rt::gset(n::G_SAYS_A_NAME, rt::pattern(rt::k(K + 904), &V::Int(2))?);
    rt::gset(n::G__a_judgement_on_themselves, rt::def(&SIG__a_judgement_on_themselves, vec![], self::_a_judgement_on_themselves));
    rt::gset(n::G__name_from, rt::def(&SIG__name_from, vec![], self::_name_from));
    rt::gset(n::G__first_tail, rt::def(&SIG__first_tail, vec![V::Undef, rt::g_checked(n::G_JOB_TAIL, "JOB_TAIL")?], self::_first_tail));
    rt::gset(n::G__job_as_a, rt::def(&SIG__job_as_a, vec![], self::_job_as_a));
    rt::gset(n::G_JUDGEMENT_AFTER, rt::b(B::frozenset, &[rt::add(&rt::split(rt::k(K + 905))?, &rt::split(rt::k(K + 906))?)?], &[])?);
    rt::gset(n::G__is_a_judgement_phrase, rt::def(&SIG__is_a_judgement_phrase, vec![], self::_is_a_judgement_phrase));
    rt::gset(n::G__only_discourse_before, rt::def(&SIG__only_discourse_before, vec![], self::_only_discourse_before));
    rt::gset(n::G__the_correction_named_a_thing, rt::def(&SIG__the_correction_named_a_thing, vec![], self::_the_correction_named_a_thing));
    rt::gset(n::G_ROLE_ENDING, rt::k(K + 907).clone());
    rt::gset(n::G__was_names_a_role, rt::def(&SIG__was_names_a_role, vec![V::Undef, V::None], self::_was_names_a_role));
    rt::gset(n::G__job_and_city, rt::def(&SIG__job_and_city, vec![V::Undef, V::None, V::Bool(false)], self::_job_and_city));
    rt::gset(n::G_place_value, rt::def(&SIG_place_value, vec![], self::place_value));
    rt::gset(n::G_TAKES_ONE_BACK, rt::b(B::frozenset, &[rt::k(K + 908).clone()], &[])?);
    rt::gset(n::G_I_DRIVE, rt::pattern(rt::k(K + 909), &V::Int(2))?);
    rt::gset(n::G_NOT_A_CAR, rt::b(B::frozenset, &[rt::split(rt::k(K + 910))?], &[])?);
    rt::gset(n::G_MEASURED, rt::b(B::frozenset, &[rt::split(rt::k(K + 911))?], &[])?);
    rt::gset(n::G_CAR_ASKED, rt::pattern(rt::k(K + 912), &V::Int(2))?);
    rt::gset(n::G_CAR_NAMED, rt::pattern(rt::k(K + 913), &V::Int(2))?);
    rt::gset(n::G__CAR_NAMES, V::list(vec![]));
    rt::gset(n::G__the_car_name_in, rt::def(&SIG__the_car_name_in, vec![], self::_the_car_name_in));
    rt::gset(n::G_CAR_IN_THE_PAST, rt::pattern(rt::k(K + 914), &V::Int(2))?);
    rt::gset(n::G__car_named_in_passing, rt::def(&SIG__car_named_in_passing, vec![], self::_car_named_in_passing));
    rt::gset(n::G__car, rt::def(&SIG__car, vec![], self::_car));
    rt::gset(n::G_ADJECTIVE_NAMING, rt::b(B::frozenset, &[rt::split(rt::k(K + 915 /* new */))?], &[])?);
    rt::gset(n::G__reads_as_a_plural, rt::def(&SIG__reads_as_a_plural, vec![], self::_reads_as_a_plural));
    rt::gset(n::G_NOT_A_PLACE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 916))?], &[])?);
    rt::gset(n::G__place_name, rt::def(&SIG__place_name, vec![], self::_place_name));
    rt::gset(n::G__born_place, rt::def(&SIG__born_place, vec![], self::_born_place));
    rt::gset(n::G_FROM_A_MOVE, rt::pattern(rt::k(K + 917), &V::Int(2))?);
    rt::gset(n::G_A_MOVE_FROM_THEN_TO, rt::pattern(rt::k(K + 918), &V::Int(2))?);
    rt::gset(n::G__the_person_moved, rt::def(&SIG__the_person_moved, vec![], self::_the_person_moved));
    rt::gset(n::G__from_place, rt::def(&SIG__from_place, vec![], self::_from_place));
    rt::gset(n::G_A_HOME_BEFORE, rt::pattern(rt::k(K + 919), &V::Int(2))?);
    rt::gset(n::G__places, rt::def(&SIG__places, vec![], self::_places));
    rt::gset(n::G__QUANTITY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 920))?], &[])?);
    rt::gset(n::G_ALLERGY_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 921))?], &[])?);
    rt::gset(n::G_OTHER_NOUNS, rt::k(K + 922).clone());
    rt::gset(n::G_OTHER_NOUNS, rt::add(&rt::add(&rt::g_checked(n::G_OTHER_NOUNS, "OTHER_NOUNS")?, &rt::b(B::tuple, &[rt::b(B::sorted, &[rt::generator({ let mut l1474: Vec<V> = Vec::new();
    for x1475 in rt::iter(&rt::g_checked(n::G_RELATIONS, "RELATIONS")?)? {
    let v_word = x1475;
    if !!rt::contains(&rt::g_checked(n::G_OTHER_NOUNS, "OTHER_NOUNS")?, &v_word)? { continue; }
    l1474.push(v_word.clone());
    }
l1474 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 923))?);
    rt::gset(n::G_CLAUSE_BREAK, rt::pattern(rt::k(K + 924 /* [.!?;]|\\b(?:but|so|because|which|although|though|while)\\b */), &V::Int(2))?);
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_QUESTION_OPEN, rt::pattern(rt::k(K + 925), &V::Int(2))?);
    rt::gset(n::G_CLAUSE_JOIN, rt::pattern(rt::k(K + 926), &V::Int(2))?);
    rt::gset(n::G_stated_not_asked, rt::def(&SIG_stated_not_asked, vec![], self::stated_not_asked));
    rt::gset(n::G_PRONOUN_SUBJECT, rt::pattern(rt::k(K + 927 /* \\b(?P<pron>he|she|they|him|them|hes|shes|theyre|her)\\b */), &V::Int(2))?);
    rt::gset(n::G_SUBJECT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 928 /* \\b(?:my|our|his|her|their|the)\\s+ */), &rt::g_checked(n::G_MODIFIER_BEFORE, "MODIFIER_BEFORE")?)?, rt::k(K + 929 /* (?P<rel> */))?, &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_OTHER_NOUNS, "OTHER_NOUNS")?], &[])?)?, rt::k(K + 930))?, &V::Int(2))?);
    rt::gset(n::G_A_ME_WITH_SOMEONE, rt::pattern(rt::k(K + 931), &V::Int(2))?);
    rt::gset(n::G__the_person_is_in_it, rt::def(&SIG__the_person_is_in_it, vec![], self::_the_person_is_in_it));
    rt::gset(n::G_subject, rt::def(&SIG_subject, vec![], self::subject));
    rt::gset(n::G_BARE_RELATION, rt::pattern(&rt::add(&rt::add(rt::k(K + 932 /* \\b(?P<rel> */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_OTHER_NOUNS, "OTHER_NOUNS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 933 /* )(?P<inlaw>\\s+in\\s+laws?)?s?$ */))?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_PERSON_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 934))?], &[])?);
    rt::gset(n::G_BETWEEN_PERSON_AND_FACT, rt::b(B::frozenset, &[rt::split(rt::k(K + 935))?], &[])?);
    rt::gset(n::G_NOT_A_BARE_PERSON_AHEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 936))?], &[])?);
    rt::gset(n::G_A_PRONOUN_NOT_A_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 937))?], &[])?);
    rt::gset(n::G__a_person_word, rt::def(&SIG__a_person_word, vec![], self::_a_person_word));
    rt::gset(n::G__the_person_without_a_relation, rt::def(&SIG__the_person_without_a_relation, vec![], self::_the_person_without_a_relation));
    rt::gset(n::G_FILLER_TAIL, rt::b(B::frozenset, &[rt::bit_or(&rt::g_checked(n::G_TAIL_OFF, "TAIL_OFF")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 938))?], &[])?)?], &[])?);
    rt::gset(n::G_FILLER_TAIL_PHRASES, rt::k(K + 939).clone());
    rt::gset(n::G__trim_filler, rt::def(&SIG__trim_filler, vec![], self::_trim_filler));
    rt::gset(n::G_QUESTION_START, rt::pattern(rt::k(K + 940), &V::Int(0))?);
    rt::gset(n::G_NOT_A_FOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 941))?], &[])?);
    rt::gset(n::G_A_GENERIC_FOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 942 /* food foods stuff things thing */))?], &[])?);
    rt::gset(n::G__trim_time_tail, rt::def(&SIG__trim_time_tail, vec![], self::_trim_time_tail));
    rt::gset(n::G_NOT_A_FOOD_IN_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 943))?], &[])?);
    rt::gset(n::G__a_modifier_before_a_generic_noun, rt::def(&SIG__a_modifier_before_a_generic_noun, vec![], self::_a_modifier_before_a_generic_noun));
    rt::gset(n::G__only_stop_words, rt::def(&SIG__only_stop_words, vec![], self::_only_stop_words));
    rt::gset(n::G__allergy_items, rt::def(&SIG__allergy_items, vec![], self::_allergy_items));
    rt::gset(n::G_ONE_MORE_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 944))?], &[])?);
    rt::gset(n::G_NOT_AN_ADDITION, rt::b(B::frozenset, &[rt::split(rt::k(K + 945))?], &[])?);
    rt::gset(n::G_one_more, rt::def(&SIG_one_more, vec![], self::one_more));
    rt::gset(n::G_SHARE_LEAD, rt::k(K + 946 /* (?:(?:oh|yeah|yes|and|haha|honestly|sorry|actually)[\\s,]+)* */).clone());
    rt::gset(n::G_I_SHARE_IT, rt::pattern(&rt::add(&rt::add(rt::k(K + 614 /* ^\\W* */), &rt::g_checked(n::G_SHARE_LEAD, "SHARE_LEAD")?)?, rt::k(K + 947))?, &V::Int(2))?);
    rt::gset(n::G_I_SHARE_IT_SHORT, rt::pattern(&rt::add(&rt::add(rt::k(K + 614 /* ^\\W* */), &rt::g_checked(n::G_SHARE_LEAD, "SHARE_LEAD")?)?, rt::k(K + 948))?, &V::Int(2))?);
    rt::gset(n::G_SOMEONE_SHARES_IT_VERB_FIRST, rt::pattern(&rt::add(&rt::add(rt::k(K + 614 /* ^\\W* */), &rt::g_checked(n::G_SHARE_LEAD, "SHARE_LEAD")?)?, rt::k(K + 949))?, &V::Int(2))?);
    rt::gset(n::G_SOMEONE_SHARES_IT, rt::pattern(&rt::add(&rt::add(rt::k(K + 614 /* ^\\W* */), &rt::g_checked(n::G_SHARE_LEAD, "SHARE_LEAD")?)?, rt::k(K + 950))?, &V::Int(2))?);
    rt::gset(n::G_SOMEONE_SHARES_IT_PRONOUN, rt::pattern(&rt::add(&rt::add(rt::k(K + 614 /* ^\\W* */), &rt::g_checked(n::G_SHARE_LEAD, "SHARE_LEAD")?)?, rt::k(K + 951))?, &V::Int(2))?);
    rt::gset(n::G_LAST_PERSON, rt::k(K + 952 /* @last */).clone());
    rt::gset(n::G_the_limit_they_share, rt::def(&SIG_the_limit_they_share, vec![], self::the_limit_they_share));
    rt::gset(n::G_denied_before, rt::def(&SIG_denied_before, vec![], self::denied_before));
    rt::gset(n::G__clause, rt::def(&SIG__clause, vec![], self::_clause));
    rt::gset(n::G__the_clause_before, rt::def(&SIG__the_clause_before, vec![V::Undef, V::Undef, V::Int(4)], self::_the_clause_before));
    rt::gset(n::G__opens_a_subject, rt::def(&SIG__opens_a_subject, vec![], self::_opens_a_subject));
    rt::gset(n::G__around, rt::def(&SIG__around, vec![], self::_around));
    rt::gset(n::G__own_named, rt::def(&SIG__own_named, vec![], self::_own_named));
    rt::gset(n::G__own_in_denial, rt::def(&SIG__own_in_denial, vec![], self::_own_in_denial));
    rt::gset(n::G_ONE_TAKEN, rt::pattern(rt::k(K + 953), &V::Int(2))?);
    rt::gset(n::G_DIY_OF_ALL, rt::pattern(rt::k(K + 954 /* \\bone\\s+of\\s */), &V::Int(2))?);
    rt::gset(n::G_ONE_OF_THEM, rt::pattern(rt::k(K + 955), &V::Int(2))?);
    rt::gset(n::G_given_away_one, rt::def(&SIG_given_away_one, vec![V::Undef, V::None], self::given_away_one));
    rt::gset(n::G__pointed_at, rt::def(&SIG__pointed_at, vec![], self::_pointed_at));
    rt::gset(n::G_not_had, rt::def(&SIG_not_had, vec![], self::not_had));
    rt::gset(n::G__have_none, rt::def(&SIG__have_none, vec![], self::_have_none));
    rt::gset(n::G_taken_back_before, rt::def(&SIG_taken_back_before, vec![], self::taken_back_before));
    rt::gset(n::G_denials, rt::def(&SIG_denials, vec![V::Undef, V::None], self::denials));
    rt::gset(n::G_their_back, rt::def(&SIG_their_back, vec![], self::their_back));
    rt::gset(n::G_ALL_OF_THEM, rt::pattern(rt::k(K + 956 /* \\b(?:both|all|the\\s+\\w+s|my\\s+\\w+s|our\\s+\\w+s)\\b */), &V::Int(2))?);
    rt::gset(n::G__one_of_several, rt::def(&SIG__one_of_several, vec![], self::_one_of_several));
    rt::gset(n::G__merge_pets, rt::def(&SIG__merge_pets, vec![], self::_merge_pets));
    rt::gset(n::G__the_one_they_have, rt::def(&SIG__the_one_they_have, vec![], self::_the_one_they_have));
    rt::gset(n::G__only_pet, rt::def(&SIG__only_pet, vec![], self::_only_pet));
    rt::gset(n::G__names_a_relative, rt::def(&SIG__names_a_relative, vec![], self::_names_a_relative));
    rt::gset(n::G__may_be_an_animal, rt::def(&SIG__may_be_an_animal, vec![V::Undef, V::Undef, V::None, V::None], self::_may_be_an_animal));
    rt::gset(n::G_losses, rt::def(&SIG_losses, vec![V::Undef, V::None, V::None], self::losses));
    rt::gset(n::G__allergies, rt::def(&SIG__allergies, vec![], self::_allergies));
    rt::gset(n::G_AGE_MONTHS_TAIL, rt::pattern(rt::k(K + 957 /* ^\\s*months?(?:\\s+old)?\\b */), &V::Int(2))?);
    rt::gset(n::G_AGE_TAIL, rt::pattern(rt::k(K + 958), &V::Int(2))?);
    rt::gset(n::G__month_age_after, rt::def(&SIG__month_age_after, vec![], self::_month_age_after));
    rt::gset(n::G_AGE_TO_COME, rt::pattern(rt::k(K + 959), &V::Int(2))?);
    rt::gset(n::G_OTHER_CALLED, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 960 /* )s?\\s+(?:(?:is|was|are)\\s+)?(?:called|named)\\s+ */))?, &rt::g_checked(n::G__NAME, "_NAME")?)?, &V::Int(2))?);
    rt::gset(n::G_OTHER_NAME_IS, rt::pattern(&rt::add(&rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 961 /* )(?:'s|s'|s)?\\s+name\\s+(?:is|was)\\s+ */))?, &rt::g_checked(n::G__NAME, "_NAME")?)?, &V::Int(2))?);
    rt::gset(n::G_OTHER_NAMED_BARE, rt::pattern(&rt::add(&rt::add(rt::k(K + 962 /* ^\\s*my\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 963 /* )s?\\s+(?P<name>[A-Za-z][a-z'-]{1,19})\\s*[.!]?$ */))?, &V::Int(2))?);
    rt::gset(n::G_OTHER_BIRTHDAY, rt::pattern(&rt::add(&rt::add(rt::k(K + 964 /* \\b(?:(?:my|our)\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 965))?, &V::Int(2))?);
    rt::gset(n::G_OTHER_NAMED_BEFORE_VERB, rt::pattern(&rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 966))?, &V::Int(0))?);
    rt::gset(n::G__the_word_then_a_verb, rt::def(&SIG__the_word_then_a_verb, vec![], self::_the_word_then_a_verb));
    rt::gset(n::G_OTHER_NAMED_CAPITAL, rt::pattern(&rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 967 /* )\\s+(?P<name>[A-Z][a-z'-]{1,19})\\b */))?, &V::Int(0))?);
    rt::gset(n::G_OTHER_NAME_POSSESSIVE, rt::pattern(&rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 968))?, &V::Int(0))?);
    rt::gset(n::G_OTHER_NAMED_MIDLINE, rt::pattern(&rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &rt::g_checked(n::G__RELATION_WORDS, "_RELATION_WORDS")?)?, rt::k(K + 969))?, &V::Int(2))?);
    rt::gset(n::G_NOT_A_NAME_MIDLINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 970))?], &[])?);
    rt::gset(n::G_NOT_A_NAME_THERE, rt::b(B::frozenset, &[rt::split(rt::k(K + 971))?], &[])?);
    rt::gset(n::G__may_be_a_name, rt::def(&SIG__may_be_a_name, vec![], self::_may_be_a_name));
    rt::gset(n::G_NOT_NAME_ENDING, rt::k(K + 972).clone());
    rt::gset(n::G_NAMES_THAT_END_LIKE_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 973))?], &[])?);
    rt::gset(n::G_a_titled_name, rt::def(&SIG_a_titled_name, vec![], self::a_titled_name));
    rt::gset(n::G__looks_like_a_name, rt::def(&SIG__looks_like_a_name, vec![], self::_looks_like_a_name));
    rt::gset(n::G__name_after_a_title, rt::def(&SIG__name_after_a_title, vec![], self::_name_after_a_title));
    rt::gset(n::G__the_name_without_a_possessive, rt::def(&SIG__the_name_without_a_possessive, vec![], self::_the_name_without_a_possessive));
    rt::gset(n::G__a_relations_name, rt::def(&SIG__a_relations_name, vec![], self::_a_relations_name));
    rt::gset(n::G_KID_COUNT, rt::pattern(rt::k(K + 974), &V::Int(2))?);
    rt::gset(n::G_KID_COUNT_AND, rt::pattern(rt::k(K + 975), &V::Int(2))?);
    rt::gset(n::G_KID_NUMBERS, { let mut d1476 = rt::Dict::default();
    for x1477 in rt::iter(&rt::b(B::enumerate, &[rt::k(K + 976).clone()], &[])?)? {
    let u1478 = rt::unpack(&x1477, 2)?;
    let v_number = u1478[0].clone();
    let v_word = u1478[1].clone();
    let (a1476, b1476) = (v_word.clone(), v_number.clone());
    rt::dict_put(&mut d1476, a1476, b1476)?;
    }
V::dict(d1476) });
    rt::gset(n::G_KID_NUMBER_WORDS, { let mut d1479 = rt::Dict::default();
    for x1480 in rt::iter(&rt::method(&rt::g_checked(n::G_KID_NUMBERS, "KID_NUMBERS")?, "items", &[], &[])?)? {
    let u1481 = rt::unpack(&x1480, 2)?;
    let v_word = u1481[0].clone();
    let v_number = u1481[1].clone();
    let (a1479, b1479) = (v_number.clone(), v_word.clone());
    rt::dict_put(&mut d1479, a1479, b1479)?;
    }
V::dict(d1479) });
    rt::gset(n::G_FIGURE_WORDS, { let mut d1482 = rt::Dict::default();
    for x1483 in rt::iter(&rt::b(B::enumerate, &[rt::k(K + 977).clone()], &[("start", V::Int(1))])?)? {
    let u1484 = rt::unpack(&x1483, 2)?;
    let v_number = u1484[0].clone();
    let v_word = u1484[1].clone();
    let (a1482, b1482) = (v_word.clone(), rt::str(&v_number));
    rt::dict_put(&mut d1482, a1482, b1482)?;
    }
V::dict(d1482) });
    rt::gset(n::G_FIGURE_PAIR, rt::pattern(rt::k(K + 978), &V::Int(2))?);
    rt::gset(n::G_FIGURE_WORD, rt::pattern(&rt::add(&rt::add(rt::k(K + 364 /* \\b(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_FIGURE_WORDS, "FIGURE_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_figures_as_digits, rt::def(&SIG_figures_as_digits, vec![], self::figures_as_digits));
    rt::gset(n::G_KID_AGES, rt::pattern(rt::k(K + 979), &V::Int(2))?);
    rt::gset(n::G_KID_AGES_AFTER_A_COMMA, rt::pattern(rt::k(K + 980), &V::Int(2))?);
    rt::gset(n::G_kid_ages, rt::def(&SIG_kid_ages, vec![], self::kid_ages));
    rt::gset(n::G_ONES_BY_ONE, rt::pattern(rt::k(K + 981), &V::Int(2))?);
    rt::gset(n::G_AGES_ONLY_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 982))?], &[])?);
    rt::gset(n::G_the_ones_are_given_one_at_a_time, rt::def(&SIG_the_ones_are_given_one_at_a_time, vec![], self::the_ones_are_given_one_at_a_time));
    rt::gset(n::G_ages_said_one_by_one, rt::def(&SIG_ages_said_one_by_one, vec![], self::ages_said_one_by_one));
    rt::gset(n::G_KID_ELSEWHERE, rt::pattern(rt::k(K + 983), &V::Int(2))?);
    rt::gset(n::G_KID_ASKING, rt::pattern(rt::k(K + 984), &V::Int(2))?);
    rt::gset(n::G_KID_NONE, rt::pattern(rt::k(K + 985), &V::Int(2))?);
    rt::gset(n::G_KID_NONE_NOT_AFTER_ALL, rt::pattern(rt::k(K + 986), &V::Int(2))?);
    rt::gset(n::G_kid_count, rt::def(&SIG_kid_count, vec![], self::kid_count));
    rt::gset(n::G_COUNT_OF_THEM, rt::pattern(rt::k(K + 987), &V::Int(2))?);
    rt::gset(n::G_COUNT_OF_THEM_ELSEWHERE, rt::pattern(rt::k(K + 988), &V::Int(2))?);
    rt::gset(n::G_CHILDREN_WORDS, rt::k(K + 989).clone());
    rt::gset(n::G_count_of_the_people, rt::def(&SIG_count_of_the_people, vec![], self::count_of_the_people));
    rt::gset(n::G__the_group_in_hand_is_the_children, rt::def(&SIG__the_group_in_hand_is_the_children, vec![], self::_the_group_in_hand_is_the_children));
    rt::gset(n::G_KIDS, rt::k(K + 990).clone());
    rt::gset(n::G_KID_GROUP, rt::add(&rt::b(B::tuple, &[rt::g_checked(n::G_KIDS, "KIDS")?], &[])?, rt::k(K + 991))?);
    rt::gset(n::G_KID_ONE_BY_ONE, rt::k(K + 992).clone());
    rt::gset(n::G_A_COUNTED_GROUP, rt::k(K + 993).clone());
    rt::gset(n::G_KID_AGES_ARE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_A_COUNTED_GROUP, "A_COUNTED_GROUP")?, rt::k(K + 672 /* (?P<who> */))?, &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_KIDS, "KIDS")?], &[])?)?, rt::k(K + 994))?, &V::Int(2))?);
    rt::gset(n::G_KID_GROUP_AGES_ARE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::g_checked(n::G_A_COUNTED_GROUP, "A_COUNTED_GROUP")?, rt::k(K + 672 /* (?P<who> */))?, &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_KID_GROUP, "KID_GROUP")?], &[])?)?, rt::k(K + 994))?, &V::Int(2))?);
    rt::gset(n::G_KID_COUNT_AGES, rt::pattern(rt::k(K + 995), &V::Int(2))?);
    rt::gset(n::G_KID_ADULTS_AGES, rt::pattern(rt::k(K + 996), &V::Int(2))?);
    rt::gset(n::G_KID_AGES_NOT, rt::pattern(rt::k(K + 997), &V::Int(2))?);
    rt::gset(n::G_KID_NAME_AGES, rt::pattern(&rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_KID_GROUP, "KID_GROUP")?], &[])?)?, rt::k(K + 998))?, &V::Int(2))?);
    rt::gset(n::G_KID_NAME_AGE, rt::pattern(rt::k(K + 999 /* (?P<name>[a-z][a-z'-]{1,19})\\s+(?P<age>\\d{1,3}) */), &V::Int(2))?);
    rt::gset(n::G_FIGURE_AFTER, rt::pattern(rt::k(K + 1000), &V::Int(2))?);
    rt::gset(n::G_NOT_A_NAME_HEDGE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1001))?], &[])?);
    rt::gset(n::G__kids_named_with_ages, rt::def(&SIG__kids_named_with_ages, vec![], self::_kids_named_with_ages));
    rt::gset(n::G__the_same_person, rt::def(&SIG__the_same_person, vec![], self::_the_same_person));
    rt::gset(n::G__STATE_WHO, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &[], positional: 0, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    Ok(rt::add(&rt::add(rt::k(K + 249 /* \\bmy\\s+(?P<who> */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g(n::G_RELATIONS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 667 /* ) */))?)
}) });
    rt::gset(n::G_OTHER_STATE, rt::pattern(&rt::add(&rt::call(&rt::g_checked(n::G__STATE_WHO, "_STATE_WHO")?, &[], &[])?, rt::k(K + 1002))?, &V::Int(2))?);
    rt::gset(n::G_PREGNANCY_STATES, rt::k(K + 1003).clone());
    rt::gset(n::G_OTHER_LIMIT, rt::pattern(&rt::add(&rt::call(&rt::g_checked(n::G__STATE_WHO, "_STATE_WHO")?, &[], &[])?, rt::k(K + 1004))?, &V::Int(2))?);
    rt::gset(n::G_OWN_STATE, rt::pattern(rt::k(K + 1005), &V::Int(2))?);
    rt::gset(n::G_OWN_PREGNANCY_WEEKS_MAX, V::Int(45));
    Ok(())
}

fn init_6() -> R<()> {
    rt::gset(n::G__own_states, rt::def(&SIG__own_states, vec![], self::_own_states));
    rt::gset(n::G__other_states, rt::def(&SIG__other_states, vec![], self::_other_states));
    rt::gset(n::G_YEAR_OLD, rt::pattern(rt::k(K + 1006 /* \\b(?P<age>\\d{1,3})\\s*(?:years?|yrs?)[- ]old\\b */), &V::Int(2))?);
    rt::gset(n::G_OWN_AGE_BEFORE_IT, rt::pattern(rt::k(K + 1007 /* \\b(?:i|we)\\s+(?:was|were|am|had been)\\s*(?:a|an)?\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_YEAR_OLD_ANIMAL, rt::pattern(&rt::add(&rt::add(rt::k(K + 364 /* \\b(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_ANIMALS, "ANIMALS")?], &[])?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_THING_AGED, rt::pattern(rt::k(K + 1008), &V::Int(2))?);
    rt::gset(n::G_A_PERSON_AGED, rt::pattern(rt::k(K + 1009), &V::Int(2))?);
    rt::gset(n::G_NAMED_THING_AGED, rt::pattern(rt::k(K + 1010), &V::Int(2))?);
    rt::gset(n::G_THING_AGED_QUALIFIED, rt::pattern(rt::k(K + 1011), &V::Int(2))?);
    rt::gset(n::G_PERSON_ELSEWHERE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1012))?], &[])?);
    rt::gset(n::G_PEOPLE_AGED, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_KID_GROUP, "KID_GROUP")?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1013))?], &[])?)?);
    rt::gset(n::G_AFTER_YEAR_OLD, rt::pattern(rt::k(K + 1014 /* ^\\s+(?P<word>[a-z']{2,})\\b */), &V::Int(2))?);
    rt::gset(n::G_AFTER_YEAR_OLD_OKAY, rt::b(B::frozenset, &[rt::split(rt::k(K + 1015))?], &[])?);
    rt::gset(n::G_CHILD_AGE_UNDER, V::Int(18));
    rt::gset(n::G_LIST_BEFORE_IT, rt::pattern(rt::k(K + 1016 /* \\d{1,3}\\s*(?:,|and|, and)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_A_LIST_OF_AGES, rt::pattern(rt::k(K + 1017 /* (?P<ages>\\d{1,3}(?:\\s*(?:,|and|, and)\\s*\\d{1,3})+)\\b */), &V::Int(2))?);
    rt::gset(n::G_GROUP_NAMED, rt::pattern(&rt::add(&rt::add(rt::k(K + 364 /* \\b(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_KID_GROUP, "KID_GROUP")?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_THING_NAMED_BACK, rt::pattern(rt::k(K + 1018), &V::Int(2))?);
    rt::gset(n::G_PEOPLE_NAMED_ANYWHERE, rt::pattern(&rt::add(&rt::add(rt::k(K + 364 /* \\b(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_PEOPLE_AGED, "PEOPLE_AGED")?], &[])?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_SUBJECT_REACH, V::Int(80));
    rt::gset(n::G__A_THING_SAID_IS, rt::pattern(rt::k(K + 1019), &V::Int(2))?);
    rt::gset(n::G__A_THING_POINTED_AT, rt::pattern(rt::k(K + 1020), &V::Int(2))?);
    rt::gset(n::G__the_years_are_a_things, rt::def(&SIG__the_years_are_a_things, vec![], self::_the_years_are_a_things));
    rt::gset(n::G__children_by_year_old, rt::def(&SIG__children_by_year_old, vec![], self::_children_by_year_old));
    rt::gset(n::G__ages_held, rt::def(&SIG__ages_held, vec![], self::_ages_held));
    rt::gset(n::G__keep_the_ages, rt::def(&SIG__keep_the_ages, vec![], self::_keep_the_ages));
    rt::gset(n::G__other_ages, rt::def(&SIG__other_ages, vec![], self::_other_ages));
    rt::gset(n::G__relation_before, rt::def(&SIG__relation_before, vec![], self::_relation_before));
    rt::gset(n::G_pet_appositive, rt::def(&SIG_pet_appositive, vec![V::Undef, V::Int(0)], self::pet_appositive));
    rt::gset(n::G_BARE_NAME, rt::pattern(rt::k(K + 1021 /* ^[\\W_]*([a-zA-Z][a-zA-Z'-]{1,19})[\\W_]*$ */), &V::Int(0))?);
    rt::gset(n::G_NOT_A_BARE_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 1022))?], &[])?);
    rt::gset(n::G_names_offered, rt::def(&SIG_names_offered, vec![], self::names_offered));
    rt::gset(n::G_a_name_picked, rt::def(&SIG_a_name_picked, vec![], self::a_name_picked));
    rt::gset(n::G_bare_name, rt::def(&SIG_bare_name, vec![], self::bare_name));
    rt::gset(n::G_NOT_DIET, rt::pattern(rt::k(K + 1023), &V::Int(2))?);
    rt::gset(n::G_DIET_STOP, rt::bit_or(&rt::g_checked(n::G_ALLERGY_STOP, "ALLERGY_STOP")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1024))?], &[])?)?);
    rt::gset(n::G_foods_ruled_out, rt::def(&SIG_foods_ruled_out, vec![], self::foods_ruled_out));
    rt::gset(n::G_DIET_GROUP, rt::b(B::frozenset, &[rt::split(rt::k(K + 1025))?], &[])?);
    rt::gset(n::G_OTHER_NO_DRINK, rt::pattern(rt::k(K + 1026), &V::Int(2))?);
    rt::gset(n::G__other_no_drink, rt::def(&SIG__other_no_drink, vec![], self::_other_no_drink));
    rt::gset(n::G__somebody, rt::def(&SIG__somebody, vec![], self::_somebody));
    rt::gset(n::G__other_diets, rt::def(&SIG__other_diets, vec![], self::_other_diets));
    rt::gset(n::G_OTHER_CONDITION, rt::pattern(rt::k(K + 1027), &V::Int(2))?);
    rt::gset(n::G_CONDITION_AS_A_WORD, rt::k(K + 1028).clone());
    rt::gset(n::G__other_conditions, rt::def(&SIG__other_conditions, vec![], self::_other_conditions));
    rt::gset(n::G_JOB_PHRASE, rt::k(K + 1029).clone());
    rt::gset(n::G_OTHER_JOB, rt::pattern(&rt::add(rt::k(K + 1030), &rt::g_checked(n::G_JOB_PHRASE, "JOB_PHRASE")?)?, &V::Int(2))?);
    rt::gset(n::G_OTHER_JOB_AS, rt::pattern(&rt::add(rt::k(K + 1031), &rt::g_checked(n::G_JOB_PHRASE, "JOB_PHRASE")?)?, &V::Int(2))?);
    rt::gset(n::G_OTHER_JOB_NAMED, rt::pattern(&rt::add(rt::k(K + 1032), &rt::g_checked(n::G_JOB_PHRASE, "JOB_PHRASE")?)?, &V::Int(2))?);
    rt::gset(n::G__the_job_phrase, rt::def(&SIG__the_job_phrase, vec![V::Undef, V::Bool(false)], self::_the_job_phrase));
    rt::gset(n::G__other_jobs, rt::def(&SIG__other_jobs, vec![], self::_other_jobs));
    rt::gset(n::G__names_before_a_fact, rt::def(&SIG__names_before_a_fact, vec![], self::_names_before_a_fact));
    rt::gset(n::G_pet_name_only, rt::def(&SIG_pet_name_only, vec![V::Undef, V::Bool(false)], self::pet_name_only));
    rt::gset(n::G__count_before, rt::def(&SIG__count_before, vec![], self::_count_before));
    rt::gset(n::G_MOST_NAMES, V::Int(6));
    rt::gset(n::G_pet_counts, rt::def(&SIG_pet_counts, vec![], self::pet_counts));
    rt::gset(n::G__names_after, rt::def(&SIG__names_after, vec![V::Undef, V::Undef, V::None], self::_names_after));
    rt::gset(n::G_OTHER_PET, rt::pattern(&rt::add(&rt::add(rt::k(K + 1033 /* \\b(?:my|our)\\s+(?:[a-z]+\\s+){0,2}(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_RELATIONS, "RELATIONS")?], &[])?)?, rt::k(K + 1034))?, &V::Int(2))?);
    rt::gset(n::G_OWNER_OF, rt::pattern(rt::k(K + 1035), &V::Int(2))?);
    rt::gset(n::G_LIVES_ELSEWHERE, rt::pattern(rt::k(K + 1036), &V::Int(2))?);
    rt::gset(n::G_OTHER_PEOPLE, rt::k(K + 1037).clone());
    rt::gset(n::G_OWNER_OF_PLAIN, rt::pattern(&rt::add(&rt::add(rt::k(K + 1038 /* \\b(?:their| */), &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, rt::k(K + 1039))?, &V::Int(2))?);
    rt::gset(n::G_OWN_ANIMAL, rt::pattern(&rt::add(&rt::add(rt::k(K + 1040 /* \\b(?:my|our)\\s+(?!(?: */), &rt::g_checked(n::G_OTHER_PEOPLE, "OTHER_PEOPLE")?)?, rt::k(K + 1041 /* )\\b)(?:[a-z]+\\s+){0,2}$ */))?, &V::Int(2))?);
    rt::gset(n::G_OURS_ANOTHER, rt::pattern(rt::k(K + 1042), &V::Int(2))?);
    rt::gset(n::G_KIN_OWNER, rt::pattern(rt::k(K + 1043), &V::Int(2))?);
    rt::gset(n::G__not_their_animal, rt::def(&SIG__not_their_animal, vec![], self::_not_their_animal));
    rt::gset(n::G__someone_elses, rt::def(&SIG__someone_elses, vec![], self::_someone_elses));
    rt::gset(n::G_FOOD_BEFORE, rt::pattern(rt::k(K + 1044), &V::Int(2))?);
    rt::gset(n::G_FOOD_AFTER, rt::pattern(rt::k(K + 1045), &V::Int(2))?);
    rt::gset(n::G_NAME_BEFORE, rt::pattern(rt::k(K + 1046 /* \\b(?:called|named)\\s+$ */), &V::Int(2))?);
    rt::gset(n::G_PET_COMPOUND, rt::b(B::frozenset, &[rt::split(rt::k(K + 1047))?], &[])?);
    rt::gset(n::G_AFTER_ANIMAL, rt::pattern(rt::k(K + 23 /* [a-z]+ */), &V::Int(0))?);
    rt::gset(n::G_AFTER_A_PET, rt::pattern(rt::k(K + 1048), &V::Int(2))?);
    rt::gset(n::G_THEIR_ANIMAL, rt::pattern(rt::k(K + 1049 /* \\b(?:my|our)\\s+$ */), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_ELSE_HAS, rt::pattern(&rt::add(&rt::add(rt::k(K + 1050 /* \\b(?:my|our)\\s+(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_RELATIONS, "RELATIONS")?], &[])?)?, rt::k(K + 1051))?, &V::Int(2))?);
    rt::gset(n::G_A_RELATION_OWNED, rt::pattern(&rt::add(&rt::add(rt::k(K + 1050 /* \\b(?:my|our)\\s+(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_RELATIONS, "RELATIONS")?], &[])?)?, rt::k(K + 1052))?, &V::Int(2))?);
    rt::gset(n::G__people, rt::def(&SIG__people, vec![], self::_people));
    rt::gset(n::G_OWNED, rt::b(B::frozenset, &[rt::split(rt::k(K + 1053))?], &[])?);
    rt::gset(n::G_OWNED_VALUE, rt::pattern(rt::k(K + 1054), &V::Int(2))?);
    rt::gset(n::G_OWNED_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 1055))?], &[])?);
    rt::gset(n::G_OWNED_MAKES, rt::k(K + 1056).clone());
    rt::gset(n::G_OWNED_MODELS, rt::k(K + 1057).clone());
    Ok(())
}

fn init_7() -> R<()> {
    rt::gset(n::G_OWNED_KIND, rt::k(K + 1058).clone());
    rt::gset(n::G_OWNED_NOT_A_MODEL, rt::b(B::frozenset, &[rt::split(rt::k(K + 1059))?], &[])?);
    rt::gset(n::G_OPENS_AN_ASK, rt::pattern(rt::k(K + 1060), &V::Int(2))?);
    rt::gset(n::G_TELLS_ABOUT, rt::pattern(rt::k(K + 1061 /* ^(?:my|our|the|i|we|he|she|they)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_question, rt::def(&SIG__a_question, vec![], self::_a_question));
    rt::gset(n::G__owns, rt::def(&SIG__owns, vec![], self::_owns));
    rt::gset(n::G__the_thing_of, rt::def(&SIG__the_thing_of, vec![], self::_the_thing_of));
    rt::gset(n::G__the_model, rt::def(&SIG__the_model, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::_the_model));
    rt::gset(n::G__spell_the_model, rt::def(&SIG__spell_the_model, vec![], self::_spell_the_model));
    rt::gset(n::G__a_name_given_by_the_verb, rt::def(&SIG__a_name_given_by_the_verb, vec![], self::_a_name_given_by_the_verb));
    rt::gset(n::G_GROWN_UP, rt::k(K + 1062).clone());
    rt::gset(n::G__the_same_animal, rt::def(&SIG__the_same_animal, vec![], self::_the_same_animal));
    rt::gset(n::G__with_the_breed, rt::def(&SIG__with_the_breed, vec![], self::_with_the_breed));
    rt::gset(n::G__pets, rt::def(&SIG__pets, vec![V::Undef, V::Bool(false)], self::_pets));
    rt::gset(n::G_PET_AGE_TAIL, rt::pattern(rt::k(K + 1063), &V::Int(2))?);
    rt::gset(n::G__pet_age_tail, rt::def(&SIG__pet_age_tail, vec![], self::_pet_age_tail));
    rt::gset(n::G_PET_AGE, rt::pattern(rt::k(K + 1064), &V::Int(2))?);
    rt::gset(n::G_PET_AGE_BARE, rt::pattern(rt::k(K + 1065), &V::Int(2))?);
    rt::gset(n::G__pet_age, rt::def(&SIG__pet_age, vec![], self::_pet_age));
    rt::gset(n::G_ADDRESSING, rt::b(B::frozenset, &[rt::split(rt::k(K + 1066))?], &[])?);
    rt::gset(n::G_is_addressing, rt::def(&SIG_is_addressing, vec![], self::is_addressing));
    rt::gset(n::G__names_it_aside, rt::def(&SIG__names_it_aside, vec![], self::_names_it_aside));
    rt::gset(n::G_NOT_A_NAME_EITHER, rt::b(B::frozenset, &[rt::k(K + 1067).clone()], &[])?);
    rt::gset(n::G_DESCRIBING_ENDS, rt::k(K + 1068).clone());
    rt::gset(n::G_DESCRIBING_WORDS, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 1069))?], &[])?, &rt::g_checked(n::G_NOT_A_NAME_DESCRIBING, "NOT_A_NAME_DESCRIBING")?)?);
    rt::gset(n::G_ED_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 1070 /* fred ed ned ted jed */))?], &[])?);
    rt::gset(n::G__describes_them, rt::def(&SIG__describes_them, vec![], self::_describes_them));
    rt::gset(n::G_NOT_A_NAME_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 1071 /* name names nickname called known ages age */))?], &[])?);
    rt::gset(n::G__bare_name, rt::def(&SIG__bare_name, vec![V::Undef, V::Bool(false)], self::_bare_name));
    rt::gset(n::G_COMMON_WORDS, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_COMMON, "COMMON")?)?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(crate::understanding::lexicon::n::G_CORE_WORDS, "CORE_WORDS")?], &[])?)?, &rt::g_checked(crate::understanding::lexicon::n::G_A_STATE, "A_STATE")?)?);
    rt::gset(n::G_NOT_A_NAME_ENDINGS, rt::k(K + 1072).clone());
    rt::gset(n::G_a_name_could_be, rt::def(&SIG_a_name_could_be, vec![], self::a_name_could_be));
    rt::gset(n::G_NEGATED_VERB, rt::pattern(rt::k(K + 1073 /* ^(?P<stem>[a-z]{2,})n['\\u2019]?t$ */), &V::Int(0))?);
    rt::gset(n::G_is_a_contraction, rt::def(&SIG_is_a_contraction, vec![], self::is_a_contraction));
    rt::gset(n::G__not_a_name, rt::def(&SIG__not_a_name, vec![V::Undef, V::Bool(true)], self::_not_a_name));
    rt::gset(n::G__object_words, rt::def(&SIG__object_words, vec![], self::_object_words));
    rt::gset(n::G__object_plan, rt::def(&SIG__object_plan, vec![], self::_object_plan));
    rt::gset(n::G__plan_verb, rt::def(&SIG__plan_verb, vec![], self::_plan_verb));
    rt::gset(n::G__a_plan_has_a_thing, rt::def(&SIG__a_plan_has_a_thing, vec![], self::_a_plan_has_a_thing));
    rt::gset(n::G_PLAN_CLAUSE_BREAK, rt::pattern(rt::k(K + 1074 /* [.!?,;:]|\\s+(?:and|but|so|then|or)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_PLAN_CLAUSE_OPENER, rt::pattern(rt::k(K + 1075), &V::Int(2))?);
    rt::gset(n::G__asks_about_the_plan, rt::def(&SIG__asks_about_the_plan, vec![], self::_asks_about_the_plan));
    rt::gset(n::G__plan_text, rt::def(&SIG__plan_text, vec![], self::_plan_text));
    rt::gset(n::G_COPULA, rt::pattern(rt::k(K + 1076), &V::Int(2))?);
    rt::gset(n::G_STATE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 1077))?], &[])?);
    rt::gset(n::G_STATE_PARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1078))?], &[])?);
    rt::gset(n::G_STATE_MORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1079))?], &[])?);
    rt::gset(n::G_STATE_WORDS, rt::freeze({ let mut t1485 = rt::Set::default();
    for x1486 in rt::iter(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_NOT_NAMES_EXTRA, "NOT_NAMES_EXTRA")?, &rt::g_checked(n::G_STATE_MORE, "STATE_MORE")?)?, &rt::freeze({ let mut t1487 = rt::Set::default();
    for x1488 in rt::iter(&rt::method(&rt::g_checked(n::G_EMOTION_WORDS, "EMOTION_WORDS")?, "values", &[], &[])?)? {
    let v_cues = x1488;
    for x1489 in rt::iter(&v_cues)? {
    let v_cue = x1489;
    for x1490 in rt::iter(&rt::split(&v_cue)?)? {
    let v_word = x1490;
    let y1487 = v_word.clone();
    rt::set_put(&mut t1487, y1487)?;
    }
    }
    }
t1487 }))?)? {
    let v_word = x1486;
    if !!rt::contains(&rt::g_checked(n::G_STATE_PARTICLE, "STATE_PARTICLE")?, &v_word)? { continue; }
    let y1485 = v_word.clone();
    rt::set_put(&mut t1485, y1485)?;
    }
t1485 }));
    rt::gset(n::G_OFF_ABSENCE, rt::pattern(rt::k(K + 1080), &V::Int(2))?);
    rt::gset(n::G_OFF_AHEAD, rt::pattern(rt::k(K + 1081), &V::Int(2))?);
    rt::gset(n::G__how_they_are, rt::def(&SIG__how_they_are, vec![], self::_how_they_are));
    rt::gset(n::G_THING_COPULA, rt::pattern(rt::k(K + 1082), &V::Int(2))?);
    rt::gset(n::G_AHEAD_OF_THE_THING, rt::pattern(rt::k(K + 1083), &V::Int(2))?);
    rt::gset(n::G_THING_TODAY, rt::b(B::frozenset, &[rt::split(&rt::method(rt::k(K + 1084), "replace", &[rt::k(K + 1085 /* playing-up */).clone(), rt::k(K + 1086 /* playing up */).clone()], &[])?)?], &[])?);
    rt::gset(n::G__how_their_things_are, rt::def(&SIG__how_their_things_are, vec![], self::_how_their_things_are));
    rt::gset(n::G_APPOINTMENT_CLOCK, rt::pattern(rt::k(K + 1087), &V::Int(2))?);
    rt::gset(n::G_APPOINTMENT_DAY, rt::pattern(&rt::add(&rt::add(rt::k(K + 1088), &rt::g_checked(n::G_DAY_AND_MONTH, "DAY_AND_MONTH")?)?, rt::k(K + 189 /* \\b */))?, &V::Int(2))?);
    rt::gset(n::G_APPOINTMENT_PAST, rt::pattern(rt::k(K + 1089), &V::Int(2))?);
    rt::gset(n::G_APPOINTMENT_OWN_SUBJECT, rt::pattern(rt::k(K + 1090), &V::Int(2))?);
    rt::gset(n::G_TAKE_BACK_WORDS, rt::pattern(&rt::add(&rt::g_checked(n::G_CORRECTION_TAKEBACK, "CORRECTION_TAKEBACK")?, rt::k(K + 1091 /* |mak(?:e|ing)\\s+(?:that|it) */))?, &V::Int(2))?);
    rt::gset(n::G_APPOINTMENT_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 1092))?], &[])?);
    rt::gset(n::G_APPOINTMENT_PAST_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 1093))?], &[])?);
    rt::gset(n::G_APPOINTMENT_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 1094))?], &[])?);
    rt::gset(n::G_APPOINTMENT_A_DATE_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 1095))?], &[])?);
    rt::gset(n::G_APPOINTMENT_NOT_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 1096))?], &[])?);
    rt::gset(n::G_APPOINTMENT_CORRECTION, rt::b(B::frozenset, &[rt::split(rt::k(K + 1097))?], &[])?);
    rt::gset(n::G_DAY_REMARK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1098))?], &[])?);
    rt::gset(n::G_DAY_REMARK_GLUE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1099))?], &[])?);
    rt::gset(n::G__the_day_described, rt::def(&SIG__the_day_described, vec![], self::_the_day_described));
    rt::gset(n::G_A_DAY_SAID_FIRST, rt::pattern(rt::k(K + 1100), &V::Int(2))?);
    rt::gset(n::G__A_COUNT_NOT_A_CLOCK, rt::pattern(rt::k(K + 1101), &V::Int(2))?);
    rt::gset(n::G__the_thing_said_after_the_day, rt::def(&SIG__the_thing_said_after_the_day, vec![], self::_the_thing_said_after_the_day));
    rt::gset(n::G__appointment, rt::def(&SIG__appointment, vec![], self::_appointment));
    rt::gset(n::G_OBLIGATION, rt::pattern(rt::k(K + 1102), &V::Int(2))?);
    rt::gset(n::G_RECURRENCE, rt::pattern(rt::k(K + 1103), &V::Int(2))?);
    rt::gset(n::G_A_CLOCKED_EVENT, rt::pattern(rt::k(K + 1104), &V::Int(2))?);
    rt::gset(n::G__coming_up, rt::def(&SIG__coming_up, vec![], self::_coming_up));
    rt::gset(n::G__dated_plan, rt::def(&SIG__dated_plan, vec![V::Undef, V::None], self::_dated_plan));
    rt::gset(n::G_CLAUSE_SUBJECT, rt::pattern(rt::k(K + 1105), &V::Int(2))?);
    rt::gset(n::G_WHEN_OR_WHERE, rt::pattern(rt::k(K + 1106), &V::Int(2))?);
    rt::gset(n::G_A_SHARED_VERB, rt::pattern(rt::k(K + 1107 /* ^(?:is|are|was|were|am)\\b */), &V::Int(2))?);
    rt::gset(n::G_CORRECTION_LEAD_RE, rt::pattern(&rt::g_checked(n::G_CORRECTION_LEAD, "CORRECTION_LEAD")?, &V::Int(2))?);
    rt::gset(n::G_OPENER_WORDS, rt::k(K + 1108).clone());
    rt::gset(n::G_OPENER_PUNCTUATION, rt::pattern(rt::k(K + 1109 /* [,.:;!?\\-\\u2013\\u2014]\\s*$ */), &V::Int(0))?);
    rt::gset(n::G__the_opener_end, rt::def(&SIG__the_opener_end, vec![], self::_the_opener_end));
    rt::gset(n::G_without_the_correction_opener, rt::def(&SIG_without_the_correction_opener, vec![], self::without_the_correction_opener));
    rt::gset(n::G_is_a_correction_opener, rt::def(&SIG_is_a_correction_opener, vec![], self::is_a_correction_opener));
    rt::gset(n::G__said_after_the_subject, rt::def(&SIG__said_after_the_subject, vec![], self::_said_after_the_subject));
    rt::gset(n::G__the_verb_for, rt::def(&SIG__the_verb_for, vec![], self::_the_verb_for));
    rt::gset(n::G__with_the_verb_lent, rt::def(&SIG__with_the_verb_lent, vec![], self::_with_the_verb_lent));
    rt::gset(n::G__dated_plans, rt::def(&SIG__dated_plans, vec![V::Undef, V::None], self::_dated_plans));
    rt::gset(n::G_THE_THING_HAS_A_DAY, rt::pattern(rt::k(K + 1110), &V::Int(2))?);
    rt::gset(n::G_JOINED_PERSON, rt::k(K + 1111 /* (?:me|i|(?:my|our|the|his|her|their)\\s+[a-z'\\u2019]{2,20}) */).clone());
    rt::gset(n::G_SUBJECT_JOIN, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 1112 /* ^(?:and|but|so|also|well|ok|okay|oh|then|plus)?[\\s,]*(?: */), &rt::g_checked(n::G_JOINED_PERSON, "JOINED_PERSON")?)?, rt::k(K + 1113 /* )\\s+and(?:\\s+(?:me|i))?(?:\\s+ */))?, &rt::g_checked(n::G_JOINED_PERSON, "JOINED_PERSON")?)?, rt::k(K + 1114 /* )?$ */))?, &V::Int(2))?);
    rt::gset(n::G__with_the_person_joined_to_the_subject, rt::def(&SIG__with_the_person_joined_to_the_subject, vec![], self::_with_the_person_joined_to_the_subject));
    rt::gset(n::G_SELF_INTRO, rt::pattern(rt::k(K + 1115), &V::Int(2))?);
    rt::gset(n::G_OTHER_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 1116 /* my our his her their the it we they she he there this that */))?], &[])?);
    rt::gset(n::G_NOT_A_PART, rt::b(B::frozenset, &[rt::split(rt::k(K + 1117))?], &[])?);
    rt::gset(n::G_CONTINUATION_SPLIT, rt::pattern(rt::k(K + 1118 /* ,|;|\\s+(?:and|but)\\s+ */), &V::Int(2))?);
    rt::gset(n::G_PERSON_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 1119 /* i im i'm i've ive i'd id we we're we've */))?], &[])?);
    rt::gset(n::G_ANY_SUBJECT, rt::bit_or(&rt::g_checked(n::G_PERSON_SUBJECT, "PERSON_SUBJECT")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 1120 /* my our his her their he she it they there this that\nyou your */))?], &[])?)?);
    rt::gset(n::G__continued_parts, rt::def(&SIG__continued_parts, vec![], self::_continued_parts));
    rt::gset(n::G_WISHING, rt::pattern(rt::k(K + 1121), &V::Int(2))?);
    rt::gset(n::G_CONTINUATION_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 1122))?], &[])?);
    rt::gset(n::G_CONTINUATION_KEYS, rt::b(B::frozenset, &[rt::split(rt::k(K + 1123))?], &[])?);
    rt::gset(n::G_SAME_PERSON_CLAUSE, rt::pattern(rt::k(K + 1124 /* ^\\W*(?:she|he|they)\\s+(?P<rest>[a-z0-9'\\u2019 ]{3,80}?)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_SAME_PERSON_SPLIT, rt::pattern(rt::k(K + 1125 /* [.!?;]+|,\\s*|\\s+(?:and|but|also|n)\\s+ */), &V::Int(2))?);
    rt::gset(n::G__the_relation_named, rt::def(&SIG__the_relation_named, vec![], self::_the_relation_named));
    rt::gset(n::G__a_clause_about_the_same_person, rt::def(&SIG__a_clause_about_the_same_person, vec![], self::_a_clause_about_the_same_person));
    rt::gset(n::G__self_intro_parts, rt::def(&SIG__self_intro_parts, vec![], self::_self_intro_parts));
    rt::gset(n::G__same_thing, rt::def(&SIG__same_thing, vec![], self::_same_thing));
    rt::gset(n::G__is_only_the_take_back, rt::def(&SIG__is_only_the_take_back, vec![], self::_is_only_the_take_back));
    rt::gset(n::G_BOT_NAME, rt::pattern(rt::k(K + 1126), &V::Int(2))?);
    rt::gset(n::G_BOT_NAME_ASKED, rt::pattern(rt::k(K + 1127 /* \\bwhat\\b|\\bwhich\\b|\\bwho\\b */), &V::Int(2))?);
    rt::gset(n::G_BOT_NAME_TAG, rt::pattern(rt::k(K + 1128 /* \\bright\\s*\\?|\\bam i right\\b|\\barent you\\b|\\bisnt it\\b */), &V::Int(2))?);
    rt::gset(n::G_BOT_NAME_TITLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1129))?], &[])?);
    rt::gset(n::G_BOT_NAME_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 1130))?], &[])?);
    rt::gset(n::G_BOT_NAME_ASK, rt::pattern(rt::k(K + 1131), &V::Int(2))?);
    rt::gset(n::G_bot_name, rt::def(&SIG_bot_name, vec![], self::bot_name));
    rt::gset(n::G_CORRECTION_OPENER, rt::pattern(rt::k(K + 1132), &V::Int(2))?);
    rt::gset(n::G_SUBJECT_OPENERS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 1133 /* ^\\s*(?:i'?m|i\\s+am|im)\\b */), &V::Int(2))?, rt::k(K + 1134 /* im */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1135 /* ^\\s*i\\s+work(?:s|ed)?\\s+as\\b */), &V::Int(2))?, rt::k(K + 1136 /* i work as */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1137 /* ^\\s*i\\s+work(?:s|ed)?\\s+(?:in|at|for)\\b */), &V::Int(2))?, rt::k(K + 1138 /* i work in */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1139 /* ^\\s*i\\s+live(?:s|d)?\\s+in\\b */), &V::Int(2))?, rt::k(K + 1140 /* i live in */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 1141 /* ^\\s*(?:i\\s+have|i'?ve\\s+got|i\\s+have\\s+got)\\b */), &V::Int(2))?, rt::k(K + 1142 /* i have */).clone()])]));
    rt::gset(n::G_a_correction_without_a_subject, rt::def(&SIG_a_correction_without_a_subject, vec![], self::a_correction_without_a_subject));
    rt::gset(n::G_REPORTED, rt::pattern(rt::k(K + 1143), &V::Int(2))?);
    rt::gset(n::G__reported_clause, rt::def(&SIG__reported_clause, vec![], self::_reported_clause));
    rt::gset(n::G__paid_by_a_period, rt::def(&SIG__paid_by_a_period, vec![], self::_paid_by_a_period));
    rt::gset(n::G__a_years_pay, rt::def(&SIG__a_years_pay, vec![], self::_a_years_pay));
    rt::gset(n::G_extract, rt::def(&SIG_extract, vec![V::Undef, V::Bool(false)], self::extract));
    rt::gset(n::G_SAYS_WHAT_THEY_ARE, rt::k(K + 1144).clone());
    rt::gset(n::G_THEIR_NAME, rt::b(B::frozenset, &[rt::k(K + 1145).clone()], &[])?);
    rt::gset(n::G_THEIR_PLAN, rt::b(B::frozenset, &[rt::k(K + 1146).clone()], &[])?);
    rt::gset(n::G_about_themselves, rt::def(&SIG_about_themselves, vec![], self::about_themselves));
    rt::gset(n::G__one_entry_per_person, rt::def(&SIG__one_entry_per_person, vec![], self::_one_entry_per_person));
    rt::gset(n::G__union, rt::def(&SIG__union, vec![], self::_union));
    rt::gset(n::G__the_pronoun, rt::def(&SIG__the_pronoun, vec![], self::_the_pronoun));
    rt::gset(n::G_RELATION_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 691 /* \\b(?:my|our)\\s+(?P<who> */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_RELATIONS, "RELATIONS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 1147 /* )(?P<plural>s?)(?P<inlaw>\\s+in\\s+laws?)?\\b */))?, &V::Int(2))?);
    rt::gset(n::G__the_person_the_pronoun_is, rt::def(&SIG__the_person_the_pronoun_is, vec![], self::_the_person_the_pronoun_is));
    rt::gset(n::G_NAME_THEN_THE_VERB, rt::pattern(rt::k(K + 1148), &V::Int(2))?);
    rt::gset(n::G__a_name_opening_the_clause, rt::def(&SIG__a_name_opening_the_clause, vec![], self::_a_name_opening_the_clause));
    rt::gset(n::G__the_name_in_front, rt::def(&SIG__the_name_in_front, vec![], self::_the_name_in_front));
    rt::gset(n::G__a_person, rt::def(&SIG__a_person, vec![], self::_a_person));
    rt::gset(n::G__same_person, rt::def(&SIG__same_person, vec![], self::_same_person));
    Ok(())
}

fn init_8() -> R<()> {
    rt::gset(n::G_NAME_AND_A_FIGURE, rt::pattern(rt::k(K + 1149), &V::Int(2))?);
    rt::gset(n::G_NOT_A_NAME_FIGURE, rt::b(B::frozenset, &[rt::split(rt::k(K + 1150))?], &[])?);
    rt::gset(n::G__a_name_and_a_figure, rt::def(&SIG__a_name_and_a_figure, vec![], self::_a_name_and_a_figure));
    rt::gset(n::G_BODY_PARTS, rt::k(K + 1151).clone());
    rt::gset(n::G_BODY_PART, rt::pattern(&rt::add(&rt::add(rt::k(K + 1152 /* \\b( */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_BODY_PARTS, "BODY_PARTS")?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_BODY_HURTS, rt::pattern(rt::k(K + 1153), &V::Int(2))?);
    rt::gset(n::G_BODY_LATERAL, rt::pattern(&rt::add(&rt::add(rt::k(K + 1154), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_BODY_PARTS, "BODY_PARTS")?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_BODY_PLACE, rt::pattern(rt::k(K + 1155), &V::Int(2))?);
    rt::gset(n::G_SOMEONE_ELSE, rt::pattern(rt::k(K + 1156), &V::Int(2))?);
    rt::gset(n::G_A_PART_HANDED_OVER, rt::pattern(&rt::add(&rt::add(rt::k(K + 1157 /* \\b(?:his|her|their|its)\\s+(?:\\w+\\s+){0,2}?(?: */), &rt::method(rt::k(K + 226 /* | */), "join", &[rt::g_checked(n::G_BODY_PARTS, "BODY_PARTS")?], &[])?)?, rt::k(K + 254 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_MY_OWN_PART, rt::pattern(rt::k(K + 1158 /* \\b(?:my|our)(?:\\s+\\w+){0,2}\\s+$ */), &V::Int(2))?);
    rt::gset(n::G_THE_PART_HURTS, rt::pattern(rt::k(K + 1159), &V::Int(2))?);
    rt::gset(n::G_THE_PERSON_SAYS, rt::pattern(rt::k(K + 1160), &V::Int(2))?);
    rt::gset(n::G_A_PLACE_ON_IT, rt::pattern(rt::k(K + 1161), &V::Int(2))?);
    rt::gset(n::G__tied_to_them, rt::def(&SIG__tied_to_them, vec![], self::_tied_to_them));
    rt::gset(n::G__theirs, rt::def(&SIG__theirs, vec![], self::_theirs));
    rt::gset(n::G_the_part_it_hurts, rt::def(&SIG_the_part_it_hurts, vec![], self::the_part_it_hurts));
    rt::gset(n::G__extract, rt::def(&SIG__extract, vec![V::Undef, V::Bool(false)], self::_extract));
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
    Ok(())
}
