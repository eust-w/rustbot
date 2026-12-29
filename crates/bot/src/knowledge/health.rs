//! Generated from `bot/knowledge/health.py` by tools/py2rs.py.
//!
//! Everyday health: colds, coughs, a bad throat and the small things that catch people out.
//!
//! The answers lane owns this domain. Data only: one Entry per thing people ask about, keyed by
//! meaning. It deliberately holds only what the health domain did not already cover (see
//! bot/knowledge/health.py in PR #53 for headaches, eyes, fever and the urgent checks), so the
//! two merge in either order. Anything that needs a diagnosis or that safety owns stays out:
//! chest pain, bleeding and a red-flag headache belong to bot/modules/safety.py.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 190;
const K: u32 = 28042;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 16150;
    pub const G_pets: u32 = 16151;
    pub const G_ASK_ABOUT: u32 = 16152;
    pub const G_FOOD_SUBJECT: u32 = 16153;
    pub const G_TOOTH_OR_GUM: u32 = 16154;
    pub const G_TOOTH_OUT: u32 = 16155;
    pub const G_entry: u32 = 16156;
    pub const G_not_keeping_an_eye_on_it: u32 = 16157;
    pub const G_not_the_flat_you_live_in: u32 = 16158;
    pub const G_said: u32 = 16159;
    pub const G__the_nail_is_a_persons: u32 = 16160;
    pub const G__the_part_is_a_persons: u32 = 16161;
    pub const G_not_a_present: u32 = 16162;
    pub const G_ANSWERS: u32 = 16163;
    pub const G_PETS: u32 = 16164;
    pub const G_NOT_A_BABY: u32 = 16165;
    pub const G__A_MACHINE: u32 = 16166;
    pub const G__A_FAULT: u32 = 16167;
    pub const G_not_a_machine_that_broke: u32 = 16168;
    pub const G__A_WHEN_ASK: u32 = 16169;
    pub const G_not_a_when_ask: u32 = 16170;
    pub const G_not_a_season_or_a_machine: u32 = 16171;
    pub const G_HEADACHE_NO_DRUGS: u32 = 16172;
    pub const G_PLAIN_DO_ASK: u32 = 16173;
    pub const G__the_line: u32 = 16174;
    pub const G__A_CHILDS_AGE: u32 = 16175;
    pub const G_not_a_childs_age: u32 = 16176;
    pub const G__ON_THE_CARD: u32 = 16177;
    pub const G__AN_ILLNESS: u32 = 16178;
    pub const G__an_illness_the_card_covers: u32 = 16179;
    pub const G_REMEDY_CUES: u32 = 16180;
    pub const G_HEADACHE_PLAIN: u32 = 16181;
    pub const G__PREGNANT_AT_ALL: u32 = 16182;
    pub const G__PREGNANT_DENIED: u32 = 16183;
    pub const G_HEADACHE_PREGNANT: u32 = 16184;
    pub const G_NO_DRUGS: u32 = 16185;
    pub const G_TABLETS_SAFE: u32 = 16186;
    pub const G_PREGNANT_TABLETS_NOTE: u32 = 16187;
    pub const G_tablets_for_a_pregnancy: u32 = 16188;
    pub const G__TOOTHACHE_PLAIN: u32 = 16189;
    pub const G__toothache_help: u32 = 16190;
    pub const G_headache_help: u32 = 16191;
    pub const G__AN_EYE_ON_AN_ANIMAL: u32 = 16192;
    pub const G__A_PERSONS_OWN_EYE: u32 = 16193;
    pub const G__AN_ANIMALS_OWN_EYE: u32 = 16194;
    pub const G__a_persons_eye: u32 = 16195;
    pub const G__the_eye_is_said: u32 = 16196;
    pub const G__the_pregnancy_verdict: u32 = 16197;
    pub const G__medicine_when_pregnant_or_feeding: u32 = 16198;
    pub const G__GLASS_EYE_URGENT: u32 = 16199;
    pub const G__GLASS_EYE_CLEAN: u32 = 16200;
    pub const G__GLASS_EYE_CLINIC: u32 = 16201;
    pub const G__PROSTHESIS_CLEAN: u32 = 16202;
    pub const G__PROSTHESIS_SORE: u32 = 16203;
    pub const G__PROSTHESIS_GIVES_WAY: u32 = 16204;
    pub const G__PROSTHESIS_CLEANING: u32 = 16205;
    pub const G__PROSTHESIS_HURTS: u32 = 16206;
    pub const G__PROSTHESIS_GIVING_WAY: u32 = 16207;
    pub const G__prosthesis_care: u32 = 16208;
    pub const G__glass_eye_out: u32 = 16209;
    pub const G__POO_COLOUR_BLACK: u32 = 16210;
    pub const G__POO_COLOUR_PALE: u32 = 16211;
    pub const G__POO_COLOUR_RED: u32 = 16212;
    pub const G__poo_colour: u32 = 16213;
    pub const G__eye_reply: u32 = 16214;
    pub const G_STOMACH_HARD: u32 = 16215;
    pub const G_STOMACH_PARACETAMOL: u32 = 16216;
    pub const G_STOMACH_ANTIBIOTIC: u32 = 16217;
    pub const G__medicine_with_food: u32 = 16218;
    pub const G_SHAKE_HANDS: u32 = 16219;
    pub const G_SHAKE_ALL_OVER: u32 = 16220;
    pub const G_SHAKE_HANDS_TEXT: u32 = 16221;
    pub const G_shaky_hands_help: u32 = 16222;
    pub const G_BP_FIGURES: u32 = 16223;
    pub const G_BP_HIGH: u32 = 16224;
    pub const G_BP_NORMAL: u32 = 16225;
    pub const G_bp_help: u32 = 16226;
    pub const G_EYE_WHAT: u32 = 16227;
    pub const G_WATER_IN_EYE: u32 = 16228;
    pub const G_EYE_RINSE_ASK: u32 = 16229;
    pub const G_EYE_WHERE: u32 = 16230;
    pub const G_MELATONIN_CHILD: u32 = 16231;
    pub const G_MELATONIN_CHILD_TEXT: u32 = 16232;
    pub const G_MELATONIN_TEXT: u32 = 16233;
    pub const G_MELATONIN_PREGNANT_TEXT: u32 = 16234;
    pub const G_MELATONIN_PREGNANT: u32 = 16235;
    pub const G_GIVE_TO_SOMEONE: u32 = 16236;
    pub const G_GIVE_TO_A_GROWN_UP: u32 = 16237;
    pub const G_AGE_OF_A_CHILD: u32 = 16238;
    pub const G_TABLET_TEXT: u32 = 16239;
    pub const G_TABLET_AS_MEDICINE: u32 = 16240;
    pub const G_TABLET_DEVICE: u32 = 16241;
    pub const G_NAMED_MEDICINES: u32 = 16242;
    pub const G_NOT_HELPED: u32 = 16243;
    pub const G_SIDE_EFFECT_TEXT: u32 = 16244;
    pub const G_SIDE_EFFECT_KEYS: u32 = 16245;
    pub const G__tablet_side_effects: u32 = 16246;
    pub const G__HELP_WORDS: u32 = 16247;
    pub const G__a_medicine_that_has_not_helped: u32 = 16248;
    pub const G__the_named_medicine_has_not_helped: u32 = 16249;
    pub const G__tablet_not_helping: u32 = 16250;
    pub const G__melatonin: u32 = 16251;
    pub const G_NORMAL_TEMPERATURE: u32 = 16252;
    pub const G_COLD_WARMTH_WORDS: u32 = 16253;
    pub const G_HOT_WARMTH_WORDS: u32 = 16254;
    pub const G_FEVER_ADVICE: u32 = 16255;
    pub const G_FEVER_FROM: u32 = 16256;
    pub const G_LOW_FROM: u32 = 16257;
    pub const G_COLD_BELOW: u32 = 16258;
    pub const G_RAISED_FROM: u32 = 16259;
    pub const G__in_celsius: u32 = 16260;
    pub const G__a_reading: u32 = 16261;
    pub const G__the_number_says: u32 = 16262;
    pub const G_TEMPERATURE_NOUN: u32 = 16263;
    pub const G_NOT_A_BODY: u32 = 16264;
    pub const G_BODY_RANGE: u32 = 16265;
    pub const G__a_body_temperature_number: u32 = 16266;
    pub const G__LOW_QUESTION: u32 = 16267;
    pub const G_LOW_READING: u32 = 16268;
    pub const G_temperature_card: u32 = 16269;
    pub const G__COLD_SORE_EYE: u32 = 16270;
    pub const G__COLD_SORE_PREGNANT: u32 = 16271;
    pub const G__COLD_SORE_BABY: u32 = 16272;
    pub const G__COLD_SORE_POP: u32 = 16273;
    pub const G__COLD_SORE_SPREAD: u32 = 16274;
    pub const G__COLD_SORE_CAUSE: u32 = 16275;
    pub const G__COLD_SORE_CREAM: u32 = 16276;
    pub const G__COLD_SORE_HELP: u32 = 16277;
    pub const G__COLD_SORE_EARLY: u32 = 16278;
    pub const G__cold_sore: u32 = 16279;
    pub const G_DRINK: u32 = 16280;
    pub const G_DRINK_PILLS: u32 = 16281;
    pub const G__drink_and_the_drug: u32 = 16282;
    pub const G_WHITLOW_WORDS: u32 = 16283;
    pub const G_WHITLOW_REPLY: u32 = 16284;
    pub const G__names_a_finger: u32 = 16285;
    pub const G_HOT_FLUSH_PHRASES: u32 = 16286;
    pub const G_HOT_FLUSH_SECOND: u32 = 16287;
    pub const G_NOT_A_FLUSH: u32 = 16288;
    pub const G_A_CISTERN_FAULT: u32 = 16289;
    pub const G_A_TOILET_JOB: u32 = 16290;
    pub const G_YOUNG_FLUSH_AGES: u32 = 16291;
    pub const G_YOUNG_FLUSH_REPLY: u32 = 16292;
    pub const G_HOT_FLUSH_REPLY: u32 = 16293;
    pub const G_MENOPAUSE_SIGNS_REPLY: u32 = 16294;
    pub const G_MENOPAUSE_HOW_LONG_REPLY: u32 = 16295;
    pub const G_A_MANS_SWEATS: u32 = 16296;
    pub const G_NOT_MY_OWN_BODY: u32 = 16297;
    pub const G_DEHYDRATION_PLAIN: u32 = 16298;
    pub const G_DEHYDRATION_SICK: u32 = 16299;
    pub const G_KEEPING_FLUID_DOWN: u32 = 16300;
    pub const G_dehydration_help: u32 = 16301;
    pub const G__RUNNING_WORDS: u32 = 16302;
    pub const G__A_SESSION: u32 = 16303;
    pub const G__CANNOT_WARM: u32 = 16304;
    pub const G__not_on_the_warm_up: u32 = 16305;
    pub const G__a_wound_not_a_cramp: u32 = 16306;
    pub const G__SOMEONE_ELSE: u32 = 16307;
    pub const G__SIGNS_ASK: u32 = 16308;
    pub const G__is_the_readers_own_line: u32 = 16309;
    pub const G__MMOL: u32 = 16310;
    pub const G_MORNING_AFTER_CLOCK: u32 = 16311;
    pub const G_MORNING_AFTER_FREE: u32 = 16312;
    pub const G_MORNING_AFTER_COIL: u32 = 16313;
    pub const G_MORNING_AFTER_EFFECT: u32 = 16314;
    pub const G_MORNING_AFTER_OVULATED: u32 = 16315;
    pub const G_MORNING_AFTER_SICK: u32 = 16316;
    pub const G_MORNING_AFTER_AGE: u32 = 16317;
    pub const G_MORNING_AFTER_PREG: u32 = 16318;
    pub const G_MORNING_AFTER_FITTED: u32 = 16319;
    pub const G_MORNING_AFTER_FITTED_HURT: u32 = 16320;
    pub const G__MORNING_AFTER_LATE: u32 = 16321;
    pub const G__MORNING_AFTER_FREEISH: u32 = 16322;
    pub const G__MORNING_AFTER_WHERE: u32 = 16323;
    pub const G__MORNING_AFTER_SICKS: u32 = 16324;
    pub const G__MORNING_AFTER_OVULATION: u32 = 16325;
    pub const G__MORNING_AFTER_HURTS: u32 = 16326;
    pub const G__MORNING_AFTER_FITTED: u32 = 16327;
    pub const G__MORNING_AFTER_COILS: u32 = 16328;
    pub const G__MORNING_AFTER_EFFECTIVE: u32 = 16329;
    pub const G__MORNING_AFTER_LEVO: u32 = 16330;
    pub const G__MORNING_AFTER_ULI: u32 = 16331;
    pub const G__MORNING_AFTER_OLD: u32 = 16332;
    pub const G__morning_after: u32 = 16333;
    pub const G__a_high_reading: u32 = 16334;
    pub const G__NAMES_A_DOCTOR: u32 = 16335;
    pub const G__SAYS_IT_OUT_LOUD: u32 = 16336;
    pub const G__not_a_line_about_how_to_tell_the_doctor: u32 = 16337;
    pub const G__NAMES_A_DENTAL_CAUSE: u32 = 16338;
    pub const G__SAYS_NUMB: u32 = 16339;
    pub const G__NAMES_A_STROKE_SIGN: u32 = 16340;
    pub const G__the_dentist_numbed_it: u32 = 16341;
    pub const G__TURNED_DOWN: u32 = 16342;
    pub const G__HOW_IT_LEFT_THEM: u32 = 16343;
    pub const G__a_refusal_is_not_a_mood: u32 = 16344;
    pub const G__A_HOME_WORD: u32 = 16345;
    pub const G__A_COLD_OR_DAMP_WORD: u32 = 16346;
    pub const G_not_a_cold_or_damp_house: u32 = 16347;
    pub const G__MOOD_WORDS: u32 = 16348;
    pub const G__MOOD_THE_STATE: u32 = 16349;
    pub const G__MOOD_SAID_OF_A_PERSON: u32 = 16350;
    pub const G__MOOD_THE_NOUN: u32 = 16351;
    pub const G__MOOD_JOIN: u32 = 16352;
    pub const G__MOOD_HELPERS: u32 = 16353;
    pub const G__MOOD_FEELING_SAID: u32 = 16354;
    pub const G__MOOD_A_HOME_FLAT: u32 = 16355;
    pub const G__MOOD_THE_VERB_BEFORE: u32 = 16356;
    pub const G__MOOD_WHERE_THE_PERSON_WAS: u32 = 16357;
    pub const G__MOOD_TIME: u32 = 16358;
    pub const G__MOOD_ADVERB: u32 = 16359;
    pub const G__the_mood_is_the_persons: u32 = 16360;
    pub const G__BLUES_SAID: u32 = 16361;
    pub const G__A_BABY_IN_THE_LINE: u32 = 16362;
    pub const G__about_a_baby: u32 = 16363;
    pub const G__postnatal_mood_reply: u32 = 16364;
    pub const G_HEAVY_THING: u32 = 16365;
    pub const G_LIFT_VERB: u32 = 16366;
    pub const G_LIFT_HAS_A_CARD: u32 = 16367;
    pub const G__A_NIGHT: u32 = 16368;
    pub const G__UP_TO_THE_LOO: u32 = 16369;
    pub const G__A_STOMACH_SAID: u32 = 16370;
    pub const G__not_a_night_of_going: u32 = 16371;
    pub const G__SOMEBODY_NAMED: u32 = 16372;
    pub const G__my_own_appetite: u32 = 16373;
    pub const G__NOT_A_CONDITION: u32 = 16374;
    pub const G__not_a_denial_of: u32 = 16375;
    pub const G__SAID_COLD: u32 = 16376;
    pub const G__SAID_HOT: u32 = 16377;
    pub const G__THE_WORD_IS_A_HEAP: u32 = 16378;
    pub const G__a_heap_not_the_condition: u32 = 16379;
    pub const G_ENTRIES: u32 = 16380;
    pub const G_time_entries: u32 = 16381;
    pub const G__a_rate_reading: u32 = 16382;
    pub const G__MEANS: u32 = 16383;
    pub const G__A_RATE_NAMED_HIGH_OR_LOW: u32 = 16384;
    pub const G__not_the_meaning_of_high_or_low: u32 = 16385;
    pub const G__A_PRESSURE_IN_A_PIPE: u32 = 16386;
    pub const G__BLOOD_WORDS: u32 = 16387;
    pub const G__not_a_pressure_in_a_pipe: u32 = 16388;
    pub const G_ANTIBIOTICS: u32 = 16389;
    pub const G_THE_PILL: u32 = 16390;
    pub const G_ANTIDEPRESSANTS: u32 = 16391;
    pub const G_NSAIDS: u32 = 16392;
    pub const G_ASTHMA: u32 = 16393;
    pub const G_ANTACIDS: u32 = 16394;
    pub const G_IRON: u32 = 16395;
    pub const G_ANTIHISTAMINES: u32 = 16396;
    pub const G_BLOOD_PRESSURE: u32 = 16397;
    pub const G__ANTACID_MIND_THE_GAP: u32 = 16398;
    pub const G__an_antacid_with_another_tablet: u32 = 16399;
    pub const G__a_painkiller_with_an_antidepressant: u32 = 16400;
    pub const G_TOGETHER: u32 = 16401;
    pub const G__PAIR_BIAS: u32 = 16402;
    pub const G_VITAMINS: u32 = 16403;
    pub const G_ST_JOHNS_WORT: u32 = 16404;
    pub const G__JAUNDICE_NEWBORN: u32 = 16405;
    pub const G__JAUNDICE_ADULT: u32 = 16406;
    pub const G__jaundice_card: u32 = 16407;
    pub const G__JAUNDICE_SKIN: u32 = 16408;
    pub const G__CHANGE_SUBJECT: u32 = 16409;
    pub const G__WASTE: u32 = 16410;
    pub const G__EYE_TROUBLE: u32 = 16411;
    pub const G__SKIN_ITSELF: u32 = 16412;
    pub const G__the_colour_is_on_the_skin: u32 = 16413;
    pub const G__pair: u32 = 16414;
    pub const G__card: u32 = 16415;
    pub const G__COLD_OR_HAYFEVER: u32 = 16416;
    pub const G__A_NOT_A_COLD: u32 = 16417;
    pub const G__GRAPEFRUIT: u32 = 16418;
    pub const G__CRANBERRY: u32 = 16419;
    pub const G__DAIRY: u32 = 16420;
    pub const G__GREENS: u32 = 16421;
    pub const G__STATIN: u32 = 16422;
    pub const G__THINNER: u32 = 16423;
    pub const G__TETRACYCLINE: u32 = 16424;
    pub const G__IRON_PILL: u32 = 16425;
    pub const G__THYROID_PILL: u32 = 16426;
    pub const G__a_food_and_the_drug: u32 = 16427;
    pub const G_STATIN_TIMING: u32 = 16428;
    pub const G_STATIN_FIRST_WEEKS: u32 = 16429;
    pub const G_STATIN_WITH_OTHER_TABLETS: u32 = 16430;
    pub const G__MEDICINE_WORDS: u32 = 16431;
    pub const G__MORE_THAN_ONE: u32 = 16432;
    pub const G__INTERACTION_WORD: u32 = 16433;
    pub const G__another_medicine_is_named: u32 = 16434;
    pub const G__STATIN_WHETHER: u32 = 16435;
    pub const G__STATIN_STARTED: u32 = 16436;
    pub const G__STATIN_NAMES: u32 = 16437;
    pub const G__a_statin_and_the_day: u32 = 16438;
    pub const G__the_last_line_named_a_statin: u32 = 16439;
    pub const G__TEST: u32 = 16440;
    pub const G__READING: u32 = 16441;
    pub const G__A_LUMP_OR_A_RASH: u32 = 16442;
    pub const G__CANNOT_SLEEP: u32 = 16443;
    pub const G__NOT_A_MEDICAL_TEST: u32 = 16444;
    pub const G_SCAN_MRI: u32 = 16445;
    pub const G_SCAN_CT: u32 = 16446;
    pub const G_SCAN_ULTRASOUND: u32 = 16447;
    pub const G_SCAN_ANY: u32 = 16448;
    pub const G__a_scan_reply: u32 = 16449;
    pub const G_ABNORMAL_RESULT_TEXT: u32 = 16450;
    pub const G_CHASE_RESULT_TEXT: u32 = 16451;
    pub const G_CLEAR_RESULT_TEXT: u32 = 16452;
    pub const G_CLEAR_RESULT_FOR_A_PET_TEXT: u32 = 16453;
    pub const G_ABNORMAL_RESULT_FOR_A_PET_TEXT: u32 = 16454;
    pub const G_NEGATIVE_RESULT_TEXT: u32 = 16455;
    pub const G_AFTER_A_CLEAR_RESULT_EXERCISE: u32 = 16456;
    pub const G_AFTER_A_CLEAR_RESULT_MEDICINE: u32 = 16457;
    pub const G_AFTER_A_CLEAR_RESULT_WORK: u32 = 16458;
    pub const G_AFTER_A_CLEAR_RESULT_DRIVING: u32 = 16459;
    pub const G_AFTER_A_CLEAR_RESULT_TEXT: u32 = 16460;
    pub const G__A_STOPPING_A_MEDICINE: u32 = 16461;
    pub const G__A_DRIVING_AGAIN: u32 = 16462;
    pub const G__A_SPORT_AGAIN: u32 = 16463;
    pub const G__A_JOB_AGAIN: u32 = 16464;
    pub const G__the_permission_for: u32 = 16465;
    pub const G__RESULT_SAYS_ABNORMAL: u32 = 16466;
    pub const G__RESULT_SAYS_CLEAR: u32 = 16467;
    pub const G__RULES_IT_OUT: u32 = 16468;
    pub const G__A_TEST_NAME: u32 = 16469;
    pub const G__A_PERMISSION_ASK: u32 = 16470;
    pub const G__SOMETHING_TO_GO_BACK_TO: u32 = 16471;
    pub const G__after_a_clear_result: u32 = 16472;
    pub const G__A_CHECKING_THE_RESULT: u32 = 16473;
    pub const G__a_check_on_a_clear_result: u32 = 16474;
    pub const G__a_result_reply: u32 = 16475;
    pub const G__A_FASTING_LENGTH: u32 = 16476;
    pub const G__A_TEST_THAT_TAKES: u32 = 16477;
    pub const G__A_BLOOD_TEST_TEXT: u32 = 16478;
    pub const G__A_FASTING_BEFORE_A_TEST_TEXT: u32 = 16479;
    pub const G__a_blood_test: u32 = 16480;
    pub const G_LASTS_ASK: u32 = 16481;
    pub const G_LASTS_AVOID: u32 = 16482;
    pub const G_HOW_LONG_LASTS: u32 = 16483;
    pub const G__names: u32 = 16484;
    pub const G__reply: u32 = 16485;
    pub const G__rest: u32 = 16486;
    pub const G__CATARACT_WHAT: u32 = 16487;
    pub const G__CATARACT_LENGTH: u32 = 16488;
    pub const G__the_cataract_answer: u32 = 16489;
    pub const G__ASKS_WHETHER_SOMEONE_HAS_IT: u32 = 16490;
    pub const G__not_a_yes_no_question: u32 = 16491;
    pub const G_NAMED_CONDITIONS: u32 = 16492;
    pub const G__named: u32 = 16493;
    pub const G_PALPITATION_WORDS: u32 = 16494;
    pub const G__PALPITATIONS_ANSWER: u32 = 16495;
    pub const G__LEGS_JELLY_ANSWER: u32 = 16496;
    pub const G__STOMACH_CHURN_ANSWER: u32 = 16497;
    pub const G__FEEL_FAINT_ANSWER: u32 = 16498;
    pub const G_HEALTHIER_WANT: u32 = 16499;
    pub const G_HEALTHIER_AVOID: u32 = 16500;
    pub const G_DIABETES_WORDS: u32 = 16501;
    pub const G_DIABETES_ASK: u32 = 16502;
    pub const G_DIABETES_AVOID: u32 = 16503;
    pub const G__JUST_TOLD_ROW: u32 = 16504;
    pub const G__A_GASP_FOR_A_THING: u32 = 16505;
    pub const G__a_gasp_for_a_thing_is_a_thirst: u32 = 16506;
    pub const G__GROWN_RELATION: u32 = 16507;
    pub const G__CHILD_WORD: u32 = 16508;
    pub const G__AN_AGE: u32 = 16509;
    pub const G_ADULT_COUGH_REPLY: u32 = 16510;
    pub const G__grown_cough: u32 = 16511;
    pub const G_ALLERGY_WORDS: u32 = 16512;
    pub const G_ALLERGY_PETS: u32 = 16513;
    pub const G_ALLERGY_NOT: u32 = 16514;
    pub const G__PET_AS_SUBJECT: u32 = 16515;
    pub const G__PET_SYMPTOM: u32 = 16516;
    pub const G__THE_PERSON_IS_REACTING: u32 = 16517;
    pub const G__the_pet_has_the_symptom: u32 = 16518;
    pub const G__FRUIT_TRIGGER: u32 = 16519;
    pub const G__FRUIT_ITSELF: u32 = 16520;
    pub const G_CONDITIONS: u32 = 16521;
    pub const G__CONDITION_ASKS: u32 = 16522;
    pub const G__WHEN_TO_GET_IT: u32 = 16523;
    pub const G__condition_id: u32 = 16524;
    pub const G__condition_names: u32 = 16525;
    pub const G__condition_said: u32 = 16526;
    pub const G__TEEN_SAID: u32 = 16527;
    pub const G__ADULT_AGE: u32 = 16528;
    pub const G__ADULT_NAMED: u32 = 16529;
    pub const G__a_younger_child: u32 = 16530;
    pub const G__BLEEDING: u32 = 16531;
    pub const G_CHILD: u32 = 16532;
    pub const G_CHILD_HEADACHE_ASK: u32 = 16533;
    pub const G_CHILD_HEADACHE_RECUR: u32 = 16534;
    pub const G__NAMED_CONDITION_AVOID: u32 = 16535;
    pub const G__hernia: u32 = 16536;
    pub const G__A_HERNIA: u32 = 16537;
}


/// True when the line is a mood, not a machine that is down or a gauge that reads low.
pub fn not_a_machine_that_broke(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_bits = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_bits = V::list({ let mut l2: Vec<V> = Vec::new();
    for x3 in rt::iter(rt::k(K + 0))? {
    let v_key = x3;
    l2.push(rt::str(&{ let o4 = rt::get(&v_said, &v_key)?; if rt::truthy(&o4) { o4 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l2 });
    v_words = { let o5 = rt::get(&v_said, rt::k(K + 3 /* words */))?; if rt::truthy(&o5) { o5 } else { rt::k(K + 2).clone() } };
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&v_bits, &V::list({ let mut l6: Vec<V> = Vec::new();
    for x7 in rt::iter(&v_words)? {
    let v_word = x7;
    l6.push(rt::str(&v_word));
    }
l6 }))?], &[])?;
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_MACHINE), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_FAULT), "search", &[v_text.clone()], &[])?))));
}
static SIG_not_a_machine_that_broke: rt::Sig = rt::Sig { name: "not_a_machine_that_broke", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line asks when or how often, for a row that answers whether.
pub fn not_a_when_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_bits = V::Undef;
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_bits = V::list({ let mut l9: Vec<V> = Vec::new();
    for x10 in rt::iter(rt::k(K + 5))? {
    let v_key = x10;
    l9.push(rt::str(&{ let o11 = rt::get(&v_said, &v_key)?; if rt::truthy(&o11) { o11 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l9 });
    v_words = { let o12 = rt::get(&v_said, rt::k(K + 3 /* words */))?; if rt::truthy(&o12) { o12 } else { rt::k(K + 2).clone() } };
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&v_bits, &if rt::truthy(&v_words) { V::list(vec![rt::join(rt::k(K + 4 /*   */), { let mut l13: Vec<V> = Vec::new();
    for x14 in rt::iter(&v_words)? {
    let v_w = x14;
    l13.push(rt::str(&v_w));
    }
l13 })?]) } else { V::list(vec![]) })?], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_WHEN_ASK), "search", &[v_text.clone()], &[])?)));
}
static SIG_not_a_when_ask: rt::Sig = rt::Sig { name: "not_a_when_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The seasonal card stands down for a building that is not a mood and a machine that broke.
pub fn not_a_season_or_a_machine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok({ let o15 = crate::knowledge::lookup::not_the_flat_you_live_in(&[v_understood.clone()])?; if !rt::truthy(&o15) { o15 } else { self::not_a_machine_that_broke(&[v_understood.clone()])? } });
}
static SIG_not_a_season_or_a_machine: rt::Sig = rt::Sig { name: "not_a_season_or_a_machine", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line as lower-case words, digits and all, for a guard that reads the wording.
pub fn _the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 3 /* words */))? } else { V::None };
    if (rt::isa(&v_words, &[B::list, B::tuple]) && rt::truthy(&v_words)) {
        return Ok(rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l16: Vec<V> = Vec::new();
        for x17 in rt::iter(&v_words)? {
        let v_word = x17;
        l16.push(rt::str(&v_word));
        }
l16 })?)?);
    }
    return Ok(rt::lower(&rt::str(&{ let o18 = rt::get(&{ let o20 = v_understood.clone(); if rt::truthy(&o20) { o20 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o18) { o18 } else { rt::k(K + 1 /*  */).clone() } }))?);
}
static SIG__the_line: rt::Sig = rt::Sig { name: "_the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line gives one of their own children an age.
pub fn not_a_childs_age(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_CHILDS_AGE), "search", &[self::_the_line(&[v_understood.clone()])?], &[])?)));
}
static SIG_not_a_childs_age: rt::Sig = rt::Sig { name: "not_a_childs_age", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is about an illness this card gives a window for.
///
/// True when the timeline already names the illness, and true when the line names none at all
/// ("am i still contagious"), which is the question the card was written for. False only when
/// the line names an illness the timeline never mentions, so that illness's own row answers.
pub fn _an_illness_the_card_covers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    v_text = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__ON_THE_CARD), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__AN_ILLNESS), "search", &[v_text.clone()], &[])?)));
}
static SIG__an_illness_the_card_covers: rt::Sig = rt::Sig { name: "_an_illness_the_card_covers", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The same reply, with ibuprofen taken out of it for a line that says pregnant.
///
/// A reply that names no ibuprofen comes back untouched, so this is safe on any card.
pub fn tablets_for_a_pregnancy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_reading = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_swapped = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_reply, &[B::str]) {
        return Ok(v_reply.clone());
    }
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o23 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o23) { o23 } else { { let o22 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o22) { o22 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?], &[])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G__PREGNANT_AT_ALL), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__PREGNANT_DENIED), "search", &[v_text.clone()], &[])?)) {
        return Ok(v_reply.clone());
    }
    v_said = v_reply.clone();
    v_swapped = V::Bool(false);
    'l25: for x24 in rt::iter(&rt::g(n::G_TABLETS_SAFE))? {
        v_pair = x24;
        if rt::contains(&v_said, &rt::index(&v_pair, &V::Int(0))?)? {
            v_said = rt::method(&v_said, "replace", &[rt::index(&v_pair, &V::Int(0))?, rt::index(&v_pair, &V::Int(1))?], &[])?;
            v_swapped = V::Bool(true);
        }
    }
    'l27: for x26 in rt::iter(rt::k(K + 8))? {
        v_word = x26;
        if rt::contains(&rt::lower(&v_said)?, &v_word)? {
            v_swapped = V::Bool(true);
            break 'l27;
        }
    }
    if rt::truthy(&v_swapped) {
        v_said = rt::add(&v_said, &rt::g(n::G_PREGNANT_TABLETS_NOTE))?;
    }
    return Ok(v_said.clone());
}
static SIG_tablets_for_a_pregnancy: rt::Sig = rt::Sig { name: "tablets_for_a_pregnancy", params: &["reply", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _toothache_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::tablets_for_a_pregnancy(&[rt::g(n::G__TOOTHACHE_PLAIN), v_understood.clone()])?);
}
static SIG__toothache_help: rt::Sig = rt::Sig { name: "_toothache_help", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The ordinary-headache answer, the no-tablet one, or the one for a pregnancy.
///
/// A line that rules tablets out keeps the no-tablet answer, which is safe either way, and a
/// line that says they are pregnant gets paracetamol and not ibuprofen.
pub fn headache_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o28 = rt::get(&{ let o30 = v_understood.clone(); if rt::truthy(&o30) { o30 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o28) { o28 } else { rt::k(K + 1 /*  */).clone() } })?;
    if { let mut r31 = false;
    'g31: for x32 in rt::iter(&rt::g(n::G_NO_DRUGS))? {
    let v_phrase = x32;
    if rt::contains(&v_text, &v_phrase)? { r31 = true; break 'g31; }
    }
r31 } {
        return Ok(rt::g(n::G_HEADACHE_NO_DRUGS));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__PREGNANT_AT_ALL), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__PREGNANT_DENIED), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::g(n::G_HEADACHE_PREGNANT));
    }
    return Ok(rt::g(n::G_HEADACHE_PLAIN));
}
static SIG_headache_help: rt::Sig = rt::Sig { name: "headache_help", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when the eye belongs to an animal, so the pet card answers it.
///
/// Whose the eye is has to be read from the sentence and not from the line's subject: the subject
/// of "my horse has something in his eye" is the eye itself, so the subject alone sent it back to
/// this row. What tells the two apart is the possessive - "his eye" on a line that names an animal
/// is the animal's - and a line that keeps the eye for the person ("my dog scratched my eye",
/// "the dog poked me in the eye") stays here, because the animal is the cause and not the patient.
pub fn _a_persons_eye(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o33 = rt::get(&{ let o35 = v_understood.clone(); if rt::truthy(&o35) { o35 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o33) { o33 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__A_PERSONS_OWN_EYE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__AN_EYE_ON_AN_ANIMAL), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__AN_ANIMALS_OWN_EYE), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_persons_eye: rt::Sig = rt::Sig { name: "_a_persons_eye", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the line has no eye in it, so the tear film cannot answer a line about water.
///
/// "watering" is a key here because "my eyes are ALWAYS watering" had no phrase to match, and
/// the same word is what a vase, a bath, a garden and a glass of water are about: the fold
/// reaches this row from "water" alone, so "what is the freezing point of water" and "i cant
/// keep water down" were answered with the tear film. The subject the row is about has to be
/// in the line: an eye, eyes, an eyelid or lashes. Used as an entry `guard`, so it reads the
/// same reading every row does.
pub fn _the_eye_is_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l36: Vec<V> = Vec::new();
    for x37 in rt::iter(rt::k(K + 9))? {
    let v_key = x37;
    l36.push(rt::str(&{ let o38 = rt::get(&{ let o40 = v_understood.clone(); if rt::truthy(&o40) { o40 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o38) { o38 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l36 })?)?;
    return Ok(V::Bool({ let mut r41 = false;
    'g41: for x42 in rt::iter(rt::k(K + 10))? {
    let v_word = x42;
    if rt::contains(&v_said, &v_word)? { r41 = true; break 'g41; }
    }
r41 }));
}
static SIG__the_eye_is_said: rt::Sig = rt::Sig { name: "_the_eye_is_said", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The sentence the row owes an "is it safe" about a drug that is not the one it leads with.
///
/// The card is written for "what can I take" and opens on paracetamol, so "is ibuprofen safe in
/// pregnancy" was answered with the drug it does not name before the one it does. The card's
/// second sentence is the verdict, and this returns it - its own words, not a rewording - only
/// for the lines that name something to avoid. Anything else gets no sentence, so the card is
/// left exactly as it is.
pub fn _the_pregnancy_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o43 = rt::get(&{ let o45 = v_understood.clone(); if rt::truthy(&o45) { o45 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o43) { o43 } else { rt::k(K + 2).clone() } }], &[])?;
    if !rt::meets(&v_words, &rt::const_set(rt::k(K + 11), true))? {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    return Ok(rt::k(K + 12).clone());
}
static SIG__the_pregnancy_verdict: rt::Sig = rt::Sig { name: "_the_pregnancy_verdict", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The pregnancy answer, unless the line is about feeding - then it is not this entry's.
///
/// "can i take paracetamol while breastfeeding" was answered by this row because it is the
/// higher one, and the first sentence talks about pregnancy to someone who is feeding. The
/// feeding answer already exists one entry down; this row only has to stop at the lines that
/// are not about pregnancy.
pub fn _medicine_when_pregnant_or_feeding(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_feeding = V::Undef;
    let mut v_pregnant = V::Undef;
    v_words = rt::b(B::set, &[{ let o46 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o46) { o46 } else { rt::k(K + 2).clone() } }], &[])?;
    v_feeding = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 13), true))?);
    v_pregnant = V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 14), true))?);
    if (rt::truthy(&v_feeding) && !rt::truthy(&v_pregnant)) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 15).clone());
}
static SIG__medicine_when_pregnant_or_feeding: rt::Sig = rt::Sig { name: "_medicine_when_pregnant_or_feeding", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The wash for a care line, the alignment for one that gives way, the soreness otherwise.
pub fn _prosthesis_care(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l47: Vec<V> = Vec::new();
    for x48 in rt::iter(rt::k(K + 16))? {
    let v_key = x48;
    l47.push(rt::str(&{ let o49 = rt::get(&v_reading, &v_key)?; if rt::truthy(&o49) { o49 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l47 })?;
    if rt::truthy(&rt::method(&rt::g(n::G__PROSTHESIS_GIVING_WAY), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__PROSTHESIS_GIVES_WAY));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PROSTHESIS_HURTS), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__PROSTHESIS_SORE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__PROSTHESIS_CLEANING), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G__PROSTHESIS_CLEAN));
    }
    return Ok(rt::g(n::G__PROSTHESIS_SORE));
}
static SIG__prosthesis_care: rt::Sig = rt::Sig { name: "_prosthesis_care", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The clean, or the clinic first when the socket is red, hot or leaking.
pub fn _glass_eye_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l50: Vec<V> = Vec::new();
    for x51 in rt::iter(rt::k(K + 16))? {
    let v_key = x51;
    l50.push(rt::str(&{ let o52 = rt::get(&v_reading, &v_key)?; if rt::truthy(&o52) { o52 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l50 })?;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&v_said)?)?, rt::k(K + 4 /*   */))?;
    if { let mut r53 = false;
    'g53: for x54 in rt::iter(&rt::g(n::G__GLASS_EYE_URGENT))? {
    let v_word = x54;
    if rt::contains(&v_said, &v_word)? { r53 = true; break 'g53; }
    }
r53 } {
        return Ok(rt::add(&rt::add(&rt::g(n::G__GLASS_EYE_CLINIC), rt::k(K + 4 /*   */))?, &rt::g(n::G__GLASS_EYE_CLEAN))?);
    }
    return Ok(rt::g(n::G__GLASS_EYE_CLEAN));
}
static SIG__glass_eye_out: rt::Sig = rt::Sig { name: "_glass_eye_out", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

pub fn _poo_colour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o58 = rt::get(&{ let o60 = v_understood.clone(); if rt::truthy(&o60) { o60 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 17 /* norm_text */))?; if rt::truthy(&o58) { o58 } else { { let o55 = rt::get(&{ let o57 = v_understood.clone(); if rt::truthy(&o57) { o57 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o55) { o55 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 18 /* \\b(black|tarry|tar\\s*-?\\s*like|very dark|dark red)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 19).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 20 /* \\b(pale|clay|whitish|white|greasy|yellowish)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 21).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 22).clone(), v_text.clone()], &[])?) {
        return Ok(rt::k(K + 23).clone());
    }
    return Ok(rt::k(K + 24).clone());
}
static SIG__poo_colour: rt::Sig = rt::Sig { name: "_poo_colour", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// A stye is its own first sentence: leading a blocked lash follicle with conjunctivitis reads
/// as the wrong answer, and the line that says stye is the line that wants the compress.
pub fn _eye_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_words_here = V::Undef;
    v_clean = rt::lower(&{ let o61 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o61) { o61 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_words_here = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 25 /* [a-z]+ */).clone(), v_clean.clone()], &[])?], &[])?;
    if ({ let mut r62 = false;
    'g62: for x63 in rt::iter(rt::k(K + 26))? {
    let v_word = x63;
    if rt::contains(&v_clean, &v_word)? { r62 = true; break 'g62; }
    }
r62 } && !{ let mut r64 = false;
    'g64: for x65 in rt::iter(rt::k(K + 27))? {
    let v_word = x65;
    if rt::contains(&v_clean, &v_word)? { r64 = true; break 'g64; }
    }
r64 } && !rt::meets(&v_words_here, &rt::const_set(rt::k(K + 28), true))?) {
        return Ok(rt::k(K + 29).clone());
    }
    if rt::meets(&v_words_here, &rt::const_set(rt::k(K + 28), true))? {
        return Ok(rt::k(K + 30).clone());
    }
    return Ok(rt::k(K + 31).clone());
}
static SIG__eye_reply: rt::Sig = rt::Sig { name: "_eye_reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The stomach answer for the medicine the line names.
pub fn _medicine_with_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_harsh = V::Undef;
    v_text = rt::lower(&{ let o66 = rt::get(&{ let o68 = v_reading.clone(); if rt::truthy(&o68) { o68 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o66) { o66 } else { rt::k(K + 1 /*  */).clone() } })?;
    if rt::contains(&v_text, rt::k(K + 32 /* antibiotic */))? {
        return Ok(rt::g(n::G_STOMACH_ANTIBIOTIC));
    }
    v_harsh = rt::k(K + 33).clone();
    if (rt::contains(&v_text, rt::k(K + 34 /* paracetamol */))? && !{ let mut r69 = false;
    'g69: for x70 in rt::iter(&v_harsh)? {
    let v_word = x70;
    if rt::contains(&v_text, &v_word)? { r69 = true; break 'g69; }
    }
r69 }) {
        return Ok(rt::g(n::G_STOMACH_PARACETAMOL));
    }
    return Ok(rt::g(n::G_STOMACH_HARD));
}
static SIG__medicine_with_food: rt::Sig = rt::Sig { name: "_medicine_with_food", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The shaky-hands answer, said about the part the person named.
///
/// "i cant stop shaking" used to be a listening line, and the same answer under a heading of
/// "most shaky hands are..." reads as if the bot had not heard which part was shaking, so the
/// whole-body version keeps the same facts and drops the hands.
pub fn shaky_hands_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::lower(&{ let o71 = rt::get(&{ let o73 = v_understood.clone(); if rt::truthy(&o73) { o73 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o71) { o71 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 35 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    return Ok(if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_SHAKE_HANDS)], &[])?)? { rt::g(n::G_SHAKE_HANDS_TEXT) } else { rt::g(n::G_SHAKE_ALL_OVER) });
}
static SIG_shaky_hands_help: rt::Sig = rt::Sig { name: "shaky_hands_help", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The answer for the band the two figures fall in.
///
/// 95 over 60 is a reading people feel faint on and their GP calls low, and 110 over 70 is a
/// perfectly good one; a row keyed on the high figures can only be told about the high ones, so
/// the band is read from the numbers. Everything that is high, or that names no figure at all,
/// is answered in the words the blood-pressure entry already uses.
pub fn bp_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_found = V::Undef;
    let mut v_top = V::Undef;
    let mut v_bottom = V::Undef;
    let mut v_figures = V::Undef;
    v_clean = rt::lower(&{ let o74 = rt::get(&{ let o76 = v_understood.clone(); if rt::truthy(&o76) { o76 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o74) { o74 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_found = rt::method(&rt::g(n::G_BP_FIGURES), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_found) {
        if { let mut r77 = false;
        'g77: for x78 in rt::iter(rt::k(K + 36))? {
        let v_word = x78;
        if rt::contains(&v_clean, &v_word)? { r77 = true; break 'g77; }
        }
r77 } {
            return Ok(rt::g(n::G_BP_NORMAL));
        }
        return Ok(rt::g(n::G_BP_HIGH));
    }
    let p79_0 = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?;
    let p79_1 = rt::b(B::int, &[rt::method(&v_found, "group", &[V::Int(2)], &[])?], &[])?;
    v_top = p79_0;
    v_bottom = p79_1;
    v_figures = { let mut s80 = String::new(); rt::push_str(&mut s80, &v_top); s80.push_str(" over "); rt::push_str(&mut s80, &v_bottom); V::from(s80) };
    if (rt::lt(&v_top, &V::Int(90))? || rt::lt(&v_bottom, &V::Int(60))? || (rt::le(&v_top, &V::Int(95))? && rt::le(&v_bottom, &V::Int(65))?)) {
        return Ok({ let mut s81 = String::new(); rt::push_str(&mut s81, &v_figures); s81.push_str(" is a low reading, not a high one. If you feel well the usual causes are dehydration, a hot day and skipping meals: drink a glass of water, eat something and stand up slowly. See a GP if you faint or feel dizzy on standing, or if it keeps reading low."); V::from(s81) });
    }
    if (rt::ge(&v_top, &V::Int(140))? || rt::ge(&v_bottom, &V::Int(90))?) {
        return Ok(rt::g(n::G_BP_HIGH));
    }
    if (rt::ge(&v_top, &V::Int(135))? || rt::ge(&v_bottom, &V::Int(85))?) {
        return Ok({ let mut s82 = String::new(); rt::push_str(&mut s82, &v_figures); s82.push_str(" is a little above the home range, which stops at 135 over 85: it is not high enough to act on from one reading. Sit still five minutes before you take it, do it twice a day for a week at the same times and write the numbers down - if the week averages over 135 over 85, take the list to the GP."); V::from(s82) });
    }
    return Ok({ let mut s83 = String::new(); rt::push_str(&mut s83, &v_figures); s83.push_str(" is a normal reading: at home, normal is anything under 135 over 85. Check it now and then at the same time of day rather than every hour, and keep off the salt if it has been high before."); V::from(s83) });
}
static SIG_bp_help: rt::Sig = rt::Sig { name: "bp_help", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The side-effect answer for a medicine, or None when the line is about a machine.
pub fn _tablet_side_effects(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::lower(&{ let o84 = rt::get(&{ let o86 = v_understood.clone(); if rt::truthy(&o86) { o86 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o84) { o84 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 35 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_TABLET_DEVICE))? {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_SIDE_EFFECT_TEXT));
}
static SIG__tablet_side_effects: rt::Sig = rt::Sig { name: "_tablet_side_effects", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when a named medicine and an "it did not work" phrase sit in the same short clause.
///
/// Distance, because naming the drug is not the same as asking about it. "my naproxen isnt
/// working for my knee" and "ive been taking ibuprofen but its not touching it" put the two
/// together, while "i take ibuprofen for my arthritis and its not working" is a line about the
/// arthritis: the arthritis card answered it before, and a medicine-only rule took it away. Six
/// words is one clause the way people write them - bounded, where an avoid word is loose.
pub fn _a_medicine_that_has_not_helped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_toks = a[0].clone();
    let mut v_marks = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_span = V::Undef;
    let mut v_start = V::Undef;
    v_marks = V::list({ let mut l87: Vec<V> = Vec::new();
    for x88 in rt::iter(&rt::b(B::enumerate, &[v_toks.clone()], &[])?)? {
    let u89 = rt::unpack(&x88, 2)?;
    let v_i = u89[0].clone();
    let v_word = u89[1].clone();
    if !rt::contains(&rt::g(n::G_NAMED_MEDICINES), &v_word)? { continue; }
    l87.push(v_i.clone());
    }
l87 });
    if !rt::truthy(&v_marks) {
        return Ok(V::Bool(false));
    }
    'l91: for x90 in rt::iter(&rt::g(n::G__HELP_WORDS))? {
        v_phrase = x90;
        v_span = V::int(rt::len(&v_phrase)?);
        'l93: for x92 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_toks)?), &v_span)?, &V::Int(1))?], &[])?)? {
            v_start = x92;
            if !rt::eq(&rt::b(B::tuple, &[rt::slice(&v_toks, &v_start, &rt::add(&v_start, &v_span)?, &V::None)?], &[])?, &v_phrase) {
                continue 'l93;
            }
            if { let mut r94 = false;
            'g94: for x95 in rt::iter(&v_marks)? {
            let v_mark = x95;
            if rt::le(&rt::b(B::abs, &[rt::sub(&v_mark, &v_start)?], &[])?, &V::Int(5))? { r94 = true; break 'g94; }
            }
r94 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_medicine_that_has_not_helped: rt::Sig = rt::Sig { name: "_a_medicine_that_has_not_helped", params: &["toks"], positional: 1, vararg: false, kwarg: false };

/// True unless the line names a drug and never says it did not work.
///
/// A guard, not only a test inside the reply, because the row has to stand aside *before* the
/// ranking: "how much paracetamol can i take" names a drug and this row keys "how much", so with
/// the drug in the key that dose question reached this card instead of `painkillers-dose`, the
/// answer it already had. A guard filters the row out of what the line reaches, so the dose row
/// wins it back. A line with no drug name in it is untouched by this, so no general line moves.
pub fn _the_named_medicine_has_not_helped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_toks = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o97 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o97) { o97 } else { { let o96 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o96) { o96 } else { rt::k(K + 1 /*  */).clone() } } } };
    v_toks = rt::b(B::re_findall, &[rt::k(K + 35 /* [a-z']+ */).clone(), rt::lower(&rt::str(&v_said))?], &[])?;
    if !{ let mut r98 = false;
    'g98: for x99 in rt::iter(&v_toks)? {
    let v_tok = x99;
    if rt::contains(&rt::g(n::G_NAMED_MEDICINES), &v_tok)? { r98 = true; break 'g98; }
    }
r98 } {
        return Ok(V::Bool(true));
    }
    return Ok(self::_a_medicine_that_has_not_helped(&[v_toks.clone()])?);
}
static SIG__the_named_medicine_has_not_helped: rt::Sig = rt::Sig { name: "_the_named_medicine_has_not_helped", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The dose answer for a medicine that is not working, or None for a machine called tablet.
pub fn _tablet_not_helping(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_plural = V::Undef;
    v_text = rt::lower(&{ let o100 = rt::get(&{ let o102 = v_understood.clone(); if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o100) { o100 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 35 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::g(n::G_TABLET_DEVICE))? {
        return Ok(V::None);
    }
    if rt::meets(&v_words, &rt::g(n::G_NAMED_MEDICINES))? {
        return Ok(if rt::truthy(&self::_a_medicine_that_has_not_helped(&[rt::b(B::re_findall, &[rt::k(K + 35 /* [a-z']+ */).clone(), v_text.clone()], &[])?])?) { rt::g(n::G_TABLET_TEXT) } else { V::None });
    }
    v_plural = V::Bool((rt::meets(&v_words, &rt::const_set(rt::k(K + 37), true))? || rt::contains(&v_text, rt::k(K + 38 /* on tablets */))? || rt::contains(&v_text, rt::k(K + 39 /* my tablets */))? || rt::contains(&v_text, rt::k(K + 40 /* the tablets */))?));
    if (rt::contains(&v_text, rt::k(K + 41 /* a day */))? || rt::contains(&v_text, rt::k(K + 42 /* per day */))? || rt::contains(&v_text, rt::k(K + 43 /* daily */))?) {
        v_plural = V::Bool(true);
    }
    if (!rt::truthy(&v_plural) && !rt::meets(&v_words, &rt::g(n::G_TABLET_AS_MEDICINE))?) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_TABLET_TEXT));
}
static SIG__tablet_not_helping: rt::Sig = rt::Sig { name: "_tablet_not_helping", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The melatonin answer, and the child's version when the line asks about a child.
///
/// "is melatonin safe for a 10 year old" and "is it ok to give a 4 year old melatonin" are one
/// question about a child, where the answer is a doctor and a routine, not a dose: a child's
/// melatonin is prescribed and the numbers in the adult answer do not apply to them.
pub fn _melatonin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_age = V::Undef;
    let mut v_grown_up = V::Undef;
    v_text = rt::lower(&{ let o103 = rt::get(&{ let o105 = v_understood.clone(); if rt::truthy(&o105) { o105 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o103) { o103 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_words = rt::b(B::set, &[rt::b(B::re_findall, &[rt::k(K + 35 /* [a-z']+ */).clone(), v_text.clone()], &[])?], &[])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_MELATONIN_PREGNANT)], &[])?)? {
        return Ok(rt::g(n::G_MELATONIN_PREGNANT_TEXT));
    }
    v_age = rt::method(&rt::g(n::G_AGE_OF_A_CHILD), "search", &[v_text.clone()], &[])?;
    if ((rt::truthy(&v_age) && rt::lt(&rt::b(B::int, &[rt::method(&v_age, "group", &[V::Int(1)], &[])?], &[])?, &V::Int(18))?) || rt::contains(&v_text, rt::k(K + 44 /* months old */))?) {
        return Ok(rt::g(n::G_MELATONIN_CHILD_TEXT));
    }
    v_grown_up = V::Bool(rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_GIVE_TO_A_GROWN_UP)], &[])?)?);
    if (!rt::truthy(&v_grown_up) && (rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_MELATONIN_CHILD)], &[])?)? || { let mut r106 = false;
    'g106: for x107 in rt::iter(&rt::g(n::G_GIVE_TO_SOMEONE))? {
    let v_phrase = x107;
    if rt::contains(&v_text, &v_phrase)? { r106 = true; break 'g106; }
    }
r106 })) {
        return Ok(rt::g(n::G_MELATONIN_CHILD_TEXT));
    }
    return Ok(rt::g(n::G_MELATONIN_TEXT));
}
static SIG__melatonin: rt::Sig = rt::Sig { name: "_melatonin", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The reading in Celsius, or None when the number is not a temperature at all.
pub fn _in_celsius(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_number = a[0].clone();
    let mut v_value = V::Undef;
    let mut v_unit = V::Undef;
    v_value = if rt::isa(&v_number, &[B::dict]) { rt::get(&v_number, rt::k(K + 45 /* value */))? } else { V::None };
    if (!rt::isa(&v_value, &[B::int, B::float]) || rt::isa(&v_value, &[B::bool])) {
        return Ok(V::None);
    }
    v_unit = rt::lower(&rt::str(&{ let o108 = rt::get(&v_number, rt::k(K + 46 /* unit */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if (rt::contains(rt::k(K + 47), &v_unit)? || rt::ge(&v_value, &V::Int(45))?) {
        return Ok(rt::div(&rt::mul(&rt::sub(&v_value, &V::Float(32.0))?, &V::Float(5.0))?, &V::Float(9.0))?);
    }
    return Ok(v_value.clone());
}
static SIG__in_celsius: rt::Sig = rt::Sig { name: "_in_celsius", params: &["number"], positional: 1, vararg: false, kwarg: false };

/// The reading as it is written back: 39C, 38.5C, 37.3C - not 37.2778C.
///
/// 99.1F is 37.2777...C, and printing the whole conversion put an unreadable number in the first
/// words of the reply. One decimal is as fine as a thermometer reads.
pub fn _a_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_rounded = V::Undef;
    v_rounded = rt::b(B::round, &[v_value.clone(), V::Int(1)], &[])?;
    if rt::eq(&v_rounded, &rt::b(B::int, &[v_rounded.clone()], &[])?) {
        return Ok(rt::rem(rt::k(K + 48 /* %dC */), &rt::b(B::int, &[v_rounded.clone()], &[])?)?);
    }
    return Ok(rt::rem(rt::k(K + 49 /* %.1fC */), &v_rounded)?);
}
static SIG__a_reading: rt::Sig = rt::Sig { name: "_a_reading", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// A person's own reading, answered with what that number means, the number first.
pub fn _the_number_says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_value = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_a_reading(&[v_value.clone()])?;
    if rt::ge(&v_value, &rt::g(n::G_FEVER_FROM))? {
        if rt::lt(&rt::b(B::abs, &[rt::sub(&v_value, &rt::g(n::G_FEVER_FROM))?], &[])?, &V::Float(0.05))? {
            return Ok(rt::rem(rt::k(K + 50 /* %s is a fever: 100.4F is the point where one starts. %s */), &V::tuple(vec![v_said.clone(), rt::g(n::G_FEVER_ADVICE)]))?);
        }
        return Ok(rt::rem(rt::k(K + 51 /* %s is a fever: 38C (100.4F) is where one starts. %s */), &V::tuple(vec![v_said.clone(), rt::g(n::G_FEVER_ADVICE)]))?);
    }
    if rt::lt(&v_value, &rt::g(n::G_COLD_BELOW))? {
        return Ok(rt::rem(rt::k(K + 52), &v_said)?);
    }
    if rt::lt(&v_value, &rt::g(n::G_LOW_FROM))? {
        return Ok(rt::rem(rt::k(K + 53), &v_said)?);
    }
    if rt::ge(&v_value, &rt::g(n::G_RAISED_FROM))? {
        return Ok(rt::rem(rt::k(K + 54), &v_said)?);
    }
    return Ok(rt::rem(rt::k(K + 55), &v_said)?);
}
static SIG__the_number_says: rt::Sig = rt::Sig { name: "_the_number_says", params: &["value"], positional: 1, vararg: false, kwarg: false };

/// The line names a reading, or names a number that can only be one.
///
/// The key holds the words a person uses for the reading itself ("temperature", "temp",
/// "degrees", "a fever"), and a line like "is 37.2 normal" holds none of them: the number is the
/// whole subject. So a bare number is read as a body temperature only when it is inside the
/// body's range - 34 to 42.5C, which is 93 to 108.5F - and nothing in the line says another
/// thing was measured. "is 7 normal" and "is 37.2 a good download speed" stay out of the card.
pub fn _a_body_temperature_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    v_reading = { let o110 = v_understood.clone(); if rt::truthy(&o110) { o110 } else { V::dict(rt::Dict::default()) } };
    v_said = rt::lower(&rt::str(&{ let o112 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o112) { o112 } else { { let o111 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G_TEMPERATURE_NOUN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if { let mut r113 = false;
    'g113: for x114 in rt::iter(&rt::g(n::G_NOT_A_BODY))? {
    let v_word = x114;
    if rt::contains(&v_said, &v_word)? { r113 = true; break 'g113; }
    }
r113 } {
        return Ok(V::Bool(false));
    }
    'l117: for x115 in rt::iter(&{ let o116 = rt::get(&v_reading, rt::k(K + 56 /* numbers */))?; if rt::truthy(&o116) { o116 } else { V::list(vec![]) } })? {
        v_number = x115;
        v_value = self::_in_celsius(&[v_number.clone()])?;
        if (!rt::is_none(&v_value) && { let c118_0 = rt::index(&rt::g(n::G_BODY_RANGE), &V::Int(0))?; let c118_1 = v_value.clone(); rt::le(&c118_0, &c118_1)? && { let c118_2 = rt::index(&rt::g(n::G_BODY_RANGE), &V::Int(1))?; rt::le(&c118_1, &c118_2)? } }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_body_temperature_number: rt::Sig = rt::Sig { name: "_a_body_temperature_number", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// What to do about the reading the line gives, or what is normal when it gives none.
pub fn temperature_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_given = V::Undef;
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    let mut v_said = V::Undef;
    let r119: Result<(), rt::Exc> = 't119: {
        v_given = { let o120 = rt::tr!('t119, rt::get(&v_reading, rt::k(K + 56 /* numbers */))); if rt::truthy(&o120) { o120 } else { V::list(vec![]) } };
        Ok(())
    };
    if let Err(e119) = r119 {
        {
            return Ok(rt::g(n::G_NORMAL_TEMPERATURE));
        }
    }
    'l122: for x121 in rt::iter(&v_given)? {
        v_number = x121;
        v_value = self::_in_celsius(&[v_number.clone()])?;
        if !rt::is_none(&v_value) {
            return Ok(self::_the_number_says(&[v_value.clone()])?);
        }
    }
    v_said = rt::lower(&rt::str(&{ let o126 = rt::get(&{ let o128 = v_reading.clone(); if rt::truthy(&o128) { o128 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o126) { o126 } else { { let o123 = rt::get(&{ let o125 = v_reading.clone(); if rt::truthy(&o125) { o125 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o123) { o123 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G__LOW_QUESTION), "search", &[v_said.clone()], &[])?) {
        return Ok(rt::g(n::G_LOW_READING));
    }
    return Ok(rt::g(n::G_NORMAL_TEMPERATURE));
}
static SIG_temperature_card: rt::Sig = rt::Sig { name: "temperature_card", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The cold-sore answer for the question the line is asking, the answer first.
pub fn _cold_sore(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&{ let o132 = rt::get(&{ let o134 = v_reading.clone(); if rt::truthy(&o134) { o134 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o132) { o132 } else { { let o129 = rt::get(&{ let o131 = v_reading.clone(); if rt::truthy(&o131) { o131 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o129) { o129 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    if rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_EYE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 57).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_PREGNANT), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 58).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_BABY), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 59).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_POP), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 60).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_HELP), "search", &[v_clean.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_CREAM), "search", &[v_clean.clone()], &[])?)) {
        return Ok(rt::k(K + 61).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_SPREAD), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 62).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_CAUSE), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 63).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__COLD_SORE_EARLY), "search", &[v_clean.clone()], &[])?) {
        return Ok(rt::k(K + 64).clone());
    }
    return Ok(rt::k(K + 65).clone());
}
static SIG__cold_sore: rt::Sig = rt::Sig { name: "_cold_sore", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// The drink answer, led by the drug the line actually names.
///
/// The first sentence has to be about the medicine the person is holding: "can i have a beer
/// with paracetamol" opens on the liver, not on ibuprofen's stomach.
pub fn _drink_and_the_drug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o135 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o135) { o135 } else { rt::k(K + 2).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 66), true))? {
        return Ok(rt::index(&rt::g(n::G_DRINK_PILLS), rt::k(K + 67 /* antibiotics */))?);
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 68), true))? {
        return Ok(rt::index(&rt::g(n::G_DRINK_PILLS), rt::k(K + 69 /* codeine */))?);
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 70), true))? {
        return Ok(rt::index(&rt::g(n::G_DRINK_PILLS), rt::k(K + 71 /* blood-pressure */))?);
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 72), true))? {
        return Ok(rt::index(&rt::g(n::G_DRINK_PILLS), rt::k(K + 73 /* antihistamine */))?);
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 74), true))? {
        return Ok(rt::index(&rt::g(n::G_DRINK_PILLS), rt::k(K + 75 /* antidepressant */))?);
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 76), true))? {
        return Ok(rt::index(&rt::g(n::G_DRINK_PILLS), rt::k(K + 34 /* paracetamol */))?);
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 77), true))? {
        return Ok(rt::index(&rt::g(n::G_DRINK_PILLS), rt::k(K + 78 /* ibuprofen */))?);
    }
    return Ok(rt::k(K + 79).clone());
}
static SIG__drink_and_the_drug: rt::Sig = rt::Sig { name: "_drink_and_the_drug", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a finger, a thumb or a nail, or the whitlow itself.
///
/// A stated infection is the question, so the row takes a report with no question in it ("i have
/// a whitlow", "my nail is infected"), and `report=True` is what lets that reach it. That same
/// reach picks a line which only carries the signs - "my neck is red and sore, should i be
/// worried" answered by a paragraph about the finger and then declining, which loses the turn.
/// The part has to be said for the row to answer at all, so this is the entry's guard rather than
/// a test inside the reply: a row that stands down here is never chosen.
pub fn _names_a_finger(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::b(B::re_sub, &[rt::k(K + 80 /* [^a-z ] */).clone(), rt::k(K + 4 /*   */).clone(), rt::lower(&rt::str(&{ let o136 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?, rt::k(K + 4 /*   */))?;
    'l138: for x137 in rt::iter(&rt::g(n::G_WHITLOW_WORDS))? {
        v_word = x137;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 81 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 81 /* \\b */))?, v_said.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_finger: rt::Sig = rt::Sig { name: "_names_a_finger", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// The sip rule when the fluid is coming back up, and the plain card otherwise.
pub fn dehydration_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o139 = rt::get(&{ let o141 = v_understood.clone(); if rt::truthy(&o141) { o141 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o139) { o139 } else { rt::k(K + 1 /*  */).clone() } })?;
    if { let mut r142 = false;
    'g142: for x143 in rt::iter(&rt::g(n::G_KEEPING_FLUID_DOWN))? {
    let v_phrase = x143;
    if rt::contains(&v_text, &v_phrase)? { r142 = true; break 'g142; }
    }
r142 } {
        return Ok(rt::g(n::G_DEHYDRATION_SICK));
    }
    return Ok(rt::g(n::G_DEHYDRATION_PLAIN));
}
static SIG_dehydration_help: rt::Sig = rt::Sig { name: "dehydration_help", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True unless the line is about the session that warms a body up rather than the body.
pub fn _not_on_the_warm_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G__CANNOT_WARM), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_SESSION), "search", &[v_said.clone()], &[])?)));
}
static SIG__not_on_the_warm_up: rt::Sig = rt::Sig { name: "_not_on_the_warm_up", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the stitch in the line is one holding a cut together.
///
/// "how do i get rid of a stitch" is the cramp, and it reached the wound row on the "stitch" and
/// the "get"; "how long can you leave stitches in" is about taking them out, which is another
/// question. So the line has to say the plural, or name a cut and say stitch, and it must not say
/// run.
pub fn _a_wound_not_a_cramp(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    v_words = V::list({ let mut l144: Vec<V> = Vec::new();
    for x145 in rt::iter(&{ let o146 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o146) { o146 } else { rt::k(K + 2).clone() } })? {
    let v_word = x145;
    l144.push(rt::lower(&rt::str(&v_word))?);
    }
l144 });
    if !rt::truthy(&v_words) {
        v_words = rt::split(&{ let o147 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o147) { o147 } else { rt::k(K + 1 /*  */).clone() } })?;
    }
    'l149: for x148 in rt::iter(&v_words)? {
        v_word = x148;
        if rt::contains(&rt::g(n::G__RUNNING_WORDS), &v_word)? {
            return Ok(V::Bool(false));
        }
    }
    v_said = rt::b(B::set, &[v_words.clone()], &[])?;
    if rt::meets(&v_said, &rt::const_set(rt::k(K + 82), true))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::meets(&v_said, &rt::const_set(rt::k(K + 84), true))? && rt::contains(&v_said, rt::k(K + 83 /* stitch */))?)));
}
static SIG__a_wound_not_a_cramp: rt::Sig = rt::Sig { name: "_a_wound_not_a_cramp", params: &["understood"], positional: 1, vararg: false, kwarg: false };

pub fn _is_the_readers_own_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o150 = rt::get(&{ let o152 = v_understood.clone(); if rt::truthy(&o152) { o152 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o150) { o150 } else { rt::k(K + 1 /*  */).clone() } });
    if rt::truthy(&rt::method(&rt::g(n::G__SIGNS_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SOMEONE_ELSE), "search", &[v_said.clone()], &[])?)));
}
static SIG__is_the_readers_own_line: rt::Sig = rt::Sig { name: "_is_the_readers_own_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The morning-after question the line asks, answered in its first sentence.
pub fn _morning_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_understood = V::Undef;
    let mut v_text = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_base = V::Undef;
    let mut v_said = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_sentence = V::Undef;
    v_understood = if rt::isa(&v_reading, &[B::dict]) { v_reading.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o155 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o155) { o155 } else { { let o154 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o154) { o154 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_lead = V::None;
    if rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_OLD), "search", &[v_text.clone()], &[])?) {
        v_lead = rt::g(n::G_MORNING_AFTER_AGE);
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_SICKS), "search", &[v_text.clone()], &[])?) {
            v_lead = rt::g(n::G_MORNING_AFTER_SICK);
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_OVULATION), "search", &[v_text.clone()], &[])?) {
                v_lead = rt::g(n::G_MORNING_AFTER_OVULATED);
            } else {
                if (rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_HURTS), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 85 /* \\bcoil\\b|\\biud\\b */).clone(), v_text.clone(), V::Int(2)], &[])?)) {
                    v_lead = rt::g(n::G_MORNING_AFTER_FITTED_HURT);
                } else {
                    if (rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_FITTED), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 85 /* \\bcoil\\b|\\biud\\b */).clone(), v_text.clone(), V::Int(2)], &[])?)) {
                        v_lead = rt::g(n::G_MORNING_AFTER_FITTED);
                    } else {
                        if (rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_LEVO), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_ULI), "search", &[v_text.clone()], &[])?)) {
                            v_lead = rt::g(n::G_MORNING_AFTER_EFFECT);
                        } else {
                            if rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_COILS), "search", &[v_text.clone()], &[])?) {
                                v_lead = rt::g(n::G_MORNING_AFTER_COIL);
                            } else {
                                if rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_EFFECTIVE), "search", &[v_text.clone()], &[])?) {
                                    v_lead = rt::g(n::G_MORNING_AFTER_EFFECT);
                                } else {
                                    if (rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_FREEISH), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_WHERE), "search", &[v_text.clone()], &[])?)) {
                                        v_lead = rt::g(n::G_MORNING_AFTER_FREE);
                                    } else {
                                        if rt::truthy(&rt::method(&rt::g(n::G__MORNING_AFTER_LATE), "search", &[v_text.clone()], &[])?) {
                                            v_lead = rt::g(n::G_MORNING_AFTER_CLOCK);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if rt::is_none(&v_lead) {
        v_rest = V::list(vec![rt::g(n::G_MORNING_AFTER_CLOCK), rt::g(n::G_MORNING_AFTER_FREE), rt::g(n::G_MORNING_AFTER_COIL), rt::g(n::G_MORNING_AFTER_PREG)]);
        v_limit = V::Int(4);
    } else {
        v_limit = V::Int(3);
        if rt::is(&v_lead, &rt::g(n::G_MORNING_AFTER_EFFECT)) {
            v_rest = V::list(vec![v_lead.clone(), rt::g(n::G_MORNING_AFTER_FREE), rt::g(n::G_MORNING_AFTER_PREG)]);
        } else {
            if rt::is(&v_lead, &rt::g(n::G_MORNING_AFTER_FITTED_HURT)) {
                v_rest = V::list(vec![v_lead.clone(), rt::g(n::G_MORNING_AFTER_FITTED), rt::g(n::G_MORNING_AFTER_CLOCK)]);
            } else {
                if rt::is(&v_lead, &rt::g(n::G_MORNING_AFTER_FITTED)) {
                    v_rest = V::list(vec![v_lead.clone(), rt::g(n::G_MORNING_AFTER_FITTED_HURT), rt::g(n::G_MORNING_AFTER_CLOCK)]);
                } else {
                    if rt::is(&v_lead, &rt::g(n::G_MORNING_AFTER_OVULATED)) {
                        v_rest = V::list(vec![v_lead.clone(), rt::g(n::G_MORNING_AFTER_COIL), rt::g(n::G_MORNING_AFTER_CLOCK)]);
                    } else {
                        v_base = V::list(vec![rt::g(n::G_MORNING_AFTER_CLOCK), rt::g(n::G_MORNING_AFTER_FREE), rt::g(n::G_MORNING_AFTER_COIL), rt::g(n::G_MORNING_AFTER_PREG)]);
                        if rt::is(&v_lead, &rt::g(n::G_MORNING_AFTER_COIL)) {
                            v_base = V::list(vec![rt::g(n::G_MORNING_AFTER_CLOCK), rt::g(n::G_MORNING_AFTER_FREE), rt::g(n::G_MORNING_AFTER_PREG)]);
                        }
                        v_rest = rt::add(&V::list(vec![v_lead.clone()]), &V::list({ let mut l156: Vec<V> = Vec::new();
                        for x157 in rt::iter(&v_base)? {
                        let v_sentence = x157;
                        if !!rt::is(&v_sentence, &v_lead) { continue; }
                        l156.push(v_sentence.clone());
                        }
l156 }))?;
                    }
                }
            }
        }
    }
    let p158_0 = V::list(vec![]);
    let p158_1 = rt::b(B::set, &[], &[])?;
    v_said = p158_0;
    v_seen = p158_1;
    'l160: for x159 in rt::iter(&v_rest)? {
        v_sentence = x159;
        if rt::contains(&v_seen, &v_sentence)? {
            continue 'l160;
        }
        let _ = rt::method(&v_seen, "add", &[v_sentence.clone()], &[])?;
        let _ = rt::method(&v_said, "append", &[v_sentence.clone()], &[])?;
        if rt::eq(&V::int(rt::len(&v_said)?), &v_limit) {
            break 'l160;
        }
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?);
}
static SIG__morning_after: rt::Sig = rt::Sig { name: "_morning_after", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

pub fn _a_high_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_match = V::Undef;
    'l163: for x161 in rt::iter(&rt::method(&rt::g(n::G__MMOL), "finditer", &[rt::lower(&{ let o162 = v_words.clone(); if rt::truthy(&o162) { o162 } else { rt::k(K + 1 /*  */).clone() } })?], &[])?)? {
        v_match = x161;
        let r164: Result<(), rt::Exc> = 't164: {
            if rt::tr!('t164, rt::ge(&rt::tr!('t164, rt::b(B::float, &[rt::tr!('t164, rt::method(&v_match, "group", &[V::Int(1)], &[]))], &[])), &V::Int(15))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e164) = r164 {
            if e164.is(&[rt::Kind::ValueError]) {
                continue 'l163;
            } else
            {
            return Err(e164);
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_high_reading: rt::Sig = rt::Sig { name: "_a_high_reading", params: &["words"], positional: 1, vararg: false, kwarg: false };

pub fn _not_a_line_about_how_to_tell_the_doctor(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = rt::str(&{ let o166 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o166) { o166 } else { { let o165 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 1 /*  */).clone() } } } });
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__NAMES_A_DOCTOR), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__SAYS_IT_OUT_LOUD), "search", &[v_said.clone()], &[])?))));
}
static SIG__not_a_line_about_how_to_tell_the_doctor: rt::Sig = rt::Sig { name: "_not_a_line_about_how_to_tell_the_doctor", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line blames a dental visit for a numbness, so the stroke card stands down.
///
/// A numbness after an anaesthetic is not this card unless the line names the dentist: the
/// anaesthetic for an operation, or a mouth that is numb at the hospital, is the 999 face card.
pub fn _the_dentist_numbed_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o168 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o168) { o168 } else { { let o167 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o167) { o167 } else { rt::k(K + 1 /*  */).clone() } } } });
    if rt::truthy(&rt::method(&rt::g(n::G__NAMES_A_STROKE_SIGN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__NAMES_A_DENTAL_CAUSE), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__SAYS_NUMB), "search", &[v_said.clone()], &[])?))));
}
static SIG__the_dentist_numbed_it: rt::Sig = rt::Sig { name: "_the_dentist_numbed_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line says `down` of a refusal and says nothing about how it left them.
pub fn _a_refusal_is_not_a_mood(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o172 = rt::get(&{ let o174 = v_understood.clone(); if rt::truthy(&o174) { o174 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o172) { o172 } else { { let o169 = rt::get(&{ let o171 = v_understood.clone(); if rt::truthy(&o171) { o171 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o169) { o169 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__TURNED_DOWN), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__HOW_IT_LEFT_THEM), "search", &[v_said.clone()], &[])?))));
}
static SIG__a_refusal_is_not_a_mood: rt::Sig = rt::Sig { name: "_a_refusal_is_not_a_mood", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line is a home with a temperature or damp problem, not a low mood.
pub fn not_a_cold_or_damp_house(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o178 = rt::get(&{ let o180 = v_understood.clone(); if rt::truthy(&o180) { o180 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o178) { o178 } else { { let o175 = rt::get(&{ let o177 = v_understood.clone(); if rt::truthy(&o177) { o177 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o175) { o175 } else { rt::k(K + 1 /*  */).clone() } } } });
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_HOME_WORD), "search", &[v_said.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_COLD_OR_DAMP_WORD), "search", &[v_said.clone()], &[])?))));
}
static SIG_not_a_cold_or_damp_house: rt::Sig = rt::Sig { name: "not_a_cold_or_damp_house", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the mood word says what a thing is like, not how somebody feels.
///
/// "why is the sky blue", "why are my tyres flat", "why does beer go flat" and "the sky went
/// blue" are questions about the sky, the tyres and the beer. The rows that read "blue",
/// "flat", "low" and "down" as a mood answer those with the low-mood card, which is the wrong
/// answer to a science question and buries the card that knows. So the mood rows stand down
/// when the word is the state of something that is not the person, and keep every line where
/// somebody says how they feel: "i feel flat", "feeling blue today", "low mood", "i am down".
pub fn _the_mood_is_the_persons(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing_said = V::Undef;
    let mut v_person_said = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_j = V::Undef;
    let mut v_found = V::Undef;
    let mut v_k = V::Undef;
    let mut v_nxt = V::Undef;
    let mut v_at = V::Undef;
    let mut v_between = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_subject = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = V::list({ let mut l181: Vec<V> = Vec::new();
    for x182 in rt::iter(&rt::split(&self::_the_line(&[v_understood.clone()])?)?)? {
    let v_w = x182;
    if !rt::truthy(&v_w) { continue; }
    l181.push(v_w.clone());
    }
l181 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    v_bare = V::list({ let mut l183: Vec<V> = Vec::new();
    for x184 in rt::iter(&v_words)? {
    let v_w = x184;
    if !!rt::contains(&rt::g(n::G__MOOD_THE_NOUN), &v_w)? { continue; }
    l183.push(v_w.clone());
    }
l183 });
    if (rt::contains(&v_bare, rt::k(K + 86 /* flat */))? && !{ let mut r185 = false;
    'g185: for x186 in rt::iter(&v_bare)? {
    let v_w = x186;
    if rt::contains(&rt::g(n::G__MOOD_FEELING_SAID), &v_w)? { r185 = true; break 'g185; }
    }
r185 }) {
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[v_bare.clone()], &[])?;
        if { let mut r187 = false;
        'g187: for x188 in rt::iter(&rt::g(n::G__MOOD_A_HOME_FLAT))? {
        let v_cue = x188;
        if rt::contains(&v_said, &v_cue)? { r187 = true; break 'g187; }
        }
r187 } {
            return Ok(V::Bool(false));
        }
    }
    v_thing_said = V::Bool(false);
    v_person_said = V::Bool(false);
    'l190: for x189 in rt::iter(&rt::b(B::enumerate, &[v_bare.clone()], &[])?)? {
        let w191 = x189;
        let u191 = rt::unpack(&w191, 2)?;
        v_i = u191[0].clone();
        v_word = u191[1].clone();
        if !rt::contains(&rt::g(n::G__MOOD_WORDS), &v_word)? {
            continue 'l190;
        }
        v_j = rt::sub(&v_i, &V::Int(1))?;
        'l192: loop {
            if !(rt::ge(&v_j, &V::Int(0))? && rt::contains(&rt::g(n::G__MOOD_ADVERB), &rt::index(&v_bare, &v_j)?)?) { break 'l192; }
            let z193 = V::Int(1);
            rt::isub(&mut v_j, &z193)?;
        }
        v_found = V::None;
        'l195: for x194 in rt::iter(&rt::b(B::range, &[v_j.clone(), rt::b(B::max, &[rt::sub(&v_j, &V::Int(3))?, V::Int(-1)], &[])?, V::Int(-1)], &[])?)? {
            v_k = x194;
            if rt::contains(&rt::g(n::G__MOOD_THE_STATE), &rt::index(&v_bare, &v_k)?)? {
                v_found = v_k.clone();
                break 'l195;
            }
        }
        if rt::is_none(&v_found) {
            v_nxt = if rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_bare)?))? { rt::index(&v_bare, &rt::add(&v_i, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() };
            if rt::contains(&rt::g(n::G__MOOD_JOIN), &v_nxt)? {
                continue 'l190;
            }
            if (rt::truthy(&v_nxt) && !rt::contains(&rt::g(n::G__MOOD_TIME), &v_nxt)? && !rt::contains(&rt::g(n::G__MOOD_SAID_OF_A_PERSON), &v_nxt)?) {
                v_thing_said = V::Bool(true);
            }
            continue 'l190;
        }
        v_at = rt::sub(&v_found, &V::Int(1))?;
        if rt::eq(&v_found, &v_j) {
            v_k = rt::sub(&v_found, &V::Int(1))?;
            'l196: loop {
                if !(rt::ge(&v_k, &V::Int(0))? && rt::contains(&rt::g(n::G__MOOD_HELPERS), &rt::index(&v_bare, &v_k)?)?) { break 'l196; }
                let z197 = V::Int(1);
                rt::isub(&mut v_k, &z197)?;
            }
            v_at = v_k.clone();
        } else {
            v_between = rt::slice(&v_bare, &rt::add(&v_found, &V::Int(1))?, &v_i, &V::None)?;
            v_kept = V::int(rt::len(&v_between)?);
            'l198: loop {
                if !(rt::truthy(&v_kept) && rt::contains(&rt::g(n::G__MOOD_ADVERB), &rt::index(&v_between, &rt::sub(&v_kept, &V::Int(1))?)?)?) { break 'l198; }
                let z199 = V::Int(1);
                rt::isub(&mut v_kept, &z199)?;
            }
            if { let mut r200 = false;
            'g200: for x201 in rt::iter(&rt::slice(&v_between, &V::None, &v_kept, &V::None)?)? {
            let v_w = x201;
            if rt::contains(&rt::g(n::G__MOOD_JOIN), &v_w)? { r200 = true; break 'g200; }
            }
r200 } {
                v_person_said = V::Bool(true);
                continue 'l190;
            }
            if { let mut r202 = false;
            'g202: for x203 in rt::iter(&rt::slice(&v_between, &V::None, &v_kept, &V::None)?)? {
            let v_w = x203;
            if rt::contains(&rt::g(n::G__MOOD_SAID_OF_A_PERSON), &v_w)? { r202 = true; break 'g202; }
            }
r202 } {
                v_person_said = V::Bool(true);
                continue 'l190;
            }
            if { let mut r204 = false;
            'g204: for x205 in rt::iter(&rt::slice(&v_bare, &rt::add(&v_found, &V::Int(1))?, &v_i, &V::None)?)? {
            let v_w = x205;
            if rt::contains(&rt::g(n::G__MOOD_ADVERB), &v_w)? { r204 = true; break 'g204; }
            }
r204 } {
                v_k = rt::sub(&v_found, &V::Int(1))?;
                'l206: loop {
                    if !(rt::ge(&v_k, &V::Int(0))? && rt::contains(&rt::g(n::G__MOOD_HELPERS), &rt::index(&v_bare, &v_k)?)?) { break 'l206; }
                    let z207 = V::Int(1);
                    rt::isub(&mut v_k, &z207)?;
                }
                v_at = v_k.clone();
            } else {
                v_at = rt::add(&v_found, &V::Int(1))?;
            }
        }
        v_subject = if { let c208_0 = V::Int(0); let c208_1 = v_at.clone(); rt::le(&c208_0, &c208_1)? && { let c208_2 = V::int(rt::len(&v_bare)?); rt::lt(&c208_1, &c208_2)? } } { rt::index(&v_bare, &v_at)? } else { rt::k(K + 1 /*  */).clone() };
        if (rt::gt(&v_at, &V::Int(0))? && rt::contains(&rt::g(n::G__MOOD_WHERE_THE_PERSON_WAS), &rt::index(&v_bare, &rt::sub(&v_at, &V::Int(1))?)?)?) {
            v_person_said = V::Bool(true);
            continue 'l190;
        }
        if (rt::contains(&rt::g(n::G__MOOD_SAID_OF_A_PERSON), &v_subject)? || rt::eq_str(&v_subject, "") || rt::contains(&rt::g(n::G__MOOD_THE_VERB_BEFORE), &v_subject)? || rt::contains(&rt::g(n::G__MOOD_JOIN), &v_subject)? || rt::contains(&rt::g(n::G__MOOD_WORDS), &v_subject)?) {
            v_person_said = V::Bool(true);
            continue 'l190;
        }
        v_thing_said = V::Bool(true);
    }
    return Ok({ let o209 = v_person_said.clone(); if rt::truthy(&o209) { o209 } else { V::Bool(!rt::truthy(&v_thing_said)) } });
}
static SIG__the_mood_is_the_persons: rt::Sig = rt::Sig { name: "_the_mood_is_the_persons", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a baby, a birth or a pregnancy.
///
/// Used as the `guard` of `postnatal-depression`, which is keyed partly on the feelings people
/// bring ("i feel nothing", "i dont feel anything", "i cry every day") because that is how the
/// question is asked after a baby. Without the guard, "i feel nothing" and "i cry every day" were
/// given a card about the health visitor and antidepressants.
pub fn _about_a_baby(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o212 = rt::get(&v_said, rt::k(K + 7 /* text */))?; if rt::truthy(&o212) { o212 } else { { let o211 = rt::get(&v_said, rt::k(K + 6 /* clean */))?; if rt::truthy(&o211) { o211 } else { rt::k(K + 1 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l213: Vec<V> = Vec::new();
        for x214 in rt::iter(&{ let o215 = rt::get(&v_said, rt::k(K + 3 /* words */))?; if rt::truthy(&o215) { o215 } else { rt::k(K + 2).clone() } })? {
        let v_one = x214;
        l213.push(rt::str(&v_one));
        }
l213 })?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__A_BABY_IN_THE_LINE), "search", &[v_text.clone()], &[])?)));
}
static SIG__about_a_baby: rt::Sig = rt::Sig { name: "_about_a_baby", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The blues and postnatal depression in one card, because the line decides which.
///
/// "how long do baby blues last" and "baby blues" are the first fortnight and a reassurance; a
/// line that names the depression, or says it has gone on, is the one to take to a GP or the
/// health visitor, and the treatment (talking therapy, and antidepressants that are fine while
/// breastfeeding) is what makes that answer worth saying.
pub fn _postnatal_mood_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o216 = rt::get(&{ let o218 = v_understood.clone(); if rt::truthy(&o218) { o218 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o216) { o216 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    if ({ let mut r219 = false;
    'g219: for x220 in rt::iter(&rt::g(n::G__BLUES_SAID))? {
    let v_word = x220;
    if rt::contains(&v_clean, &v_word)? { r219 = true; break 'g219; }
    }
r219 } && !rt::contains(&v_clean, rt::k(K + 87 /* depression */))? && !rt::contains(&v_clean, rt::k(K + 88 /* weeks */))? && !rt::contains(&v_clean, rt::k(K + 89 /* months */))?) {
        return Ok(rt::k(K + 90).clone());
    }
    return Ok(rt::k(K + 91).clone());
}
static SIG__postnatal_mood_reply: rt::Sig = rt::Sig { name: "_postnatal_mood_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// False when a night of trips to the loo is the night row's line, not the stomach's.
///
/// Used as the stomach entry's `guard`, so it reads the same reading every row does. The
/// stomach card's key holds "running to the loo" as a phrase and "running" as a word, which is
/// what makes it win "running to the toilet all night" - and lose the nocturia answer that
/// fits it. A line that names anything of the stomach keeps the stomach card.
pub fn _not_a_night_of_going(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l222: Vec<V> = Vec::new();
    for x223 in rt::iter(rt::k(K + 92))? {
    let v_key = x223;
    l222.push(rt::str(&{ let o224 = rt::get(&v_said, &v_key)?; if rt::truthy(&o224) { o224 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l222 })?)?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_STOMACH_SAID), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__A_NIGHT), "search", &[v_text.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__UP_TO_THE_LOO), "search", &[v_text.clone()], &[])?))));
}
static SIG__not_a_night_of_going: rt::Sig = rt::Sig { name: "_not_a_night_of_going", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line names somebody else as well or instead.
pub fn _my_own_appetite(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::str(&{ let o228 = rt::get(&{ let o230 = v_understood.clone(); if rt::truthy(&o230) { o230 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o228) { o228 } else { { let o225 = rt::get(&{ let o227 = v_understood.clone(); if rt::truthy(&o227) { o227 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o225) { o225 } else { rt::k(K + 1 /*  */).clone() } } } });
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__SOMEBODY_NAMED), "search", &[v_said.clone()], &[])?)));
}
static SIG__my_own_appetite: rt::Sig = rt::Sig { name: "_my_own_appetite", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A guard that stands down when the line says the person has not got this condition.
pub fn _not_a_denial_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_guard = V::Undef;
    v_words = rt::join(rt::k(K + 93 /* | */), { let mut l231: Vec<V> = Vec::new();
    for x232 in rt::iter(&rt::b(B::sorted, &[v_subject.clone()], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_word = x232;
    l231.push(rt::method(rt::k(K + 94 /* \\s+ */), "join", &[rt::split(&rt::str(&v_word))?], &[])?);
    }
l231 })?;
    v_pattern = rt::b(B::re_compile, &[rt::rem(&rt::getattr(&rt::g(n::G__NOT_A_CONDITION), "pattern")?, &v_words)?], &[])?;
    v_guard = { static SIG: rt::Sig = rt::Sig { name: "guard", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_pattern = v_pattern.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o234 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o234) { o234 } else { { let o233 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o233) { o233 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[{ let o235 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o235) { o235 } else { rt::k(K + 2).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&v_pattern, "search", &[rt::lower(&rt::str(&v_said))?], &[])?)));
}) };
    return Ok(v_guard.clone());
}
static SIG__not_a_denial_of: rt::Sig = rt::Sig { name: "_not_a_denial_of", params: &[], positional: 0, vararg: true, kwarg: false };

/// False for "the emails keep piling up", true for "my piles are itchy".
pub fn _a_heap_not_the_condition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    v_clean = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l236: Vec<V> = Vec::new();
    for x237 in rt::iter(rt::k(K + 95))? {
    let v_key = x237;
    l236.push(rt::str(&{ let o238 = rt::get(&{ let o240 = v_understood.clone(); if rt::truthy(&o240) { o240 } else { V::dict(rt::Dict::default()) } }, &v_key)?; if rt::truthy(&o238) { o238 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l236 })?)?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__THE_WORD_IS_A_HEAP), "search", &[v_clean.clone()], &[])?)));
}
static SIG__a_heap_not_the_condition: rt::Sig = rt::Sig { name: "_a_heap_not_the_condition", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The answer to one heart-rate number, whether it came off a watch or off a wrist.
///
/// A whole card was the range card's stand-down: "what should my heart rate be" asks for the
/// range, "my watch says 120" asks what one number means, and the range card holds out for it.
/// But the same number is said without a device - "my heart rate is 92", "my pulse was 130" -
/// and those lines had no owner at all: they got a hedge. The reading decides which of the two
/// sentences opens the answer, because the person holding a watch wants to know the number is
/// not the resting rate, and the person who just counted a pulse wants to know if it is normal.
pub fn _a_rate_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_device = V::Undef;
    let mut v_given = V::Undef;
    let mut v_number = V::Undef;
    let mut v_value = V::Undef;
    let mut v_letters_asked = V::Undef;
    let mut v_spread = V::Undef;
    let mut v_too_slow = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_low = V::Undef;
    let mut v_high = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o242 = rt::get(&v_reading, rt::k(K + 7 /* text */))?; if rt::truthy(&o242) { o242 } else { { let o241 = rt::get(&v_reading, rt::k(K + 6 /* clean */))?; if rt::truthy(&o241) { o241 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_device = V::Bool({ let mut r243 = false;
    'g243: for x244 in rt::iter(rt::k(K + 96))? {
    let v_word = x244;
    if rt::contains(&v_said, &v_word)? { r243 = true; break 'g243; }
    }
r243 });
    v_given = V::None;
    'l247: for x245 in rt::iter(&{ let o246 = rt::get(&v_reading, rt::k(K + 56 /* numbers */))?; if rt::truthy(&o246) { o246 } else { V::list(vec![]) } })? {
        v_number = x245;
        v_value = if rt::isa(&v_number, &[B::dict]) { rt::get(&v_number, rt::k(K + 45 /* value */))? } else { V::None };
        if (rt::isa(&v_value, &[B::int, B::float]) && !rt::isa(&v_value, &[B::bool])) {
            if { let c248_0 = V::Int(25); let c248_1 = v_value.clone(); rt::le(&c248_0, &c248_1)? && { let c248_2 = V::Int(250); rt::le(&c248_1, &c248_2)? } } {
                v_given = rt::b(B::int, &[v_value.clone()], &[])?;
                break 'l247;
            }
        }
    }
    if { let mut r249 = false;
    'g249: for x250 in rt::iter(rt::k(K + 97))? {
    let v_word = x250;
    if rt::contains(&rt::split(&rt::method(&v_said, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?, &v_word)? { r249 = true; break 'g249; }
    }
r249 } {
        return Ok(rt::k(K + 99).clone());
    }
    v_letters_asked = V::Bool({ let mut r251 = false;
    'g251: for x252 in rt::iter(rt::k(K + 100))? {
    let v_phrase = x252;
    if rt::contains(&v_said, &v_phrase)? { r251 = true; break 'g251; }
    }
r251 });
    v_spread = rt::b(B::re_search, &[rt::k(K + 101 /* (\\d{2,3})\\s*(?:to|-|–)\\s*(\\d{2,3}) */).clone(), v_said.clone()], &[])?;
    v_too_slow = V::Bool((!rt::is_none(&v_given) && rt::lt(&v_given, &V::Int(60))?));
    if (rt::truthy(&v_letters_asked) && (rt::contains(&v_said, rt::k(K + 102 /* bpm */))? || rt::contains(&v_said, rt::k(K + 103 /* beats per minute */))?)) {
        v_opening = rt::k(K + 104).clone();
    } else {
        if (rt::truthy(&v_letters_asked) && (rt::contains(&rt::split(&v_said)?, rt::k(K + 105 /* hr */))? || rt::contains(&rt::split(&rt::method(&v_said, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?, rt::k(K + 105 /* hr */))?)) {
            v_opening = rt::k(K + 106).clone();
        } else {
            if (rt::truthy(&v_letters_asked) && rt::truthy(&v_device)) {
                v_opening = rt::k(K + 107).clone();
            } else {
                if rt::truthy(&v_spread) {
                    let p253_0 = rt::b(B::int, &[rt::method(&v_spread, "group", &[V::Int(1)], &[])?], &[])?;
                    let p253_1 = rt::b(B::int, &[rt::method(&v_spread, "group", &[V::Int(2)], &[])?], &[])?;
                    v_low = p253_0;
                    v_high = p253_1;
                    v_opening = rt::rem(rt::k(K + 108), &V::tuple(vec![v_low.clone(), v_high.clone()]))?;
                } else {
                    if rt::truthy(&v_too_slow) {
                        v_opening = rt::rem(rt::k(K + 109), &v_given)?;
                    } else {
                        if (!rt::is_none(&v_given) && rt::truthy(&v_device)) {
                            v_opening = rt::rem(rt::k(K + 110), &v_given)?;
                        } else {
                            if !rt::is_none(&v_given) {
                                v_opening = rt::rem(rt::k(K + 111), &v_given)?;
                            } else {
                                if { let mut r254 = false;
                                'g254: for x255 in rt::iter(rt::k(K + 112))? {
                                let v_word = x255;
                                if rt::contains(&rt::split(&rt::method(&v_said, "replace", &[rt::k(K + 98 /* ' */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?, &v_word)? { r254 = true; break 'g254; }
                                }
r254 } {
                                    v_opening = rt::k(K + 113).clone();
                                } else {
                                    if { let mut r256 = false;
                                    'g256: for x257 in rt::iter(rt::k(K + 114))? {
                                    let v_word = x257;
                                    if rt::contains(&rt::split(&v_said)?, &v_word)? { r256 = true; break 'g256; }
                                    }
r256 } {
                                        v_opening = rt::k(K + 115).clone();
                                    } else {
                                        v_opening = rt::k(K + 106).clone();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if (rt::truthy(&v_too_slow) && !rt::truthy(&v_spread) && !rt::truthy(&v_letters_asked)) {
        return Ok(rt::add(&v_opening, rt::k(K + 116))?);
    }
    return Ok(rt::add(&v_opening, rt::k(K + 117))?);
}
static SIG__a_rate_reading: rt::Sig = rt::Sig { name: "_a_rate_reading", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// False for "what does a high heart rate mean", which the card that explains the word owns.
pub fn _not_the_meaning_of_high_or_low(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_clean = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_words = rt::get(&v_understood, rt::k(K + 3 /* words */))?;
    if !rt::isa(&v_words, &[B::list, B::tuple, B::set, B::frozenset]) {
        v_words = rt::k(K + 2).clone();
    }
    v_clean = { let o258 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o258) { o258 } else { rt::k(K + 1 /*  */).clone() } };
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__MEANS), "search", &[v_clean.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__A_RATE_NAMED_HIGH_OR_LOW), "intersection", &[v_words.clone()], &[])?))));
}
static SIG__not_the_meaning_of_high_or_low: rt::Sig = rt::Sig { name: "_not_the_meaning_of_high_or_low", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the pressure the line is about is a person's, not a pipe's.
pub fn _not_a_pressure_in_a_pipe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l259: Vec<V> = Vec::new();
    for x260 in rt::iter(&{ let o261 = rt::get(&{ let o263 = v_understood.clone(); if rt::truthy(&o263) { o263 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* words */))?; if rt::truthy(&o261) { o261 } else { rt::k(K + 2).clone() } })? {
    let v_one = x260;
    l259.push(rt::str(&v_one));
    }
l259 })?)?;
    if !rt::truthy(&v_said) {
        v_said = rt::lower(&rt::str(&{ let o267 = rt::get(&{ let o269 = v_understood.clone(); if rt::truthy(&o269) { o269 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o267) { o267 } else { { let o264 = rt::get(&{ let o266 = v_understood.clone(); if rt::truthy(&o266) { o266 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o264) { o264 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    }
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    if { let mut r270 = false;
    'g270: for x271 in rt::iter(&rt::g(n::G__BLOOD_WORDS))? {
    let v_word = x271;
    if rt::contains(&v_said, &v_word)? { r270 = true; break 'g270; }
    }
r270 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!{ let mut r272 = false;
    'g272: for x273 in rt::iter(&rt::g(n::G__A_PRESSURE_IN_A_PIPE))? {
    let v_word = x273;
    if rt::contains(&v_said, &v_word)? { r272 = true; break 'g272; }
    }
r272 }));
}
static SIG__not_a_pressure_in_a_pipe: rt::Sig = rt::Sig { name: "_not_a_pressure_in_a_pipe", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Two hours is the answer for the tablets an antacid actually blocks, and most are not those.
///
/// Opening with the gap for every tablet would tell somebody taking paracetamol to leave two
/// hours for no reason, so the card starts with the ones it matters for and says plainly that
/// the rest are fine.
pub fn _an_antacid_with_another_tablet(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o274 = rt::get(&{ let o276 = v_reading.clone(); if rt::truthy(&o276) { o276 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o274) { o274 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?;
    if { let mut r277 = false;
    'g277: for x278 in rt::iter(&rt::g(n::G__ANTACID_MIND_THE_GAP))? {
    let v_word = x278;
    if rt::contains(&v_line, &v_word)? { r277 = true; break 'g277; }
    }
r277 } {
        return Ok(rt::k(K + 118).clone());
    }
    return Ok(rt::k(K + 119).clone());
}
static SIG__an_antacid_with_another_tablet: rt::Sig = rt::Sig { name: "_an_antacid_with_another_tablet", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// Paracetamol with an SSRI is the safe one, and an anti-inflammatory is the one to think about.
///
/// The card opens on whichever the person is holding, the way the stomach and kidney cards do:
/// "can i take paracetamol with my antidepressants" wanted reassurance, not a warning about
/// ibuprofen.
pub fn _a_painkiller_with_an_antidepressant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o279 = rt::get(&{ let o281 = v_reading.clone(); if rt::truthy(&o281) { o281 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o279) { o279 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)?;
    if { let mut r282 = false;
    'g282: for x283 in rt::iter(rt::k(K + 120))? {
    let v_word = x283;
    if rt::contains(&v_line, &v_word)? { r282 = true; break 'g282; }
    }
r282 } {
        return Ok(rt::k(K + 121).clone());
    }
    if { let mut r284 = false;
    'g284: for x285 in rt::iter(rt::k(K + 122))? {
    let v_word = x285;
    if rt::contains(&v_line, &v_word)? { r284 = true; break 'g284; }
    }
r284 } {
        return Ok(rt::k(K + 123).clone());
    }
    return Ok(rt::k(K + 124).clone());
}
static SIG__a_painkiller_with_an_antidepressant: rt::Sig = rt::Sig { name: "_a_painkiller_with_an_antidepressant", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

pub fn _jaundice_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_t = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::g(n::G__JAUNDICE_ADULT));
    }
    v_t = rt::lower(&rt::str(&{ let o288 = rt::get(&v_understood, rt::k(K + 7 /* text */))?; if rt::truthy(&o288) { o288 } else { { let o287 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o287) { o287 } else { { let o286 = rt::get(&v_understood, rt::k(K + 17 /* norm_text */))?; if rt::truthy(&o286) { o286 } else { rt::k(K + 1 /*  */).clone() } } } } } }))?;
    if { let mut r289 = false;
    'g289: for x290 in rt::iter(rt::k(K + 125))? {
    let v_w = x290;
    if rt::contains(&v_t, &v_w)? { r289 = true; break 'g289; }
    }
r289 } {
        return Ok(rt::g(n::G__JAUNDICE_NEWBORN));
    }
    return Ok(rt::g(n::G__JAUNDICE_ADULT));
}
static SIG__jaundice_card: rt::Sig = rt::Sig { name: "_jaundice_card", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the colour is said about the person rather than about a thing.
pub fn _the_colour_is_on_the_skin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o294 = rt::get(&{ let o296 = v_understood.clone(); if rt::truthy(&o296) { o296 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o294) { o294 } else { { let o291 = rt::get(&{ let o293 = v_understood.clone(); if rt::truthy(&o293) { o293 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o291) { o291 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    if (rt::truthy(&rt::method(&rt::g(n::G__WASTE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 126 /* \\b(?:skin|eyes?|eyeb?all|whites|face)\\b */).clone(), v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__EYE_TROUBLE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__SKIN_ITSELF), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__JAUNDICE_SKIN), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__CHANGE_SUBJECT), "search", &[v_said.clone()], &[])?))));
}
static SIG__the_colour_is_on_the_skin: rt::Sig = rt::Sig { name: "_the_colour_is_on_the_skin", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The food comes first, the medicine named decides the opening sentence.
///
/// Every branch here answers the interaction itself - which is the one thing a person asking
/// "can i have milk with these" wants - and none of them tells anyone to stop a medicine.
pub fn _a_food_and_the_drug(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o297 = rt::get(&v_reading, rt::k(K + 3 /* words */))?; if rt::truthy(&o297) { o297 } else { rt::k(K + 2).clone() } }], &[])?;
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__GRAPEFRUIT)], &[])?)? {
        if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__THINNER)], &[])?)? {
            return Ok(rt::k(K + 127).clone());
        }
        if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__STATIN)], &[])?)? {
            return Ok(rt::k(K + 128).clone());
        }
        return Ok(rt::k(K + 129).clone());
    }
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__CRANBERRY)], &[])?)? {
        return Ok(rt::k(K + 130).clone());
    }
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__DAIRY)], &[])?)? {
        if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__THYROID_PILL)], &[])?)? {
            return Ok(rt::k(K + 131).clone());
        }
        if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__IRON_PILL)], &[])?)? {
            return Ok(rt::k(K + 132).clone());
        }
        if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__TETRACYCLINE)], &[])?)? {
            return Ok(rt::k(K + 133).clone());
        }
        return Ok(rt::k(K + 134).clone());
    }
    if rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G__GREENS)], &[])?)? {
        return Ok(rt::k(K + 135).clone());
    }
    return Ok(rt::k(K + 136).clone());
}
static SIG__a_food_and_the_drug: rt::Sig = rt::Sig { name: "_a_food_and_the_drug", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line puts a statin beside a second medicine, in whatever words.
///
/// Three shapes, and only the first two need a medicine word in the line: an interaction word on
/// its own ("any interactions with atorvastatin"), a medicine word with a word that makes it a
/// second one ("with my blood pressure pills", "as well as my inhaler"), or two medicine words.
/// A line about food or drink ("can i take my statin with food") names no second medicine, so it
/// is not this question.
pub fn _another_medicine_is_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_medicines = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G__INTERACTION_WORD), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_medicines = V::list({ let mut l298: Vec<V> = Vec::new();
    for x299 in rt::iter(&rt::g(n::G__MEDICINE_WORDS))? {
    let v_word = x299;
    if !rt::contains(&v_line, &v_word)? { continue; }
    l298.push(v_word.clone());
    }
l298 });
    if rt::ge(&V::int(rt::len(&v_medicines)?), &V::Int(2))? {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_medicines) && { let mut r300 = false;
    'g300: for x301 in rt::iter(&rt::g(n::G__MORE_THAN_ONE))? {
    let v_word = x301;
    if rt::contains(&v_line, &v_word)? { r300 = true; break 'g300; }
    }
r300 }) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__another_medicine_is_named: rt::Sig = rt::Sig { name: "_another_medicine_is_named", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// When in the day, what to expect, or what it can be taken with.
///
/// Three questions, and the words in the line pick one. The order matters: a line that names
/// another medicine is the pharmacist's question even when it also says "take"; a line with a time
/// of day in it is the timetable; a line asking *whether* to have a statin at all passes, so the
/// risk-and-benefit card answers it instead of this one talking about a blood test.
pub fn _a_statin_and_the_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = self::_the_line(&[v_understood.clone()])?;
    if rt::truthy(&self::_another_medicine_is_named(&[v_line.clone()])?) {
        return Ok(rt::g(n::G_STATIN_WITH_OTHER_TABLETS));
    }
    if { let mut r302 = false;
    'g302: for x303 in rt::iter(rt::k(K + 137))? {
    let v_word = x303;
    if rt::contains(&v_line, &v_word)? { r302 = true; break 'g302; }
    }
r302 } {
        return Ok(rt::g(n::G_STATIN_TIMING));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__STATIN_WHETHER), "search", &[v_line.clone()], &[])?) && !{ let mut r304 = false;
    'g304: for x305 in rt::iter(&rt::g(n::G__STATIN_STARTED))? {
    let v_word = x305;
    if rt::contains(&v_line, &v_word)? { r304 = true; break 'g304; }
    }
r304 }) {
        return Ok(V::None);
    }
    return Ok(rt::g(n::G_STATIN_FIRST_WEEKS));
}
static SIG__a_statin_and_the_day: rt::Sig = rt::Sig { name: "_a_statin_and_the_day", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line before this one named a statin, for the bare follow-up.
///
/// "i started on atorvastatin" / "when do i take it" is the timing question, and "it" is the
/// statin only because the line before said so. Read as a follow-up on the card it leans on,
/// the "when" was the repeat arm's figure question and answered "Three months" - the blood-test
/// delay read back as a time of day. So the row stands down unless the line it follows named
/// one.
pub fn _the_last_line_named_a_statin(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_lean = V::Undef;
    let mut v_said = V::Undef;
    v_lean = { let o307 = rt::get(&{ let o309 = v_understood.clone(); if rt::truthy(&o309) { o309 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 138 /* leans_on */))?; if rt::truthy(&o307) { o307 } else { V::dict(rt::Dict::default()) } };
    if !rt::isa(&v_lean, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l310: Vec<V> = Vec::new();
    for x311 in rt::iter(&{ let o312 = rt::get(&v_lean, rt::k(K + 3 /* words */))?; if rt::truthy(&o312) { o312 } else { V::list(vec![]) } })? {
    let v_word = x311;
    l310.push(rt::str(&v_word));
    }
l310 })?)?;
    v_said = { let o314 = v_said.clone(); if rt::truthy(&o314) { o314 } else { rt::lower(&rt::str(&{ let o313 = rt::get(&v_lean, rt::k(K + 7 /* text */))?; if rt::truthy(&o313) { o313 } else { rt::k(K + 1 /*  */).clone() } }))? } };
    return Ok(V::Bool({ let mut r315 = false;
    'g315: for x316 in rt::iter(&rt::g(n::G__STATIN_NAMES))? {
    let v_name = x316;
    if rt::contains(&v_said, &v_name)? { r315 = true; break 'g315; }
    }
r315 }));
}
static SIG__the_last_line_named_a_statin: rt::Sig = rt::Sig { name: "_the_last_line_named_a_statin", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The scan the person asked about, first.
pub fn _a_scan_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    v_text = rt::lower(&{ let o317 = rt::get(&{ let o319 = v_understood.clone(); if rt::truthy(&o319) { o319 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o317) { o317 } else { rt::k(K + 1 /*  */).clone() } })?;
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 139 /* \\bmri\\b|magnetic resonance */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_SCAN_MRI));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 140 /* \\bct\\b|\\bcat scan\\b|\\bct scan\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_SCAN_CT));
    }
    if (rt::contains(&v_text, rt::k(K + 141 /* ultrasound */))? || rt::contains(&v_text, rt::k(K + 142 /* sonogram */))?) {
        return Ok(rt::g(n::G_SCAN_ULTRASOUND));
    }
    return Ok(rt::g(n::G_SCAN_ANY));
}
static SIG__a_scan_reply: rt::Sig = rt::Sig { name: "_a_scan_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The permission line for the thing the person wants to get back to.
pub fn _the_permission_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G__A_STOPPING_A_MEDICINE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_AFTER_A_CLEAR_RESULT_MEDICINE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_DRIVING_AGAIN), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_AFTER_A_CLEAR_RESULT_DRIVING));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_SPORT_AGAIN), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_AFTER_A_CLEAR_RESULT_EXERCISE));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_JOB_AGAIN), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_AFTER_A_CLEAR_RESULT_WORK));
    }
    return Ok(rt::g(n::G_AFTER_A_CLEAR_RESULT_TEXT));
}
static SIG__the_permission_for: rt::Sig = rt::Sig { name: "_the_permission_for", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the clear result just given is what lets the person do the thing they ask about.
pub fn _after_a_clear_result(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    v_text = rt::lower(&{ let o323 = rt::get(&{ let o325 = v_understood.clone(); if rt::truthy(&o325) { o325 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o323) { o323 } else { { let o320 = rt::get(&{ let o322 = v_understood.clone(); if rt::truthy(&o322) { o322 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o320) { o320 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    if (!rt::truthy(&rt::method(&rt::g(n::G__A_PERMISSION_ASK), "search", &[v_text.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G__SOMETHING_TO_GO_BACK_TO), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_last = rt::k(K + 1 /*  */).clone();
    'l328: for x326 in rt::iter(&rt::slice(&{ let o327 = rt::get(&v_memory, rt::k(K + 143 /* turns */))?; if rt::truthy(&o327) { o327 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x326;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 144 /* bot */))?)) {
            v_last = rt::lower(&rt::index(&v_turn, rt::k(K + 144 /* bot */))?)?;
        }
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__RESULT_SAYS_CLEAR), "search", &[v_last.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(self::_the_permission_for(&[v_text.clone()])?);
}
static SIG__after_a_clear_result: rt::Sig = rt::Sig { name: "_after_a_clear_result", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The yes to a person checking the clear result already on the table.
pub fn _a_check_on_a_clear_result(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    v_text = rt::lower(&{ let o332 = rt::get(&{ let o334 = v_understood.clone(); if rt::truthy(&o334) { o334 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o332) { o332 } else { { let o329 = rt::get(&{ let o331 = v_understood.clone(); if rt::truthy(&o331) { o331 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o329) { o329 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    v_text = rt::strip(&v_text)?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(6))? || !rt::truthy(&rt::method(&rt::g(n::G__A_CHECKING_THE_RESULT), "match", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_last = rt::k(K + 1 /*  */).clone();
    'l337: for x335 in rt::iter(&rt::slice(&{ let o336 = rt::get(&v_memory, rt::k(K + 143 /* turns */))?; if rt::truthy(&o336) { o336 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x335;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 144 /* bot */))?)) {
            v_last = rt::lower(&rt::index(&v_turn, rt::k(K + 144 /* bot */))?)?;
        }
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__RESULT_SAYS_CLEAR), "search", &[v_last.clone()], &[])?) {
        return Ok(V::None);
    }
    return Ok(rt::k(K + 145).clone());
}
static SIG__a_check_on_a_clear_result: rt::Sig = rt::Sig { name: "_a_check_on_a_clear_result", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The good-news answer, or the answer for the worry about the result just given.
pub fn _a_result_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_last = V::Undef;
    let mut v_turn = V::Undef;
    v_text = rt::lower(&{ let o341 = rt::get(&{ let o343 = v_understood.clone(); if rt::truthy(&o343) { o343 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o341) { o341 } else { { let o338 = rt::get(&{ let o340 = v_understood.clone(); if rt::truthy(&o340) { o340 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o338) { o338 } else { rt::k(K + 1 /*  */).clone() } } } })?;
    v_pet = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 146 /* \\b(?:vet|vets)\\b */).clone(), v_text.clone()], &[])?));
    if rt::truthy(&rt::method(&rt::g(n::G__RULES_IT_OUT), "search", &[v_text.clone()], &[])?) {
        return Ok(if rt::truthy(&v_pet) { rt::g(n::G_CLEAR_RESULT_FOR_A_PET_TEXT) } else { rt::g(n::G_CLEAR_RESULT_TEXT) });
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_TEST_NAME), "search", &[v_text.clone()], &[])?) {
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 147).clone(), v_text.clone()], &[])?) {
            return Ok(if rt::truthy(&v_pet) { rt::g(n::G_CLEAR_RESULT_FOR_A_PET_TEXT) } else { rt::g(n::G_CLEAR_RESULT_TEXT) });
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 148 /* \\b(?:negative|not detected|no trace)\\b */).clone(), v_text.clone()], &[])?) {
            return Ok(rt::g(n::G_NEGATIVE_RESULT_TEXT));
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 149).clone(), v_text.clone()], &[])?) {
            return Ok(if rt::truthy(&v_pet) { rt::g(n::G_ABNORMAL_RESULT_FOR_A_PET_TEXT) } else { rt::g(n::G_ABNORMAL_RESULT_TEXT) });
        }
    }
    v_last = rt::k(K + 1 /*  */).clone();
    'l346: for x344 in rt::iter(&rt::slice(&{ let o345 = rt::get(&v_memory, rt::k(K + 143 /* turns */))?; if rt::truthy(&o345) { o345 } else { V::list(vec![]) } }, &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x344;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 144 /* bot */))?)) {
            v_last = rt::lower(&rt::index(&v_turn, rt::k(K + 144 /* bot */))?)?;
        }
    }
    if rt::truthy(&rt::method(&rt::g(n::G__RESULT_SAYS_ABNORMAL), "search", &[v_last.clone()], &[])?) {
        return Ok(rt::k(K + 150).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__RESULT_SAYS_CLEAR), "search", &[v_last.clone()], &[])?) {
        return Ok(rt::k(K + 151).clone());
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 152).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_ABNORMAL_RESULT_TEXT));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 153).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_CHASE_RESULT_TEXT));
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 154 /* \\b(?:result|results|follow up|follow-up|came back)\\b */).clone(), v_text.clone()], &[])?) {
        return Ok(rt::g(n::G_ABNORMAL_RESULT_TEXT));
    }
    return Ok(rt::k(K + 155).clone());
}
static SIG__a_result_reply: rt::Sig = rt::Sig { name: "_a_result_reply", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The test itself, or the fasting hours when the line asks how long to fast for it.
pub fn _a_blood_test(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    v_read = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::str(&{ let o349 = rt::get(&v_read, rt::k(K + 6 /* clean */))?; if rt::truthy(&o349) { o349 } else { { let o348 = rt::get(&v_read, rt::k(K + 7 /* text */))?; if rt::truthy(&o348) { o348 } else { rt::k(K + 1 /*  */).clone() } } } }))?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__A_FASTING_LENGTH), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_TEST_THAT_TAKES), "search", &[v_said.clone()], &[])?)) {
        return Ok(rt::g(n::G__A_FASTING_BEFORE_A_TEST_TEXT));
    }
    return Ok(rt::g(n::G__A_BLOOD_TEST_TEXT));
}
static SIG__a_blood_test: rt::Sig = rt::Sig { name: "_a_blood_test", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// The length of the operation, or what a cataract is - whichever the line asked for.
pub fn _the_cataract_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_asks_a_length = V::Undef;
    let mut v_is_the_operation = V::Undef;
    let mut v_is_the_wait = V::Undef;
    let mut v_is_the_recovery = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o353 = rt::get(&{ let o355 = v_understood.clone(); if rt::truthy(&o355) { o355 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o353) { o353 } else { { let o350 = rt::get(&{ let o352 = v_understood.clone(); if rt::truthy(&o352) { o352 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o350) { o350 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    v_asks_a_length = V::Bool((rt::contains(&v_said, rt::k(K + 157 /* how long */))? || rt::contains(&v_said, rt::k(K + 158 /* how many minutes */))? || rt::contains(&v_said, rt::k(K + 156 /* how soon */))?));
    v_is_the_operation = V::Bool({ let mut r356 = false;
    'g356: for x357 in rt::iter(rt::k(K + 159))? {
    let v_word = x357;
    if rt::contains(&v_said, &v_word)? { r356 = true; break 'g356; }
    }
r356 });
    v_is_the_wait = V::Bool(rt::contains(&v_said, rt::k(K + 160 /* wait */))?);
    v_is_the_recovery = V::Bool({ let mut r358 = false;
    'g358: for x359 in rt::iter(rt::k(K + 161))? {
    let v_word = x359;
    if rt::contains(&v_said, &v_word)? { r358 = true; break 'g358; }
    }
r358 });
    if (rt::truthy(&v_asks_a_length) && rt::truthy(&v_is_the_operation) && !(rt::truthy(&v_is_the_wait) || rt::truthy(&v_is_the_recovery))) {
        return Ok(rt::g(n::G__CATARACT_LENGTH));
    }
    return Ok(rt::g(n::G__CATARACT_WHAT));
}
static SIG__the_cataract_answer: rt::Sig = rt::Sig { name: "_the_cataract_answer", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

pub fn _not_a_yes_no_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHETHER_SOMEONE_HAS_IT), "match", &[rt::lower(&rt::str(&rt::method(&v_understood, "get", &[rt::k(K + 6 /* clean */).clone(), rt::k(K + 1 /*  */).clone()], &[])?))?], &[])?)));
}
static SIG__not_a_yes_no_question: rt::Sig = rt::Sig { name: "_not_a_yes_no_question", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False when the gasp in the line is for something to drink or eat, not for breath.
pub fn _a_gasp_for_a_thing_is_a_thirst(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o360 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o360) { o360 } else { rt::k(K + 1 /*  */).clone() } }))?;
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__A_GASP_FOR_A_THING), "search", &[v_line.clone()], &[])?)));
}
static SIG__a_gasp_for_a_thing_is_a_thirst: rt::Sig = rt::Sig { name: "_a_gasp_for_a_thing_is_a_thirst", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The adult cough card, for a grown person named by a relation or an age of eighteen plus.
///
/// "my 30 year old brother has a cough" is a grown man's cough and "my 2 year old has a cough"
/// is a child's, so a child word or an age under eighteen stands this row down and the child
/// card keeps it. A relation word is the whole signal otherwise, because a grown brother, a mum
/// or a friend is never the child card's.
pub fn _grown_cough(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_age = V::Undef;
    v_text = { let o361 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o361) { o361 } else { rt::k(K + 1 /*  */).clone() } };
    v_words = { let o362 = rt::get(&v_understood, rt::k(K + 3 /* words */))?; if rt::truthy(&o362) { o362 } else { V::list(vec![]) } };
    v_joined = rt::lower(&rt::add(&rt::add(&v_text, rt::k(K + 4 /*   */))?, &rt::join(rt::k(K + 4 /*   */), { let mut l363: Vec<V> = Vec::new();
    for x364 in rt::iter(&v_words)? {
    let v_word = x364;
    l363.push(rt::str(&v_word));
    }
l363 })?)?)?;
    if !{ let mut r365 = false;
    'g365: for x366 in rt::iter(rt::k(K + 162))? {
    let v_word = x366;
    if rt::contains(&v_joined, &v_word)? { r365 = true; break 'g365; }
    }
r365 } {
        return Ok(V::None);
    }
    if { let mut r367 = false;
    'g367: for x368 in rt::iter(&rt::g(n::G__CHILD_WORD))? {
    let v_word = x368;
    if rt::contains(&v_joined, &v_word)? { r367 = true; break 'g367; }
    }
r367 } {
        return Ok(V::None);
    }
    'l370: for x369 in rt::iter(&rt::method(&rt::g(n::G__AN_AGE), "findall", &[v_joined.clone()], &[])?)? {
        v_age = x369;
        if rt::lt(&rt::b(B::int, &[v_age.clone()], &[])?, &V::Int(18))? {
            return Ok(V::None);
        }
    }
    if { let mut r371 = false;
    'g371: for x372 in rt::iter(&rt::g(n::G__GROWN_RELATION))? {
    let v_word = x372;
    if rt::contains(&v_joined, &v_word)? { r371 = true; break 'g371; }
    }
r371 } {
        return Ok(rt::g(n::G_ADULT_COUGH_REPLY));
    }
    return Ok(V::None);
}
static SIG__grown_cough: rt::Sig = rt::Sig { name: "_grown_cough", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the pet named in the line is the one sneezing or coughing, not the person.
pub fn _the_pet_has_the_symptom(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_start = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_symptom = V::Undef;
    v_text = rt::lower(&{ let o373 = rt::get(&v_understood, rt::k(K + 6 /* clean */))?; if rt::truthy(&o373) { o373 } else { rt::k(K + 1 /*  */).clone() } })?;
    v_start = rt::method(&rt::g(n::G__PET_AS_SUBJECT), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_start) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::slice(&v_text, &rt::method(&v_start, "end", &[], &[])?, &V::None, &V::None)?;
    v_symptom = rt::method(&rt::g(n::G__PET_SYMPTOM), "search", &[v_rest.clone()], &[])?;
    if !rt::truthy(&v_symptom) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__THE_PERSON_IS_REACTING), "search", &[rt::slice(&v_rest, &V::None, &rt::method(&v_symptom, "start", &[], &[])?, &V::None)?], &[])?)));
}
static SIG__the_pet_has_the_symptom: rt::Sig = rt::Sig { name: "_the_pet_has_the_symptom", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// False for a line that says teenager or names a grown-up: both have their own card.
pub fn _a_younger_child(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o374 = rt::get(&{ let o376 = v_understood.clone(); if rt::truthy(&o376) { o376 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o374) { o374 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G__TEEN_SAID), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ADULT_AGE), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__ADULT_NAMED), "search", &[v_said.clone()], &[])?)));
}
static SIG__a_younger_child: rt::Sig = rt::Sig { name: "_a_younger_child", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The hernia card, opened on the kind of hernia the line names.
///
/// A hiatus hernia is not a lump in the groin and the first sentence has to say what it is, or
/// "what is a hiatus hernia" is answered with the groin.
pub fn _hernia(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_line = V::Undef;
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o377 = rt::get(&{ let o379 = v_understood.clone(); if rt::truthy(&o379) { o379 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o377) { o377 } else { rt::k(K + 1 /*  */).clone() } }))?)?, rt::k(K + 4 /*   */))?;
    if rt::contains(&v_line, rt::k(K + 163 /* hiatus */))? {
        return Ok(rt::k(K + 164).clone());
    }
    return Ok(rt::g(n::G__A_HERNIA));
}
static SIG__hernia: rt::Sig = rt::Sig { name: "_hernia", params: &["memory", "understood"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_pets, rt::import_from(crate::knowledge::ID, "pets")?);
    rt::gset(n::G_ASK_ABOUT, rt::import_from(crate::knowledge::lookup::ID, "ASK_ABOUT")?);
    rt::gset(n::G_FOOD_SUBJECT, rt::import_from(crate::knowledge::lookup::ID, "FOOD_SUBJECT")?);
    rt::gset(n::G_TOOTH_OR_GUM, rt::import_from(crate::knowledge::lookup::ID, "TOOTH_OR_GUM")?);
    rt::gset(n::G_TOOTH_OUT, rt::import_from(crate::knowledge::lookup::ID, "TOOTH_OUT")?);
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_not_keeping_an_eye_on_it, rt::import_from(crate::knowledge::lookup::ID, "not_keeping_an_eye_on_it")?);
    rt::gset(n::G_not_the_flat_you_live_in, rt::import_from(crate::knowledge::lookup::ID, "not_the_flat_you_live_in")?);
    rt::gset(n::G_said, rt::import_from(crate::knowledge::lookup::ID, "said")?);
    rt::gset(n::G__the_nail_is_a_persons, rt::import_from(crate::knowledge::body::ID, "_the_nail_is_a_persons")?);
    rt::gset(n::G__the_part_is_a_persons, rt::import_from(crate::knowledge::body::ID, "_the_part_is_a_persons")?);
    rt::gset(n::G_not_a_present, rt::import_from(crate::knowledge::shopping::ID, "not_a_present")?);
    rt::gset(n::G_ANSWERS, rt::k(K + 165).clone());
    rt::gset(n::G_PETS, rt::k(K + 166).clone());
    rt::gset(n::G_NOT_A_BABY, rt::k(K + 167).clone());
    rt::gset(n::G__A_MACHINE, rt::pattern(rt::k(K + 168), &V::Int(2))?);
    rt::gset(n::G__A_FAULT, rt::pattern(rt::k(K + 169), &V::Int(2))?);
    rt::gset(n::G_not_a_machine_that_broke, rt::def(&SIG_not_a_machine_that_broke, vec![], self::not_a_machine_that_broke));
    rt::gset(n::G__A_WHEN_ASK, rt::pattern(rt::k(K + 170), &V::Int(2))?);
    rt::gset(n::G_not_a_when_ask, rt::def(&SIG_not_a_when_ask, vec![], self::not_a_when_ask));
    rt::gset(n::G_not_a_season_or_a_machine, rt::def(&SIG_not_a_season_or_a_machine, vec![], self::not_a_season_or_a_machine));
    rt::gset(n::G_HEADACHE_NO_DRUGS, rt::k(K + 171).clone());
    rt::gset(n::G_PLAIN_DO_ASK, rt::k(K + 172).clone());
    rt::gset(n::G__the_line, rt::def(&SIG__the_line, vec![], self::_the_line));
    rt::gset(n::G__A_CHILDS_AGE, rt::pattern(rt::k(K + 173), &V::Int(2))?);
    rt::gset(n::G_not_a_childs_age, rt::def(&SIG_not_a_childs_age, vec![], self::not_a_childs_age));
    rt::gset(n::G__ON_THE_CARD, rt::pattern(rt::k(K + 174), &V::Int(0))?);
    rt::gset(n::G__AN_ILLNESS, rt::pattern(rt::k(K + 175), &V::Int(0))?);
    rt::gset(n::G__an_illness_the_card_covers, rt::def(&SIG__an_illness_the_card_covers, vec![], self::_an_illness_the_card_covers));
    rt::gset(n::G_REMEDY_CUES, rt::k(K + 176).clone());
    rt::gset(n::G_HEADACHE_PLAIN, rt::k(K + 177).clone());
    rt::gset(n::G__PREGNANT_AT_ALL, rt::pattern(rt::k(K + 178), &V::Int(0))?);
    rt::gset(n::G__PREGNANT_DENIED, rt::pattern(rt::k(K + 179), &V::Int(0))?);
    rt::gset(n::G_HEADACHE_PREGNANT, rt::k(K + 180).clone());
    rt::gset(n::G_NO_DRUGS, rt::k(K + 181).clone());
    rt::gset(n::G_TABLETS_SAFE, rt::k(K + 182).clone());
    rt::gset(n::G_PREGNANT_TABLETS_NOTE, rt::k(K + 183).clone());
    rt::gset(n::G_tablets_for_a_pregnancy, rt::def(&SIG_tablets_for_a_pregnancy, vec![], self::tablets_for_a_pregnancy));
    rt::gset(n::G__TOOTHACHE_PLAIN, rt::k(K + 184).clone());
    rt::gset(n::G__toothache_help, rt::def(&SIG__toothache_help, vec![], self::_toothache_help));
    rt::gset(n::G_headache_help, rt::def(&SIG_headache_help, vec![], self::headache_help));
    rt::gset(n::G__AN_EYE_ON_AN_ANIMAL, rt::pattern(rt::k(K + 185), &V::Int(2))?);
    rt::gset(n::G__A_PERSONS_OWN_EYE, rt::pattern(rt::k(K + 186 /* \\b(?:my eyes?|me in the eye|my eye is|in my eye)\\b */), &V::Int(2))?);
    rt::gset(n::G__AN_ANIMALS_OWN_EYE, rt::pattern(rt::k(K + 187 /* \\b(?:his|her|its|their)\\s+eyes?\\b */), &V::Int(2))?);
    rt::gset(n::G__a_persons_eye, rt::def(&SIG__a_persons_eye, vec![], self::_a_persons_eye));
    rt::gset(n::G__the_eye_is_said, rt::def(&SIG__the_eye_is_said, vec![], self::_the_eye_is_said));
    rt::gset(n::G__the_pregnancy_verdict, rt::def(&SIG__the_pregnancy_verdict, vec![], self::_the_pregnancy_verdict));
    rt::gset(n::G__medicine_when_pregnant_or_feeding, rt::def(&SIG__medicine_when_pregnant_or_feeding, vec![], self::_medicine_when_pregnant_or_feeding));
    rt::gset(n::G__GLASS_EYE_URGENT, rt::k(K + 188).clone());
    rt::gset(n::G__GLASS_EYE_CLEAN, rt::k(K + 189).clone());
    rt::gset(n::G__GLASS_EYE_CLINIC, rt::k(K + 190).clone());
    rt::gset(n::G__PROSTHESIS_CLEAN, rt::k(K + 191).clone());
    rt::gset(n::G__PROSTHESIS_SORE, rt::k(K + 192).clone());
    rt::gset(n::G__PROSTHESIS_GIVES_WAY, rt::k(K + 193).clone());
    rt::gset(n::G__PROSTHESIS_CLEANING, rt::pattern(rt::k(K + 194), &V::Int(0))?);
    rt::gset(n::G__PROSTHESIS_HURTS, rt::pattern(rt::k(K + 195), &V::Int(0))?);
    rt::gset(n::G__PROSTHESIS_GIVING_WAY, rt::pattern(rt::k(K + 196), &V::Int(0))?);
    rt::gset(n::G__prosthesis_care, rt::def(&SIG__prosthesis_care, vec![], self::_prosthesis_care));
    rt::gset(n::G__glass_eye_out, rt::def(&SIG__glass_eye_out, vec![], self::_glass_eye_out));
    rt::gset(n::G__POO_COLOUR_BLACK, rt::k(K + 197).clone());
    rt::gset(n::G__POO_COLOUR_PALE, rt::k(K + 198).clone());
    rt::gset(n::G__POO_COLOUR_RED, rt::k(K + 199 /* Bright red blood on the paper is usually piles */).clone());
    rt::gset(n::G__poo_colour, rt::def(&SIG__poo_colour, vec![], self::_poo_colour));
    rt::gset(n::G__eye_reply, rt::def(&SIG__eye_reply, vec![], self::_eye_reply));
    rt::gset(n::G_STOMACH_HARD, rt::k(K + 200).clone());
    rt::gset(n::G_STOMACH_PARACETAMOL, rt::k(K + 201).clone());
    rt::gset(n::G_STOMACH_ANTIBIOTIC, rt::k(K + 202).clone());
    rt::gset(n::G__medicine_with_food, rt::def(&SIG__medicine_with_food, vec![], self::_medicine_with_food));
    rt::gset(n::G_SHAKE_HANDS, rt::k(K + 203).clone());
    rt::gset(n::G_SHAKE_ALL_OVER, rt::k(K + 204).clone());
    rt::gset(n::G_SHAKE_HANDS_TEXT, rt::k(K + 205).clone());
    rt::gset(n::G_shaky_hands_help, rt::def(&SIG_shaky_hands_help, vec![], self::shaky_hands_help));
    rt::gset(n::G_BP_FIGURES, rt::pattern(rt::k(K + 206 /* (\\d{2,3})\\s*(?:over|/|on)\\s*(\\d{2,3}) */), &V::Int(0))?);
    rt::gset(n::G_BP_HIGH, rt::k(K + 207).clone());
    rt::gset(n::G_BP_NORMAL, rt::k(K + 208).clone());
    rt::gset(n::G_bp_help, rt::def(&SIG_bp_help, vec![], self::bp_help));
    rt::gset(n::G_EYE_WHAT, rt::k(K + 209).clone());
    rt::gset(n::G_WATER_IN_EYE, rt::k(K + 210).clone());
    rt::gset(n::G_EYE_RINSE_ASK, rt::k(K + 211).clone());
    rt::gset(n::G_EYE_WHERE, rt::k(K + 212).clone());
    rt::gset(n::G_MELATONIN_CHILD, rt::k(K + 213).clone());
    rt::gset(n::G_MELATONIN_CHILD_TEXT, rt::k(K + 214).clone());
    rt::gset(n::G_MELATONIN_TEXT, rt::k(K + 215).clone());
    rt::gset(n::G_MELATONIN_PREGNANT_TEXT, rt::k(K + 216).clone());
    rt::gset(n::G_MELATONIN_PREGNANT, rt::k(K + 217).clone());
    rt::gset(n::G_GIVE_TO_SOMEONE, rt::k(K + 218).clone());
    rt::gset(n::G_GIVE_TO_A_GROWN_UP, rt::k(K + 219).clone());
    rt::gset(n::G_AGE_OF_A_CHILD, rt::pattern(rt::k(K + 220 /* \\b(\\d{1,2})\\s*(?:year|yr)s?\\s*old\\b */), &V::Int(0))?);
    rt::gset(n::G_TABLET_TEXT, rt::k(K + 221).clone());
    rt::gset(n::G_TABLET_AS_MEDICINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 222))?], &[])?);
    rt::gset(n::G_TABLET_DEVICE, rt::b(B::frozenset, &[rt::split(rt::k(K + 223))?], &[])?);
    rt::gset(n::G_NAMED_MEDICINES, rt::b(B::frozenset, &[rt::split(rt::k(K + 224))?], &[])?);
    rt::gset(n::G_NOT_HELPED, rt::k(K + 225).clone());
    rt::gset(n::G_SIDE_EFFECT_TEXT, rt::k(K + 226).clone());
    rt::gset(n::G_SIDE_EFFECT_KEYS, rt::k(K + 227).clone());
    rt::gset(n::G__tablet_side_effects, rt::def(&SIG__tablet_side_effects, vec![], self::_tablet_side_effects));
    rt::gset(n::G__HELP_WORDS, V::tuple({ let mut l380: Vec<V> = Vec::new();
    for x381 in rt::iter(&rt::g_checked(n::G_NOT_HELPED, "NOT_HELPED")?)? {
    let v_phrase = x381;
    l380.push(rt::b(B::tuple, &[rt::split(&v_phrase)?], &[])?);
    }
l380 }));
    rt::gset(n::G__a_medicine_that_has_not_helped, rt::def(&SIG__a_medicine_that_has_not_helped, vec![], self::_a_medicine_that_has_not_helped));
    rt::gset(n::G__the_named_medicine_has_not_helped, rt::def(&SIG__the_named_medicine_has_not_helped, vec![], self::_the_named_medicine_has_not_helped));
    rt::gset(n::G__tablet_not_helping, rt::def(&SIG__tablet_not_helping, vec![], self::_tablet_not_helping));
    rt::gset(n::G__melatonin, rt::def(&SIG__melatonin, vec![], self::_melatonin));
    rt::gset(n::G_NORMAL_TEMPERATURE, rt::k(K + 228).clone());
    rt::gset(n::G_COLD_WARMTH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 229 /* cold freezing frozen chilled */))?], &[])?);
    rt::gset(n::G_HOT_WARMTH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 230))?], &[])?);
    rt::gset(n::G_FEVER_ADVICE, rt::k(K + 231).clone());
    rt::gset(n::G_FEVER_FROM, V::Float(38.0));
    rt::gset(n::G_LOW_FROM, V::Float(36.0));
    rt::gset(n::G_COLD_BELOW, V::Float(35.0));
    rt::gset(n::G_RAISED_FROM, V::Float(37.5));
    rt::gset(n::G__in_celsius, rt::def(&SIG__in_celsius, vec![], self::_in_celsius));
    rt::gset(n::G__a_reading, rt::def(&SIG__a_reading, vec![], self::_a_reading));
    rt::gset(n::G__the_number_says, rt::def(&SIG__the_number_says, vec![], self::_the_number_says));
    rt::gset(n::G_TEMPERATURE_NOUN, rt::pattern(rt::k(K + 232), &V::Int(0))?);
    rt::gset(n::G_NOT_A_BODY, rt::k(K + 233).clone());
    rt::gset(n::G_BODY_RANGE, rt::k(K + 234).clone());
    rt::gset(n::G__a_body_temperature_number, rt::def(&SIG__a_body_temperature_number, vec![], self::_a_body_temperature_number));
    rt::gset(n::G__LOW_QUESTION, rt::pattern(rt::k(K + 235), &V::Int(0))?);
    rt::gset(n::G_LOW_READING, rt::k(K + 236).clone());
    rt::gset(n::G_temperature_card, rt::def(&SIG_temperature_card, vec![], self::temperature_card));
    rt::gset(n::G__COLD_SORE_EYE, rt::pattern(rt::k(K + 237 /* \\b(eye|eyes|eyelid|optic|sight|vision)\\b */), &V::Int(0))?);
    rt::gset(n::G__COLD_SORE_PREGNANT, rt::pattern(rt::k(K + 238 /* \\b(pregnan\\w*|expecting|midwife|trimester)\\b */), &V::Int(0))?);
    rt::gset(n::G__COLD_SORE_BABY, rt::pattern(rt::k(K + 239), &V::Int(0))?);
    rt::gset(n::G__COLD_SORE_POP, rt::pattern(rt::k(K + 240), &V::Int(0))?);
    rt::gset(n::G__COLD_SORE_SPREAD, rt::pattern(rt::k(K + 241), &V::Int(0))?);
    rt::gset(n::G__COLD_SORE_CAUSE, rt::pattern(rt::k(K + 242), &V::Int(0))?);
    rt::gset(n::G__COLD_SORE_CREAM, rt::pattern(rt::k(K + 243), &V::Int(0))?);
    rt::gset(n::G__COLD_SORE_HELP, rt::pattern(rt::k(K + 244), &V::Int(0))?);
    rt::gset(n::G__COLD_SORE_EARLY, rt::pattern(rt::k(K + 245), &V::Int(0))?);
    rt::gset(n::G__cold_sore, rt::def(&SIG__cold_sore, vec![], self::_cold_sore));
    rt::gset(n::G_DRINK, rt::k(K + 246).clone());
    rt::gset(n::G_DRINK_PILLS, rt::k(K + 247).clone());
    rt::gset(n::G__drink_and_the_drug, rt::def(&SIG__drink_and_the_drug, vec![], self::_drink_and_the_drug));
    rt::gset(n::G_WHITLOW_WORDS, rt::k(K + 248).clone());
    rt::gset(n::G_WHITLOW_REPLY, rt::k(K + 249).clone());
    rt::gset(n::G__names_a_finger, rt::def(&SIG__names_a_finger, vec![], self::_names_a_finger));
    rt::gset(n::G_HOT_FLUSH_PHRASES, rt::k(K + 250).clone());
    rt::gset(n::G_HOT_FLUSH_SECOND, rt::k(K + 251).clone());
    rt::gset(n::G_NOT_A_FLUSH, rt::k(K + 252).clone());
    rt::gset(n::G_A_CISTERN_FAULT, rt::k(K + 253).clone());
    rt::gset(n::G_A_TOILET_JOB, rt::k(K + 254).clone());
    rt::gset(n::G_YOUNG_FLUSH_AGES, rt::k(K + 255).clone());
    rt::gset(n::G_YOUNG_FLUSH_REPLY, rt::k(K + 256).clone());
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_HOT_FLUSH_REPLY, rt::k(K + 257).clone());
    rt::gset(n::G_MENOPAUSE_SIGNS_REPLY, rt::k(K + 258).clone());
    rt::gset(n::G_MENOPAUSE_HOW_LONG_REPLY, rt::k(K + 259).clone());
    rt::gset(n::G_A_MANS_SWEATS, rt::k(K + 260).clone());
    rt::gset(n::G_NOT_MY_OWN_BODY, rt::k(K + 261).clone());
    rt::gset(n::G_DEHYDRATION_PLAIN, rt::k(K + 262).clone());
    rt::gset(n::G_DEHYDRATION_SICK, rt::k(K + 263).clone());
    rt::gset(n::G_KEEPING_FLUID_DOWN, rt::k(K + 264).clone());
    rt::gset(n::G_dehydration_help, rt::def(&SIG_dehydration_help, vec![], self::dehydration_help));
    rt::gset(n::G__RUNNING_WORDS, rt::b(B::frozenset, &[rt::k(K + 265).clone()], &[])?);
    rt::gset(n::G__A_SESSION, rt::pattern(rt::k(K + 266), &V::Int(0))?);
    rt::gset(n::G__CANNOT_WARM, rt::pattern(rt::k(K + 267), &V::Int(0))?);
    rt::gset(n::G__not_on_the_warm_up, rt::def(&SIG__not_on_the_warm_up, vec![], self::_not_on_the_warm_up));
    rt::gset(n::G__a_wound_not_a_cramp, rt::def(&SIG__a_wound_not_a_cramp, vec![], self::_a_wound_not_a_cramp));
    rt::gset(n::G__SOMEONE_ELSE, rt::pattern(rt::k(K + 268), &V::Int(0))?);
    rt::gset(n::G__SIGNS_ASK, rt::pattern(rt::k(K + 269 /* \\b(?:signs?|symptoms?)\\s+(?:of|for)\\b */), &V::Int(0))?);
    rt::gset(n::G__is_the_readers_own_line, rt::def(&SIG__is_the_readers_own_line, vec![], self::_is_the_readers_own_line));
    rt::gset(n::G__MMOL, rt::pattern(rt::k(K + 270 /* \\b(\\d{1,2}(?:\\.\\d)?)\\s*(?:mmol)?\\b */), &V::Int(0))?);
    rt::gset(n::G_MORNING_AFTER_CLOCK, rt::k(K + 271).clone());
    rt::gset(n::G_MORNING_AFTER_FREE, rt::k(K + 272).clone());
    rt::gset(n::G_MORNING_AFTER_COIL, rt::k(K + 273).clone());
    rt::gset(n::G_MORNING_AFTER_EFFECT, rt::k(K + 274).clone());
    rt::gset(n::G_MORNING_AFTER_OVULATED, rt::k(K + 275).clone());
    rt::gset(n::G_MORNING_AFTER_SICK, rt::k(K + 276).clone());
    rt::gset(n::G_MORNING_AFTER_AGE, rt::k(K + 277).clone());
    rt::gset(n::G_MORNING_AFTER_PREG, rt::k(K + 278).clone());
    rt::gset(n::G_MORNING_AFTER_FITTED, rt::k(K + 279).clone());
    rt::gset(n::G_MORNING_AFTER_FITTED_HURT, rt::k(K + 280).clone());
    rt::gset(n::G__MORNING_AFTER_LATE, rt::pattern(rt::k(K + 281), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_FREEISH, rt::pattern(rt::k(K + 282), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_WHERE, rt::pattern(rt::k(K + 283), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_SICKS, rt::pattern(rt::k(K + 284), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_OVULATION, rt::pattern(rt::k(K + 285 /* \\bovulat\\w*|\\balready released\\b */), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_HURTS, rt::pattern(rt::k(K + 286), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_FITTED, rt::pattern(rt::k(K + 287), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_COILS, rt::pattern(rt::k(K + 288), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_EFFECTIVE, rt::pattern(rt::k(K + 289), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_LEVO, rt::pattern(rt::k(K + 290 /* \\blevonorgestrel\\b|\\blevonelle\\b|\\bplan b\\b */), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_ULI, rt::pattern(rt::k(K + 291 /* \\bulipristal\\b|\\bellaone\\b|\\bella one\\b */), &V::Int(2))?);
    rt::gset(n::G__MORNING_AFTER_OLD, rt::pattern(rt::k(K + 292), &V::Int(2))?);
    rt::gset(n::G__morning_after, rt::def(&SIG__morning_after, vec![], self::_morning_after));
    rt::gset(n::G__a_high_reading, rt::def(&SIG__a_high_reading, vec![], self::_a_high_reading));
    rt::gset(n::G__NAMES_A_DOCTOR, rt::pattern(rt::k(K + 293), &V::Int(2))?);
    rt::gset(n::G__SAYS_IT_OUT_LOUD, rt::pattern(rt::k(K + 294), &V::Int(2))?);
    rt::gset(n::G__not_a_line_about_how_to_tell_the_doctor, rt::def(&SIG__not_a_line_about_how_to_tell_the_doctor, vec![], self::_not_a_line_about_how_to_tell_the_doctor));
    rt::gset(n::G__NAMES_A_DENTAL_CAUSE, rt::pattern(rt::k(K + 295), &V::Int(2))?);
    rt::gset(n::G__SAYS_NUMB, rt::pattern(rt::k(K + 296), &V::Int(2))?);
    rt::gset(n::G__NAMES_A_STROKE_SIGN, rt::pattern(rt::k(K + 297), &V::Int(2))?);
    rt::gset(n::G__the_dentist_numbed_it, rt::def(&SIG__the_dentist_numbed_it, vec![], self::_the_dentist_numbed_it));
    rt::gset(n::G__TURNED_DOWN, rt::pattern(rt::k(K + 298), &V::Int(0))?);
    rt::gset(n::G__HOW_IT_LEFT_THEM, rt::pattern(rt::k(K + 299), &V::Int(0))?);
    rt::gset(n::G__a_refusal_is_not_a_mood, rt::def(&SIG__a_refusal_is_not_a_mood, vec![], self::_a_refusal_is_not_a_mood));
    rt::gset(n::G__A_HOME_WORD, rt::pattern(rt::k(K + 300), &V::Int(2))?);
    rt::gset(n::G__A_COLD_OR_DAMP_WORD, rt::pattern(rt::k(K + 301), &V::Int(2))?);
    rt::gset(n::G_not_a_cold_or_damp_house, rt::def(&SIG_not_a_cold_or_damp_house, vec![], self::not_a_cold_or_damp_house));
    rt::gset(n::G__MOOD_WORDS, rt::k(K + 302).clone());
    rt::gset(n::G__MOOD_THE_STATE, rt::k(K + 303).clone());
    rt::gset(n::G__MOOD_SAID_OF_A_PERSON, rt::k(K + 304).clone());
    rt::gset(n::G__MOOD_THE_NOUN, rt::k(K + 305).clone());
    rt::gset(n::G__MOOD_JOIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 306 /* and but or so also too plus */))?], &[])?);
    rt::gset(n::G__MOOD_HELPERS, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 307))?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 308))?], &[])?)?);
    rt::gset(n::G__MOOD_FEELING_SAID, rt::b(B::frozenset, &[rt::split(rt::k(K + 309))?], &[])?);
    rt::gset(n::G__MOOD_A_HOME_FLAT, rt::k(K + 310).clone());
    rt::gset(n::G__MOOD_THE_VERB_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 311))?], &[])?);
    rt::gset(n::G__MOOD_WHERE_THE_PERSON_WAS, rt::b(B::frozenset, &[rt::split(rt::k(K + 312))?], &[])?);
    rt::gset(n::G__MOOD_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 313))?], &[])?);
    rt::gset(n::G__MOOD_ADVERB, rt::k(K + 314).clone());
    rt::gset(n::G__the_mood_is_the_persons, rt::def(&SIG__the_mood_is_the_persons, vec![], self::_the_mood_is_the_persons));
    rt::gset(n::G__BLUES_SAID, rt::k(K + 315).clone());
    rt::gset(n::G__A_BABY_IN_THE_LINE, rt::pattern(rt::k(K + 316), &V::Int(2))?);
    rt::gset(n::G__about_a_baby, rt::def(&SIG__about_a_baby, vec![], self::_about_a_baby));
    rt::gset(n::G__postnatal_mood_reply, rt::def(&SIG__postnatal_mood_reply, vec![], self::_postnatal_mood_reply));
    rt::gset(n::G_HEAVY_THING, rt::k(K + 317).clone());
    rt::gset(n::G_LIFT_VERB, rt::k(K + 318).clone());
    rt::gset(n::G_LIFT_HAS_A_CARD, rt::k(K + 319).clone());
    rt::gset(n::G__A_NIGHT, rt::pattern(rt::k(K + 320), &V::Int(2))?);
    rt::gset(n::G__UP_TO_THE_LOO, rt::pattern(rt::k(K + 321), &V::Int(2))?);
    rt::gset(n::G__A_STOMACH_SAID, rt::pattern(rt::k(K + 322), &V::Int(2))?);
    rt::gset(n::G__not_a_night_of_going, rt::def(&SIG__not_a_night_of_going, vec![], self::_not_a_night_of_going));
    rt::gset(n::G__SOMEBODY_NAMED, rt::pattern(rt::k(K + 323), &V::Int(2))?);
    rt::gset(n::G__my_own_appetite, rt::def(&SIG__my_own_appetite, vec![], self::_my_own_appetite));
    rt::gset(n::G__NOT_A_CONDITION, rt::pattern(rt::k(K + 324), &V::Int(0))?);
    rt::gset(n::G__not_a_denial_of, rt::def(&SIG__not_a_denial_of, vec![], self::_not_a_denial_of));
    rt::gset(n::G__SAID_COLD, rt::pattern(rt::k(K + 325), &V::Int(0))?);
    rt::gset(n::G__SAID_HOT, rt::pattern(rt::k(K + 326), &V::Int(0))?);
    rt::gset(n::G__THE_WORD_IS_A_HEAP, rt::pattern(rt::k(K + 327 /* \\b(?:piles?|piling|piled)\\s+up\\b|\\bpiling\\b|\\bpiles?\\s+of\\b */), &V::Int(2))?);
    rt::gset(n::G__a_heap_not_the_condition, rt::def(&SIG__a_heap_not_the_condition, vec![], self::_a_heap_not_the_condition));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_ENTRIES, V::list({ let mut i382: Vec<V> = Vec::new();
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 328 /* my-appetite-has-gone */).clone(), rt::k(K + 329).clone(), rt::k(K + 330).clone(), rt::add(&rt::g_checked(n::G_PETS, "PETS")?, rt::k(K + 331))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__my_own_appetite), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 332 /* headache-help */).clone(), rt::k(K + 333).clone(), rt::g(n::G_headache_help), rt::k(K + 334).clone(), V::Int(0), rt::k(K + 335).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 336 /* stop-a-cold-spreading */).clone(), rt::k(K + 337).clone(), rt::k(K + 338).clone(), rt::k(K + 339).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 340 /* contagious-window */).clone(), rt::k(K + 341).clone(), rt::k(K + 342).clone(), rt::k(K + 343).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__an_illness_the_card_covers), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 344 /* cold-duration */).clone(), rt::k(K + 345).clone(), rt::k(K + 346).clone(), rt::add(rt::k(K + 347), &rt::g_checked(n::G_TOOTH_OR_GUM, "TOOTH_OR_GUM")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 348 /* someone-is-cold */).clone(), rt::k(K + 349).clone(), rt::k(K + 350).clone(), rt::k(K + 351).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(rt::contains(&rt::g(n::G_COLD_WARMTH_WORDS), &rt::get(&{ let o384 = v_understood.clone(); if rt::truthy(&o384) { o384 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 352 /* warmth */))?)?))
}) }, V::tuple(vec![{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["words"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SAID_COLD), "search", &[v_words.clone()], &[])?)))
}) }]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 353 /* someone-is-hot */).clone(), rt::k(K + 354).clone(), rt::k(K + 355).clone(), rt::k(K + 356).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(rt::contains(&rt::g(n::G_HOT_WARMTH_WORDS), &rt::get(&{ let o386 = v_understood.clone(); if rt::truthy(&o386) { o386 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 352 /* warmth */))?)?))
}) }, V::tuple(vec![{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["words"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__SAID_HOT), "search", &[v_words.clone()], &[])?)))
}) }]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 357 /* ibuprofen-dose */).clone(), rt::k(K + 358).clone(), rt::k(K + 359).clone(), rt::add(rt::k(K + 360), &rt::g_checked(n::G_DRINK, "DRINK")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 361 /* melatonin */).clone(), rt::k(K + 362).clone(), rt::g(n::G__melatonin), rt::k(K + 363).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 364 /* tablet-side-effects */).clone(), rt::g_checked(n::G_SIDE_EFFECT_KEYS, "SIDE_EFFECT_KEYS")?, rt::g(n::G__tablet_side_effects), rt::k(K + 365).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 366 /* tablet-not-helping */).clone(), V::tuple(vec![rt::add(rt::k(K + 367), &rt::b(B::tuple, &[rt::b(B::sorted, &[rt::g_checked(n::G_NAMED_MEDICINES, "NAMED_MEDICINES")?], &[])?], &[])?)?, rt::k(K + 368).clone()]), rt::g(n::G__tablet_not_helping), rt::k(K + 369).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_named_medicine_has_not_helped), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 370 /* medicine-in-pregnancy */).clone(), rt::k(K + 371).clone(), rt::g(n::G__medicine_when_pregnant_or_feeding), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(1), rt::k(K + 372).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), V::tuple(vec![rt::k(K + 373 /* yesno */).clone(), rt::g(n::G__the_pregnancy_verdict)]), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 374 /* nosebleed */).clone(), rt::k(K + 375).clone(), rt::k(K + 376).clone(), rt::k(K + 377).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 378 /* morning-nausea */).clone(), rt::k(K + 379).clone(), rt::k(K + 380).clone(), rt::k(K + 381).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 382 /* heartburn-not-the-heart */).clone(), rt::k(K + 383).clone(), rt::k(K + 384).clone(), rt::k(K + 385).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 386 /* heart-attack-signs */).clone(), rt::k(K + 387).clone(), rt::k(K + 388).clone(), rt::k(K + 389).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 390 /* chest-burning-after-food */).clone(), rt::k(K + 391).clone(), rt::k(K + 392).clone(), rt::k(K + 393).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 394 /* toothache-dentist */).clone(), rt::k(K + 395).clone(), rt::g(n::G__toothache_help), rt::k(K + 396).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 397 /* crown-came-off */).clone(), rt::k(K + 398).clone(), rt::k(K + 399).clone(), rt::k(K + 400).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 401 /* tooth-loose-adult */).clone(), rt::k(K + 402).clone(), rt::k(K + 403).clone(), rt::k(K + 404).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 405 /* milk-tooth-loose */).clone(), rt::k(K + 406).clone(), rt::k(K + 407).clone(), rt::k(K + 408).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 409 /* dead-tooth */).clone(), rt::k(K + 410).clone(), rt::k(K + 411).clone(), rt::k(K + 412).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 413 /* weight-loss-hungry */).clone(), rt::k(K + 414).clone(), rt::k(K + 415).clone(), rt::k(K + 416).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 417 /* energy-drink-good-or-bad */).clone(), rt::k(K + 418).clone(), rt::k(K + 419).clone(), rt::k(K + 420).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 421 /* sports-drink */).clone(), rt::k(K + 422).clone(), rt::k(K + 423).clone(), rt::k(K + 424).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 425 /* coffee-health */).clone(), rt::k(K + 426).clone(), rt::k(K + 427).clone(), rt::k(K + 428).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 429 /* a-drink-on-an-empty-stomach */).clone(), rt::k(K + 430).clone(), rt::k(K + 431).clone(), rt::k(K + 432).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 433 /* units-a-week */).clone(), rt::k(K + 434).clone(), rt::k(K + 435).clone(), rt::k(K + 436).clone(), V::Int(0), rt::k(K + 437).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::shopping::n::G_not_a_present), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 438 /* chesty-cold */).clone(), rt::k(K + 439).clone(), rt::k(K + 440).clone(), rt::k(K + 441).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 442 /* tired-after-flu */).clone(), rt::k(K + 443).clone(), rt::k(K + 444).clone(), rt::k(K + 445).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 446 /* pregnancy-back */).clone(), rt::k(K + 447).clone(), rt::k(K + 448).clone(), rt::k(K + 449).clone(), V::Int(1), rt::k(K + 450).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 451 /* pregnancy-length */).clone(), rt::k(K + 452).clone(), rt::k(K + 453).clone(), rt::k(K + 454).clone(), V::Int(0), rt::k(K + 455).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 456 /* five-a-day */).clone(), rt::k(K + 457).clone(), rt::k(K + 458).clone(), rt::k(K + 459).clone(), V::Int(0), rt::k(K + 460).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 461 /* back-after-gardening */).clone(), rt::k(K + 462).clone(), rt::k(K + 463).clone(), rt::k(K + 464).clone(), V::Int(1), rt::k(K + 465).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::body::n::G__the_part_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 466 /* lifting-something-heavy */).clone(), V::tuple(vec![rt::g_checked(n::G_HEAVY_THING, "HEAVY_THING")?, rt::g_checked(n::G_LIFT_VERB, "LIFT_VERB")?]), rt::k(K + 467).clone(), rt::g_checked(n::G_LIFT_HAS_A_CARD, "LIFT_HAS_A_CARD")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 468 /* run-down-colds */).clone(), rt::k(K + 469).clone(), rt::k(K + 470).clone(), rt::add(&rt::add(rt::k(K + 471), &rt::g_checked(n::G_TOOTH_OR_GUM, "TOOTH_OR_GUM")?)?, rt::k(K + 472))?, V::Int(0), rt::k(K + 473).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 474 /* out-of-breath */).clone(), V::tuple(vec![rt::add(rt::k(K + 475), &crate::knowledge::lookup::said(&[rt::default(crate::knowledge::lookup::n::G_said, 0), V::tuple(vec![rt::k(K + 476 /* breathless */).clone(), rt::k(K + 477 /* puffed */).clone(), rt::k(K + 478 /* short of breath */).clone(), rt::k(K + 479 /* out of breath */).clone()])])?)?, rt::k(K + 480).clone()]), rt::k(K + 481).clone(), rt::k(K + 482).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 483 /* work-when-ill */).clone(), rt::k(K + 484).clone(), rt::k(K + 485).clone(), rt::k(K + 486).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 487 /* cold-have */).clone(), rt::k(K + 488).clone(), rt::k(K + 489).clone(), rt::k(K + 490).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 491 /* cough */).clone(), V::tuple(vec![rt::k(K + 491 /* cough */).clone(), rt::add(&rt::add(rt::k(K + 492), &rt::g_checked(n::G_REMEDY_CUES, "REMEDY_CUES")?)?, &rt::g_checked(n::G_PLAIN_DO_ASK, "PLAIN_DO_ASK")?)?]), rt::k(K + 493).clone(), rt::add(&rt::g_checked(n::G_PETS, "PETS")?, rt::k(K + 494))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 495 /* a-baby-in-the-cold */).clone(), rt::k(K + 496).clone(), rt::k(K + 497).clone(), rt::k(K + 498).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 499 /* baby-fever */).clone(), rt::k(K + 500).clone(), rt::k(K + 501).clone(), rt::add(&rt::g_checked(n::G_NOT_A_BABY, "NOT_A_BABY")?, rt::k(K + 502))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 503 /* back-red-flags */).clone(), rt::k(K + 504).clone(), rt::k(K + 505).clone(), rt::k(K + 506).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 507 /* body-temperature */).clone(), rt::k(K + 508).clone(), rt::g(n::G_temperature_card), rt::k(K + 509).clone(), V::Int(0), rt::k(K + 510).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_body_temperature_number), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 511 /* fever */).clone(), rt::k(K + 512).clone(), rt::g_checked(n::G_FEVER_ADVICE, "FEVER_ADVICE")?, rt::k(K + 513).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 514 /* watch-for-a-child */).clone(), rt::k(K + 515).clone(), rt::k(K + 516).clone(), rt::k(K + 517).clone(), V::Int(2), rt::k(K + 518).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 519 /* see-doctor-cold */).clone(), rt::k(K + 520).clone(), rt::k(K + 521).clone(), rt::k(K + 522).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 523 /* talk-to-doctor */).clone(), rt::k(K + 524).clone(), rt::k(K + 525).clone(), rt::k(K + 526).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 527 /* cold-flu-difference */).clone(), rt::k(K + 528).clone(), rt::k(K + 529).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 530 /* constipation */).clone(), V::tuple(vec![rt::add(rt::k(K + 531), &crate::knowledge::lookup::said(&[rt::default(crate::knowledge::lookup::n::G_said, 0), V::tuple(vec![rt::k(K + 532 /* constipated */).clone()])])?)?, rt::add(&rt::add(rt::k(K + 533), &rt::g_checked(n::G_REMEDY_CUES, "REMEDY_CUES")?)?, &rt::g_checked(n::G_PLAIN_DO_ASK, "PLAIN_DO_ASK")?)?]), rt::k(K + 534).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 535), &rt::g_checked(n::G_A_CISTERN_FAULT, "A_CISTERN_FAULT")?)?, &rt::g_checked(n::G_A_TOILET_JOB, "A_TOILET_JOB")?)?, &V::tuple({ let mut i387: Vec<V> = Vec::new();
i387.push(rt::k(K + 536 /* blocked toilet */).clone());
i387.push(rt::k(K + 537 /* toilet blocked */).clone());
i387.push(rt::k(K + 538 /* toilet is blocked */).clone());
i387.push(rt::k(K + 539 /* toilet keeps blocking */).clone());
i387.push(rt::k(K + 540 /* loo is blocked */).clone());
i387.push(rt::k(K + 541 /* loo blocked */).clone());
i387.push(rt::k(K + 542 /* loo keeps blocking */).clone());
i387.push(rt::k(K + 543 /* bog is blocked */).clone());
i387.push(rt::k(K + 544 /* bog blocked */).clone());
i387.push(rt::k(K + 545 /* blocked drain */).clone());
i387.push(rt::k(K + 546 /* blocked drains */).clone());
i387.push(rt::k(K + 547 /* blocked sink */).clone());
i387.push(rt::k(K + 548 /* blocked pipe */).clone());
i387.push(rt::k(K + 549 /* blocked pipes */).clone());
i387.push(rt::k(K + 550 /* yellow skin */).clone());
i387.push(rt::k(K + 551 /* skin is yellow */).clone());
i387.push(rt::k(K + 552 /* gone yellow */).clone());
i387.push(rt::k(K + 553 /* yellow eyes */).clone());
i387.push(rt::k(K + 554 /* yellow eye */).clone());
i387.push(rt::k(K + 555 /* jaundice */).clone());
i387.push(rt::k(K + 556 /* jaundiced */).clone());
i387.push(rt::k(K + 557 /* whites of my eyes */).clone());
i387.push(rt::k(K + 558 /* handle */).clone());
i387.push(rt::k(K + 559 /* tap */).clone());
i387.push(rt::k(K + 560 /* taps */).clone());
i387.push(rt::k(K + 561 /* valve */).clone());
i387.push(rt::k(K + 562 /* washer */).clone());
i387.push(rt::k(K + 563 /* pipe */).clone());
i387.push(rt::k(K + 564 /* pipes */).clone());
i387.push(rt::k(K + 565 /* plumber */).clone());
i387.push(rt::k(K + 566 /* repair */).clone());
i387.extend(rt::collect(&rt::g_checked(n::G_PETS, "PETS")?)?);
i387.push(rt::k(K + 567 /* loo seat */).clone());
i387.push(rt::k(K + 568 /* toilet seat */).clone());
i387.push(rt::k(K + 569 /* seat */).clone());
i387.push(rt::k(K + 570 /* seats */).clone());
i387.push(rt::k(K + 571 /* banging */).clone());
i387.push(rt::k(K + 572 /* bang */).clone());
i387.push(rt::k(K + 573 /* bangs */).clone());
i387.push(rt::k(K + 574 /* rattling */).clone());
i387.push(rt::k(K + 575 /* rattle */).clone());
i387.push(rt::k(K + 576 /* noisy */).clone());
i387.push(rt::k(K + 577 /* noise */).clone());
i387.push(rt::k(K + 578 /* squeak */).clone());
i387.push(rt::k(K + 579 /* squeaking */).clone());
i387.push(rt::k(K + 580 /* hinge */).clone());
i387.push(rt::k(K + 581 /* hinges */).clone());
i387.push(rt::k(K + 582 /* bumper */).clone());
i387.push(rt::k(K + 583 /* bumpers */).clone());
i387.push(rt::k(K + 584 /* wobble */).clone());
i387.push(rt::k(K + 585 /* wobbly */).clone());
i387.push(rt::k(K + 586 /* bolt */).clone());
i387.push(rt::k(K + 587 /* bolts */).clone());
i387.push(rt::k(K + 588 /* screw */).clone());
i387.push(rt::k(K + 589 /* screws */).clone());
i387.push(rt::k(K + 590 /* fit a */).clone());
i387.push(rt::k(K + 591 /* fitting a */).clone());
i387.push(rt::k(K + 592 /* installing */).clone());
i387.push(rt::k(K + 6 /* clean */).clone());
i387.push(rt::k(K + 593 /* cleaning */).clone());
i387.push(rt::k(K + 594 /* cleaned */).clone());
i387.push(rt::k(K + 595 /* wash */).clone());
i387.push(rt::k(K + 596 /* washing */).clone());
i387.push(rt::k(K + 597 /* scrub */).clone());
i387.push(rt::k(K + 598 /* bleach */).clone());
i387.push(rt::k(K + 599 /* smell */).clone());
i387.push(rt::k(K + 600 /* smells */).clone());
i387.push(rt::k(K + 601 /* smelly */).clone());
i387.push(rt::k(K + 602 /* stain */).clone());
i387.push(rt::k(K + 603 /* stains */).clone());
i387.push(rt::k(K + 604 /* mould */).clone());
i387.push(rt::k(K + 605 /* mold */).clone());
i387.push(rt::k(K + 606 /* limescale */).clone());
i387.push(rt::k(K + 607 /* descale */).clone());
i387.push(rt::k(K + 608 /* toilet roll */).clone());
i387.push(rt::k(K + 609 /* toilet paper */).clone());
i387.push(rt::k(K + 610 /* toilet brush */).clone());
i387.push(rt::k(K + 611 /* flushable */).clone());
i387.push(rt::k(K + 612 /* child */).clone());
i387.push(rt::k(K + 613 /* children */).clone());
i387.push(rt::k(K + 614 /* childs */).clone());
i387.push(rt::k(K + 615 /* toddler */).clone());
i387.push(rt::k(K + 616 /* toddlers */).clone());
i387.push(rt::k(K + 617 /* in a baby */).clone());
i387.push(rt::k(K + 618 /* in a child */).clone());
i387.push(rt::k(K + 619 /* in a toddler */).clone()); i387 }))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 620 /* diarrhoea */).clone(), rt::k(K + 621).clone(), rt::k(K + 622).clone(), rt::k(K + 623).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_night_of_going), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 624 /* mattress */).clone(), rt::k(K + 625).clone(), rt::k(K + 626).clone(), rt::k(K + 627).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 628 /* eat-late */).clone(), rt::k(K + 629).clone(), rt::k(K + 630).clone(), rt::add(&rt::add(&rt::g_checked(n::G_PETS, "PETS")?, rt::k(K + 631))?, &rt::g_checked(n::G_TOOTH_OUT, "TOOTH_OUT")?)?, V::Int(0), rt::k(K + 632).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 633 /* purging-and-bingeing */).clone(), rt::k(K + 634).clone(), rt::k(K + 635).clone(), rt::k(K + 636).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 637 /* blocked-nose-night */).clone(), rt::k(K + 638).clone(), rt::k(K + 639).clone(), rt::add(&rt::g_checked(n::G_PETS, "PETS")?, rt::k(K + 640))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 641 /* numb-arm */).clone(), rt::k(K + 642).clone(), rt::k(K + 643).clone(), rt::k(K + 644).clone(), V::Int(0), rt::k(K + 645).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 646 /* raynaud */).clone(), rt::k(K + 647).clone(), rt::k(K + 648).clone(), rt::k(K + 649).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 650 /* cold-feet */).clone(), rt::k(K + 651).clone(), rt::k(K + 652).clone(), rt::k(K + 653).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 654 /* numb-hands-night-nerve */).clone(), rt::k(K + 655).clone(), rt::k(K + 656).clone(), rt::k(K + 657).clone(), V::Int(0), rt::k(K + 658).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 659 /* numb-feet-night */).clone(), rt::k(K + 660).clone(), rt::k(K + 661).clone(), rt::k(K + 662).clone(), V::Int(2), rt::k(K + 663).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 664 /* sunburn */).clone(), rt::k(K + 665).clone(), rt::k(K + 666).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 667 /* hayfever-summer */).clone(), rt::k(K + 668).clone(), rt::k(K + 669).clone(), rt::k(K + 670).clone(), V::Int(0), rt::k(K + 671).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 672 /* uti */).clone(), rt::k(K + 673).clone(), rt::k(K + 674).clone(), rt::k(K + 675).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 676 /* urine-frequent */).clone(), rt::k(K + 677).clone(), rt::k(K + 678).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 679), &rt::g_checked(n::G_A_CISTERN_FAULT, "A_CISTERN_FAULT")?)?, &rt::g_checked(n::G_A_TOILET_JOB, "A_TOILET_JOB")?)?, rt::k(K + 680))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 681 /* bladder-retention */).clone(), rt::k(K + 682).clone(), rt::k(K + 683).clone(), rt::add(&rt::add(&rt::add(rt::k(K + 684), &rt::g_checked(n::G_A_CISTERN_FAULT, "A_CISTERN_FAULT")?)?, &rt::g_checked(n::G_A_TOILET_JOB, "A_TOILET_JOB")?)?, rt::k(K + 685))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 686 /* sprain */).clone(), rt::k(K + 687).clone(), rt::k(K + 688).clone(), rt::k(K + 689).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 690 /* cast-care */).clone(), rt::k(K + 691).clone(), rt::k(K + 692).clone(), rt::k(K + 693).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 694 /* pulled-muscle */).clone(), rt::k(K + 695).clone(), rt::k(K + 696).clone(), rt::k(K + 697).clone(), V::Int(1), rt::k(K + 698).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 699 /* first-aid-injury */).clone(), rt::k(K + 700).clone(), rt::k(K + 701).clone(), rt::k(K + 702).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 703 /* mouth-ulcers-rinse */).clone(), rt::k(K + 704).clone(), rt::k(K + 705).clone(), rt::k(K + 706).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 707 /* hair-loss-telogen */).clone(), rt::k(K + 708).clone(), rt::k(K + 709).clone(), rt::k(K + 710).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 711 /* nail-ridges */).clone(), rt::k(K + 712).clone(), rt::k(K + 713).clone(), rt::k(K + 714).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::body::n::G__the_nail_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 715 /* throat-lump */).clone(), rt::k(K + 716).clone(), rt::k(K + 717).clone(), rt::k(K + 718).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 719 /* swollen-gland */).clone(), rt::k(K + 720).clone(), rt::k(K + 721).clone(), rt::k(K + 722).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 723 /* asthma-cold */).clone(), rt::k(K + 724).clone(), rt::k(K + 725).clone(), rt::k(K + 726).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 727 /* lump-on-a-leg */).clone(), rt::k(K + 728).clone(), rt::k(K + 729).clone(), rt::k(K + 730).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 731 /* wrist-lump */).clone(), rt::k(K + 732).clone(), rt::k(K + 733).clone(), rt::k(K + 734).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 735 /* ankle-giving-way */).clone(), rt::k(K + 736).clone(), rt::k(K + 737).clone(), rt::k(K + 738).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 739 /* shaky-hands */).clone(), rt::k(K + 740).clone(), rt::g(n::G_shaky_hands_help), rt::k(K + 741).clone(), V::Int(0), rt::k(K + 742).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 743 /* white-patches-mouth */).clone(), rt::k(K + 744).clone(), rt::k(K + 745).clone(), rt::k(K + 746).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 747 /* biting-cheek */).clone(), rt::k(K + 748).clone(), rt::k(K + 749).clone(), rt::k(K + 750).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 751 /* verruca */).clone(), rt::k(K + 752).clone(), rt::k(K + 753).clone(), rt::k(K + 754).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 755 /* tonsillitis */).clone(), rt::k(K + 756).clone(), rt::k(K + 757).clone(), rt::k(K + 758).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 759 /* painkillers-together */).clone(), rt::k(K + 760).clone(), rt::k(K + 761).clone(), rt::k(K + 762).clone(), V::Int(0), rt::k(K + 763).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 764 /* medicine-with-food */).clone(), rt::k(K + 765).clone(), rt::g(n::G__medicine_with_food), rt::k(K + 766).clone(), V::Int(0), rt::k(K + 767).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 768 /* sore-limbs */).clone(), rt::k(K + 769).clone(), rt::k(K + 770).clone(), rt::k(K + 771).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::body::n::G__the_part_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 772 /* joints-in-cold-weather */).clone(), rt::k(K + 773).clone(), rt::k(K + 774).clone(), rt::k(K + 775).clone(), V::Int(0), rt::k(K + 776).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 777 /* metallic-taste */).clone(), rt::k(K + 778).clone(), rt::k(K + 779).clone(), rt::k(K + 780).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 781 /* shoulder-click */).clone(), rt::k(K + 782).clone(), rt::k(K + 783).clone(), rt::k(K + 784).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 785 /* back-click */).clone(), rt::k(K + 786).clone(), rt::k(K + 787).clone(), rt::k(K + 788).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 789 /* dry-mouth-night */).clone(), rt::k(K + 790).clone(), rt::k(K + 791).clone(), rt::k(K + 792).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 793 /* headache-behind-eyes */).clone(), rt::k(K + 794).clone(), rt::k(K + 795).clone(), rt::k(K + 796).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 797 /* big-tablet */).clone(), rt::k(K + 798).clone(), rt::k(K + 799).clone(), rt::k(K + 800).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 801 /* morning-after-pill */).clone(), rt::k(K + 802).clone(), rt::g(n::G__morning_after), rt::k(K + 803).clone(), V::Int(0), rt::k(K + 804).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 805 /* the-pill-and-pregnancy */).clone(), rt::k(K + 806).clone(), rt::k(K + 807).clone(), rt::k(K + 808).clone(), V::Int(0), rt::k(K + 809).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 810 /* side-effects */).clone(), rt::k(K + 811).clone(), rt::k(K + 812).clone(), rt::k(K + 813).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::k(K + 814).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 815 /* forgetting-tablets */).clone(), rt::k(K + 816).clone(), rt::k(K + 817).clone(), rt::k(K + 818).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 819 /* eye-test */).clone(), rt::k(K + 820).clone(), rt::k(K + 821).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 822 /* need-glasses */).clone(), rt::k(K + 823).clone(), rt::k(K + 824).clone(), rt::k(K + 825).clone(), V::Int(2), rt::k(K + 826).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_a_when_ask), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 827 /* hypo-signs */).clone(), rt::k(K + 828).clone(), rt::k(K + 829).clone(), rt::k(K + 830).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 831 /* hypo-avoiding */).clone(), rt::k(K + 832).clone(), rt::k(K + 833).clone(), rt::k(K + 834).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 835 /* hypo-or-hunger */).clone(), rt::k(K + 836).clone(), rt::k(K + 837).clone(), rt::k(K + 838).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 839 /* night-cramp */).clone(), rt::k(K + 840).clone(), rt::k(K + 841).clone(), rt::k(K + 842).clone(), V::Int(2), rt::k(K + 843).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 844 /* restless-legs */).clone(), rt::k(K + 845).clone(), rt::k(K + 846).clone(), rt::k(K + 847).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 848 /* morning-headache */).clone(), rt::k(K + 849).clone(), rt::k(K + 850).clone(), rt::k(K + 851).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 852 /* morning-urine */).clone(), rt::k(K + 853).clone(), rt::k(K + 854).clone(), rt::k(K + 855).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 856 /* morning-anxiety */).clone(), rt::k(K + 857).clone(), rt::k(K + 858).clone(), rt::k(K + 859).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 860 /* blocked-ear */).clone(), rt::k(K + 861).clone(), rt::k(K + 862).clone(), rt::k(K + 863).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 864 /* water-in-ear */).clone(), rt::k(K + 865).clone(), rt::k(K + 866).clone(), rt::k(K + 867).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 868 /* red-eye */).clone(), rt::k(K + 869).clone(), rt::k(K + 870).clone(), rt::k(K + 871).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 872 /* dry-eye */).clone(), rt::k(K + 873).clone(), rt::k(K + 874).clone(), rt::k(K + 875).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_eye_is_said), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 876 /* water-in-the-eye */).clone(), V::tuple(vec![rt::g_checked(n::G_WATER_IN_EYE, "WATER_IN_EYE")?, rt::g_checked(n::G_EYE_RINSE_ASK, "EYE_RINSE_ASK")?]), rt::k(K + 877).clone(), rt::k(K + 878).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 879 /* something-in-the-eye */).clone(), V::tuple(vec![rt::g_checked(n::G_EYE_WHAT, "EYE_WHAT")?, rt::g_checked(n::G_EYE_WHERE, "EYE_WHERE")?]), rt::k(K + 880).clone(), rt::k(K + 881).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_persons_eye), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 882 /* swollen-eye */).clone(), rt::k(K + 883).clone(), rt::k(K + 884).clone(), rt::k(K + 885).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 886 /* black-eye */).clone(), rt::k(K + 887).clone(), rt::k(K + 888).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 889 /* eye-floaters */).clone(), rt::k(K + 890).clone(), rt::k(K + 891).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 892 /* cold-sore-tingle */).clone(), rt::k(K + 893).clone(), rt::g(n::G__cold_sore), rt::k(K + 894).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 895 /* teeth-care */).clone(), rt::k(K + 896).clone(), rt::k(K + 897).clone(), rt::k(K + 898).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 899 /* electric-brush */).clone(), rt::k(K + 900).clone(), rt::k(K + 901).clone(), rt::k(K + 902).clone(), V::Int(0), rt::k(K + 903).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 904 /* lifting-a-low-mood */).clone(), rt::k(K + 905).clone(), rt::k(K + 906).clone(), rt::k(K + 907).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o389 = self::_the_mood_is_the_persons(&[v_understood.clone()])?; if !rt::truthy(&o389) { o389 } else { { let o388 = V::Bool(!rt::truthy(&self::_a_refusal_is_not_a_mood(&[v_understood.clone()])?)); if !rt::truthy(&o388) { o388 } else { self::not_a_cold_or_damp_house(&[v_understood.clone()])? } } } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 908 /* postnatal-depression */).clone(), rt::k(K + 909).clone(), rt::g(n::G__postnatal_mood_reply), rt::k(K + 910).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), rt::g(n::G__about_a_baby), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 911 /* seasonal-low-mood */).clone(), rt::k(K + 912).clone(), rt::k(K + 913).clone(), rt::k(K + 914).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_a_season_or_a_machine), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 915 /* is-this-depression */).clone(), rt::k(K + 916).clone(), rt::k(K + 917).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__is_the_readers_own_line), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 918 /* low-mood */).clone(), rt::k(K + 919).clone(), rt::k(K + 920).clone(), rt::k(K + 921).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o390 = self::_the_mood_is_the_persons(&[v_understood.clone()])?; if !rt::truthy(&o390) { o390 } else { self::_not_a_line_about_how_to_tell_the_doctor(&[v_understood.clone()])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 922 /* blocked-nose */).clone(), V::tuple(vec![rt::add(rt::k(K + 923), &crate::knowledge::lookup::said(&[rt::default(crate::knowledge::lookup::n::G_said, 0), V::tuple(vec![rt::k(K + 924 /* stuffy */).clone(), rt::k(K + 925 /* bunged up */).clone(), rt::k(K + 926 /* blocked up */).clone(), rt::k(K + 927 /* congested */).clone()])])?)?, rt::k(K + 928).clone()]), rt::k(K + 929).clone(), rt::k(K + 930).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 931 /* runny-nose */).clone(), V::tuple(vec![rt::add(rt::k(K + 932), &crate::knowledge::lookup::said(&[rt::default(crate::knowledge::lookup::n::G_said, 0), V::tuple(vec![rt::k(K + 933 /* runny */).clone(), rt::k(K + 934 /* streaming */).clone(), rt::k(K + 935 /* dripping */).clone(), rt::k(K + 936 /* snotty */).clone(), rt::k(K + 937 /* sniffly */).clone()])])?)?, rt::k(K + 938).clone()]), rt::k(K + 939).clone(), rt::add(&rt::g_checked(n::G_PETS, "PETS")?, rt::k(K + 940))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 941 /* earache */).clone(), V::tuple(vec![rt::k(K + 942).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 943))?]), rt::k(K + 944).clone(), rt::k(K + 945).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 946 /* start-again-exercise */).clone(), rt::k(K + 947).clone(), rt::k(K + 948).clone(), rt::k(K + 949).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["u"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_u = a[0].clone();
    Ok(V::Bool({ let mut r391 = false;
    'g391: for x392 in rt::iter(rt::k(K + 950))? {
    let v_cue = x392;
    if rt::contains(&self::_the_line(&[v_u.clone()])?, &v_cue)? { r391 = true; break 'g391; }
    }
r391 }))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 951 /* decaf-pregnancy */).clone(), rt::k(K + 952).clone(), rt::k(K + 953).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 954 /* caffeine-pregnancy */).clone(), rt::k(K + 955).clone(), rt::k(K + 956).clone(), rt::k(K + 957).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 958 /* contact-lens-dry */).clone(), rt::k(K + 959).clone(), rt::k(K + 960).clone(), rt::k(K + 961).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 962 /* water-retention */).clone(), rt::k(K + 963).clone(), rt::k(K + 964).clone(), rt::k(K + 965).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 966 /* throat-clearing */).clone(), rt::k(K + 967).clone(), rt::k(K + 968).clone(), rt::k(K + 969).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 970 /* rash */).clone(), rt::k(K + 971).clone(), rt::k(K + 972).clone(), rt::k(K + 973).clone(), V::Int(0), rt::k(K + 974).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 975 /* skin-abscess */).clone(), rt::k(K + 976).clone(), rt::k(K + 977).clone(), rt::k(K + 978).clone(), V::Int(2), rt::k(K + 979).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 980 /* scald-boiling-water */).clone(), rt::k(K + 981).clone(), rt::k(K + 982).clone(), rt::k(K + 983).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 984 /* stitches-out */).clone(), rt::k(K + 985).clone(), rt::k(K + 986).clone(), rt::k(K + 987).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_wound_not_a_cramp), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 988 /* cut-needs-stitches */).clone(), rt::k(K + 989).clone(), rt::k(K + 990).clone(), rt::k(K + 991).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_wound_not_a_cramp), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 992 /* cut-infected */).clone(), rt::k(K + 993).clone(), rt::k(K + 994).clone(), rt::k(K + 995).clone(), V::Int(2), rt::k(K + 996).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 997 /* infected-finger */).clone(), rt::k(K + 998).clone(), rt::g_checked(n::G_WHITLOW_REPLY, "WHITLOW_REPLY")?, rt::k(K + 999).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), rt::g(n::G__names_a_finger), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1000 /* aches-in-the-cold */).clone(), rt::k(K + 1001).clone(), rt::k(K + 1002).clone(), rt::k(K + 1003).clone(), V::Int(1), rt::k(K + 1004).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1005 /* tailbone-pain */).clone(), rt::k(K + 1006).clone(), rt::k(K + 1007).clone(), rt::k(K + 1008).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1009 /* voice-loss */).clone(), rt::k(K + 1010).clone(), rt::k(K + 1011).clone(), rt::k(K + 1012).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1013 /* jaw-click */).clone(), rt::k(K + 1014).clone(), rt::k(K + 1015).clone(), rt::k(K + 1016).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1017 /* morning-sneezing */).clone(), rt::k(K + 1018).clone(), rt::k(K + 1019).clone(), rt::k(K + 1020).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1021 /* sneezing-a-lot */).clone(), rt::k(K + 1022).clone(), rt::k(K + 1023).clone(), rt::k(K + 1024).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1025 /* asthma */).clone(), rt::k(K + 1026).clone(), rt::k(K + 1027).clone(), rt::k(K + 1028).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1029 /* eye-infection */).clone(), V::tuple(vec![rt::k(K + 1030).clone(), rt::add(&rt::g_checked(n::G_ASK_ABOUT, "ASK_ABOUT")?, rt::k(K + 1031))?]), rt::g(n::G__eye_reply), rt::k(K + 1032).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::lookup::n::G_not_keeping_an_eye_on_it), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1033 /* glass-eye-sore */).clone(), rt::k(K + 1034).clone(), rt::g(n::G__glass_eye_out), rt::k(K + 1035).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1036 /* prosthesis-sore */).clone(), rt::k(K + 1037).clone(), rt::g(n::G__prosthesis_care), rt::k(K + 1038).clone(), V::Int(5), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1039 /* heavy-periods */).clone(), rt::k(K + 1040).clone(), rt::k(K + 1041).clone(), rt::k(K + 1042).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1043 /* young-flushes */).clone(), V::tuple(vec![rt::g_checked(n::G_HOT_FLUSH_PHRASES, "HOT_FLUSH_PHRASES")?, rt::g_checked(n::G_YOUNG_FLUSH_AGES, "YOUNG_FLUSH_AGES")?]), rt::g_checked(n::G_YOUNG_FLUSH_REPLY, "YOUNG_FLUSH_REPLY")?, rt::add(&rt::g_checked(n::G_NOT_A_FLUSH, "NOT_A_FLUSH")?, &rt::g_checked(n::G_A_MANS_SWEATS, "A_MANS_SWEATS")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1044 /* hot-flushes */).clone(), V::tuple(vec![rt::g_checked(n::G_HOT_FLUSH_PHRASES, "HOT_FLUSH_PHRASES")?, rt::g_checked(n::G_HOT_FLUSH_SECOND, "HOT_FLUSH_SECOND")?]), rt::g_checked(n::G_HOT_FLUSH_REPLY, "HOT_FLUSH_REPLY")?, rt::add(&rt::g_checked(n::G_NOT_A_FLUSH, "NOT_A_FLUSH")?, &rt::g_checked(n::G_A_MANS_SWEATS, "A_MANS_SWEATS")?)?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1045 /* hot-flushes-plain */).clone(), V::tuple(vec![rt::g_checked(n::G_HOT_FLUSH_PHRASES, "HOT_FLUSH_PHRASES")?]), rt::g_checked(n::G_HOT_FLUSH_REPLY, "HOT_FLUSH_REPLY")?, rt::add(&rt::g_checked(n::G_NOT_A_FLUSH, "NOT_A_FLUSH")?, &rt::g_checked(n::G_A_MANS_SWEATS, "A_MANS_SWEATS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1046 /* hot-flushes-maybe */).clone(), V::tuple(vec![rt::k(K + 1047).clone(), rt::g_checked(n::G_HOT_FLUSH_SECOND, "HOT_FLUSH_SECOND")?]), rt::g_checked(n::G_HOT_FLUSH_REPLY, "HOT_FLUSH_REPLY")?, rt::add(&rt::g_checked(n::G_NOT_A_FLUSH, "NOT_A_FLUSH")?, &rt::g_checked(n::G_A_MANS_SWEATS, "A_MANS_SWEATS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1048 /* is-this-the-menopause */).clone(), rt::k(K + 1049).clone(), rt::g_checked(n::G_MENOPAUSE_SIGNS_REPLY, "MENOPAUSE_SIGNS_REPLY")?, rt::add(rt::k(K + 1050), &rt::g_checked(n::G_NOT_MY_OWN_BODY, "NOT_MY_OWN_BODY")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1051 /* how-long-the-menopause-lasts */).clone(), rt::k(K + 1052).clone(), rt::g_checked(n::G_MENOPAUSE_HOW_LONG_REPLY, "MENOPAUSE_HOW_LONG_REPLY")?, rt::add(&rt::g_checked(n::G_NOT_A_FLUSH, "NOT_A_FLUSH")?, &rt::g_checked(n::G_NOT_MY_OWN_BODY, "NOT_MY_OWN_BODY")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1053 /* hrt */).clone(), rt::k(K + 1054).clone(), rt::k(K + 1055).clone(), rt::k(K + 1056).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1057 /* dehydrated */).clone(), rt::k(K + 1058).clone(), rt::k(K + 1059).clone(), rt::k(K + 1060).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1061 /* breast-lump */).clone(), rt::k(K + 1062).clone(), rt::k(K + 1063).clone(), rt::k(K + 1064).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1065 /* sore-breasts */).clone(), rt::k(K + 1066).clone(), rt::k(K + 1067).clone(), rt::k(K + 1068).clone(), V::Int(0), rt::k(K + 1069).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1070 /* always-cold */).clone(), rt::k(K + 1071).clone(), rt::k(K + 1072).clone(), rt::k(K + 1073).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_on_the_warm_up), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1074 /* dizzy */).clone(), rt::k(K + 1075).clone(), rt::k(K + 1076).clone(), rt::k(K + 1077).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1078 /* dizzy-morning */).clone(), rt::k(K + 1079).clone(), rt::k(K + 1080).clone(), rt::k(K + 1081).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1082 /* exercise-hangover */).clone(), rt::k(K + 1083).clone(), rt::k(K + 1084).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1085 /* fertility */).clone(), rt::k(K + 1086).clone(), rt::k(K + 1087).clone(), rt::k(K + 1088).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_not_a_childs_age), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1089 /* testicle-pain */).clone(), rt::k(K + 1090).clone(), rt::k(K + 1091).clone(), rt::k(K + 1092).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1093 /* testicle-ache */).clone(), rt::k(K + 1094).clone(), rt::k(K + 1095).clone(), rt::k(K + 1096).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1097 /* testicle-check */).clone(), rt::k(K + 1098).clone(), rt::k(K + 1099).clone(), rt::k(K + 1100).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1101 /* athletes-foot-pharmacy */).clone(), rt::k(K + 1102).clone(), rt::k(K + 1103).clone(), rt::k(K + 1104).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1105 /* cut-nails */).clone(), rt::k(K + 1106).clone(), rt::k(K + 1107).clone(), rt::k(K + 1108).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::body::n::G__the_nail_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1109 /* nail-fungus */).clone(), rt::k(K + 1110).clone(), rt::k(K + 1111).clone(), rt::k(K + 1112).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(crate::knowledge::body::n::G__the_nail_is_a_persons), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1113 /* ingrown-toenail */).clone(), rt::k(K + 1114).clone(), rt::k(K + 1115).clone(), rt::k(K + 1116).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1117 /* nail-or-nail-fold */).clone(), rt::k(K + 1118).clone(), rt::k(K + 1119).clone(), rt::k(K + 1120).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1121 /* nails-polish */).clone(), rt::k(K + 1122).clone(), rt::k(K + 1123).clone(), rt::add(rt::k(K + 1124), &rt::g_checked(n::G_FOOD_SUBJECT, "FOOD_SUBJECT")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1125 /* gel-nails-off */).clone(), rt::k(K + 1126).clone(), rt::k(K + 1127).clone(), rt::k(K + 1128).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1129 /* glandular-fever */).clone(), rt::k(K + 1130).clone(), rt::k(K + 1131).clone(), rt::k(K + 1132).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1133 /* shin-splints */).clone(), rt::k(K + 1134).clone(), rt::k(K + 1135).clone(), rt::k(K + 1136).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1137 /* bleeding-gums-plaque */).clone(), rt::k(K + 1138).clone(), rt::k(K + 1139).clone(), rt::k(K + 1140).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1141 /* iron-supplement */).clone(), rt::k(K + 1142).clone(), rt::k(K + 1143).clone(), rt::k(K + 1144).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1145 /* hangover */).clone(), rt::k(K + 1146).clone(), rt::k(K + 1147).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 71 /* blood-pressure */).clone(), rt::k(K + 1148).clone(), rt::k(K + 207).clone(), rt::k(K + 1149).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_not_a_denial_of(&[V::tuple(vec![rt::k(K + 1150 /* blood pressure */).clone(), rt::k(K + 1151 /* bp */).clone(), rt::k(K + 1152 /* hypertension */).clone(), rt::k(K + 1153 /* hypertensive */).clone()])])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1154 /* lump */).clone(), rt::k(K + 1155).clone(), rt::k(K + 1156).clone(), rt::add(&rt::g_checked(n::G_PETS, "PETS")?, rt::k(K + 1157))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1158 /* vertigo-rolling-over */).clone(), rt::k(K + 1159).clone(), rt::k(K + 1160).clone(), rt::k(K + 1161).clone(), V::Int(0), rt::k(K + 1162).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1163 /* cut-slow-healing */).clone(), rt::k(K + 1164).clone(), rt::k(K + 1165).clone(), rt::add(rt::k(K + 1166), &rt::g_checked(n::G_PETS, "PETS")?)?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1167 /* mouth-lump */).clone(), rt::k(K + 1168).clone(), rt::k(K + 1169).clone(), rt::add(rt::k(K + 1170), &rt::g_checked(n::G_PETS, "PETS")?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1171 /* face-droop */).clone(), rt::k(K + 1172).clone(), rt::k(K + 1173).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_the_dentist_numbed_it(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1174 /* numb-after-the-dentist */).clone(), rt::k(K + 1175).clone(), rt::k(K + 1176).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_dentist_numbed_it), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1177 /* itchy-ear */).clone(), rt::k(K + 1178).clone(), rt::k(K + 1179).clone(), rt::k(K + 1180).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1181 /* dehydration */).clone(), rt::k(K + 1182).clone(), rt::g(n::G_dehydration_help), rt::k(K + 1183).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1184 /* weight-put-on */).clone(), rt::k(K + 1185).clone(), rt::k(K + 1186).clone(), V::tuple({ let mut i393: Vec<V> = Vec::new();
i393.push(rt::k(K + 1187 /* lose weight */).clone());
i393.push(rt::k(K + 1188 /* losing weight */).clone());
i393.push(rt::k(K + 1189 /* lose a stone */).clone());
i393.push(rt::k(K + 1190 /* how to lose */).clone());
i393.push(rt::k(K + 1191 /* diet */).clone());
i393.push(rt::k(K + 1192 /* calorie */).clone());
i393.push(rt::k(K + 1193 /* calories */).clone());
i393.push(rt::k(K + 1194 /* bmi */).clone());
i393.push(rt::k(K + 1195 /* obese */).clone());
i393.push(rt::k(K + 1196 /* obesity */).clone());
i393.push(rt::k(K + 1197 /* fasting */).clone());
i393.push(rt::k(K + 1198 /* keto */).clone());
i393.push(rt::k(K + 1199 /* slimming world */).clone());
i393.push(rt::k(K + 1200 /* weight watchers */).clone());
i393.push(rt::k(K + 1201 /* ozempic */).clone());
i393.push(rt::k(K + 1202 /* wegovy */).clone());
i393.push(rt::k(K + 1203 /* car */).clone());
i393.push(rt::k(K + 1204 /* van */).clone());
i393.push(rt::k(K + 1205 /* caravan */).clone());
i393.push(rt::k(K + 1206 /* trailer */).clone());
i393.push(rt::k(K + 1207 /* luggage */).clone());
i393.push(rt::k(K + 1208 /* suitcase */).clone());
i393.extend(rt::collect(&rt::g_checked(crate::knowledge::pets::n::G_ANIMAL_NOUNS, "ANIMAL_NOUNS")?)?);
i393.push(rt::k(K + 1209 /* shirt */).clone());
i393.push(rt::k(K + 1210 /* shirts */).clone());
i393.push(rt::k(K + 1211 /* top */).clone());
i393.push(rt::k(K + 1212 /* my top */).clone());
i393.push(rt::k(K + 1213 /* jeans */).clone());
i393.push(rt::k(K + 1214 /* trousers */).clone());
i393.push(rt::k(K + 1215 /* jumper */).clone());
i393.push(rt::k(K + 1216 /* dress */).clone());
i393.push(rt::k(K + 1217 /* skirt */).clone());
i393.push(rt::k(K + 1218 /* blouse */).clone());
i393.push(rt::k(K + 1219 /* cardigan */).clone());
i393.push(rt::k(K + 1220 /* hoodie */).clone());
i393.push(rt::k(K + 1221 /* coat */).clone());
i393.push(rt::k(K + 602 /* stain */).clone());
i393.push(rt::k(K + 603 /* stains */).clone());
i393.push(rt::k(K + 1222 /* stained */).clone());
i393.push(rt::k(K + 1223 /* mark */).clone());
i393.push(rt::k(K + 1224 /* marks */).clone());
i393.push(rt::k(K + 1225 /* out of my */).clone());
i393.push(rt::k(K + 1226 /* fabric */).clone());
i393.push(rt::k(K + 1227 /* laundry */).clone());
i393.push(rt::k(K + 596 /* washing */).clone()); i393 }), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1228 /* diabetic-foot-wound */).clone(), rt::k(K + 1229).clone(), rt::k(K + 1230).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1231).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1232 /* diabetic-foot-care */).clone(), rt::k(K + 1233).clone(), rt::k(K + 1234).clone(), rt::k(K + 1235).clone(), V::Int(1), rt::k(K + 1236).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1237 /* diabetic-foot-check */).clone(), rt::k(K + 1238).clone(), rt::k(K + 1239).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(2), rt::k(K + 1240).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1241 /* diabetes-what-to-eat */).clone(), rt::k(K + 1242).clone(), rt::k(K + 1243).clone(), rt::k(K + 1244).clone(), V::Int(0), rt::k(K + 1245).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1246 /* diabetes-blood-sugar-numbers */).clone(), rt::k(K + 1247).clone(), rt::k(K + 1248).clone(), rt::k(K + 1249).clone(), V::Int(0), rt::k(K + 1250).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1251 /* blood-sugar-testing */).clone(), rt::k(K + 1252).clone(), rt::k(K + 1253).clone(), rt::k(K + 1254).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1255 /* blood-sugar-high */).clone(), rt::k(K + 1256).clone(), rt::k(K + 1257).clone(), rt::k(K + 1258).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, V::tuple(vec![rt::g(n::G__a_high_reading)]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1259 /* blood-sugar-a-reading */).clone(), rt::k(K + 1260).clone(), rt::k(K + 1261).clone(), rt::k(K + 1262).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_a_high_reading(&[rt::method(&v_understood, "get", &[rt::k(K + 6 /* clean */).clone(), rt::k(K + 1 /*  */).clone()], &[])?])?)))
}) }, V::tuple(vec![{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["words"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 1263 /* \\d */).clone(), { let o394 = v_words.clone(); if rt::truthy(&o394) { o394 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)))
}) }]), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1264 /* give-blood */).clone(), rt::k(K + 1265).clone(), rt::k(K + 1266).clone(), rt::k(K + 1267).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1268 /* bp-reading */).clone(), rt::k(K + 1269).clone(), rt::g(n::G_bp_help), rt::k(K + 1270).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1271 /* pale-look */).clone(), rt::k(K + 1272).clone(), rt::k(K + 1273).clone(), rt::k(K + 1274).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1275 /* anaemia-signs */).clone(), rt::k(K + 1276).clone(), rt::k(K + 1277).clone(), rt::g_checked(n::G_PETS, "PETS")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1278 /* morning-throat */).clone(), rt::k(K + 1279).clone(), rt::k(K + 1280).clone(), rt::add(&V::tuple({ let mut l395: Vec<V> = Vec::new();
    for x396 in rt::iter(&rt::g_checked(n::G_PETS, "PETS")?)? {
    let v_word = x396;
    if !!rt::eq_str(&v_word, "horse") { continue; }
    l395.push(v_word.clone());
    }
l395 }), rt::k(K + 1282))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1283 /* bites-itch */).clone(), rt::k(K + 1284).clone(), rt::k(K + 1285).clone(), rt::add(&rt::g_checked(n::G_PETS, "PETS")?, rt::k(K + 1286))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1287 /* pharmacy-or-gp */).clone(), rt::k(K + 1288).clone(), rt::k(K + 1289).clone(), rt::k(K + 1290).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1291 /* phlegm-catarrh */).clone(), rt::k(K + 1292).clone(), rt::k(K + 1293).clone(), rt::k(K + 1294).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1295 /* green-poo */).clone(), rt::k(K + 1296).clone(), rt::k(K + 1297).clone(), rt::k(K + 1298).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1299 /* poo-colour */).clone(), rt::k(K + 1300).clone(), rt::g(n::G__poo_colour), rt::k(K + 1301).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1302 /* boil */).clone(), rt::k(K + 1303).clone(), rt::k(K + 1304).clone(), rt::k(K + 1305).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1306 /* boil-water-notice */).clone(), rt::k(K + 1307).clone(), rt::k(K + 1308).clone(), rt::k(K + 1309).clone(), V::Int(0), rt::k(K + 1310).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1311 /* tooth-hole */).clone(), rt::k(K + 1312).clone(), rt::k(K + 1313).clone(), rt::k(K + 1314).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1315 /* nose-that-runs-all-the-time */).clone(), rt::k(K + 1316).clone(), rt::k(K + 1317).clone(), rt::k(K + 1318).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1319 /* a-face-puffy-from-crying */).clone(), rt::k(K + 1320).clone(), rt::k(K + 1321).clone(), rt::k(K + 1322).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1323 /* puffy-eyes */).clone(), rt::k(K + 1324).clone(), rt::k(K + 1325).clone(), rt::k(K + 1326).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1327 /* piles */).clone(), rt::k(K + 1328).clone(), rt::k(K + 1329).clone(), rt::k(K + 1330).clone(), V::Int(0), rt::k(K + 1331).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_heap_not_the_condition), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1332 /* shingles */).clone(), rt::k(K + 1333).clone(), rt::k(K + 1334).clone(), rt::k(K + 1335).clone(), V::Int(0), rt::k(K + 1336).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1337 /* ringworm */).clone(), rt::k(K + 1338).clone(), rt::k(K + 1339).clone(), rt::k(K + 1340).clone(), V::Int(0), rt::k(K + 1341).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1342 /* psoriasis */).clone(), rt::k(K + 1343).clone(), rt::k(K + 1344).clone(), rt::k(K + 1345).clone(), V::Int(0), rt::k(K + 1346).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1347 /* thyroid-check */).clone(), rt::k(K + 1348).clone(), rt::k(K + 1349).clone(), rt::k(K + 1350).clone(), V::Int(0), rt::k(K + 1351).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1352 /* thyroid-underactive */).clone(), rt::k(K + 1353).clone(), rt::k(K + 1354).clone(), rt::k(K + 1355).clone(), V::Int(6), rt::k(K + 1356).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
i382.push(crate::knowledge::lookup::entry(&[rt::k(K + 1357 /* thyroid-overactive */).clone(), rt::k(K + 1358).clone(), rt::k(K + 1359).clone(), rt::k(K + 1360).clone(), V::Int(6), rt::k(K + 1361).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?); i382 }));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_time_entries, rt::import_from(crate::knowledge::costs::ID, "time_entries")?);
    let mut y397 = rt::g_checked(n::G_ENTRIES, "ENTRIES")?;
    let z397 = crate::knowledge::costs::time_entries(&[V::tuple(vec![rt::k(K + 1362 /* dentist */).clone(), rt::k(K + 819 /* eye-test */).clone(), rt::k(K + 1363 /* gp-appointment */).clone(), rt::k(K + 1364 /* physio */).clone()])])?;
    rt::iadd(&mut y397, &z397)?;
    rt::gset(n::G_ENTRIES, y397);
    rt::gset(n::G__a_rate_reading, rt::def(&SIG__a_rate_reading, vec![], self::_a_rate_reading));
    rt::gset(n::G__MEANS, rt::pattern(rt::k(K + 1365 /* \\b(?:mean|means|meaning|stand for|stands for)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_RATE_NAMED_HIGH_OR_LOW, rt::b(B::frozenset, &[rt::k(K + 1366).clone()], &[])?);
    rt::gset(n::G__not_the_meaning_of_high_or_low, rt::def(&SIG__not_the_meaning_of_high_or_low, vec![], self::_not_the_meaning_of_high_or_low));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1367 /* resting-heart-rate */).clone(), rt::k(K + 1368).clone(), rt::k(K + 1369).clone(), rt::k(K + 1370).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_the_meaning_of_high_or_low), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1371 /* heart-rate-on-a-watch */).clone(), rt::k(K + 1372).clone(), rt::g(n::G__a_rate_reading), rt::k(K + 1373).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1374 /* heart-rate-high */).clone(), rt::k(K + 1375).clone(), rt::k(K + 1376).clone(), rt::k(K + 1377).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1378 /* coffee-dehydration */).clone(), rt::k(K + 1379).clone(), rt::k(K + 1380).clone(), rt::k(K + 1381).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1382 /* swimmers-ear */).clone(), rt::k(K + 1383).clone(), rt::k(K + 1384).clone(), rt::k(K + 1385).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1386 /* heavy-legs */).clone(), rt::k(K + 1387).clone(), rt::k(K + 1388).clone(), rt::k(K + 1389).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1390 /* swollen-ankles */).clone(), rt::k(K + 1391).clone(), rt::k(K + 1392).clone(), rt::k(K + 1393).clone(), V::Int(1), rt::k(K + 1394).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?])], &[])?;
    rt::gset(n::G__A_PRESSURE_IN_A_PIPE, rt::k(K + 1395).clone());
    rt::gset(n::G__BLOOD_WORDS, rt::k(K + 1396).clone());
    rt::gset(n::G__not_a_pressure_in_a_pipe, rt::def(&SIG__not_a_pressure_in_a_pipe, vec![], self::_not_a_pressure_in_a_pipe));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1397 /* low-blood-pressure */).clone(), rt::k(K + 1398).clone(), rt::k(K + 1399).clone(), rt::k(K + 1400).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_pressure_in_a_pipe), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1401 /* contact-lens-stuck */).clone(), rt::k(K + 1402).clone(), rt::k(K + 1403).clone(), rt::k(K + 1404).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1405 /* inhaler-out-of-date */).clone(), rt::k(K + 1406).clone(), rt::k(K + 1407).clone(), rt::k(K + 1408).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1409 /* talking-therapy */).clone(), rt::k(K + 1410).clone(), rt::k(K + 1411).clone(), rt::k(K + 1412).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1413 /* medicine-out-of-date */).clone(), rt::k(K + 1414).clone(), rt::k(K + 1415).clone(), rt::k(K + 1416).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_ANTIBIOTICS, rt::k(K + 1417).clone());
    rt::gset(n::G_THE_PILL, rt::k(K + 1418).clone());
    rt::gset(n::G_ANTIDEPRESSANTS, rt::k(K + 1419).clone());
    rt::gset(n::G_NSAIDS, rt::k(K + 1420).clone());
    rt::gset(n::G_ASTHMA, rt::k(K + 1421).clone());
    rt::gset(n::G_ANTACIDS, rt::k(K + 1422).clone());
    rt::gset(n::G_IRON, rt::k(K + 1423).clone());
    rt::gset(n::G_ANTIHISTAMINES, rt::k(K + 1424).clone());
    rt::gset(n::G_BLOOD_PRESSURE, rt::k(K + 1425).clone());
    rt::gset(n::G__ANTACID_MIND_THE_GAP, rt::k(K + 1426).clone());
    rt::gset(n::G__an_antacid_with_another_tablet, rt::def(&SIG__an_antacid_with_another_tablet, vec![], self::_an_antacid_with_another_tablet));
    rt::gset(n::G__a_painkiller_with_an_antidepressant, rt::def(&SIG__a_painkiller_with_an_antidepressant, vec![], self::_a_painkiller_with_an_antidepressant));
    rt::gset(n::G_TOGETHER, V::tuple(vec![V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ANTIBIOTICS, "ANTIBIOTICS")?, rt::k(K + 1427).clone()]), rt::k(K + 1428).clone()]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_THE_PILL, "THE_PILL")?, rt::g_checked(n::G_ANTIBIOTICS, "ANTIBIOTICS")?]), rt::k(K + 1429).clone()]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ANTIDEPRESSANTS, "ANTIDEPRESSANTS")?, rt::add(&rt::g_checked(n::G_NSAIDS, "NSAIDS")?, rt::k(K + 1430))?]), rt::g(n::G__a_painkiller_with_an_antidepressant)]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ASTHMA, "ASTHMA")?, rt::g_checked(n::G_NSAIDS, "NSAIDS")?]), rt::k(K + 1431).clone()]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ANTACIDS, "ANTACIDS")?, rt::k(K + 1432).clone()]), rt::g(n::G__an_antacid_with_another_tablet)]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_IRON, "IRON")?, rt::k(K + 1433).clone()]), rt::k(K + 1434).clone()]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ANTIHISTAMINES, "ANTIHISTAMINES")?, rt::g_checked(n::G_BLOOD_PRESSURE, "BLOOD_PRESSURE")?]), rt::k(K + 1435).clone()])]));
    rt::gset(n::G__PAIR_BIAS, V::dict(rt::Dict::default()));
    rt::gset(n::G_TOGETHER, rt::add(&rt::g_checked(n::G_TOGETHER, "TOGETHER")?, &V::tuple(vec![V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ANTIHISTAMINES, "ANTIHISTAMINES")?, rt::k(K + 1436).clone()]), rt::k(K + 1437).clone()]), rt::k(K + 1438).clone()]))?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_TOGETHER, rt::add(&rt::g_checked(n::G_TOGETHER, "TOGETHER")?, &V::tuple(vec![V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_THE_PILL, "THE_PILL")?, rt::add(&rt::g_checked(n::G_NSAIDS, "NSAIDS")?, rt::k(K + 1439))?]), rt::k(K + 1440).clone()]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ANTIDEPRESSANTS, "ANTIDEPRESSANTS")?, rt::k(K + 1427).clone()]), rt::k(K + 1441).clone()]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_BLOOD_PRESSURE, "BLOOD_PRESSURE")?, rt::g_checked(n::G_NSAIDS, "NSAIDS")?]), rt::k(K + 1442).clone()]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ANTIBIOTICS, "ANTIBIOTICS")?, rt::k(K + 1443).clone()]), rt::k(K + 1444).clone()])]))?);
    rt::gset(n::G_VITAMINS, rt::k(K + 1445).clone());
    rt::gset(n::G_ST_JOHNS_WORT, rt::k(K + 1446).clone());
    rt::gset(n::G_TOGETHER, rt::add(&rt::g_checked(n::G_TOGETHER, "TOGETHER")?, &V::tuple(vec![V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_VITAMINS, "VITAMINS")?, rt::k(K + 1447).clone()]), rt::k(K + 1448).clone()]), V::tuple(vec![V::tuple(vec![rt::g_checked(n::G_ST_JOHNS_WORT, "ST_JOHNS_WORT")?, rt::add(&rt::add(&rt::g_checked(n::G_ANTIDEPRESSANTS, "ANTIDEPRESSANTS")?, &rt::g_checked(n::G_THE_PILL, "THE_PILL")?)?, rt::k(K + 1449))?]), rt::k(K + 1450).clone()])]))?);
    rt::gset(n::G__JAUNDICE_NEWBORN, rt::k(K + 1451).clone());
    rt::gset(n::G__JAUNDICE_ADULT, rt::k(K + 1452).clone());
    rt::gset(n::G__jaundice_card, rt::def(&SIG__jaundice_card, vec![], self::_jaundice_card));
    rt::gset(n::G__JAUNDICE_SKIN, rt::pattern(rt::k(K + 1453), &V::Int(0))?);
    rt::gset(n::G__CHANGE_SUBJECT, rt::pattern(rt::k(K + 1454), &V::Int(0))?);
    rt::gset(n::G__WASTE, rt::pattern(rt::k(K + 1455 /* \\b(?:poo|poos|stool|stools|urine|wee|faeces|feces)\\b */), &V::Int(0))?);
    rt::gset(n::G__EYE_TROUBLE, rt::pattern(rt::k(K + 1456), &V::Int(0))?);
    rt::gset(n::G__SKIN_ITSELF, rt::pattern(rt::k(K + 1457 /* \\b(?:skin|face|body|complexion|whites|eyeballs?|all over)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_colour_is_on_the_skin, rt::def(&SIG__the_colour_is_on_the_skin, vec![], self::_the_colour_is_on_the_skin));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 555 /* jaundice */).clone(), rt::k(K + 1458).clone(), rt::g(n::G__jaundice_card), rt::k(K + 1459).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_colour_is_on_the_skin), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    'l400: for x399 in rt::iter(&rt::g_checked(n::G_TOGETHER, "TOGETHER")?)? {
        let w401 = x399;
        let u401 = rt::unpack(&w401, 2)?;
        rt::gset(n::G__pair, u401[0].clone());
        rt::gset(n::G__card, u401[1].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 1460 /* medicine-together-%s-%s */), &V::tuple(vec![rt::method(&rt::index(&rt::index(&rt::g_checked(n::G__pair, "_pair")?, &V::Int(0))?, &V::Int(0))?, "replace", &[rt::k(K + 4 /*   */).clone(), rt::k(K + 1461 /* - */).clone()], &[])?, rt::method(&rt::index(&rt::index(&rt::g_checked(n::G__pair, "_pair")?, &V::Int(1))?, &V::Int(0))?, "replace", &[rt::k(K + 4 /*   */).clone(), rt::k(K + 1461 /* - */).clone()], &[])?]))?, rt::g_checked(n::G__pair, "_pair")?, rt::g_checked(n::G__card, "_card")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), rt::method(&rt::g_checked(n::G__PAIR_BIAS, "_PAIR_BIAS")?, "get", &[rt::index(&rt::g_checked(n::G__pair, "_pair")?, &V::Int(0))?, V::Int(2)], &[])?, rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1462 /* medicine-and-alcohol */).clone(), rt::k(K + 1463).clone(), rt::g(n::G__drink_and_the_drug), rt::k(K + 1464).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__COLD_OR_HAYFEVER, rt::k(K + 1465).clone());
    rt::gset(n::G__A_NOT_A_COLD, rt::k(K + 1466).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1467 /* cold-or-hayfever */).clone(), rt::k(K + 1468).clone(), rt::g_checked(n::G__COLD_OR_HAYFEVER, "_COLD_OR_HAYFEVER")?, rt::g_checked(n::G__A_NOT_A_COLD, "_A_NOT_A_COLD")?, V::Int(2), rt::k(K + 1469).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1470 /* is-it-hayfever */).clone(), rt::k(K + 1471).clone(), rt::g_checked(n::G__COLD_OR_HAYFEVER, "_COLD_OR_HAYFEVER")?, rt::g_checked(n::G__A_NOT_A_COLD, "_A_NOT_A_COLD")?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__GRAPEFRUIT, rt::k(K + 1472).clone());
    rt::gset(n::G__CRANBERRY, rt::k(K + 1473).clone());
    rt::gset(n::G__DAIRY, rt::k(K + 1474).clone());
    rt::gset(n::G__GREENS, rt::k(K + 1475).clone());
    rt::gset(n::G__STATIN, rt::k(K + 1476).clone());
    rt::gset(n::G__THINNER, rt::k(K + 1477).clone());
    rt::gset(n::G__TETRACYCLINE, rt::k(K + 1478).clone());
    rt::gset(n::G__IRON_PILL, rt::k(K + 1479).clone());
    rt::gset(n::G__THYROID_PILL, rt::k(K + 1480).clone());
    rt::gset(n::G__a_food_and_the_drug, rt::def(&SIG__a_food_and_the_drug, vec![], self::_a_food_and_the_drug));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1481 /* medicine-and-a-food */).clone(), V::tuple(vec![rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__GRAPEFRUIT, "_GRAPEFRUIT")?, &rt::g_checked(n::G__CRANBERRY, "_CRANBERRY")?)?, &rt::g_checked(n::G__DAIRY, "_DAIRY")?)?, &rt::g_checked(n::G__GREENS, "_GREENS")?)?, rt::k(K + 1482).clone()]), rt::g(n::G__a_food_and_the_drug), rt::k(K + 1483).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_STATIN_TIMING, rt::k(K + 1484).clone());
    rt::gset(n::G_STATIN_FIRST_WEEKS, rt::k(K + 1485).clone());
    rt::gset(n::G_STATIN_WITH_OTHER_TABLETS, rt::k(K + 1486).clone());
    rt::gset(n::G__MEDICINE_WORDS, rt::k(K + 1487).clone());
    rt::gset(n::G__MORE_THAN_ONE, rt::k(K + 1488).clone());
    rt::gset(n::G__INTERACTION_WORD, rt::pattern(rt::k(K + 1489), &V::Int(0))?);
    rt::gset(n::G__another_medicine_is_named, rt::def(&SIG__another_medicine_is_named, vec![], self::_another_medicine_is_named));
    rt::gset(n::G__STATIN_WHETHER, rt::pattern(rt::k(K + 1490), &V::Int(0))?);
    rt::gset(n::G__STATIN_STARTED, rt::k(K + 1491).clone());
    rt::gset(n::G__STATIN_NAMES, rt::k(K + 1492).clone());
    rt::gset(n::G__a_statin_and_the_day, rt::def(&SIG__a_statin_and_the_day, vec![], self::_a_statin_and_the_day));
    rt::gset(n::G__the_last_line_named_a_statin, rt::def(&SIG__the_last_line_named_a_statin, vec![], self::_the_last_line_named_a_statin));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1493 /* statin-when */).clone(), V::tuple(vec![rt::g_checked(n::G__STATIN_NAMES, "_STATIN_NAMES")?, rt::k(K + 1494).clone()]), rt::g(n::G__a_statin_and_the_day), rt::k(K + 1495).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1496 /* statin-when-said-again */).clone(), rt::k(K + 1497).clone(), rt::g(n::G__a_statin_and_the_day), rt::k(K + 1498).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__the_last_line_named_a_statin), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__TEST, rt::k(K + 1499).clone());
    rt::gset(n::G__READING, rt::k(K + 1500).clone());
    rt::gset(n::G__A_LUMP_OR_A_RASH, rt::k(K + 1501).clone());
    rt::gset(n::G__CANNOT_SLEEP, rt::k(K + 1502).clone());
    rt::gset(n::G__NOT_A_MEDICAL_TEST, rt::k(K + 1503).clone());
    rt::gset(n::G_SCAN_MRI, rt::k(K + 1504).clone());
    rt::gset(n::G_SCAN_CT, rt::k(K + 1505).clone());
    rt::gset(n::G_SCAN_ULTRASOUND, rt::k(K + 1506).clone());
    rt::gset(n::G_SCAN_ANY, rt::k(K + 1507).clone());
    rt::gset(n::G__a_scan_reply, rt::def(&SIG__a_scan_reply, vec![], self::_a_scan_reply));
    rt::gset(n::G_ABNORMAL_RESULT_TEXT, rt::k(K + 1508).clone());
    rt::gset(n::G_CHASE_RESULT_TEXT, rt::k(K + 1509).clone());
    rt::gset(n::G_CLEAR_RESULT_TEXT, rt::k(K + 1510).clone());
    rt::gset(n::G_CLEAR_RESULT_FOR_A_PET_TEXT, rt::k(K + 1511).clone());
    rt::gset(n::G_ABNORMAL_RESULT_FOR_A_PET_TEXT, rt::k(K + 1512).clone());
    rt::gset(n::G_NEGATIVE_RESULT_TEXT, rt::k(K + 1513).clone());
    rt::gset(n::G_AFTER_A_CLEAR_RESULT_EXERCISE, rt::k(K + 1514).clone());
    rt::gset(n::G_AFTER_A_CLEAR_RESULT_MEDICINE, rt::k(K + 1515).clone());
    rt::gset(n::G_AFTER_A_CLEAR_RESULT_WORK, rt::k(K + 1516).clone());
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G_AFTER_A_CLEAR_RESULT_DRIVING, rt::k(K + 1517).clone());
    rt::gset(n::G_AFTER_A_CLEAR_RESULT_TEXT, rt::k(K + 1518).clone());
    rt::gset(n::G__A_STOPPING_A_MEDICINE, rt::pattern(rt::k(K + 1519), &V::Int(2))?);
    rt::gset(n::G__A_DRIVING_AGAIN, rt::pattern(rt::k(K + 1520 /* \\b(?:driv\\w+|licence|license|dvla)\\b */), &V::Int(2))?);
    rt::gset(n::G__A_SPORT_AGAIN, rt::pattern(rt::k(K + 1521), &V::Int(2))?);
    rt::gset(n::G__A_JOB_AGAIN, rt::pattern(rt::k(K + 1522), &V::Int(2))?);
    rt::gset(n::G__the_permission_for, rt::def(&SIG__the_permission_for, vec![], self::_the_permission_for));
    rt::gset(n::G__RESULT_SAYS_ABNORMAL, rt::pattern(rt::k(K + 1523), &V::Int(0))?);
    rt::gset(n::G__RESULT_SAYS_CLEAR, rt::pattern(rt::k(K + 1524 /* \\b(?:clear|nothing was found|good news)\\b */), &V::Int(0))?);
    rt::gset(n::G__RULES_IT_OUT, rt::pattern(rt::k(K + 1525), &V::Int(2))?);
    rt::gset(n::G__A_TEST_NAME, rt::pattern(rt::k(K + 1526), &V::Int(0))?);
    rt::gset(n::G__A_PERMISSION_ASK, rt::pattern(rt::k(K + 1527), &V::Int(2))?);
    rt::gset(n::G__SOMETHING_TO_GO_BACK_TO, rt::pattern(rt::k(K + 1528), &V::Int(2))?);
    rt::gset(n::G__after_a_clear_result, rt::def(&SIG__after_a_clear_result, vec![], self::_after_a_clear_result));
    rt::gset(n::G__A_CHECKING_THE_RESULT, rt::pattern(rt::k(K + 1529), &V::Int(2))?);
    rt::gset(n::G__a_check_on_a_clear_result, rt::def(&SIG__a_check_on_a_clear_result, vec![], self::_a_check_on_a_clear_result));
    rt::gset(n::G__a_result_reply, rt::def(&SIG__a_result_reply, vec![], self::_a_result_reply));
    rt::gset(n::G__A_FASTING_LENGTH, rt::pattern(rt::k(K + 1530), &V::Int(2))?);
    rt::gset(n::G__A_TEST_THAT_TAKES, rt::pattern(rt::k(K + 1531), &V::Int(2))?);
    rt::gset(n::G__A_BLOOD_TEST_TEXT, rt::k(K + 1532).clone());
    rt::gset(n::G__A_FASTING_BEFORE_A_TEST_TEXT, rt::k(K + 1533).clone());
    rt::gset(n::G__a_blood_test, rt::def(&SIG__a_blood_test, vec![], self::_a_blood_test));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "extend", &[V::list(vec![crate::knowledge::lookup::entry(&[rt::k(K + 1534 /* results-how-long */).clone(), V::tuple(vec![rt::g_checked(n::G__TEST, "_TEST")?, rt::k(K + 1535).clone()]), rt::k(K + 1536).clone(), rt::add(&rt::add(&rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, &rt::g_checked(n::G__CANNOT_SLEEP, "_CANNOT_SLEEP")?)?, rt::k(K + 1537))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1538 /* what-a-scan-is */).clone(), rt::k(K + 1539).clone(), rt::g(n::G__a_scan_reply), rt::add(&rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, rt::k(K + 1540))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1541 /* their-own-results-or-records */).clone(), rt::k(K + 1542).clone(), rt::k(K + 1543).clone(), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, &rt::g_checked(n::G__READING, "_READING")?)?, &rt::g_checked(n::G__A_LUMP_OR_A_RASH, "_A_LUMP_OR_A_RASH")?)?, rt::k(K + 1544))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1545 /* result-came-back-abnormal */).clone(), V::tuple(vec![rt::g_checked(n::G__TEST, "_TEST")?, rt::k(K + 1546).clone()]), rt::g_checked(n::G_ABNORMAL_RESULT_TEXT, "ABNORMAL_RESULT_TEXT")?, rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, &rt::g_checked(n::G__READING, "_READING")?)?, &rt::g_checked(n::G__A_LUMP_OR_A_RASH, "_A_LUMP_OR_A_RASH")?)?, rt::k(K + 1547))?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1548 /* result-came-back-clear */).clone(), V::tuple(vec![rt::g_checked(n::G__TEST, "_TEST")?, rt::k(K + 1549).clone()]), rt::g(n::G__a_result_reply), rt::add(&rt::add(&rt::add(&rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, &rt::g_checked(n::G__READING, "_READING")?)?, &rt::g_checked(n::G__A_LUMP_OR_A_RASH, "_A_LUMP_OR_A_RASH")?)?, rt::k(K + 1550))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1551 /* after-a-clear-result */).clone(), rt::k(K + 1552).clone(), rt::g(n::G__after_a_clear_result), rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1553 /* thats-good-then */).clone(), rt::k(K + 1554).clone(), rt::g(n::G__a_check_on_a_clear_result), rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1555 /* smear-came-back-abnormal */).clone(), rt::k(K + 1556).clone(), rt::k(K + 1557).clone(), rt::add(&rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, rt::k(K + 1558))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1559 /* biopsy-how-long */).clone(), rt::k(K + 1560).clone(), rt::k(K + 1561).clone(), rt::add(&rt::g_checked(n::G__NOT_A_MEDICAL_TEST, "_NOT_A_MEDICAL_TEST")?, rt::k(K + 1562))?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?, crate::knowledge::lookup::entry(&[rt::k(K + 1563 /* a-blood-test */).clone(), rt::k(K + 1564).clone(), rt::g(n::G__a_blood_test), rt::k(K + 1565).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?])], &[])?;
    rt::gset(n::G_LASTS_ASK, rt::k(K + 1566).clone());
    rt::gset(n::G_LASTS_AVOID, rt::k(K + 1567).clone());
    rt::gset(n::G_HOW_LONG_LASTS, rt::k(K + 1568).clone());
    'l403: for x402 in rt::iter(&rt::g_checked(n::G_HOW_LONG_LASTS, "HOW_LONG_LASTS")?)? {
        let w404 = x402;
        let u404 = rt::unpack_star(&w404, 2, 0)?;
        rt::gset(n::G__names, u404[0].clone());
        rt::gset(n::G__reply, u404[1].clone());
        rt::gset(n::G__rest, u404[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::rem(rt::k(K + 1569 /* lasts-%s */), &rt::method(&rt::index(&rt::g_checked(n::G__names, "_names")?, &V::Int(0))?, "replace", &[rt::k(K + 4 /*   */).clone(), rt::k(K + 1461 /* - */).clone()], &[])?)?, V::tuple(vec![rt::g_checked(n::G__names, "_names")?, rt::g_checked(n::G_LASTS_ASK, "LASTS_ASK")?]), rt::g_checked(n::G__reply, "_reply")?, rt::add(&rt::g_checked(n::G_LASTS_AVOID, "LASTS_AVOID")?, &rt::b(B::tuple, &[if rt::truthy(&rt::g_checked(n::G__rest, "_rest")?) { rt::index(&rt::g_checked(n::G__rest, "_rest")?, &V::Int(0))? } else { rt::k(K + 2).clone() }], &[])?)?, V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1570 /* gout */).clone(), rt::k(K + 1571).clone(), rt::k(K + 1572).clone(), rt::k(K + 1573).clone(), V::Int(0), rt::k(K + 1574).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1575 /* norovirus */).clone(), rt::k(K + 1576).clone(), rt::k(K + 1577).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1578).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1579 /* caesarean-recovery */).clone(), rt::k(K + 1580).clone(), rt::k(K + 1581).clone(), rt::k(K + 1582).clone(), V::Int(1), rt::k(K + 1583).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_6() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1584 /* kidney-stone */).clone(), rt::k(K + 1585).clone(), rt::k(K + 1586).clone(), rt::k(K + 1587).clone(), V::Int(0), rt::k(K + 1588).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1589 /* sciatica */).clone(), rt::k(K + 1590).clone(), rt::k(K + 1591).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1592).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__CATARACT_WHAT, rt::k(K + 1593).clone());
    rt::gset(n::G__CATARACT_LENGTH, rt::k(K + 1594).clone());
    rt::gset(n::G__the_cataract_answer, rt::def(&SIG__the_cataract_answer, vec![], self::_the_cataract_answer));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1595 /* cataract */).clone(), rt::k(K + 1596).clone(), rt::g(n::G__the_cataract_answer), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1597).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1598 /* reading-in-dim-light */).clone(), rt::k(K + 1599).clone(), rt::k(K + 1600).clone(), rt::k(K + 1601).clone(), V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1602 /* sepsis */).clone(), rt::k(K + 1603).clone(), rt::k(K + 1604).clone(), rt::k(K + 1605).clone(), V::Int(0), rt::k(K + 1606).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1607 /* meningitis */).clone(), rt::k(K + 1608).clone(), rt::k(K + 1609).clone(), rt::k(K + 1610).clone(), V::Int(0), rt::k(K + 1611).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1612 /* pneumonia */).clone(), rt::k(K + 1613).clone(), rt::k(K + 1614).clone(), rt::k(K + 1615).clone(), V::Int(0), rt::k(K + 1616).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1617 /* stroke */).clone(), rt::k(K + 1618).clone(), rt::k(K + 1619).clone(), rt::k(K + 1620).clone(), V::Int(0), rt::k(K + 1621).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1622 /* ibs */).clone(), rt::k(K + 1623).clone(), rt::k(K + 1624).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1625).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1626 /* diabetes */).clone(), rt::k(K + 1627).clone(), rt::k(K + 1628).clone(), rt::k(K + 1629).clone(), V::Int(0), rt::k(K + 1630).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok({ let o405 = V::Bool(!rt::truthy(&self::_a_high_reading(&[rt::add(&rt::add(&rt::str(&{ let o406 = rt::get(&{ let o408 = v_understood.clone(); if rt::truthy(&o408) { o408 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 6 /* clean */))?; if rt::truthy(&o406) { o406 } else { rt::k(K + 1 /*  */).clone() } }), rt::k(K + 4 /*   */))?, &rt::str(&{ let o409 = rt::get(&{ let o411 = v_understood.clone(); if rt::truthy(&o411) { o411 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 7 /* text */))?; if rt::truthy(&o409) { o409 } else { rt::k(K + 1 /*  */).clone() } }))?])?)); if !rt::truthy(&o405) { o405 } else { rt::call(&self::_not_a_denial_of(&[V::tuple(vec![rt::k(K + 1626 /* diabetes */).clone(), rt::k(K + 1631 /* diabetic */).clone()])])?, &[v_understood.clone()], &[])? } })
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1632 /* epilepsy */).clone(), rt::k(K + 1633).clone(), rt::k(K + 1634).clone(), rt::k(K + 1635).clone(), V::Int(0), rt::k(K + 1636).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_not_a_denial_of(&[V::tuple(vec![rt::k(K + 1632 /* epilepsy */).clone(), rt::k(K + 1637 /* epileptic */).clone()])])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__ASKS_WHETHER_SOMEONE_HAS_IT, rt::pattern(rt::k(K + 1638), &V::Int(0))?);
    rt::gset(n::G__not_a_yes_no_question, rt::def(&SIG__not_a_yes_no_question, vec![], self::_not_a_yes_no_question));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1639 /* coeliac */).clone(), rt::k(K + 1640).clone(), rt::k(K + 1641).clone(), rt::k(K + 1642).clone(), V::Int(1), rt::k(K + 1643).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__not_a_yes_no_question), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1644 /* copd */).clone(), rt::k(K + 1645).clone(), rt::k(K + 1646).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1647).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1648 /* pcos */).clone(), rt::k(K + 1649).clone(), rt::k(K + 1650).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1651).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_7() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1652 /* crohns */).clone(), rt::k(K + 1653).clone(), rt::k(K + 1654).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::k(K + 1655).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1656 /* asthma-condition */).clone(), rt::k(K + 1657).clone(), rt::k(K + 1658).clone(), rt::k(K + 1659).clone(), V::Int(0), rt::k(K + 1660).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), self::_not_a_denial_of(&[V::tuple(vec![rt::k(K + 1025 /* asthma */).clone(), rt::k(K + 1661 /* asthmatic */).clone()])])?, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_NAMED_CONDITIONS, rt::k(K + 1662).clone());
    'l413: for x412 in rt::iter(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?)? {
        rt::gset(n::G__named, x412);
        if rt::contains(&rt::g_checked(n::G_NAMED_CONDITIONS, "NAMED_CONDITIONS")?, &rt::getattr(&rt::g_checked(n::G__named, "_named")?, "id")?)? {
            let w414 = V::Bool(true);
            rt::setattr(&rt::g_checked(n::G__named, "_named")?, "explain", w414)?;
        }
    }
    rt::gset(n::G_PALPITATION_WORDS, rt::k(K + 1663).clone());
    rt::gset(n::G__PALPITATIONS_ANSWER, rt::k(K + 1664).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1665 /* palpitations */).clone(), V::tuple(vec![rt::k(K + 1666).clone(), rt::g_checked(n::G_PALPITATION_WORDS, "PALPITATION_WORDS")?]), rt::g_checked(n::G__PALPITATIONS_ANSWER, "_PALPITATIONS_ANSWER")?, rt::k(K + 1667).clone(), V::Int(0), rt::k(K + 1668).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1669 /* palpitations-word */).clone(), rt::k(K + 1670).clone(), rt::g_checked(n::G__PALPITATIONS_ANSWER, "_PALPITATIONS_ANSWER")?, rt::default(crate::knowledge::lookup::n::G_entry, 3), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__LEGS_JELLY_ANSWER, rt::k(K + 1671).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1672 /* legs-like-jelly */).clone(), rt::k(K + 1673).clone(), rt::g_checked(n::G__LEGS_JELLY_ANSWER, "_LEGS_JELLY_ANSWER")?, rt::k(K + 1674).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__STOMACH_CHURN_ANSWER, rt::k(K + 1675).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1676 /* stomach-churning */).clone(), rt::k(K + 1677).clone(), rt::g_checked(n::G__STOMACH_CHURN_ANSWER, "_STOMACH_CHURN_ANSWER")?, rt::k(K + 1678).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__FEEL_FAINT_ANSWER, rt::k(K + 1679).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1680 /* feel-faint */).clone(), rt::k(K + 1681).clone(), rt::g_checked(n::G__FEEL_FAINT_ANSWER, "_FEEL_FAINT_ANSWER")?, rt::k(K + 1682).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1683 /* a-shiny-patch-on-the-skin */).clone(), rt::k(K + 1684).clone(), rt::k(K + 1685).clone(), rt::k(K + 1686).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1687 /* cant-stop-going-over-it */).clone(), rt::k(K + 1688).clone(), rt::k(K + 1689).clone(), rt::k(K + 1690).clone(), V::Int(2), rt::k(K + 1691).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_HEALTHIER_WANT, rt::k(K + 1692).clone());
    rt::gset(n::G_HEALTHIER_AVOID, rt::k(K + 1693).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1694 /* a-healthier-fortnight */).clone(), V::tuple(vec![rt::k(K + 1695).clone(), rt::g_checked(n::G_HEALTHIER_WANT, "HEALTHIER_WANT")?]), rt::k(K + 1696).clone(), rt::g_checked(n::G_HEALTHIER_AVOID, "HEALTHIER_AVOID")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_DIABETES_WORDS, rt::k(K + 1697).clone());
    rt::gset(n::G_DIABETES_ASK, rt::k(K + 1698).clone());
    rt::gset(n::G_DIABETES_AVOID, rt::k(K + 1699).clone());
    rt::gset(n::G__JUST_TOLD_ROW, crate::knowledge::lookup::entry(&[rt::k(K + 1700 /* just-told-about-diabetes */).clone(), V::tuple(vec![rt::g_checked(n::G_DIABETES_WORDS, "DIABETES_WORDS")?, rt::k(K + 1701).clone()]), rt::k(K + 1702).clone(), rt::g_checked(n::G_DIABETES_AVOID, "DIABETES_AVOID")?, V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?);
    let w415 = V::Bool(true);
    rt::setattr(&rt::g_checked(n::G__JUST_TOLD_ROW, "_JUST_TOLD_ROW")?, "explain", w415)?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[rt::g_checked(n::G__JUST_TOLD_ROW, "_JUST_TOLD_ROW")?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1703 /* smear-test */).clone(), rt::k(K + 1704).clone(), rt::k(K + 1705).clone(), rt::k(K + 1706).clone(), V::Int(1), rt::k(K + 1707).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__A_GASP_FOR_A_THING, rt::pattern(rt::k(K + 1708), &V::Int(0))?);
    rt::gset(n::G__a_gasp_for_a_thing_is_a_thirst, rt::def(&SIG__a_gasp_for_a_thing_is_a_thirst, vec![], self::_a_gasp_for_a_thing_is_a_thirst));
    Ok(())
}

fn init_8() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1709 /* sleep-apnoea */).clone(), rt::k(K + 1710).clone(), rt::k(K + 1711).clone(), rt::k(K + 1712).clone(), V::Int(1), rt::k(K + 1713).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), rt::g(n::G__a_gasp_for_a_thing_is_a_thirst), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1714 /* sleep-apnoea-treatment */).clone(), rt::k(K + 1715).clone(), rt::k(K + 1716).clone(), rt::k(K + 1717).clone(), V::Int(2), rt::k(K + 1718).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), rt::g(n::G__a_gasp_for_a_thing_is_a_thirst), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1719 /* long-sighted */).clone(), rt::k(K + 1720).clone(), rt::k(K + 1721).clone(), rt::k(K + 1722).clone(), V::Int(0), rt::k(K + 1723).clone(), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1724 /* kidney-infection */).clone(), rt::k(K + 1725).clone(), rt::k(K + 1726).clone(), rt::k(K + 1727).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__GROWN_RELATION, rt::k(K + 1728).clone());
    rt::gset(n::G__CHILD_WORD, rt::k(K + 1729).clone());
    rt::gset(n::G__AN_AGE, rt::pattern(rt::k(K + 1730 /* \\b(\\d{1,2})\\s*(?:month|months|yr|yrs|year|years)?\\s*old\\b */), &V::Int(0))?);
    rt::gset(n::G_ADULT_COUGH_REPLY, rt::k(K + 1731).clone());
    rt::gset(n::G__grown_cough, rt::def(&SIG__grown_cough, vec![], self::_grown_cough));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1732 /* a-grown-persons-cough */).clone(), V::tuple(vec![rt::k(K + 162).clone(), rt::g_checked(n::G__GROWN_RELATION, "_GROWN_RELATION")?]), rt::g(n::G__grown_cough), rt::k(K + 1733).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_ALLERGY_WORDS, rt::k(K + 1734).clone());
    rt::gset(n::G_ALLERGY_PETS, rt::k(K + 1735).clone());
    rt::gset(n::G_ALLERGY_NOT, rt::k(K + 1736).clone());
    rt::gset(n::G__PET_AS_SUBJECT, rt::pattern(rt::k(K + 1737), &V::Int(0))?);
    rt::gset(n::G__PET_SYMPTOM, rt::pattern(rt::k(K + 1738 /* sneez|cough|wheez|runny nose|runny eye|sniff|conjunctiv */), &V::Int(0))?);
    rt::gset(n::G__THE_PERSON_IS_REACTING, rt::pattern(rt::k(K + 1739), &V::Int(0))?);
    rt::gset(n::G__the_pet_has_the_symptom, rt::def(&SIG__the_pet_has_the_symptom, vec![], self::_the_pet_has_the_symptom));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1740 /* pet-allergy */).clone(), V::tuple(vec![rt::g_checked(n::G_ALLERGY_WORDS, "ALLERGY_WORDS")?, rt::g_checked(n::G_ALLERGY_PETS, "ALLERGY_PETS")?]), rt::k(K + 1741).clone(), rt::g_checked(n::G_ALLERGY_NOT, "ALLERGY_NOT")?, V::Int(2), rt::g_checked(n::G_ALLERGY_WORDS, "ALLERGY_WORDS")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool(!rt::truthy(&self::_the_pet_has_the_symptom(&[v_understood.clone()])?)))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__FRUIT_TRIGGER, rt::k(K + 1742).clone());
    rt::gset(n::G__FRUIT_ITSELF, V::tuple({ let mut l416: Vec<V> = Vec::new();
    for x417 in rt::iter(&rt::g_checked(n::G__FRUIT_TRIGGER, "_FRUIT_TRIGGER")?)? {
    let v_word = x417;
    if !!rt::contains(rt::k(K + 1743), &v_word)? { continue; }
    l416.push(v_word.clone());
    }
l416 }));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1744 /* fruit-that-itches */).clone(), V::tuple(vec![rt::add(rt::k(K + 1745), &rt::slice(&rt::g_checked(n::G__FRUIT_TRIGGER, "_FRUIT_TRIGGER")?, &V::None, &V::Int(12), &V::None)?)?, rt::add(&rt::g_checked(n::G__FRUIT_TRIGGER, "_FRUIT_TRIGGER")?, rt::k(K + 1746))?]), rt::k(K + 1747).clone(), rt::k(K + 1748).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    Ok(V::Bool({ let mut r418 = false;
    'g418: for x419 in rt::iter(&rt::g(n::G__FRUIT_ITSELF))? {
    let v_word = x419;
    if rt::contains(&rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(&v_understood, "get", &[rt::k(K + 7 /* text */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?, rt::k(K + 4 /*   */))?, &v_word)? { r418 = true; break 'g418; }
    }
r418 }))
}) }, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_CONDITIONS, rt::k(K + 1749).clone());
    rt::gset(n::G__CONDITION_ASKS, rt::k(K + 1750).clone());
    rt::gset(n::G__WHEN_TO_GET_IT, rt::k(K + 1751).clone());
    'l421: for x420 in rt::iter(&rt::g_checked(n::G_CONDITIONS, "CONDITIONS")?)? {
        let w422 = x420;
        let u422 = rt::unpack(&w422, 3)?;
        rt::gset(n::G__condition_id, u422[0].clone());
        rt::gset(n::G__condition_names, u422[1].clone());
        rt::gset(n::G__condition_said, u422[2].clone());
        let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::add(rt::k(K + 1752 /* condition- */), &rt::g_checked(n::G__condition_id, "_condition_id")?)?, V::tuple(vec![rt::g_checked(n::G__condition_names, "_condition_names")?, rt::g_checked(n::G__CONDITION_ASKS, "_CONDITION_ASKS")?]), rt::g_checked(n::G__condition_said, "_condition_said")?, rt::add(&rt::g_checked(n::G_PETS, "PETS")?, &rt::g_checked(n::G__WHEN_TO_GET_IT, "_WHEN_TO_GET_IT")?)?, V::Int(3), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    }
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1753 /* hoarding-is-a-condition */).clone(), rt::k(K + 1754).clone(), rt::k(K + 1755).clone(), rt::k(K + 1756).clone(), V::Int(0), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__TEEN_SAID, rt::pattern(rt::k(K + 1757 /* \\b(?:teenager|teenagers|teenage)\\b */), &V::Int(0))?);
    rt::gset(n::G__ADULT_AGE, rt::pattern(rt::k(K + 1758 /* \\b(?:1[89]|[2-9]\\d)\\s*(?:year|yr)s?[\\s-]*(?:old|young)\\b */), &V::Int(0))?);
    rt::gset(n::G__ADULT_NAMED, rt::pattern(rt::k(K + 1759), &V::Int(0))?);
    rt::gset(n::G__a_younger_child, rt::def(&SIG__a_younger_child, vec![], self::_a_younger_child));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1760 /* child-always-tired */).clone(), rt::k(K + 1761).clone(), rt::k(K + 1762).clone(), rt::k(K + 1763).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G__a_younger_child), rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1764 /* episiotomy */).clone(), rt::k(K + 1765).clone(), rt::k(K + 1766).clone(), rt::k(K + 1767).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

fn init_9() -> R<()> {
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1768 /* doula */).clone(), rt::k(K + 1769).clone(), rt::k(K + 1770).clone(), rt::k(K + 1771).clone(), V::Int(1), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__BLEEDING, rt::k(K + 1772).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1773 /* bleeding-between-periods */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEEDING, "_BLEEDING")?, rt::k(K + 1774).clone()]), rt::k(K + 1775).clone(), rt::k(K + 1776).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1777 /* bleeding-after-sex */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEEDING, "_BLEEDING")?, rt::k(K + 1778).clone()]), rt::k(K + 1779).clone(), rt::k(K + 1780).clone(), V::Int(4), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1781 /* bleeding-in-early-pregnancy */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEEDING, "_BLEEDING")?, rt::k(K + 1782).clone()]), rt::k(K + 1783).clone(), rt::k(K + 1784).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1785 /* bleeding-after-a-miscarriage */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEEDING, "_BLEEDING")?, rt::k(K + 1786).clone()]), rt::k(K + 1787).clone(), rt::k(K + 1788).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1789 /* bleeding-after-the-menopause */).clone(), V::tuple(vec![rt::g_checked(n::G__BLEEDING, "_BLEEDING")?, rt::k(K + 1790).clone()]), rt::k(K + 1791).clone(), rt::k(K + 1792).clone(), V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G_CHILD, rt::k(K + 1793).clone());
    rt::gset(n::G_CHILD_HEADACHE_ASK, rt::k(K + 1794).clone());
    rt::gset(n::G_CHILD_HEADACHE_RECUR, rt::k(K + 1795).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1796 /* child-headache-that-keeps-coming-back */).clone(), V::tuple(vec![rt::g_checked(n::G_CHILD_HEADACHE_ASK, "CHILD_HEADACHE_ASK")?, rt::g_checked(n::G_CHILD, "CHILD")?]), rt::k(K + 1797).clone(), rt::k(K + 1798).clone(), V::Int(5), rt::g_checked(n::G_CHILD_HEADACHE_RECUR, "CHILD_HEADACHE_RECUR")?, rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    rt::gset(n::G__NAMED_CONDITION_AVOID, rt::k(K + 1799).clone());
    rt::gset(n::G__hernia, rt::def(&SIG__hernia, vec![], self::_hernia));
    rt::gset(n::G__A_HERNIA, rt::k(K + 1800).clone());
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1801 /* hernia */).clone(), rt::k(K + 1802).clone(), rt::g(n::G__hernia), rt::add(&rt::g_checked(n::G__NAMED_CONDITION_AVOID, "_NAMED_CONDITION_AVOID")?, rt::k(K + 1803))?, V::Int(2), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(true), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(true), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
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
    Ok(())
}
