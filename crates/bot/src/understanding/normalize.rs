//! Generated from `bot/understanding/normalize.py` by tools/py2rs.py.
//!
//! Normalisation: turn the way people type into ordinary words, once, for every module.
//!
//! The understanding lane owns this file. `normalise(text)` cleans one line:
//!
//! - chat-speak and shorthand ("u", "pls", "idk", "cn u", "wats") become ordinary words;
//! - apostrophes people leave out ("cant", "ive", "whats") are filled back in;
//! - contractions are expanded ("don't" -> "do not"), so a module can match the verb;
//! - obvious typos are corrected with one edit against the common-word lexicon, but only when
//!   the correction is unambiguous: a wrong fix is worse than no fix;
//! - letters people stretch ("sooo", "pleeease") are collapsed;
//! - run-on lines are split into clauses at discourse markers ("anyway", "so", "but"), and the
//!   clause that carries the ask is marked as the focus.
//!
//! It returns a dict; nothing here reads `memory`, so it is safe to call on any line.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 522;
const K: u32 = 74870;

/// Where this module keeps its names.
pub mod n {
    pub const G_itertools: u32 = 40253;
    pub const G_re: u32 = 40254;
    pub const G_unicodedata: u32 = 40255;
    pub const G_lexicon: u32 = 40256;
    pub const G__MEASURE: u32 = 40257;
    pub const G_WORD: u32 = 40258;
    pub const G_SAID_OUT: u32 = 40259;
    pub const G_CHAT_KEPT_AS_TYPED: u32 = 40260;
    pub const G_CHAT_AS_ONE_WORD: u32 = 40261;
    pub const G_RAW_WORD: u32 = 40262;
    pub const G_URGENT_WORDS: u32 = 40263;
    pub const G__ANY_WORD: u32 = 40264;
    pub const G_respell_urgent: u32 = 40265;
    pub const G_CLIPPED_FAMILY: u32 = 40266;
    pub const G__family_put_back: u32 = 40267;
    pub const G__doubles_its_last_letter: u32 = 40268;
    pub const G_VOWEL_SET: u32 = 40269;
    pub const G_VOWEL_SET_OR_Y: u32 = 40270;
    pub const G__drops_a_final_e: u32 = 40271;
    pub const G__keeps_its_e_before_ing: u32 = 40272;
    pub const G__ing_form: u32 = 40273;
    pub const G__inflections: u32 = 40274;
    pub const G__BASE: u32 = 40275;
    pub const G_BASE: u32 = 40276;
    pub const G_LEXICON: u32 = 40277;
    pub const G_COMMON_RANK: u32 = 40278;
    pub const G_ME_FOR_MY_CLOSES: u32 = 40279;
    pub const G_THING_WORDS_BY_LENGTH: u32 = 40280;
    pub const G_THING_WORDS: u32 = 40281;
    pub const G_learn_thing_words: u32 = 40282;
    pub const G_PHRASES: u32 = 40283;
    pub const G_BREAKS: u32 = 40284;
    pub const G_PRONOUN_BASES: u32 = 40285;
    pub const G_ASK_WORDS: u32 = 40286;
    pub const G_WANT_WORDS: u32 = 40287;
    pub const G_WH_WORDS: u32 = 40288;
    pub const G_AUX_WORDS: u32 = 40289;
    pub const G_BE_WORDS: u32 = 40290;
    pub const G_SUBJECT_WORDS: u32 = 40291;
    pub const G_HOW_DEGREE: u32 = 40292;
    pub const G_NO_ASK_AFTER: u32 = 40293;
    pub const G_ASK_NOUNS: u32 = 40294;
    pub const G_REPORTING: u32 = 40295;
    pub const G_COPULAS: u32 = 40296;
    pub const G_NOMINAL_BEFORE_COPULA: u32 = 40297;
    pub const G_DETERMINERS: u32 = 40298;
    pub const G_RELATIVE: u32 = 40299;
    pub const G_RELATIVE_ASKS: u32 = 40300;
    pub const G_FREQUENT: u32 = 40301;
    pub const G_AEIOU: u32 = 40302;
    pub const G_VOWELS: u32 = 40303;
    pub const G__double_variants: u32 = 40304;
    pub const G__a_doubled_letter_typed_once: u32 = 40305;
    pub const G__three_of_a_letter: u32 = 40306;
    pub const G__doubled_letter_words: u32 = 40307;
    pub const G__ie_variants: u32 = 40308;
    pub const G_S_CLUSTERS: u32 = 40309;
    pub const G__missing_vowel: u32 = 40310;
    pub const G__extra_vowel: u32 = 40311;
    pub const G__A_WORDS: u32 = 40312;
    pub const G__a_said_for_an_ending: u32 = 40313;
    pub const G__dropped_letter: u32 = 40314;
    pub const G__an_ing_said_as_n: u32 = 40315;
    pub const G__a_leading_h: u32 = 40316;
    pub const G_E_KEPT_WORDS: u32 = 40317;
    pub const G__e_kept_before_ing: u32 = 40318;
    pub const G__swapped_pair: u32 = 40319;
    pub const G__two_letters_the_wrong_way_round: u32 = 40320;
    pub const G_NO_SWAP_TO: u32 = 40321;
    pub const G__A_WORD_THE_BOT_WRITES: u32 = 40322;
    pub const G__words_the_bot_writes: u32 = 40323;
    pub const G__a_word_the_bot_writes: u32 = 40324;
    pub const G__bones: u32 = 40325;
    pub const G__longest_consonant_run: u32 = 40326;
    pub const G_URGENT_BONES: u32 = 40327;
    pub const G__an_emergency_word_left_out: u32 = 40328;
    pub const G_NAME_FRAMES: u32 = 40329;
    pub const G_CHAT_NAMES: u32 = 40330;
    pub const G_NAME_ROLL: u32 = 40331;
    pub const G_NAME_CALLS: u32 = 40332;
    pub const G__a_name_slot: u32 = 40333;
    pub const G__dropped_g: u32 = 40334;
    pub const G_STOPPED_TH_STEMS: u32 = 40335;
    pub const G__stopped_th: u32 = 40336;
    pub const G_SHION_WORDS: u32 = 40337;
    pub const G__shun_variant: u32 = 40338;
    pub const G_F_TYPED_FOR_TH: u32 = 40339;
    pub const G__said_with_an_f: u32 = 40340;
    pub const G_A_THING_TYPED_AS_A_LITTLE_WORD: u32 = 40341;
    pub const G_A_THING_GOES_AFTER: u32 = 40342;
    pub const G__said_with_an_f_anywhere: u32 = 40343;
    pub const G__a_thing_where_a_thing_goes: u32 = 40344;
    pub const G__missing_e: u32 = 40345;
    pub const G__short_double: u32 = 40346;
    pub const G__one_letter_apart: u32 = 40347;
    pub const G_CORE_VERBS: u32 = 40348;
    pub const G_AFTER_A_VERB: u32 = 40349;
    pub const G_BEFORE_A_VERB: u32 = 40350;
    pub const G__one_letter_wrong: u32 = 40351;
    pub const G__a_word_the_reading_knows: u32 = 40352;
    pub const G__known_word: u32 = 40353;
    pub const G__stems_of: u32 = 40354;
    pub const G__a_thing_a_letter_short: u32 = 40355;
    pub const G__a_core_verb_typed_wrong: u32 = 40356;
    pub const G__its_vowels_typed_wrong: u32 = 40357;
    pub const G__near_a_part: u32 = 40358;
    pub const G_PART_REACH: u32 = 40359;
    pub const G_A_SIDE: u32 = 40360;
    pub const G_ABOUT_THE_FORM: u32 = 40361;
    pub const G_FINDING_A_TEAM: u32 = 40362;
    pub const G__a_game_named_another_way: u32 = 40363;
    pub const G__parts_that_hurt: u32 = 40364;
    pub const G__where_a_state_stands: u32 = 40365;
    pub const G_CAUSES_A_STATE: u32 = 40366;
    pub const G_OBJECT_PRONOUN: u32 = 40367;
    pub const G_PHRASE_MEASURES: u32 = 40368;
    pub const G_TIMES_A_STATE: u32 = 40369;
    pub const G_AFTER_A_TIME: u32 = 40370;
    pub const G__ends_a_state: u32 = 40371;
    pub const G__opens_a_state: u32 = 40372;
    pub const G__a_measure_spelt_wrong: u32 = 40373;
    pub const G__measures_a_state: u32 = 40374;
    pub const G__a_letter_typed_twice: u32 = 40375;
    pub const G_INTRODUCING_A_PERSON: u32 = 40376;
    pub const G_INTRODUCING_AFTER: u32 = 40377;
    pub const G__an_introduction: u32 = 40378;
    pub const G_STATES_OF_A_PERSON: u32 = 40379;
    pub const G__a_letter_wrong_in_a_state: u32 = 40380;
    pub const G__a_letter_apart: u32 = 40381;
    pub const G__near_a_feeling: u32 = 40382;
    pub const G__a_consonant_left_out_of_an_ing_word: u32 = 40383;
    pub const G__the_state_is_the_whole_frame: u32 = 40384;
    pub const G_the_feeling_two_letters_are_gone_from: u32 = 40385;
    pub const G__two_letters_out: u32 = 40386;
    pub const G__feeling_without_its_ending: u32 = 40387;
    pub const G_reads_as_a_feeling: u32 = 40388;
    pub const G__a_vowel_left_out_of_a_state: u32 = 40389;
    pub const G__one_vowel_less: u32 = 40390;
    pub const G_reads_as_a_sound: u32 = 40391;
    pub const G_repaired_tokens: u32 = 40392;
    pub const G_spelled: u32 = 40393;
    pub const G__unsays_the_word: u32 = 40394;
    pub const G__a_word_of_the_bots: u32 = 40395;
    pub const G_fix_typo: u32 = 40396;
    pub const G_OPENERS: u32 = 40397;
    pub const G_WH_OPENERS: u32 = 40398;
    pub const G__slip: u32 = 40399;
    pub const G_fix_opener: u32 = 40400;
    pub const G__plain_word: u32 = 40401;
    pub const G__repair_openers: u32 = 40402;
    pub const G__four_spells_for: u32 = 40403;
    pub const G__collapse: u32 = 40404;
    pub const G__apostrophe: u32 = 40405;
    pub const G_DIGIT_WORDS: u32 = 40406;
    pub const G_BEFORE_WORD: u32 = 40407;
    pub const G_BEFORE_VERB: u32 = 40408;
    pub const G_FOR_A: u32 = 40409;
    pub const G_FOR_OBJECT: u32 = 40410;
    pub const G_FOR_MEAL: u32 = 40411;
    pub const G_BE_VERBS: u32 = 40412;
    pub const G_TOO_A: u32 = 40413;
    pub const G_TOO_AFTER: u32 = 40414;
    pub const G_TO_AFTER: u32 = 40415;
    pub const G_A_NEGATION_BEFORE: u32 = 40416;
    pub const G_TOO_A_GRADED: u32 = 40417;
    pub const G_OPERATORS: u32 = 40418;
    pub const G_COUNTS: u32 = 40419;
    pub const G_COUNT_UNITS: u32 = 40420;
    pub const G_COMPOUND_HEADS: u32 = 40421;
    pub const G_COMPOUND_TAILS: u32 = 40422;
    pub const G_NOT_COUNTED_AFTER: u32 = 40423;
    pub const G_NOT_A_COMPOUND_HEAD: u32 = 40424;
    pub const G_NOT_A_COMPOUND_TAIL: u32 = 40425;
    pub const G__counts_a_compound: u32 = 40426;
    pub const G_A_LABEL_BEFORE: u32 = 40427;
    pub const G_NUMBERS_BEFORE: u32 = 40428;
    pub const G__counts_a_thing: u32 = 40429;
    pub const G__digit_word: u32 = 40430;
    pub const G_REPEAT_ONCE: u32 = 40431;
    pub const G_REPEAT_ONCE_SUBJECTS: u32 = 40432;
    pub const G__once_only: u32 = 40433;
    pub const G_AUX_OPENS: u32 = 40434;
    pub const G_DROPPED_SUBJECT_AUX: u32 = 40435;
    pub const G__SUBJECTS: u32 = 40436;
    pub const G__PREDICATE_ONLY: u32 = 40437;
    pub const G__A_STATE_OF_THE_PERSON: u32 = 40438;
    pub const G__SUBJECTLESS_AUX: u32 = 40439;
    pub const G__STATE_FILLER: u32 = 40440;
    pub const G__STATE_TAIL: u32 = 40441;
    pub const G__SUBJECTLESS_ONLY: u32 = 40442;
    pub const G__HAVE_NEGATIONS: u32 = 40443;
    pub const G__HAVE_PARTICIPLES: u32 = 40444;
    pub const G__HAVE_THING: u32 = 40445;
    pub const G__HAVE_ASKING: u32 = 40446;
    pub const G__AFTER_PARTICIPLE: u32 = 40447;
    pub const G_opens_without_subject: u32 = 40448;
    pub const G__only_leaders_before: u32 = 40449;
    pub const G__lookahead: u32 = 40450;
    pub const G_subject_missing: u32 = 40451;
    pub const G__opener_is: u32 = 40452;
    pub const G_CAUSE_A_SUBJECT_FOLLOWS: u32 = 40453;
    pub const G_CAUSE_A_CLAUSE_VERB: u32 = 40454;
    pub const G_CAUSE_BEFORE_A_NOUN: u32 = 40455;
    pub const G_CAUSE_BEFORE_A_VERB: u32 = 40456;
    pub const G_CAUSE_A_DEMONSTRATIVE: u32 = 40457;
    pub const G__cause_in_place_is_the_verb: u32 = 40458;
    pub const G__token: u32 = 40459;
    pub const G_ONE_WORD_FOODS: u32 = 40460;
    pub const G__one_word_food: u32 = 40461;
    pub const G_JOINED_WORDS: u32 = 40462;
    pub const G__joined_words: u32 = 40463;
    pub const G__z_for_s: u32 = 40464;
    pub const G__ache_for_aike: u32 = 40465;
    pub const G_SPLIT_CONTRACTION: u32 = 40466;
    pub const G_SPLIT_NOT: u32 = 40467;
    pub const G_NOT_WORDS: u32 = 40468;
    pub const G__a_contraction_typed_with_a_space: u32 = 40469;
    pub const G_UP_TOO_ASKS: u32 = 40470;
    pub const G_HEART_MEASURES: u32 = 40471;
    pub const G_HEART_FEELINGS: u32 = 40472;
    pub const G_HEART_SAID_AS_A_FEELING: u32 = 40473;
    pub const G_SAID_AS_A_FEELING: u32 = 40474;
    pub const G_SAID_IT: u32 = 40475;
    pub const G__the_ask_said_plainer: u32 = 40476;
    pub const G__A_CLOSING_WORD: u32 = 40477;
    pub const G__A_HEAD_IN_THE_IDIOM: u32 = 40478;
    pub const G__A_CLIPPED_HEAD: u32 = 40479;
    pub const G__me_for_my_pass: u32 = 40480;
    pub const G__phrase_pass: u32 = 40481;
    pub const G_PUNCT_BREAK: u32 = 40482;
    pub const G_SENTENCE_END: u32 = 40483;
    pub const G_TOKEN: u32 = 40484;
    pub const G_THOUSANDS: u32 = 40485;
    pub const G_THOUSANDS_SAID_WITH_A_SPACE: u32 = 40486;
    pub const G_CURRENCY_SIGNS: u32 = 40487;
    pub const G_CURRENCY_SIGN: u32 = 40488;
    pub const G_CURRENCY_FACTOR: u32 = 40489;
    pub const G__the_figure: u32 = 40490;
    pub const G__a_sign_is_a_word: u32 = 40491;
    pub const G_NOT_A_THING: u32 = 40492;
    pub const G_AFTER_A_THING: u32 = 40493;
    pub const G_BEFORE_A_THING: u32 = 40494;
    pub const G_BEFORE_A_PREPOSITION: u32 = 40495;
    pub const G_NOT_A_THING_ENDING: u32 = 40496;
    pub const G_LONG_ENOUGH_TO_BE_A_VERB: u32 = 40497;
    pub const G_ING_THINGS: u32 = 40498;
    pub const G_DOING_NOT_THING: u32 = 40499;
    pub const G__is_doing_something: u32 = 40500;
    pub const G_KIN: u32 = 40501;
    pub const G_NOT_A_THING_AFTER: u32 = 40502;
    pub const G_TIME_WORDS: u32 = 40503;
    pub const G_PLACE_WORDS: u32 = 40504;
    pub const G_NOT_A_THING_PAIR: u32 = 40505;
    pub const G_OWNING_VERBS: u32 = 40506;
    pub const G_ASKS_WHOSE: u32 = 40507;
    pub const G_possessive_me: u32 = 40508;
    pub const G_SUN_WORDS: u32 = 40509;
    pub const G_OWNING_A_PERSON: u32 = 40510;
    pub const G_SON_VERBS: u32 = 40511;
    pub const G_a_son_not_the_sun: u32 = 40512;
    pub const G_LOOSE_FOR_LOSE: u32 = 40513;
    pub const G_THE_LOSING: u32 = 40514;
    pub const G_BEFORE_THE_LOSING: u32 = 40515;
    pub const G_A_PART_THE_PAIN_IS_IN: u32 = 40516;
    pub const G_A_GLASS_OR_A_PAN: u32 = 40517;
    pub const G_A_PART_A_PERSON_OWNS: u32 = 40518;
    pub const G_A_PAIN_WORD: u32 = 40519;
    pub const G_A_KEEPING_A_THING: u32 = 40520;
    pub const G_THE_HEART_SAID_THE_OTHER_WAY: u32 = 40521;
    pub const G_A_CHOKE_SAID_THE_OTHER_WAY: u32 = 40522;
    pub const G_A_THING_WORN: u32 = 40523;
    pub const G_A_STATE_YOU_CAN_FEEL: u32 = 40524;
    pub const G_A_COPULA: u32 = 40525;
    pub const G_BEFORE_A_JOB: u32 = 40526;
    pub const G_A_JOB: u32 = 40527;
    pub const G_A_TIME_TO_LEAVE: u32 = 40528;
    pub const G__a_slip_that_is_a_word: u32 = 40529;
    pub const G_loose_is_lose: u32 = 40530;
    pub const G_DIGIT_AS_WORD: u32 = 40531;
    pub const G_MOTION_BEFORE: u32 = 40532;
    pub const G_DEMONSTRATIVE: u32 = 40533;
    pub const G_A_PERIOD_FOLLOWS: u32 = 40534;
    pub const G_A_WORD_CAN_FOLLOW: u32 = 40535;
    pub const G_KNOW_SUBJECT: u32 = 40536;
    pub const G_NOT_BEFORE_KNOW: u32 = 40537;
    pub const G_A_VERB_CAN_FOLLOW: u32 = 40538;
    pub const G_BE_FORMS: u32 = 40539;
    pub const G_HAVE_FORMS: u32 = 40540;
    pub const G_MODAL_FORMS: u32 = 40541;
    pub const G_LEFT_OFF_CONTRACTION: u32 = 40542;
    pub const G_CONTRACTION_NEXT: u32 = 40543;
    pub const G_PLURAL_SUBJECTS: u32 = 40544;
    pub const G_THIRD_PERSON: u32 = 40545;
    pub const G_PERSON_WORDS: u32 = 40546;
    pub const G_PERSON_PREPS: u32 = 40547;
    pub const G_HOW_FOLLOWS: u32 = 40548;
    pub const G_BEEN_WORDS: u32 = 40549;
    pub const G_BEEN_SUBJECT: u32 = 40550;
    pub const G_THING_POSSESSIVES: u32 = 40551;
    pub const G_IN_NOUNS: u32 = 40552;
    pub const G_BIN_CONTAINERS: u32 = 40553;
    pub const G__the_thing_has_been: u32 = 40554;
    pub const G__is_person: u32 = 40555;
    pub const G__plain_chat: u32 = 40556;
    pub const G__spells_a_helper: u32 = 40557;
    pub const G__is_be: u32 = 40558;
    pub const G_IRREGULAR_PARTICIPLES: u32 = 40559;
    pub const G__is_participle: u32 = 40560;
    pub const G_KIN_SINGULAR: u32 = 40561;
    pub const G_KIN_HAS: u32 = 40562;
    pub const G_KIN_IS: u32 = 40563;
    pub const G_KIN_FILLERS: u32 = 40564;
    pub const G_CAN_FOLLOW_A_VERB: u32 = 40565;
    pub const G__a_gerund_reads_as_a_verb: u32 = 40566;
    pub const G__kin_needs_a_helper: u32 = 40567;
    pub const G_FAMILY_SHRT: u32 = 40568;
    pub const G_SHRT_THINGS: u32 = 40569;
    pub const G_POSSESSIVES: u32 = 40570;
    pub const G__family_short: u32 = 40571;
    pub const G_PERIOD_COUNTS: u32 = 40572;
    pub const G_CLIPPED_UNITS: u32 = 40573;
    pub const G_CLIPPED_THINGS: u32 = 40574;
    pub const G_THING_AFTER: u32 = 40575;
    pub const G_THING_JOIN: u32 = 40576;
    pub const G_THING_PLACE_AFTER: u32 = 40577;
    pub const G_THING_DETERMINER: u32 = 40578;
    pub const G_THING_PLACE_WORDS: u32 = 40579;
    pub const G_THING_SUBJECT: u32 = 40580;
    pub const G_A_COUNT: u32 = 40581;
    pub const G__counts_a_period: u32 = 40582;
    pub const G__is_a_count: u32 = 40583;
    pub const G_A_PARTS_OF_A_PERIOD: u32 = 40584;
    pub const G_HR_IS_THE_DEPARTMENT_AFTER: u32 = 40585;
    pub const G__hr_is_the_department: u32 = 40586;
    pub const G__says_one: u32 = 40587;
    pub const G_NOT_BEFORE_A_NOUN: u32 = 40588;
    pub const G__is_a_thing_here: u32 = 40589;
    pub const G__clipped_thing: u32 = 40590;
    pub const G__is_before_a_noun: u32 = 40591;
    pub const G__is_said_of_a_person: u32 = 40592;
    pub const G__is_possessive: u32 = 40593;
    pub const G_A_FEELING_CAN_BE_FOLLOWED: u32 = 40594;
    pub const G_BEFORE_A_FEELING: u32 = 40595;
    pub const G__sounds_like_a_feeling: u32 = 40596;
    pub const G_AINT_FORMS: u32 = 40597;
    pub const G_HAS_SUBJECT: u32 = 40598;
    pub const G_AINT_PLURAL: u32 = 40599;
    pub const G_MISSING_E_AFTER: u32 = 40600;
    pub const G_PAST_AS_PARTICIPLE: u32 = 40601;
    pub const G_HV_SUBJECTS: u32 = 40602;
    pub const G_HV_HELPERS: u32 = 40603;
    pub const G_FIRST_PERSON_BE: u32 = 40604;
    pub const G_AMOUNT_BEFORE_A_STATE: u32 = 40605;
    pub const G_BE_BEFORE_A_STATE: u32 = 40606;
    pub const G_THIRD_PERSON_BE: u32 = 40607;
    pub const G_BARE_TO: u32 = 40608;
    pub const G_DETERMINER_IN_FRONT: u32 = 40609;
    pub const G_POSSESSIVE_IN_FRONT: u32 = 40610;
    pub const G_AFTER_A_STATE: u32 = 40611;
    pub const G_A_STATE_THEN_A_TIME: u32 = 40612;
    pub const G__WERE_STATE: u32 = 40613;
    pub const G__WERE_ARE: u32 = 40614;
    pub const G__WERE_DOING: u32 = 40615;
    pub const G__AFTER_A_DOING: u32 = 40616;
    pub const G__WERE_PLACE: u32 = 40617;
    pub const G__WERE_IN_THE_PAST: u32 = 40618;
    pub const G__AFTER_A_LEAD_IN_SUBJECT: u32 = 40619;
    pub const G__WERE_LEAD_IN: u32 = 40620;
    pub const G__A_QUESTION_VERB: u32 = 40621;
    pub const G__were_for_another_word: u32 = 40622;
    pub const G__a_doing: u32 = 40623;
    pub const G_UP_TO_SPELLINGS: u32 = 40624;
    pub const G_WHAT_ARE_YOU_SPELLINGS: u32 = 40625;
    pub const G_WHAT_ARE_YOU_AFTER: u32 = 40626;
    pub const G_LETTER_C_IS_SEE: u32 = 40627;
    pub const G_UP_TO_LEADS: u32 = 40628;
    pub const G_UP_TO_TAGS: u32 = 40629;
    pub const G_GLUED_LEFT: u32 = 40630;
    pub const G_GLUED_RIGHT: u32 = 40631;
    pub const G_GLUED_COLLAPSE: u32 = 40632;
    pub const G_GLUED_DO: u32 = 40633;
    pub const G_GLUED_AFTER_A_DO: u32 = 40634;
    pub const G__a_doubtful_split: u32 = 40635;
    pub const G_I_GLUED: u32 = 40636;
    pub const G_A_PRONOUN_GLUED: u32 = 40637;
    pub const G_A_PRONOUN_STATE: u32 = 40638;
    pub const G__PLACES_SAID_WHOLE: u32 = 40639;
    pub const G__a_place_said_whole: u32 = 40640;
    pub const G__a_pronoun_said_together: u32 = 40641;
    pub const G__a_state_typed_onto_im: u32 = 40642;
    pub const G__glued_words: u32 = 40643;
    pub const G_MRS_IS_THE_WIFE: u32 = 40644;
    pub const G__the_mrs_is_the_wife: u32 = 40645;
    pub const G__SUBJECT_SAID: u32 = 40646;
    pub const G__chat_words_said_out: u32 = 40647;
    pub const G_HELLO_SAID_SHORT: u32 = 40648;
    pub const G_HELLO_TAIL: u32 = 40649;
    pub const G__a_hello_said_short: u32 = 40650;
    pub const G__glued_said_apart: u32 = 40651;
    pub const G_RUN_ON_OPENERS: u32 = 40652;
    pub const G_RUN_ON_SELF: u32 = 40653;
    pub const G_RUN_ON_MINE: u32 = 40654;
    pub const G_RUN_ON_WORDS: u32 = 40655;
    pub const G_RUN_ON_PEOPLE: u32 = 40656;
    pub const G_RUN_ON_SELF_LONGEST: u32 = 40657;
    pub const G_RUN_ON_SHORTEST: u32 = 40658;
    pub const G_RUN_ON_LAST_PIECES: u32 = 40659;
    pub const G__said_run_on: u32 = 40660;
    pub const G__a_run_and_what_surrounds_it: u32 = 40661;
    pub const G__typed_without_spaces: u32 = 40662;
    pub const G_APOSTROPHE_TAILS: u32 = 40663;
    pub const G_APOSTROPHE_BASES: u32 = 40664;
    pub const G_APOSTROPHE_NOT: u32 = 40665;
    pub const G__the_said_apart_forms: u32 = 40666;
    pub const G__the_ways_a_word_is_typed_apart: u32 = 40667;
    pub const G_SAID_APART_FORMS: u32 = 40668;
    pub const G_SAID_APART: u32 = 40669;
    pub const G_A_LETTER_AFTER: u32 = 40670;
    pub const G__said_apart: u32 = 40671;
    pub const G_said_apart: u32 = 40672;
    pub const G_SOLFEGE: u32 = 40673;
    pub const G_MI_IS_ME_AFTER: u32 = 40674;
    pub const G_MI_IS_ME_BEFORE: u32 = 40675;
    pub const G_MI_IS_A_NAME_AFTER: u32 = 40676;
    pub const G_MI_BACK_VERBS: u32 = 40677;
    pub const G_ILL_GOES_ON: u32 = 40678;
    pub const G__ill_is_i_will_going: u32 = 40679;
    pub const G__an_ill_that_is_i_will: u32 = 40680;
    pub const G__left_off_contraction: u32 = 40681;
    pub const G_ONE_OF_A_KIND: u32 = 40682;
    pub const G_ONE_PART_AFTER: u32 = 40683;
    pub const G__one_of_the_parts: u32 = 40684;
    pub const G_VEGGIES_AFTER: u32 = 40685;
    pub const G_WEARS_AFTER: u32 = 40686;
    pub const G__wers_word: u32 = 40687;
    pub const G_SUM_THE_NOUN: u32 = 40688;
    pub const G_SUM_STAYS_AFTER: u32 = 40689;
    pub const G__sum_word: u32 = 40690;
    pub const G__positional_word: u32 = 40691;
    pub const G_YOU_ARE_AFTER: u32 = 40692;
    pub const G__join_chat_digits: u32 = 40693;
    pub const G__SPACED_RUN: u32 = 40694;
    pub const G__said_apart_as_one_word: u32 = 40695;
    pub const G__SPACED_PIECE: u32 = 40696;
    pub const G__said_apart_as_one: u32 = 40697;
    pub const G_DOCS_VISIT: u32 = 40698;
    pub const G_DOCS_PAPER: u32 = 40699;
    pub const G_DOCS_SCREEN: u32 = 40700;
    pub const G_DOCS_ON: u32 = 40701;
    pub const G__docs_on_a_screen: u32 = 40702;
    pub const G_MEAL_WORDS: u32 = 40703;
    pub const G_FOOD_SLOT_LEAD: u32 = 40704;
    pub const G_NOT_A_MEAL_TYPO: u32 = 40705;
    pub const G_TIME_AFTER_MEAL: u32 = 40706;
    pub const G__near_a_meal: u32 = 40707;
    pub const G__a_meal_word_misspelt: u32 = 40708;
    pub const G__docs_doctor: u32 = 40709;
    pub const G_ONE_RELATION: u32 = 40710;
    pub const G_HAS_FORMS: u32 = 40711;
    pub const G_ONE_RELATION_VERBS: u32 = 40712;
    pub const G_SORE_IN_FRONT: u32 = 40713;
    pub const G_SORE_FILLERS: u32 = 40714;
    pub const G_SORE_PARTS: u32 = 40715;
    pub const G_a_sor_bit_is_sore: u32 = 40716;
    pub const G__one_relation_says: u32 = 40717;
    pub const G__ask_start: u32 = 40718;
    pub const G_WH_QUANTIFIERS: u32 = 40719;
    pub const G_NOT_IN_A_QUESTION_PHRASE: u32 = 40720;
    pub const G_AFTER_AN_INVERTED_AUX: u32 = 40721;
    pub const G__a_word_between_the_ask_and_its_aux: u32 = 40722;
    pub const G__inverted_ask: u32 = 40723;
    pub const G__reported: u32 = 40724;
    pub const G__split_ask: u32 = 40725;
    pub const G_CLAUSE_OPENERS: u32 = 40726;
    pub const G__opens_clause: u32 = 40727;
    pub const G_HAS_AFTER: u32 = 40728;
    pub const G_HAS_SUBJECTS: u32 = 40729;
    pub const G__says_has: u32 = 40730;
    pub const G__clauses: u32 = 40731;
    pub const G_LEADERS: u32 = 40732;
    pub const G_LIKE_STARTS_A_CLAUSE: u32 = 40733;
    pub const G__a_leading_like_is_a_filler: u32 = 40734;
    pub const G_EXCLAIMED_AFTER_A_QUESTION: u32 = 40735;
    pub const G_EXCLAMATION_OPENS: u32 = 40736;
    pub const G_EXCLAMATION_PHRASE: u32 = 40737;
    pub const G__EXCLAMATION_SUBJECTS: u32 = 40738;
    pub const G_without_a_leading_exclamation: u32 = 40739;
    pub const G__an_exclamation_in_front: u32 = 40740;
    pub const G__an_exclamation_is_not_a_thing: u32 = 40741;
    pub const G_strip_leaders: u32 = 40742;
    pub const G__LEADER_WORD: u32 = 40743;
    pub const G_without_leaders: u32 = 40744;
    pub const G__PLACE_STOP: u32 = 40745;
    pub const G__PLACE_LEADS: u32 = 40746;
    pub const G__WH_QUESTIONS: u32 = 40747;
    pub const G__clause_stop: u32 = 40748;
    pub const G_background_clause: u32 = 40749;
    pub const G_REASON_STARTS: u32 = 40750;
    pub const G_reason_positions: u32 = 40751;
    pub const G_background_positions: u32 = 40752;
    pub const G__the_measure_clause: u32 = 40753;
    pub const G__asking: u32 = 40754;
    pub const G__focus: u32 = 40755;
    pub const G_LETTERS: u32 = 40756;
    pub const G__unaccent: u32 = 40757;
    pub const G__INTENSIFIER: u32 = 40758;
    pub const G_WH_INTENSIFIER: u32 = 40759;
    pub const G_WH_INTENSIFIER_LINE: u32 = 40760;
    pub const G_WH_ANY: u32 = 40761;
    pub const G_intensifier_positions: u32 = 40762;
    pub const G__TYPED_SURPRISE: u32 = 40763;
    pub const G__the_surprise_typed: u32 = 40764;
    pub const G__without_the_intensifier: u32 = 40765;
    pub const G__A_CLIP: u32 = 40766;
    pub const G__a_clip_kept_only_with_its_cue: u32 = 40767;
    pub const G__fix_auxiliaries: u32 = 40768;
    pub const G_TAG_WORDS: u32 = 40769;
    pub const G_TAG_PLEASE: u32 = 40770;
    pub const G_TAG_THANKS: u32 = 40771;
    pub const G_TAG_QUESTION_LEADS: u32 = 40772;
    pub const G_TAG_GUARD_BEFORE: u32 = 40773;
    pub const G_CHANGE_OF_SUBJECT: u32 = 40774;
    pub const G__change_of_subject_off: u32 = 40775;
    pub const G__without_a_tag_at_the_end: u32 = 40776;
    pub const G_SPELLING_ASK: u32 = 40777;
    pub const G_SPELLING_ENDINGS: u32 = 40778;
    pub const G__spellings_of_one_word: u32 = 40779;
    pub const G_NAMED_LETTER: u32 = 40780;
    pub const G__names_a_letter_beside_a_slip: u32 = 40781;
    pub const G__A_SHORT_WORD_IS_NAMED_BEFORE: u32 = 40782;
    pub const G__A_SHORT_WORD_IS_NAMED_AFTER: u32 = 40783;
    pub const G__a_short_word_named: u32 = 40784;
    pub const G__asks_the_spelling: u32 = 40785;
    pub const G_DAY_NAMED: u32 = 40786;
    pub const G_OWNER_WITHOUT_THE_DAY: u32 = 40787;
    pub const G_TAIL_OF_A_DAY: u32 = 40788;
    pub const G_CAN_NOT: u32 = 40789;
    pub const G__can_not_as_one_word: u32 = 40790;
    pub const G__the_day_left_out: u32 = 40791;
    pub const G_A_NUMBER_OF_SOMEONES_DAY: u32 = 40792;
    pub const G_NOT_MY_OWN_DAY: u32 = 40793;
    pub const G__a_day_named_as_not_mine: u32 = 40794;
    pub const G__KEEPING_PLACES: u32 = 40795;
    pub const G__KEPT_THINGS: u32 = 40796;
    pub const G__DAY_WORDS: u32 = 40797;
    pub const G__KEPT_ALREADY: u32 = 40798;
    pub const G__SMALL_NUMBERS: u32 = 40799;
    pub const G__NUMBER_SHAPE: u32 = 40800;
    pub const G__a_number: u32 = 40801;
    pub const G__kept_for: u32 = 40802;
    pub const G__only_doubles_a_letter: u32 = 40803;
    pub const G_normalise: u32 = 40804;
    pub const G_SICK_AS_FEELING: u32 = 40805;
    pub const G__FEELING_WORD: u32 = 40806;
    pub const G_FEELING_BEFORE_SICK: u32 = 40807;
    pub const G__the_feeling_word: u32 = 40808;
    pub const G_without_the_figure_of_speech: u32 = 40809;
    pub const G_SUGAR_LEVEL: u32 = 40810;
    pub const G_SUGAR_AFTER_ROSE: u32 = 40811;
    pub const G_SUGAR_PRICE: u32 = 40812;
    pub const G_SUGAR_PRICE_SHAPE: u32 = 40813;
    pub const G_SUGAR_FIRST_PERSON: u32 = 40814;
    pub const G_BAD_SAYING: u32 = 40815;
    pub const G_BAD_WORD: u32 = 40816;
    pub const G_PART_THAT_IS_BAD: u32 = 40817;
    pub const G_THE_ODD_PLURALS: u32 = 40818;
    pub const G__the_part_that_is_bad: u32 = 40819;
    pub const G__the_part_that_hurts: u32 = 40820;
    pub const G__the_sugar_that_is_blood: u32 = 40821;
    pub const G_glued_words: u32 = 40822;
}


/// The line as typed, with only a misspelt emergency word put right and nothing else moved.
///
/// The reading has `norm_text`, but that splits clauses and drops the punctuation, and the
/// safety module matches apostrophes ("can't breathe") and one line, so it cannot read it.
/// This keeps the line as it was typed, word for word, and only puts back a word from the
/// curated emergency table: "my son swalowed a coin" -> "my son swallowed a coin". Nothing
/// else in the line is touched, so a module that reads it sees exactly what it read before
/// for every line that is not an emergency with a misspelt word in it.
///
/// The one other thing put back is a family word clipped to its initials, because that is a
/// word the reading knows and the module cannot: "my dd fell off the slide" was answered with
/// the falls answer for an older person, and "my daughter fell off the slide" gets the two
/// questions a child's fall needs. The clipped word is only read after a possessive, and only
/// when the word after it does not make it a thing of that name ("my ds wont charge" is still
/// the console), which is the same guard the reading puts on it.
pub fn respell_urgent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_fixes = V::Undef;
    let mut v_put = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::truthy(&v_text)) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_fixes = rt::g(crate::understanding::lexicon::n::G_URGENT_MISSPELLINGS);
    v_put = { static SIG: rt::Sig = rt::Sig { name: "put", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_fixes = v_fixes.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_fix = V::Undef;
    let mut v_guessed = V::Undef;
    let mut v_keep = V::Undef;
    v_word = rt::method(&v_match, "group", &[V::Int(0)], &[])?;
    v_fix = rt::get(&v_fixes, &rt::lower(&v_word)?)?;
    if !rt::truthy(&v_fix) {
        v_guessed = self::fix_typo(&[rt::lower(&v_word)?])?;
        return Ok(if rt::contains(&rt::g(n::G_URGENT_WORDS), &v_guessed)? { v_guessed.clone() } else { v_word.clone() });
    }
    v_keep = rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?;
    return Ok(if rt::truthy(&v_keep) { rt::method(&v_fix, "capitalize", &[], &[])? } else { v_fix.clone() });
}) };
    return Ok(rt::method(&rt::g(n::G_CLIPPED_FAMILY), "sub", &[rt::g(n::G__family_put_back), rt::method(&rt::g(n::G__ANY_WORD), "sub", &[v_put.clone(), v_text.clone()], &[])?], &[])?);
}
static SIG_respell_urgent: rt::Sig = rt::Sig { name: "respell_urgent", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The clipped family word read as the word it stands for, or the match left as it was.
pub fn _family_put_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_after = V::Undef;
    let mut v_after_after = V::Undef;
    let mut v_family = V::Undef;
    v_rest = rt::split(&{ let o1 = rt::method(&v_match, "group", &[rt::k(K + 1 /* rest */).clone()], &[])?; if rt::truthy(&o1) { o1 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_after = if rt::truthy(&v_rest) { rt::lower(&rt::index(&v_rest, &V::Int(0))?)? } else { V::None };
    v_after_after = if rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? { rt::lower(&rt::index(&v_rest, &V::Int(1))?)? } else { V::None };
    v_family = self::_family_short(&[rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 2 /* word */).clone()], &[])?)?, rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 3 /* owner */).clone()], &[])?)?, v_after.clone(), v_after_after.clone()])?;
    if !rt::truthy(&v_family) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok(rt::add(&rt::add(&rt::add(&rt::method(&v_match, "group", &[rt::k(K + 3 /* owner */).clone()], &[])?, rt::k(K + 4 /*   */))?, &rt::method(rt::k(K + 4 /*   */), "join", &[v_family.clone()], &[])?)?, &{ let o2 = rt::method(&v_match, "group", &[rt::k(K + 1 /* rest */).clone()], &[])?; if rt::truthy(&o2) { o2 } else { rt::k(K + 0 /*  */).clone() } })?);
}
static SIG__family_put_back: rt::Sig = rt::Sig { name: "_family_put_back", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// "get" gives "getting" and "throb" gives "throbbing": a one-beat word that ends in a
/// consonant after a single vowel writes that consonant twice before -ing and -ed.
///
/// Only the last syllable matters to English, and this has no way to hear the stress, so it
/// asks for a word of one beat - "visit" and "open" are left alone, and so are words that end
/// in a letter English never doubles ("fix", "play", "snow").
pub fn _doubles_its_last_letter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(rt::k(K + 5 /* aeiou */), &rt::index(&v_word, &V::Int(-3))?)? || !rt::contains(rt::k(K + 5 /* aeiou */), &rt::index(&v_word, &V::Int(-2))?)? || rt::contains(rt::k(K + 6 /* aeiouwxy */), &rt::index(&v_word, &V::Int(-1))?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::eq(&V::int(rt::len(&rt::b(B::re_findall, &[rt::k(K + 7 /* [aeiou]+ */).clone(), v_word.clone()], &[])?)?), &V::Int(1))));
}
static SIG__doubles_its_last_letter: rt::Sig = rt::Sig { name: "_doubles_its_last_letter", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True for a word that loses its last e before an ending: "move" is "moving", "moved".
///
/// Every word that ends in a silent e drops it before -ed and -er, so "agree" is "agreed",
/// "free" is "freed", "eye" is "eyed" and "dye" is "dyed"; a word ending in "ee" keeps both
/// letters only before -ing. That is the one ending the letter before the e is the whole
/// question for ("seeing", "agreeing", "freeing"), and it is named in _keeps_its_e_before_ing:
/// there is no rule in English that hears it.
pub fn _drops_a_final_e(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok({ let o3 = rt::method(&v_word, "endswith", &[rt::k(K + 8 /* e */).clone()], &[])?; if !rt::truthy(&o3) { o3 } else { V::Bool(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) } });
}
static SIG__drops_a_final_e: rt::Sig = rt::Sig { name: "_drops_a_final_e", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True for a word whose "ee", "ye" or "oe" keeps both letters before -ing.
pub fn _keeps_its_e_before_ing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok({ let o4 = V::Bool(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?); if !rt::truthy(&o4) { o4 } else { rt::method(&v_word, "endswith", &[rt::k(K + 9).clone()], &[])? } });
}
static SIG__keeps_its_e_before_ing: rt::Sig = rt::Sig { name: "_keeps_its_e_before_ing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The -ing form of a word that ends in an e: "moving", "agreeing", "eyeing".
pub fn _ing_form(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(if rt::truthy(&self::_keeps_its_e_before_ing(&[v_word.clone()])?) { rt::add(&v_word, rt::k(K + 10 /* ing */))? } else { rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 10 /* ing */))? });
}
static SIG__ing_form: rt::Sig = rt::Sig { name: "_ing_form", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The everyday forms of a word, so 'likes' and 'jeans' are not 'typos'.
pub fn _inflections(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_y_for_i = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
        return Ok(v_out.clone());
    }
    v_y_for_i = { let o5 = rt::method(&v_word, "endswith", &[rt::k(K + 11 /* y */).clone()], &[])?; if !rt::truthy(&o5) { o5 } else { V::Bool(!rt::contains(&rt::g(n::G_VOWEL_SET), &rt::index(&v_word, &V::Int(-2))?)?) } };
    let _ = rt::method(&v_out, "add", &[rt::add(&v_word, rt::k(K + 12 /* ly */))?], &[])?;
    if !rt::truthy(&v_y_for_i) {
        let _ = rt::method(&v_out, "add", &[rt::add(&v_word, rt::k(K + 13 /* s */))?], &[])?;
    }
    if rt::truthy(&self::_doubles_its_last_letter(&[v_word.clone()])?) {
        let _ = rt::method(&v_out, "update", &[V::tuple(vec![rt::add(&rt::add(&v_word, &rt::index(&v_word, &V::Int(-1))?)?, rt::k(K + 10 /* ing */))?, rt::add(&rt::add(&v_word, &rt::index(&v_word, &V::Int(-1))?)?, rt::k(K + 14 /* ed */))?, rt::add(&rt::add(&v_word, &rt::index(&v_word, &V::Int(-1))?)?, rt::k(K + 15 /* er */))?])], &[])?;
    } else {
        if rt::truthy(&self::_drops_a_final_e(&[v_word.clone()])?) {
            let _ = rt::method(&v_out, "update", &[V::tuple(vec![self::_ing_form(&[v_word.clone()])?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 14 /* ed */))?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 15 /* er */))?])], &[])?;
        } else {
            let _ = rt::method(&v_out, "add", &[rt::add(&v_word, rt::k(K + 10 /* ing */))?], &[])?;
            if !rt::truthy(&v_y_for_i) {
                let _ = rt::method(&v_out, "update", &[V::tuple(vec![rt::add(&v_word, rt::k(K + 14 /* ed */))?, rt::add(&v_word, rt::k(K + 15 /* er */))?])], &[])?;
            }
        }
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 8 /* e */).clone()], &[])?) {
        let _ = rt::method(&v_out, "update", &[V::tuple(vec![rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 10 /* ing */))?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 14 /* ed */))?])], &[])?;
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 11 /* y */).clone()], &[])?) {
        let _ = rt::method(&v_out, "update", &[V::tuple(vec![rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 16 /* ies */))?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 17 /* ied */))?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 18 /* ier */))?])], &[])?;
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) {
        let _ = rt::method(&v_out, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__inflections: rt::Sig = rt::Sig { name: "_inflections", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Keep the vocabulary the topics answer for, so a thing typed a letter short is read.
pub fn learn_thing_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_word = V::Undef;
    'l7: for x6 in rt::iter(&v_words)? {
        v_word = x6;
        if (rt::isa(&v_word, &[B::str]) && rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) {
            let _ = rt::method(&rt::g(n::G_THING_WORDS), "add", &[v_word.clone()], &[])?;
            let _ = rt::method(&rt::method(&rt::g(n::G_THING_WORDS_BY_LENGTH), "setdefault", &[V::int(rt::len(&v_word)?), rt::b(B::set, &[], &[])?], &[])?, "add", &[v_word.clone()], &[])?;
        }
    }
    Ok(V::None)
}
static SIG_learn_thing_words: rt::Sig = rt::Sig { name: "learn_thing_words", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Words one doubled-letter change away ("recomend" -> "recommend", "untill" -> "until").
pub fn _double_variants(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_i = V::Undef;
    let mut v_char = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l9: for x8 in rt::iter(&rt::b(B::enumerate, &[v_word.clone()], &[])?)? {
        let w10 = x8;
        let u10 = rt::unpack(&w10, 2)?;
        v_i = u10[0].clone();
        v_char = u10[1].clone();
        if rt::contains(&rt::add(&rt::g(n::G_VOWELS), rt::k(K + 11 /* y */))?, &v_char)? {
            continue 'l9;
        }
        if (rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_word)?))? && rt::eq(&rt::index(&v_word, &rt::add(&v_i, &V::Int(1))?)?, &v_char)) {
            let _ = rt::method(&v_out, "add", &[rt::add(&rt::slice(&v_word, &V::None, &v_i, &V::None)?, &rt::slice(&v_word, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)?], &[])?;
        } else {
            let _ = rt::method(&v_out, "add", &[rt::add(&rt::add(&rt::slice(&v_word, &V::None, &v_i, &V::None)?, &v_char)?, &rt::slice(&v_word, &v_i, &V::None, &V::None)?)?], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__double_variants: rt::Sig = rt::Sig { name: "_double_variants", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Words made by writing one of this word's letters twice: "wek" -> "week".
///
/// The vowel is left out of `_double_variants` because most of the time it is the consonant
/// that doubles ("recomend"), and a doubled vowel is rarer still - but "wek", "kep" and "cok"
/// are the same slip, and a vowel is what the writer left one of.
pub fn _a_doubled_letter_typed_once(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_i = V::Undef;
    let mut v_char = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l12: for x11 in rt::iter(&rt::b(B::enumerate, &[v_word.clone()], &[])?)? {
        let w13 = x11;
        let u13 = rt::unpack(&w13, 2)?;
        v_i = u13[0].clone();
        v_char = u13[1].clone();
        if rt::truthy(&rt::method(&v_char, "isalpha", &[], &[])?) {
            let _ = rt::method(&v_out, "add", &[rt::add(&rt::add(&rt::slice(&v_word, &V::None, &v_i, &V::None)?, &v_char)?, &rt::slice(&v_word, &v_i, &V::None, &V::None)?)?], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__a_doubled_letter_typed_once: rt::Sig = rt::Sig { name: "_a_doubled_letter_typed_once", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether one letter runs three times together, which no English word does.
///
/// The lexicon works a word's endings out, so a word that already ends in the letter an
/// ending opens with comes back with three of them: "tell" + "ly" is "tellly", "full" + "ly"
/// is "fullly". Nobody types those, so three together is the mark of a word the endings made
/// rather than a word, and a spelling is never bent towards one.
pub fn _three_of_a_letter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool({ let mut r14 = false;
    'g14: for x15 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_word)?), &V::Int(2))?], &[])?)? {
    let v_at = x15;
    if { let c16_0 = rt::index(&v_word, &v_at)?; let c16_1 = rt::index(&v_word, &rt::add(&v_at, &V::Int(1))?)?; rt::eq(&c16_0, &c16_1) && { let c16_2 = rt::index(&v_word, &rt::add(&v_at, &V::Int(2))?)?; rt::eq(&c16_1, &c16_2) } } { r14 = true; break 'g14; }
    }
r14 }));
}
static SIG__three_of_a_letter: rt::Sig = rt::Sig { name: "_three_of_a_letter", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words a doubled letter would make of this one, and that the lexicon knows.
///
/// Only for a word the lexicon does not have: an ending of a word is a word of its own
/// ("planed" is not "planned"), and the lexicon's "mattres" is a plural rule run backwards
/// off "mattress", so a candidate that is a word only because a word ending in -ss lost an s
/// is not a word at all. That guard is what stops "matres" being read as "mattres".
pub fn _doubled_letter_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::contains(&rt::g(n::G_LEXICON), &v_word)? {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l17: Vec<V> = Vec::new();
    for x18 in rt::iter(&self::_a_doubled_letter_typed_once(&[v_word.clone()])?)? {
    let v_w = x18;
    if !((rt::contains(&rt::g(n::G_BASE), &v_w)? || (rt::contains(&rt::g(n::G_LEXICON), &v_w)? && !rt::contains(&rt::g(n::G_BASE), &rt::add(&v_w, rt::k(K + 13 /* s */))?)?)) && !rt::truthy(&self::_three_of_a_letter(&[v_w.clone()])?)) { continue; }
    l17.push(v_w.clone());
    }
l17 }));
}
static SIG__doubled_letter_words: rt::Sig = rt::Sig { name: "_doubled_letter_words", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Words one ie/ei swap away ("recieve" -> "receive").
pub fn _ie_variants(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_other = V::Undef;
    let mut v_start = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l20: for x19 in rt::iter(rt::k(K + 19))? {
        let w21 = x19;
        let u21 = rt::unpack(&w21, 2)?;
        v_pair = u21[0].clone();
        v_other = u21[1].clone();
        v_start = rt::method(&v_word, "find", &[v_pair.clone()], &[])?;
        'l22: loop {
            if !!rt::eq(&v_start, &V::Int(-1)) { break 'l22; }
            let _ = rt::method(&v_out, "add", &[rt::add(&rt::add(&rt::slice(&v_word, &V::None, &v_start, &V::None)?, &v_other)?, &rt::slice(&v_word, &rt::add(&v_start, &V::Int(2))?, &V::None, &V::None)?)?], &[])?;
            v_start = rt::method(&v_word, "find", &[v_pair.clone(), rt::add(&v_start, &V::Int(1))?], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__ie_variants: rt::Sig = rt::Sig { name: "_ie_variants", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words a vowel left out of the middle of a long word would make: "daughtr" ->
/// "daughter", "brthday" -> "birthday", "bicycl" -> "bicycle".
///
/// A vowel is the letter people leave out of the middle of a word they are typing fast, and
/// none of the repairs the reader already has can put one back. The new vowel has to sit in a
/// cluster of three or more consonants ("daughtr" has "ghtr", "brthday" has "brth"), because
/// that is the shape English does not have and the vowel is the sound that is missing from it.
/// Two consonants are every sound a word needs ("martin", "statin", "toast") and a cluster
/// that opens with an s is English of its own ("street", "sprint"), so a vowel is never put
/// there; that is what keeps a name a name and a drug a drug.
///
/// Only a word of five letters or more is tried, and only one the lexicon does not know, so a
/// real word is never touched: below five there is no room left for a misspelt word to be told
/// from a real one ("thnks" is "thanks"; "thnk" is a keystroke and a word). The caller keeps
/// the repair only when exactly one word of the lexicon fits.
pub fn _missing_vowel(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_i = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_cluster = V::Undef;
    let mut v_vowel = V::Undef;
    let mut v_candidate = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)?) {
        return Ok(rt::k(K + 20).clone());
    }
    v_out = rt::b(B::set, &[], &[])?;
    'l24: for x23 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::add(&V::int(rt::len(&v_word)?), &V::Int(1))?], &[])?)? {
        v_i = x23;
        v_start = v_i.clone();
        'l25: loop {
            if !(rt::gt(&v_start, &V::Int(0))? && !rt::contains(&rt::g(n::G_VOWELS), &rt::index(&v_word, &rt::sub(&v_start, &V::Int(1))?)?)?) { break 'l25; }
            let z26 = V::Int(1);
            rt::isub(&mut v_start, &z26)?;
        }
        v_end = v_i.clone();
        'l27: loop {
            if !(rt::lt(&v_end, &V::int(rt::len(&v_word)?))? && !rt::contains(&rt::g(n::G_VOWELS), &rt::index(&v_word, &v_end)?)?) { break 'l27; }
            let z28 = V::Int(1);
            rt::iadd(&mut v_end, &z28)?;
        }
        v_cluster = rt::slice(&v_word, &v_start, &v_end, &V::None)?;
        if (rt::lt(&V::int(rt::len(&v_cluster)?), &V::Int(3))? || (rt::eq_str(&rt::index(&v_cluster, &V::Int(0))?, "s") && rt::contains(&rt::g(n::G_S_CLUSTERS), &rt::index(&v_cluster, &V::Int(1))?)?)) {
            continue 'l24;
        }
        'l30: for x29 in rt::iter(&rt::g(n::G_VOWELS))? {
            v_vowel = x29;
            v_candidate = rt::add(&rt::add(&rt::slice(&v_word, &V::None, &v_i, &V::None)?, &v_vowel)?, &rt::slice(&v_word, &v_i, &V::None, &V::None)?)?;
            if rt::contains(&rt::g(n::G_BASE), &v_candidate)? {
                let _ = rt::method(&v_out, "add", &[v_candidate.clone()], &[])?;
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG__missing_vowel: rt::Sig = rt::Sig { name: "_missing_vowel", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words a vowel typed next to another vowel would make: "radiatior" -> "radiator".
///
/// People adding a vowel where two already meet ("ie", "ei", "io", "ue") is the one extra
/// letter worth undoing: "radiatior", "cookeing". Only a long word is tried, because the
/// short ones this would bend are words in their own right ("seing" is one letter from "sing",
/// "seizing" from "sizing"), the last letter is never taken, because it is what makes
/// "breathe" a verb and "breath" a noun, and only an e or an i is removed, which is what
/// people insert. The caller keeps only the candidates the lexicon knows, and only when
/// exactly one fits.
pub fn _extra_vowel(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_i = V::Undef;
    let mut v_char = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    if rt::lt(&V::int(rt::len(&v_word)?), &V::Int(8))? {
        return Ok(rt::k(K + 20).clone());
    }
    v_out = rt::b(B::set, &[], &[])?;
    'l32: for x31 in rt::iter(&rt::b(B::enumerate, &[v_word.clone()], &[])?)? {
        let w33 = x31;
        let u33 = rt::unpack(&w33, 2)?;
        v_i = u33[0].clone();
        v_char = u33[1].clone();
        if (!rt::contains(rt::k(K + 21 /* ei */), &v_char)? || rt::eq(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_word)?))) {
            continue 'l32;
        }
        v_before = if rt::truthy(&v_i) { rt::index(&v_word, &rt::sub(&v_i, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
        v_after = rt::index(&v_word, &rt::add(&v_i, &V::Int(1))?)?;
        if (rt::contains(&rt::g(n::G_VOWELS), &v_before)? || rt::contains(&rt::g(n::G_VOWELS), &v_after)?) {
            let _ = rt::method(&v_out, "add", &[rt::add(&rt::slice(&v_word, &V::None, &v_i, &V::None)?, &rt::slice(&v_word, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)?], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__extra_vowel: rt::Sig = rt::Sig { name: "_extra_vowel", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words an -er, -or, -ar or -ow said as a would make: "propa" -> "proper", "winda" -> "window".
///
/// A last syllable nobody stresses comes out as an a when people write the way they talk
/// ("propa", "showa", "brotha", "plumba", "docta", "simila", "winda", "narra"), and none of
/// those is a word, so the lexicon can say what was meant: "my winda wont shut" was read as a
/// line about nothing while the word spelled right gets the window answer. Only a word of four
/// letters or more that ends in an a after a consonant is tried, so a real word ending in an a
/// ("sofa", "pizza", "idea") never reaches the guess - it is in the lexicon and fix_typo stops
/// there - and the few real words that are not are held below.
pub fn _a_said_for_an_ending(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_stem = V::Undef;
    let mut v_plural = V::Undef;
    if rt::contains(&rt::g(n::G__A_WORDS), &v_word)? {
        return Ok(rt::k(K + 20).clone());
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 22 /* as */).clone()], &[])?) && rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))?) {
        let p34_0 = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
        let p34_1 = rt::k(K + 13 /* s */).clone();
        v_stem = p34_0;
        v_plural = p34_1;
    } else {
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 23 /* a */).clone()], &[])?) && rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
            let p35_0 = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
            let p35_1 = rt::k(K + 0 /*  */).clone();
            v_stem = p35_0;
            v_plural = p35_1;
        } else {
            return Ok(rt::k(K + 20).clone());
        }
    }
    if rt::contains(&rt::g(n::G_VOWELS), &rt::slice(&v_stem, &V::Int(-1), &V::None, &V::None)?)? {
        return Ok(rt::k(K + 20).clone());
    }
    return Ok(V::tuple({ let mut l36: Vec<V> = Vec::new();
    for x37 in rt::iter(rt::k(K + 24))? {
    let v_ending = x37;
    l36.push(rt::add(&rt::add(&v_stem, &v_ending)?, &v_plural)?);
    }
l36 }));
}
static SIG__a_said_for_an_ending: rt::Sig = rt::Sig { name: "_a_said_for_an_ending", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words a missing w would make: "kno" -> "know", "thro" -> "throw", "shado" -> "shadow".
///
/// Only a w is put back. It is the letter people leave out of a word and never hear missing
/// ("know", "throw", "shadow", "answer"), so the repair cannot turn a real word into another
/// one the way a general dropped letter can; the caller keeps only the candidates the lexicon
/// knows, which is what makes "kno" safe.
///
/// A word with a w already in it keeps one: "the windo wont shut" was read as a word the reader
/// did not know, so the window that will not shut was answered "Right. What have you tried so
/// far?" instead of the card. The w people leave off the end is the same w wherever the other
/// one sits, and the candidate still has to be a word of the lexicon, so the guard is on the
/// letter the repair would add rather than on the word ("window", "willow").
pub fn _dropped_letter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 25 /* w */).clone()], &[])?)) {
        return Ok(rt::k(K + 20).clone());
    }
    return Ok(V::tuple(vec![rt::add(&v_word, rt::k(K + 25 /* w */))?]));
}
static SIG__dropped_letter: rt::Sig = rt::Sig { name: "_dropped_letter", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The -ing form typed with the i and the g both gone: "gettn" -> "getting".
///
/// A word ending in three letters that are all consonants and the last of them an n is an -ing
/// with nothing left of the ending but the n: "forgettn", "gettn", "sittn", "chattn". The shape
/// is what makes it safe - no English word ends that way, because a syllable needs a vowel - so
/// a word that has one in its last three letters ("basin", "satin", "salmon") is left alone
/// even when it is not in the lexicon, and one the lexicon holds is never reached at all.
///
/// The verb under it may double its last letter ("get" -> "getting", "sit" -> "sitting"), so
/// both spellings are tried and the caller keeps the one the lexicon knows.
pub fn _an_ing_said_as_n(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_stem = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_known = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))? || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 26 /* n */).clone()], &[])?) || rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)?) {
        return Ok(V::None);
    }
    if { let mut r38 = false;
    'g38: for x39 in rt::iter(&rt::slice(&v_word, &V::Int(-3), &V::Int(-1), &V::None)?)? {
    let v_char = x39;
    if rt::contains(&rt::g(n::G_VOWELS), &v_char)? { r38 = true; break 'g38; }
    }
r38 } {
        return Ok(V::None);
    }
    v_stem = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    v_forms = V::list(vec![rt::add(&v_stem, rt::k(K + 10 /* ing */))?]);
    if (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(1))? && rt::eq(&rt::index(&v_stem, &V::Int(-1))?, &rt::index(&v_stem, &V::Int(-2))?)) {
        let _ = rt::method(&v_forms, "append", &[rt::add(&rt::add(&rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?, &rt::index(&v_stem, &V::Int(-1))?)?, rt::k(K + 10 /* ing */))?], &[])?;
    }
    v_known = V::set({ let mut t40 = rt::Set::default();
    for x41 in rt::iter(&v_forms)? {
    let v_form = x41;
    if !rt::contains(&rt::g(n::G_LEXICON), &v_form)? { continue; }
    let y40 = v_form.clone();
    rt::set_put(&mut t40, y40)?;
    }
t40 });
    if rt::eq(&V::int(rt::len(&v_known)?), &V::Int(1)) {
        return Ok(rt::method(&v_known, "pop", &[], &[])?);
    }
    return Ok(V::None);
}
static SIG__an_ing_said_as_n: rt::Sig = rt::Sig { name: "_an_ing_said_as_n", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The word an h put back on the front would make: "eadache" -> "headache", "eart" -> "heart".
///
/// An h at the front of a word is the letter people say and never hear, so it is the one that
/// goes missing when somebody types the way they talk: "iv got a bad eadache", "my eart is
/// racing", "the ouse is freezing", "i need an ospital". Only the front is tried, only a word
/// that opens on a vowel, and the caller keeps only candidates the lexicon knows - which is what
/// makes it safe: "eadache" is one letter from "earache" as well, and that repair reached the
/// earache card, so the h is the shorter path to the word the line is about. A word the lexicon
/// holds never arrives here ("edge", "and", "am" are words), and a word of three letters is
/// left alone because "ed" and "ed" are not a slip of anything the bot should answer with.
pub fn _a_leading_h(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::contains(rt::k(K + 5 /* aeiou */), &rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?)?) {
        return Ok(rt::k(K + 20).clone());
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_BASE), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)?) {
        return Ok(rt::k(K + 20).clone());
    }
    return Ok(V::tuple(vec![rt::add(rt::k(K + 27 /* h */), &v_word)?]));
}
static SIG__a_leading_h: rt::Sig = rt::Sig { name: "_a_leading_h", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The word an e kept before -ing would make: "moveing" -> "moving", "takeing" -> "taking".
///
/// A verb that ends in an e drops it before the ending, and a fast typist writes it anyway.
/// Only this ending is tried, because it is the one where the letter before the e decides
/// whether the e stays ("seeing", "freeing", "canoeing" all keep it) and that is a rule the
/// reader cannot hear - so the candidate has to be a word the lexicon knows and it has to be
/// the only one. The four real words that do keep the e are named above.
pub fn _e_kept_before_ing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_shorter = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(6))? || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 28 /* eing */).clone()], &[])?) || rt::contains(&rt::g(n::G_E_KEPT_WORDS), &v_word)?) {
        return Ok(rt::k(K + 20).clone());
    }
    v_shorter = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-4), &V::None)?, rt::k(K + 10 /* ing */))?;
    return Ok(if rt::contains(&rt::g(n::G_LEXICON), &v_shorter)? { V::tuple(vec![v_shorter.clone()]) } else { rt::k(K + 20).clone() });
}
static SIG__e_kept_before_ing: rt::Sig = rt::Sig { name: "_e_kept_before_ing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words swapping two letters typed the wrong way round would make, or ().
///
/// "collasped" is "collapsed" with the p and the s the wrong way round, and that is how a word
/// comes out when two keys are hit in the wrong order. Only a long word is tried, and the caller
/// keeps the candidates the vocabulary knows and only one of them: "trail"/"trial" and
/// "form"/"from" are both real words, so they never reach here, and a word with two fittings is
/// left alone. Five letters is the floor, the same as the vowel reader's: "hpone" is "phone",
/// and a word the bot's own answers write is not a slip at all.
pub fn _swapped_pair(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_at = V::Undef;
    let mut v_pair = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))? || rt::truthy(&self::_a_word_the_bot_writes(&[v_word.clone()])?)) {
        return Ok(rt::k(K + 20).clone());
    }
    v_out = rt::b(B::set, &[], &[])?;
    'l43: for x42 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_word)?), &V::Int(1))?], &[])?)? {
        v_at = x42;
        v_pair = rt::slice(&v_word, &v_at, &rt::add(&v_at, &V::Int(2))?, &V::None)?;
        if (rt::lt(&V::int(rt::len(&v_pair)?), &V::Int(2))? || rt::eq(&rt::index(&v_pair, &V::Int(0))?, &rt::index(&v_pair, &V::Int(1))?)) {
            continue 'l43;
        }
        if (rt::contains(&rt::g(n::G_VOWELS), &rt::index(&v_pair, &V::Int(0))?)? || rt::contains(&rt::g(n::G_VOWELS), &rt::index(&v_pair, &V::Int(1))?)?) {
            continue 'l43;
        }
        let _ = rt::method(&v_out, "add", &[rt::add(&rt::add(&rt::add(&rt::slice(&v_word, &V::None, &v_at, &V::None)?, &rt::index(&v_word, &rt::add(&v_at, &V::Int(1))?)?)?, &rt::index(&v_word, &v_at)?)?, &rt::slice(&v_word, &rt::add(&v_at, &V::Int(2))?, &V::None, &V::None)?)?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__swapped_pair: rt::Sig = rt::Sig { name: "_swapped_pair", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words swapping two letters typed the wrong way round would make, vowels included:
/// "brithday" -> "birthday", "cra" -> "car", "aeg" -> "age", "paekd" is not one.
///
/// This is the same slip `_swapped_pair` reads, without its two limits: that one wants a long
/// word and two consonants, because in a real word a vowel pair is how one word becomes
/// another ("form" is not "from", "trail" is not "trial"). Neither limit is needed when the
/// typed word is not a word at all, which is what this is for: a person typing fast puts two
/// keys down in the wrong order, and half the time one of them is a vowel ("brithday",
/// "taht", "hte", "aeg"). Everything the lexicon holds is left alone, and the caller keeps the
/// repair only when exactly one word fits, so a slip with two readings ("cra" is one swap from
/// "car" and from "arc") is left as it was typed.
pub fn _two_letters_the_wrong_way_round(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_at = V::Undef;
    let mut v_pair = V::Undef;
    let mut v_made = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::truthy(&self::_a_word_the_bot_writes(&[v_word.clone()])?)) {
        return Ok(rt::k(K + 20).clone());
    }
    v_out = rt::b(B::set, &[], &[])?;
    'l45: for x44 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_word)?), &V::Int(1))?], &[])?)? {
        v_at = x44;
        v_pair = rt::slice(&v_word, &v_at, &rt::add(&v_at, &V::Int(2))?, &V::None)?;
        if rt::eq(&rt::index(&v_pair, &V::Int(0))?, &rt::index(&v_pair, &V::Int(1))?) {
            continue 'l45;
        }
        if rt::eq(&V::Bool(rt::contains(&rt::g(n::G_VOWELS), &rt::index(&v_pair, &V::Int(0))?)?), &V::Bool(rt::contains(&rt::g(n::G_VOWELS), &rt::index(&v_pair, &V::Int(1))?)?)) {
            continue 'l45;
        }
        v_made = rt::add(&rt::add(&rt::add(&rt::slice(&v_word, &V::None, &v_at, &V::None)?, &rt::index(&v_pair, &V::Int(1))?)?, &rt::index(&v_pair, &V::Int(0))?)?, &rt::slice(&v_word, &rt::add(&v_at, &V::Int(2))?, &V::None, &V::None)?)?;
        if !rt::contains(&rt::g(n::G_NO_SWAP_TO), &v_made)? {
            let _ = rt::method(&v_out, "add", &[v_made.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__two_letters_the_wrong_way_round: rt::Sig = rt::Sig { name: "_two_letters_the_wrong_way_round", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every word the knowledge base's own keys and answers use, worked out once.
///
/// The guard on a swapped pair is "only read a word the reader does not know as a word", and
/// LEXICON cannot answer that on its own: it is the base words and the forms made from them, not
/// a dictionary, so "stain", "order", "paper", "spilt" and "matters" are not in it and each is
/// one swap from a word it does hold ("satin", "roder", "apper", "split", "mattres"). Read that
/// way, the reader bent 138 of the deck's own lines.
///
/// The knowledge base cannot make that mistake: its keys and answers are written by the bot, so
/// every word in them is well spelled by construction - the same reasoning `tools/typo_scan.py`
/// gives for scanning them. Asking it is a lazy import because the answer modules import it
/// anyway, and the result is held: one build a process, about a second, and nothing after that.
pub fn _words_the_bot_writes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_field = V::Undef;
    let mut v_value = V::Undef;
    let mut v_text = V::Undef;
    let mut v__ = V::Undef;
    let mut v_known = V::Undef;
    if rt::is_none(&rt::g(n::G__A_WORD_THE_BOT_WRITES)) {
        v_words = rt::b(B::set, &[], &[])?;
        let r46: Result<(), rt::Exc> = 't46: {
            let _ = rt::tr!('t46, rt::import_from(crate::knowledge::ID, "entries"));
            let _ = rt::tr!('t46, rt::import_from(crate::knowledge::ID, "lookup"));
            'l48: for x47 in rt::tr!('t46, rt::iter(&rt::tr!('t46, crate::knowledge::entries(&[])))) {
                v_entry = x47;
                'l50: for x49 in rt::tr!('t46, rt::iter(rt::k(K + 29))) {
                    v_field = x49;
                    v_value = rt::tr!('t46, rt::b(B::getattr_, &[v_entry.clone(), v_field.clone(), rt::k(K + 0 /*  */).clone()], &[]));
                    'l52: for x51 in rt::tr!('t46, rt::iter(&if rt::isa(&v_value, &[B::list, B::tuple, B::set]) { v_value.clone() } else { V::list(vec![v_value.clone()]) })) {
                        v_text = x51;
                        if rt::isa(&v_text, &[B::str]) {
                            let _ = rt::tr!('t46, rt::method(&v_words, "update", &[rt::tr!('t46, crate::knowledge::lookup::tokens(&[v_text.clone()]))], &[]));
                        }
                    }
                }
            }
            let w53 = rt::tr!('t46, crate::knowledge::lookup::_vocabulary(&[rt::tr!('t46, crate::knowledge::entries(&[]))]));
            let u53 = rt::tr!('t46, rt::unpack(&w53, 3));
            v__ = u53[0].clone();
            v__ = u53[1].clone();
            v_known = u53[2].clone();
            let _ = rt::tr!('t46, rt::method(&v_words, "update", &[rt::generator({ let mut l54: Vec<V> = Vec::new();
            for x55 in rt::tr!('t46, rt::iter(&v_known)) {
            let v_word = x55;
            if !rt::isa(&v_word, &[B::str]) { continue; }
            l54.push(v_word.clone());
            }
l54 })], &[]));
            Ok(())
        };
        if let Err(e46) = r46 {
            {
            }
        }
        rt::gset(n::G__A_WORD_THE_BOT_WRITES, rt::freeze({ let mut t56 = rt::Set::default();
        for x57 in rt::iter(&v_words)? {
        let v_word = x57;
        if !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) { continue; }
        let y56 = rt::lower(&v_word)?;
        rt::set_put(&mut t56, y56)?;
        }
t56 }));
    }
    return Ok(rt::g(n::G__A_WORD_THE_BOT_WRITES));
}
static SIG__words_the_bot_writes: rt::Sig = rt::Sig { name: "_words_the_bot_writes", params: &[], positional: 0, vararg: false, kwarg: false };

/// Whether the knowledge base writes this word as it stands, so it is not a slip.
pub fn _a_word_the_bot_writes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (rt::contains(&rt::g(crate::understanding::lexicon::n::G_TYPED_WORDS), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&self::_words_the_bot_writes(&[])?, &v_word)?));
}
static SIG__a_word_the_bot_writes: rt::Sig = rt::Sig { name: "_a_word_the_bot_writes", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The consonants of a word, in order: "collapsed" and "collpsd" are both "cllpsd".
pub fn _bones(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::join(rt::k(K + 0 /*  */), { let mut l58: Vec<V> = Vec::new();
    for x59 in rt::iter(&v_word)? {
    let v_char = x59;
    if !!rt::contains(&rt::g(n::G_VOWELS), &v_char)? { continue; }
    l58.push(v_char.clone());
    }
l58 })?);
}
static SIG__bones: rt::Sig = rt::Sig { name: "_bones", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The longest stretch of letters in a word with no vowel in it.
///
/// A vowel typed past closes a gap and leaves a run behind - "collpsd" has "psd", "bleedng"
/// has "dng" - and an ordinary word hardly ever has three consonants in a row. That is what
/// tells a typo from a word: "balding" and "sizing" are only two ("ld", "ng"), and they are
/// words, so they must not be read as "bleeding" and "seizing" (the same bones).
pub fn _longest_consonant_run(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_run = V::Undef;
    let mut v_best = V::Undef;
    let mut v_char = V::Undef;
    let q60 = V::Int(0);
    v_run = q60.clone();
    v_best = q60.clone();
    'l62: for x61 in rt::iter(&v_word)? {
        v_char = x61;
        if (rt::contains(&rt::g(n::G_VOWELS), &v_char)? || rt::eq_str(&v_char, "y")) {
            v_run = V::Int(0);
        } else {
            let z63 = V::Int(1);
            rt::iadd(&mut v_run, &z63)?;
            if rt::gt(&v_run, &v_best)? {
                v_best = v_run.clone();
            }
        }
    }
    return Ok(v_best.clone());
}
static SIG__longest_consonant_run: rt::Sig = rt::Sig { name: "_longest_consonant_run", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The emergency word this is with its vowels typed past, or None.
///
/// A frightened person types fast, and the vowels are what goes: "my mum collpsd". A letter
/// left out is the one typo the engine does not otherwise guess at, because a word one letter
/// short of another is usually the other word - but here the only words consulted are the
/// emergency vocabulary itself (lexicon.URGENT_MISSPELLINGS' values), and only when exactly
/// one of them has the same consonants in the same order. "cllpsd" is "collapsed" and nothing
/// else; a word whose bones fit two of them is left for the curated table.
///
/// The word also has to look like a vowel was left out: three consonants in a row. Without
/// that guard the same bones bend ordinary words into emergencies - "balding" is "bleeding"
/// and "sizing" is "seizing" - and a person talking about their hair got the bleeding card.
pub fn _an_emergency_word_left_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_known = V::Undef;
    let mut v_found = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(6))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::lt(&self::_longest_consonant_run(&[v_word.clone()])?, &V::Int(3))?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::g(n::G_URGENT_BONES)) {
        'l65: for x64 in rt::iter(&rt::g(n::G_URGENT_WORDS))? {
            v_known = x64;
            let _ = rt::method(&rt::method(&rt::g(n::G_URGENT_BONES), "setdefault", &[self::_bones(&[v_known.clone()])?, V::list(vec![])], &[])?, "append", &[v_known.clone()], &[])?;
        }
    }
    v_found = V::list({ let mut l66: Vec<V> = Vec::new();
    for x67 in rt::iter(&rt::method(&rt::g(n::G_URGENT_BONES), "get", &[self::_bones(&[v_word.clone()])?, rt::k(K + 20).clone()], &[])?)? {
    let v_known = x67;
    if !rt::gt(&V::int(rt::len(&v_known)?), &V::int(rt::len(&v_word)?))? { continue; }
    l66.push(v_known.clone());
    }
l66 });
    return Ok(if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) { rt::index(&v_found, &V::Int(0))? } else { V::None });
}
static SIG__an_emergency_word_left_out: rt::Sig = rt::Sig { name: "_an_emergency_word_left_out", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when this word stands where a name goes, so a spelling repair may not touch it.
///
/// The lexicon makes an "-ing" out of every word it holds, so "crispin" is one letter from
/// "crisping" and "justin" from "justing": the left-off-g repair read both as verbs, and the
/// line came back as "Noted: your brother is called crisping" and "Your cousin justing is
/// coming - noted". The store had the name right both times (`others` holds "crispin" and
/// "justin"); it is the echo of the repaired line that was wrong.
///
/// Two frames are named, and nothing else: the word after "called"/"named"/"name is", where any
/// name may stand, and a known name right beside the person it belongs to ("my cousin justin").
/// Only a known name is held back in the second frame, because a verb sits there too: "how do i
/// stop me baby wakin up at night" and "my sister sed she would come" are both the repair
/// working, and the repair stands.
pub fn _a_name_slot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_before_before = a[1].clone();
    let mut v_word = a[2].clone();
    if (!rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(2))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_NAME_FRAMES), &v_before)? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_BE_WORDS), &v_before)? && rt::eq_str(&v_before_before, "name")) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_CHAT_NAMES), &v_word)? && (rt::contains(&rt::g(n::G_NAME_ROLL), &v_before)? || (rt::contains(rt::k(K + 31), &v_before)? && rt::contains(&rt::g(n::G_NAME_CALLS), &v_before_before)?) || (rt::eq_str(&v_before, "not") && rt::contains(&rt::bit_or(&rt::g(n::G_BE_WORDS), &rt::const_set(rt::k(K + 33), false))?, &v_before_before)?))) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)? && rt::contains(&rt::g(n::G_KIN), &v_before)? && rt::contains(&rt::g(n::G_POSSESSIVES), &v_before_before)?)));
}
static SIG__a_name_slot: rt::Sig = rt::Sig { name: "_a_name_slot", params: &["before", "before_before", "word"], positional: 3, vararg: false, kwarg: false };

/// The -g people leave off a typed word: "doin" -> "doing", "mornin" -> "morning".
///
/// Only when the word is not one the lexicon knows and the form with the g is, so a real
/// word is never changed. The lexicon is missing ordinary -in words ("satin", "raisin"), so
/// those are named in lexicon.REAL_IN: "a satin dress" must not read as "a sating dress".
pub fn _dropped_g(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_longer = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_doubled = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 34 /* in */).clone()], &[])?) || rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_REAL_IN), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)?) {
        return Ok(V::None);
    }
    v_longer = rt::add(&v_word, rt::k(K + 35 /* g */))?;
    if rt::contains(&rt::g(n::G_LEXICON), &v_longer)? {
        return Ok(v_longer.clone());
    }
    v_stem = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
    if (rt::truthy(&self::_drops_a_final_e(&[v_stem.clone()])?) && rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(2))?) {
        v_dropped = self::_ing_form(&[v_stem.clone()])?;
        if rt::contains(&rt::g(n::G_LEXICON), &v_dropped)? {
            return Ok(v_dropped.clone());
        }
    }
    v_stem = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
    if (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(3))? && rt::eq(&rt::index(&v_stem, &V::Int(-1))?, &rt::index(&v_stem, &V::Int(-2))?)) {
        v_stem = rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?;
    }
    if (rt::truthy(&self::_doubles_its_last_letter(&[v_stem.clone()])?) && (rt::contains(&rt::g(n::G_BASE), &v_stem)? || rt::contains(&rt::g(n::G_LEXICON), &v_stem)?)) {
        v_doubled = rt::add(&rt::add(&v_stem, &rt::index(&v_stem, &V::Int(-1))?)?, rt::k(K + 10 /* ing */))?;
        if rt::contains(&rt::g(n::G_LEXICON), &v_doubled)? {
            return Ok(v_doubled.clone());
        }
    }
    return Ok(V::None);
}
static SIG__dropped_g: rt::Sig = rt::Sig { name: "_dropped_g", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The -thing word a stopped th is said as: "anyfing" -> "anything", "nuffing" -> "nothing".
///
/// Th-stopping ("thing" said as "fing") is regular in several of the accents people type in,
/// so it is a spelling a reader has to expect: "anyfing i can do at lunch" was read as nothing
/// in particular and answered with the stock line about a hard day. Only a word the lexicon
/// does not hold is touched, and only the four -thing words are reachable, so a line about
/// "stuffing" or "waterproofing" is left alone.
///
/// The same accents drop the g and the th: "nuffin", "anyfink" and "sumfin" are the same word
/// typed three ways, and people write all three, so the ending is not just "fing". The stem
/// still has to be one of the handful people write, which is what keeps "muffin", "puffins",
/// "griffins" and "thinking" out: no real word is built from one of these stems.
pub fn _stopped_th(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_suffix = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_found = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)?) {
        return Ok(V::None);
    }
    let mut else69 = true;
    'l69: for x68 in rt::iter(rt::k(K + 36))? {
        v_suffix = x68;
        if rt::truthy(&rt::method(&v_word, "endswith", &[v_suffix.clone()], &[])?) {
            v_stem = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_suffix)?))?, &V::None)?;
            else69 = false;
            break 'l69;
        }
    }
    if else69 {
        return Ok(V::None);
    }
    v_plural = rt::method(&rt::bound(&v_suffix, "suffix")?, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?;
    v_found = rt::get(&rt::g(n::G_STOPPED_TH_STEMS), &rt::bound(&v_stem, "stem")?)?;
    return Ok(if (rt::truthy(&v_found) && rt::truthy(&v_plural)) { rt::add(&v_found, rt::k(K + 13 /* s */))? } else { v_found.clone() });
}
static SIG__stopped_th: rt::Sig = rt::Sig { name: "_stopped_th", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The -tion people spell the way it sounds: "infecshun" -> "infection".
///
/// English spells the /shun/ sound at the end of a word -tion, so a typed word ending in
/// "shun" (or "kshun", with the k of "infection" spelled out too) is that word, and no
/// ordinary word ends that way except "shun" itself. Nothing here needs the lexicon: the whole point is a word the
/// lexicon does not have ("infection" is not one of its words either).
pub fn _shun_variant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_singular = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_spelled = V::Undef;
    if rt::contains(&rt::g(n::G_LEXICON), &v_word)? {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 37 /* shuns */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(7))?) {
        v_singular = self::_shun_variant(&[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?])?;
        if rt::truthy(&v_singular) {
            return Ok(rt::add(&v_singular, rt::k(K + 13 /* s */))?);
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 38 /* kshun */).clone()], &[])?) {
        v_stem = rt::slice(&v_word, &V::None, &V::Int(-5), &V::None)?;
    } else {
        if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 39 /* shun */).clone()], &[])?) {
            v_stem = rt::slice(&v_word, &V::None, &V::Int(-4), &V::None)?;
        } else {
            return Ok(V::None);
        }
    }
    if (rt::lt(&V::int(rt::len(&v_stem)?), &V::Int(2))? || !rt::truthy(&rt::method(&v_stem, "isalpha", &[], &[])?)) {
        return Ok(V::None);
    }
    v_kept = rt::add(&v_stem, rt::k(K + 13 /* s */))?;
    'l71: for x70 in rt::iter(&V::tuple(vec![rt::add(&v_stem, rt::k(K + 40 /* shion */))?, rt::add(&v_stem, rt::k(K + 41 /* ssion */))?, rt::add(&v_stem, rt::k(K + 42 /* sion */))?, rt::add(&v_stem, rt::k(K + 43 /* tion */))?, rt::add(&v_kept, rt::k(K + 43 /* tion */))?, rt::add(&v_kept, rt::k(K + 41 /* ssion */))?, rt::add(&v_kept, rt::k(K + 42 /* sion */))?, rt::add(&v_stem, rt::k(K + 44 /* cian */))?]))? {
        v_spelled = x70;
        if (rt::contains(&rt::g(n::G_LEXICON), &v_spelled)? || rt::contains(&rt::g(n::G_SHION_WORDS), &v_spelled)?) {
            return Ok(v_spelled.clone());
        }
    }
    return Ok(rt::add(&v_stem, rt::k(K + 43 /* tion */))?);
}
static SIG__shun_variant: rt::Sig = rt::Sig { name: "_shun_variant", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The "th" sound typed as an "f": "fanks" -> "thanks", "froat" -> "throat".
///
/// A swapped sound is not a slip a one-letter repair can find - "fanks" is two letters from
/// "thanks" - and it is common enough that "fanks", "fink" and "froat" arrive as whole
/// lines. Only the front of the word is read this way, because that is where the sound is
/// swapped, and only for a word that is not a word itself whose "th" spelling the reading
/// already knows: "fan", "fat", "fro" and "fort" are real words and stay as they are, and
/// "sumfink" is left to the spelling tables.
pub fn _said_with_an_f(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_spelled = V::Undef;
    let mut v_ending = V::Undef;
    let mut v_stem = V::Undef;
    if rt::contains(&rt::g(n::G_F_TYPED_FOR_TH), &v_word)? {
        return Ok(rt::index(&rt::g(n::G_F_TYPED_FOR_TH), &v_word)?);
    }
    if (!rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || !rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 45 /* f */).clone()], &[])?) || rt::contains(&rt::g(n::G_LEXICON), &v_word)?) {
        return Ok(V::None);
    }
    if rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? {
        return Ok(V::None);
    }
    v_spelled = rt::add(rt::k(K + 46 /* th */), &rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?)?;
    if (rt::contains(&rt::g(n::G_LEXICON), &v_spelled)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_spelled)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_spelled)?) {
        return Ok(v_spelled.clone());
    }
    'l73: for x72 in rt::iter(rt::k(K + 47))? {
        v_ending = x72;
        v_stem = rt::slice(&v_spelled, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
        if (rt::truthy(&rt::method(&v_spelled, "endswith", &[v_ending.clone()], &[])?) && rt::ge(&V::int(rt::len(&v_stem)?), &V::Int(5))? && rt::contains(&rt::g(n::G_LEXICON), &v_stem)?) {
            return Ok(v_spelled.clone());
        }
    }
    if (rt::truthy(&rt::method(&v_spelled, "endswith", &[rt::k(K + 34 /* in */).clone()], &[])?) && rt::contains(&rt::g(n::G_LEXICON), &rt::add(&v_spelled, rt::k(K + 35 /* g */))?)?) {
        return Ok(rt::add(&v_spelled, rt::k(K + 35 /* g */))?);
    }
    return Ok(V::None);
}
static SIG__said_with_an_f: rt::Sig = rt::Sig { name: "_said_with_an_f", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The same swapped sound away from the front: "wif" -> "with", "teef" -> "teeth".
///
/// The sound is swapped in the middle and at the end of a word too, and there it costs a line
/// its answer rather than only its spelling: "my teef hurt" was asked "Does it come and go, or
/// is it there all the time?" while "my teeth hurt" reaches the dentist, "mouf ulcers" reached
/// nothing at all, "how do i clean a baff" was a shrug, and a line said back to the person
/// repeated "your birfday is the 3rd of may". Only the f is touched, so the rest of the word
/// must already be the word it is meant to be: the "th" spelling has to be one the engine
/// knows, and the typed word must not be a word it knows ("if", "off", "half", "loaf" and
/// "shelf" stay as they are). Only an f nobody could mean as an f is read, which is why this
/// runs after `fix_typo` and the letters before it.
pub fn _said_with_an_f_anywhere(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_spelled = V::Undef;
    let mut v_at = V::Undef;
    let mut v_letter = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || !rt::contains(&v_word, rt::k(K + 45 /* f */))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 48 /* ff */).clone()], &[])?) {
        if rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 25 /* w */).clone()], &[])?) {
            return Ok(V::None);
        }
        v_spelled = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?, rt::k(K + 46 /* th */))?;
        return Ok(if rt::contains(&rt::g(n::G_LEXICON), &v_spelled)? { v_spelled.clone() } else { V::None });
    }
    'l75: for x74 in rt::iter(&rt::b(B::enumerate, &[v_word.clone()], &[])?)? {
        let w76 = x74;
        let u76 = rt::unpack(&w76, 2)?;
        v_at = u76[0].clone();
        v_letter = u76[1].clone();
        if !rt::eq_str(&v_letter, "f") {
            continue 'l75;
        }
        v_spelled = rt::add(&rt::add(&rt::slice(&v_word, &V::None, &v_at, &V::None)?, rt::k(K + 46 /* th */))?, &rt::slice(&v_word, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)?;
        if rt::contains(&rt::g(n::G_LEXICON), &v_spelled)? {
            return Ok(v_spelled.clone());
        }
    }
    return Ok(V::None);
}
static SIG__said_with_an_f_anywhere: rt::Sig = rt::Sig { name: "_said_with_an_f_anywhere", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The person or thing a little word stands for in the place one goes, or None.
///
/// "my wif" and "the wif" are the wife typed without the last letter. This has to be asked
/// before the chat table, which answers `wif` with "with" wherever it appears.
pub fn _a_thing_where_a_thing_goes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_thing = V::Undef;
    if (!rt::contains(&rt::g(n::G_POSSESSIVES), &v_before)? && !rt::contains(&rt::g(n::G_A_THING_GOES_AFTER), &v_before)?) {
        return Ok(V::None);
    }
    v_thing = rt::get(&rt::g(n::G_A_THING_TYPED_AS_A_LITTLE_WORD), &v_word)?;
    return Ok(if rt::contains(&rt::g(n::G_LEXICON), &v_thing)? { v_thing.clone() } else { V::None });
}
static SIG__a_thing_where_a_thing_goes: rt::Sig = rt::Sig { name: "_a_thing_where_a_thing_goes", params: &["word", "before"], positional: 2, vararg: false, kwarg: false };

/// The "-ed" people type as "-d": "askd" -> "asked", "wantd" -> "wanted", "movd" -> "moved".
///
/// A bare d is how no English word ends after a k, t, v, p, s, m, f or g, so the letter before
/// it is the sign the e was dropped; after a vowel, a l, an n or an r it is how plenty of words
/// end ("road", "old", "mend", "bird"), and there the repair could only bend a real word, so
/// those are left to the curated MISSPELLINGS map. The form with the e also has to be one the
/// lexicon knows, which is what keeps "tird" from becoming anything but "tired".
pub fn _missing_e(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_longer = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 49 /* d */).clone()], &[])?) || rt::contains(&rt::g(n::G_LEXICON), &v_word)?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 50 /* yd */).clone()], &[])?) {
        if (rt::contains(&rt::g(n::G_VOWELS), &rt::index(&v_word, &V::Int(-3))?)? || rt::eq_str(&rt::index(&v_word, &V::Int(-3))?, "y")) {
            return Ok(V::None);
        }
        v_longer = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?, rt::k(K + 17 /* ied */))?;
        return Ok(if rt::contains(&rt::g(n::G_LEXICON), &v_longer)? { v_longer.clone() } else { V::None });
    }
    if !rt::contains(&rt::g(n::G_MISSING_E_AFTER), &rt::index(&v_word, &V::Int(-2))?)? {
        return Ok(V::None);
    }
    v_longer = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 14 /* ed */))?;
    return Ok(if rt::contains(&rt::g(n::G_LEXICON), &v_longer)? { v_longer.clone() } else { V::None });
}
static SIG__missing_e: rt::Sig = rt::Sig { name: "_missing_e", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A short word typed with a doubled letter: "hii" -> "hi", "okk" -> "ok", "byee" -> "bye".
///
/// Words under four letters used to be left alone, and they are where most of the one-word
/// replies live. Only an un-doubled form that is a frequent word is taken, and only for a
/// word the lexicon does not know, so "all" and "off" are never touched.
pub fn _short_double(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_variants = V::Undef;
    let mut v_keep = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)?) {
        return Ok(V::None);
    }
    v_variants = self::_double_variants(&[v_word.clone()])?;
    if rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?) {
        let _ = rt::method(&v_variants, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    v_keep = V::list({ let mut l77: Vec<V> = Vec::new();
    for x78 in rt::iter(&v_variants)? {
    let v_variant = x78;
    if !(rt::contains(&rt::g(n::G_LEXICON), &v_variant)? && rt::contains(&rt::g(n::G_FREQUENT), &v_variant)?) { continue; }
    l77.push(v_variant.clone());
    }
l77 });
    let _ = rt::method(&v_keep, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["variant"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_variant = a[0].clone();
    Ok(rt::method(&rt::g(n::G_COMMON_RANK), "get", &[v_variant.clone(), rt::pow(&V::Int(10), &V::Int(6))?], &[])?)
}) })])?;
    return Ok(if rt::truthy(&v_keep) { rt::index(&v_keep, &V::Int(0))? } else { V::None });
}
static SIG__short_double: rt::Sig = rt::Sig { name: "_short_double", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when `word` is `other` with one letter added, left out, swapped round or replaced
/// by another vowel: the shapes people type at speed ("knackerd", "exausted", "nerveus").
pub fn _one_letter_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_differ = V::Undef;
    let mut v_i = V::Undef;
    let mut v_j = V::Undef;
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    if rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?))?], &[])?, &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    if rt::eq(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?)) {
        v_differ = V::list({ let mut l79: Vec<V> = Vec::new();
        for x80 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_word)?)], &[])?)? {
        let v_i = x80;
        if !!rt::eq(&rt::index(&v_word, &v_i)?, &rt::index(&v_other, &v_i)?) { continue; }
        l79.push(v_i.clone());
        }
l79 });
        if rt::eq(&V::int(rt::len(&v_differ)?), &V::Int(1)) {
            v_i = rt::index(&v_differ, &V::Int(0))?;
            return Ok(V::Bool((rt::contains(&rt::g(n::G_VOWEL_SET_OR_Y), &rt::index(&v_word, &v_i)?)? && rt::contains(&rt::g(n::G_VOWEL_SET_OR_Y), &rt::index(&v_other, &v_i)?)?)));
        }
        if rt::eq(&V::int(rt::len(&v_differ)?), &V::Int(2)) {
            let w81 = v_differ.clone();
            let u81 = rt::unpack(&w81, 2)?;
            v_i = u81[0].clone();
            v_j = u81[1].clone();
            return Ok(V::Bool((rt::eq(&v_j, &rt::add(&v_i, &V::Int(1))?) && rt::eq(&rt::index(&v_word, &v_i)?, &rt::index(&v_other, &v_j)?) && rt::eq(&rt::index(&v_word, &v_j)?, &rt::index(&v_other, &v_i)?))));
        }
        return Ok(V::Bool(false));
    }
    let w82 = if rt::lt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?))? { V::tuple(vec![v_word.clone(), v_other.clone()]) } else { V::tuple(vec![v_other.clone(), v_word.clone()]) };
    let u82 = rt::unpack(&w82, 2)?;
    v_short = u82[0].clone();
    v_long = u82[1].clone();
    v_i = V::Int(0);
    'l83: loop {
        if !(rt::lt(&v_i, &V::int(rt::len(&v_short)?))? && rt::eq(&rt::index(&v_short, &v_i)?, &rt::index(&v_long, &v_i)?)) { break 'l83; }
        let z84 = V::Int(1);
        rt::iadd(&mut v_i, &z84)?;
    }
    if rt::eq(&v_i, &V::int(rt::len(&v_short)?)) {
        return Ok(V::Bool(false));
    }
    if !rt::eq(&rt::slice(&v_short, &v_i, &V::None, &V::None)?, &rt::slice(&v_long, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?) {
        return Ok(V::Bool(false));
    }
    if rt::is(&v_word, &v_long) {
        return Ok(V::Bool(rt::contains(&rt::g(n::G_VOWEL_SET), &rt::index(&v_long, &v_i)?)?));
    }
    return Ok(V::Bool(true));
}
static SIG__one_letter_apart: rt::Sig = rt::Sig { name: "_one_letter_apart", params: &["word", "other"], positional: 2, vararg: false, kwarg: false };

/// True when one letter added, left out, swapped with its neighbour or typed for another
/// makes `other` out of `word`.
///
/// `_one_letter_apart` says the same thing for feelings and parts, with two limits that are
/// right there and wrong here: a letter typed *into* a word only counts when it is a vowel,
/// and a letter typed *for* another only when both are vowels. Those limits keep "gland" from
/// being "glad"; next to a closed list of the commonest verbs there is nothing to confuse it
/// with, so any letter counts.
pub fn _one_letter_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_differ = V::Undef;
    let mut v_i = V::Undef;
    let mut v_j = V::Undef;
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    if rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?))?], &[])?, &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    if rt::eq(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?)) {
        v_differ = V::list({ let mut l85: Vec<V> = Vec::new();
        for x86 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_word)?)], &[])?)? {
        let v_i = x86;
        if !!rt::eq(&rt::index(&v_word, &v_i)?, &rt::index(&v_other, &v_i)?) { continue; }
        l85.push(v_i.clone());
        }
l85 });
        if rt::eq(&V::int(rt::len(&v_differ)?), &V::Int(1)) {
            return Ok(V::Bool(true));
        }
        if rt::eq(&V::int(rt::len(&v_differ)?), &V::Int(2)) {
            let w87 = v_differ.clone();
            let u87 = rt::unpack(&w87, 2)?;
            v_i = u87[0].clone();
            v_j = u87[1].clone();
            return Ok(V::Bool((rt::eq(&v_j, &rt::add(&v_i, &V::Int(1))?) && rt::eq(&rt::index(&v_word, &v_i)?, &rt::index(&v_other, &v_j)?) && rt::eq(&rt::index(&v_word, &v_j)?, &rt::index(&v_other, &v_i)?))));
        }
        return Ok(V::Bool(false));
    }
    let w88 = if rt::lt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?))? { V::tuple(vec![v_word.clone(), v_other.clone()]) } else { V::tuple(vec![v_other.clone(), v_word.clone()]) };
    let u88 = rt::unpack(&w88, 2)?;
    v_short = u88[0].clone();
    v_long = u88[1].clone();
    v_i = V::Int(0);
    'l89: loop {
        if !(rt::lt(&v_i, &V::int(rt::len(&v_short)?))? && rt::eq(&rt::index(&v_short, &v_i)?, &rt::index(&v_long, &v_i)?)) { break 'l89; }
        let z90 = V::Int(1);
        rt::iadd(&mut v_i, &z90)?;
    }
    return Ok(V::Bool(rt::eq(&rt::slice(&v_short, &v_i, &V::None, &V::None)?, &rt::slice(&v_long, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)));
}
static SIG__one_letter_wrong: rt::Sig = rt::Sig { name: "_one_letter_wrong", params: &["word", "other"], positional: 2, vararg: false, kwarg: false };

/// Whether the topics' vocabulary or the lexicon already holds this word or a form of it.
///
/// "seeding" is not in the lexicon as it stands, and the bot does not write it, so a repair
/// read it as "seedling" - a word bent into a different word, in a line about a lawn. The
/// word, its stem and its everyday endings are asked, because the lexicon holds base words
/// and the topics hold the names of things ("seed" is a seed, "seeds" and "seeded" are forms
/// of it).
pub fn _a_word_the_reading_knows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::truthy(&self::_known_word(&[v_word.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r91 = false;
    'g91: for x92 in rt::iter(&self::_stems_of(&[v_word.clone()])?)? {
    let v_stem = x92;
    if rt::truthy(&self::_known_word(&[v_stem.clone()])?) { r91 = true; break 'g91; }
    }
r91 }));
}
static SIG__a_word_the_reading_knows: rt::Sig = rt::Sig { name: "_a_word_the_reading_knows", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether one word is held by the lexicon or by the topics' vocabulary.
pub fn _known_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::contains(&rt::g(n::G_THING_WORDS), &v_word)?)));
}
static SIG__known_word: rt::Sig = rt::Sig { name: "_known_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words `word` could be an everyday ending of.
pub fn _stems_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_stems = V::Undef;
    v_stems = rt::b(B::set, &[], &[])?;
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))?) {
        let _ = rt::method(&v_stems, "update", &[V::tuple(vec![rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 8 /* e */))?])], &[])?;
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 14 /* ed */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        let _ = rt::method(&v_stems, "update", &[V::tuple(vec![rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?, rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?])], &[])?;
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 51 /* es */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))?) {
        let _ = rt::method(&v_stems, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
        let _ = rt::method(&v_stems, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    return Ok(v_stems.clone());
}
static SIG__stems_of: rt::Sig = rt::Sig { name: "_stems_of", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The thing `word` is one letter short of, or None when none or two fit.
///
/// The same reading as `_a_core_verb_typed_wrong`, with the topics' own vocabulary as the
/// closed list: a letter left out of a thing's name is the commonest slip in a line about a
/// thing ("my fidge is broken", "my frige is making a noise", "how do i check my raiator"),
/// and next to a list of things there is little to confuse it with. Eight household and garden
/// words typed a letter short reached no card on main: "my fidge is broken" got "That would
/// bother me too. Tell me what it does", "how do i clean my frige" and "how do i clean my
/// caret" got the search shrug, "my biler is broken" got "Right. What have you tried so far?",
/// "how do i check my raiator" and "how often should i water my grss" got "I don't know enough
/// to answer that honestly", and "my feezer is frosting up" got "I'm listening — say more if it
/// helps."
///
/// The caller has already refused a real word and a name, so what is left is a word nothing
/// knows. Two things one letter away still say nothing ("roter" is a router and a roster),
/// which is the tie rule everywhere else.
///
/// The letter put back is one left out of the middle, never one on either end: a letter on the
/// end of a whole word is how a word grows, not how a typo looks. "repeat that step by step"
/// was read as "steps" and the follow-up that repeats the last answer fell to the search
/// shrug, and "wols" was read as "wools" - both a word of its own bent into a longer one.
/// "step" is not in the lexicon as it stands, so the guard against a real word did not catch
/// it; keeping the first and last letter does, and none of the repairs above loses one.
///
/// A word the reading knows somewhere else is not a word missing a letter. The lexicon is a
/// curated subset and not a dictionary, so the guard against a real word let 63 of the deck's
/// own 9,580 words through as "slips": "on fire" became "on fibre" and lost the 999 answer,
/// "we have mice" became a bolognese, "my bother", "the plans", "it moves" and "the tables"
/// were bent as well. Every one of them is a word the bot writes in its own answers, or a form
/// of one the topics name ("seeding" is a seed), so the reading asks both before it bends
/// anything - the same guard `_a_core_verb_typed_wrong` has always had.
pub fn _a_thing_a_letter_short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_fits = V::Undef;
    if rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_word_the_bot_writes(&[v_word.clone()])?) || rt::truthy(&self::_a_word_the_reading_knows(&[v_word.clone()])?)) {
        return Ok(V::None);
    }
    v_fits = V::list({ let mut l93: Vec<V> = Vec::new();
    for x94 in rt::iter(&rt::method(&rt::g(n::G_THING_WORDS_BY_LENGTH), "get", &[rt::add(&V::int(rt::len(&v_word)?), &V::Int(1))?, rt::k(K + 20).clone()], &[])?)? {
    let v_w = x94;
    if !(rt::eq(&rt::index(&v_w, &V::Int(0))?, &rt::index(&v_word, &V::Int(0))?) && rt::eq(&rt::index(&v_w, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-1))?) && rt::truthy(&self::_one_letter_wrong(&[v_word.clone(), v_w.clone()])?)) { continue; }
    l93.push(v_w.clone());
    }
l93 });
    return Ok(if rt::eq(&V::int(rt::len(&v_fits)?), &V::Int(1)) { rt::index(&v_fits, &V::Int(0))? } else { V::None });
}
static SIG__a_thing_a_letter_short: rt::Sig = rt::Sig { name: "_a_thing_a_letter_short", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The everyday verb `word` is one letter away from, right after a subject, or None.
///
/// "i tke the bus to work" was answered "I'm listening", "i gte home at 6" and "i hav a shower
/// then work" the same, "i mak dinner at 7" nothing at all; "i wek up at 6 every morning" came
/// back as "You week up at 6 every morning", because the corrector had a spelling to guess at
/// and this word has a reading from where it sits. The word being read is not in the lexicon
/// and is not a name, and one letter out of place in "take", "get", "have" or "make" is that
/// word: nothing else in the language is one edit from exactly one of them.
pub fn _a_core_verb_typed_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_found = V::Undef;
    if (!rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::gt(&V::int(rt::len(&v_word)?), &V::Int(7))?) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G_BEFORE_A_VERB), &v_before)? {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)? || rt::contains(&self::_words_the_bot_writes(&[])?, &v_word)?) {
        return Ok(V::None);
    }
    v_found = V::set({ let mut t95 = rt::Set::default();
    for x96 in rt::iter(&rt::g(n::G_CORE_VERBS))? {
    let v_verb = x96;
    if !rt::truthy(&self::_one_letter_wrong(&[v_word.clone(), v_verb.clone()])?) { continue; }
    let y95 = v_verb.clone();
    rt::set_put(&mut t95, y95)?;
    }
t95 });
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 49 /* d */).clone()], &[])?) {
        let _ = rt::method(&v_found, "discard", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
    }
    if (!rt::truthy(&v_found) && rt::contains(&rt::g(n::G_AFTER_A_VERB), &v_after)?) {
        v_found = V::set({ let mut t97 = rt::Set::default();
        for x98 in rt::iter(&rt::g(n::G_CORE_VERBS))? {
        let v_verb = x98;
        if !rt::truthy(&self::_its_vowels_typed_wrong(&[v_word.clone(), v_verb.clone()])?) { continue; }
        let y97 = v_verb.clone();
        rt::set_put(&mut t97, y97)?;
        }
t97 });
    }
    if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(rt::method(&v_found, "pop", &[], &[])?);
    }
    return Ok(V::None);
}
static SIG__a_core_verb_typed_wrong: rt::Sig = rt::Sig { name: "_a_core_verb_typed_wrong", params: &["word", "before", "after"], positional: 3, vararg: false, kwarg: false };

/// True when `other` is `word` with a vowel (or a whole syllable) typed wrong.
pub fn _its_vowels_typed_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_consonants = V::Undef;
    if (rt::eq(&v_word, &v_other) || !rt::eq(&rt::index(&v_word, &V::Int(0))?, &rt::index(&v_other, &V::Int(0))?) || !rt::truthy(&rt::method(&v_other, "startswith", &[rt::index(&v_word, &V::Int(0))?], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?))?], &[])?, &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    v_consonants = rt::join(rt::k(K + 0 /*  */), { let mut l99: Vec<V> = Vec::new();
    for x100 in rt::iter(&v_word)? {
    let v_letter = x100;
    if !!rt::contains(rt::k(K + 5 /* aeiou */), &v_letter)? { continue; }
    l99.push(v_letter.clone());
    }
l99 })?;
    return Ok({ let o103 = v_consonants.clone(); if !rt::truthy(&o103) { o103 } else { V::Bool(rt::eq(&v_consonants, &rt::join(rt::k(K + 0 /*  */), { let mut l101: Vec<V> = Vec::new();
    for x102 in rt::iter(&v_other)? {
    let v_letter = x102;
    if !!rt::contains(rt::k(K + 5 /* aeiou */), &v_letter)? { continue; }
    l101.push(v_letter.clone());
    }
l101 })?)) } });
}
static SIG__its_vowels_typed_wrong: rt::Sig = rt::Sig { name: "_its_vowels_typed_wrong", params: &["word", "other"], positional: 2, vararg: false, kwarg: false };

/// The part of the body a misspelt part is, or None.
///
/// A part is a closed list, so a word with one letter typed into it or left out of it is still
/// that part: "cheast" is a chest, "tomach" a stomach, "shouldr" a shoulder, "fingr" a
/// finger, "nee" a knee, "hed" a head. Two parts fit the word and it is left alone, and a
/// word the lexicon knows is never bent: "and" is not a hand, "year" is not an ear. The three
/// letter parts are left out, because a letter in front of one of them makes an ordinary word
/// the bot's list does not hold: "hear", "wear" and "tear" are each "ear" with one letter on.
pub fn _near_a_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_part = V::Undef;
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    let mut v_i = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_BODY_PARTS), &v_word)?) {
        return Ok(V::None);
    }
    v_found = rt::b(B::set, &[], &[])?;
    'l105: for x104 in rt::iter(&rt::g(crate::understanding::lexicon::n::G_BODY_PARTS))? {
        v_part = x104;
        if (rt::lt(&V::int(rt::len(&v_part)?), &V::Int(4))? || !rt::eq(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_part)?), &V::int(rt::len(&v_word)?))?], &[])?, &V::Int(1))) {
            continue 'l105;
        }
        let w106 = if rt::lt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_part)?))? { V::tuple(vec![v_word.clone(), v_part.clone()]) } else { V::tuple(vec![v_part.clone(), v_word.clone()]) };
        let u106 = rt::unpack(&w106, 2)?;
        v_short = u106[0].clone();
        v_long = u106[1].clone();
        v_i = V::Int(0);
        'l107: loop {
            if !(rt::lt(&v_i, &V::int(rt::len(&v_short)?))? && rt::eq(&rt::index(&v_short, &v_i)?, &rt::index(&v_long, &v_i)?)) { break 'l107; }
            let z108 = V::Int(1);
            rt::iadd(&mut v_i, &z108)?;
        }
        if rt::eq(&rt::slice(&v_short, &v_i, &V::None, &V::None)?, &rt::slice(&v_long, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?) {
            let _ = rt::method(&v_found, "add", &[v_part.clone()], &[])?;
        }
    }
    return Ok(if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) { rt::method(&v_found, "pop", &[], &[])? } else { V::None });
}
static SIG__near_a_part: rt::Sig = rt::Sig { name: "_near_a_part", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// (`norm`, `words`) with a game named by its shape read as the game's own name.
///
/// "five a side" is a small football match and nothing else is said that way, and one word stands
/// in its place so the game sits where the person put it - in their setting clause or in their ask
/// - instead of being bolted onto the end of the line. The knockabout is the same game named by the
/// thing you do with the ball. The game's name goes into `words` as well, because that is the list
/// the knowledge base is matched on; `clean` and `plain` keep the words the person typed, which is
/// what a reply quotes back.
///
/// A line about the make-up of the game, or about finding a team, names the game without asking
/// anything about playing it, so it keeps the words it typed (see `ABOUT_THE_FORM`). So does a
/// line whose subject is a part of the body that hurts: "i play five a side twice a week and my
/// groin is sore" has a groin answer of its own, and naming the game put a football-injury card's
/// clarifying question ahead of it - the person's part is the subject, and the game is only where
/// they use it.
pub fn _a_game_named_another_way(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_flat = V::Undef;
    let mut v_out = V::Undef;
    let mut v_read = V::Undef;
    let mut v_index = V::Undef;
    v_flat = rt::method(rt::k(K + 4 /*   */), "join", &[v_norm.clone()], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_FORM), "search", &[v_flat.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FINDING_A_TEAM), "search", &[v_flat.clone()], &[])?)) {
        return Ok(V::tuple(vec![v_norm.clone(), v_words.clone()]));
    }
    if ({ let mut r109 = false;
    'g109: for x110 in rt::iter(&v_words)? {
    let v_word = x110;
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_BODY_PARTS), &v_word)? { r109 = true; break 'g109; }
    }
r109 } && { let mut r111 = false;
    'g111: for x112 in rt::iter(&v_words)? {
    let v_word = x112;
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_PAIN_WORDS), &v_word)? { r111 = true; break 'g111; }
    }
r111 }) {
        return Ok(V::tuple(vec![v_norm.clone(), v_words.clone()]));
    }
    v_out = V::list(vec![]);
    v_read = V::list(vec![]);
    v_index = V::Int(0);
    'l113: loop {
        if !rt::lt(&v_index, &V::int(rt::len(&v_norm)?))? { break 'l113; }
        if (rt::contains(&rt::g(n::G_A_SIDE), &rt::index(&v_norm, &v_index)?)? && rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_norm)?))? && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)?, "a") && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_index, &V::Int(2))?)?, "side")) {
            let _ = rt::method(&v_out, "append", &[rt::k(K + 53 /* football */).clone()], &[])?;
            let _ = rt::method(&v_read, "append", &[rt::k(K + 53 /* football */).clone()], &[])?;
            let z114 = V::Int(3);
            rt::iadd(&mut v_index, &z114)?;
            continue 'l113;
        }
        if (rt::eq_str(&rt::index(&v_norm, &v_index)?, "kickabout") || (rt::eq_str(&rt::index(&v_norm, &v_index)?, "kick") && rt::eq(&rt::slice(&v_norm, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?, &V::list(vec![rt::k(K + 56 /* about */).clone()])))) {
            let _ = rt::method(&v_out, "append", &[rt::k(K + 53 /* football */).clone()], &[])?;
            let _ = rt::method(&v_read, "append", &[rt::k(K + 53 /* football */).clone()], &[])?;
            let z115 = if rt::eq_str(&rt::index(&v_norm, &v_index)?, "kickabout") { V::Int(1) } else { V::Int(2) };
            rt::iadd(&mut v_index, &z115)?;
            continue 'l113;
        }
        let _ = rt::method(&v_out, "append", &[rt::index(&v_norm, &v_index)?], &[])?;
        let z116 = V::Int(1);
        rt::iadd(&mut v_index, &z116)?;
    }
    if (!rt::truthy(&v_read) || rt::contains(&v_words, rt::k(K + 53 /* football */))?) {
        return Ok(V::tuple(vec![v_out.clone(), v_words.clone()]));
    }
    return Ok(V::tuple(vec![v_out.clone(), rt::add(&rt::b(B::list, &[v_words.clone()], &[])?, &V::list(vec![rt::k(K + 53 /* football */).clone()]))?]));
}
static SIG__a_game_named_another_way: rt::Sig = rt::Sig { name: "_a_game_named_another_way", params: &["norm", "words"], positional: 2, vararg: false, kwarg: false };

/// The line with every misspelt part of the body read as that part, repairs kept in `fixes`.
///
/// Only where the line puts the word where a part goes: right beside a word of pain ("my
/// cheast hurts", "a sore stomack", "my shouldr has been aching"), or straight after "my" or
/// "our" with a word of pain close behind. The place is what tells a part of the body from an
/// ordinary word a letter away from one, and the bot's word list does not hold every ordinary
/// word ("hear", "wear", "tear" are each a letter from "ear"; "gear" and "chip" are a letter
/// from "ear" and "hip"), so the word is never repaired on the letters alone. The words looked
/// for are the two the topic rule needs (`topics.BODY` and `topics.HURTS`), so the repair and
/// the rule cannot disagree.
pub fn _parts_that_hurt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_fixes = a[1].clone();
    let mut v_pain = V::Undef;
    let mut v_out = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_part = V::Undef;
    let mut v_beside = V::Undef;
    let mut v_mine = V::Undef;
    v_pain = V::list({ let mut l117: Vec<V> = Vec::new();
    for x118 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u119 = rt::unpack(&x118, 2)?;
    let v_at = u119[0].clone();
    let v_word = u119[1].clone();
    if !rt::contains(&rt::g(crate::understanding::lexicon::n::G_PAIN_WORDS), &v_word)? { continue; }
    l117.push(v_at.clone());
    }
l117 });
    if !rt::truthy(&v_pain) {
        return Ok(v_words.clone());
    }
    v_out = V::list(vec![]);
    'l121: for x120 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w122 = x120;
        let u122 = rt::unpack(&w122, 2)?;
        v_at = u122[0].clone();
        v_word = u122[1].clone();
        v_part = self::_near_a_part(&[v_word.clone()])?;
        v_beside = V::Bool((rt::contains(&v_pain, &rt::sub(&v_at, &V::Int(1))?)? || rt::contains(&v_pain, &rt::add(&v_at, &V::Int(1))?)?));
        v_mine = V::Bool((rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 57 /* my */).clone()]), V::list(vec![rt::k(K + 58 /* our */).clone()])]), &rt::slice(&v_words, &rt::sub(&v_at, &V::Int(1))?, &v_at, &V::None)?)? && { let mut r125 = false;
        'g125: for x126 in rt::iter(&v_pain)? {
        let v_other = x126;
        if rt::le(&rt::b(B::abs, &[rt::sub(&v_other, &v_at)?], &[])?, &rt::g(n::G_PART_REACH))? { r125 = true; break 'g125; }
        }
r125 }));
        if (rt::truthy(&v_part) && (rt::truthy(&v_beside) || rt::truthy(&v_mine))) {
            let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_part.clone()])], &[])?;
            let _ = rt::method(&v_out, "append", &[v_part.clone()], &[])?;
        } else {
            let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__parts_that_hurt: rt::Sig = rt::Sig { name: "_parts_that_hurt", params: &["words", "fixes"], positional: 2, vararg: false, kwarg: false };

/// True when the words around this one are where a feeling can be said.
///
/// The first person is the whole of the evidence ("im knackerd", "im so exausted", "i feel
/// awsome"), and for somebody else it is the be-form and what follows it: "he is worrid about
/// money" is a state, "what is nappy rash" is a rash.
///
/// Every measure word between the two is stepped back over, not one of them: "im absolutely
/// exausted", "im literally exausted", "im so so exausted" and "im really very exausted" are
/// the same state as "im exausted" (lilac-cherry, #5358). Walking back is what keeps the frame
/// off the word list, so the next temper word nobody has thought of yet ("im utterly flabbered")
/// still reads as a state.
pub fn _where_a_state_stands(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_before_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_before_words = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_done_to = V::Undef;
    let mut v_end = V::Undef;
    let mut v_back = V::Undef;
    let mut v_stands = V::Undef;
    let mut v_wide = V::Undef;
    v_words = V::list({ let mut l127: Vec<V> = Vec::new();
    for x128 in rt::iter(&if !rt::is_none(&v_before_words) { v_before_words.clone() } else { V::tuple(vec![v_before_before.clone(), v_before.clone()]) })? {
    let v_word = x128;
    if !!rt::is_none(&v_word) { continue; }
    l127.push(v_word.clone());
    }
l127 });
    if (rt::truthy(&v_words) && rt::contains(&rt::g(n::G_DETERMINER_IN_FRONT), &rt::index(&v_words, &V::Int(-1))?)?) {
        v_done_to = V::Bool((rt::contains(&rt::g(n::G_POSSESSIVE_IN_FRONT), &rt::index(&v_words, &V::Int(-1))?)? && { let mut r131 = false;
        'g131: for x132 in rt::iter(&v_words)? {
        let v_word = x132;
        if rt::contains(&rt::g(n::G_CAUSES_A_STATE), &v_word)? { r131 = true; break 'g131; }
        }
r131 }));
        if !rt::truthy(&v_done_to) {
            return Ok(V::Bool(false));
        }
    }
    v_end = rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?;
    v_back = v_end.clone();
    'l133: loop {
        if !(rt::ge(&v_back, &V::Int(0))? && rt::truthy(&self::_measures_a_state(&[rt::index(&v_words, &v_back)?, V::Bool(false)])?)) { break 'l133; }
        let z134 = V::Int(1);
        rt::isub(&mut v_back, &z134)?;
    }
    if rt::lt(&v_back, &V::Int(0))? {
        return Ok(self::_opens_a_state(&[v_after.clone()])?);
    }
    v_stands = rt::index(&v_words, &v_back)?;
    if rt::contains(&rt::g(n::G_BE_BEFORE_A_STATE), &v_stands)? {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_THIRD_PERSON_BE), &v_stands)? {
        return Ok(self::_ends_a_state(&[v_after.clone(), V::Bool(!(rt::ge(&v_back, &V::Int(1))? && (rt::contains(&rt::g(n::G_PERSON_WORDS), &rt::index(&v_words, &rt::sub(&v_back, &V::Int(1))?)?)? || rt::contains(&rt::g(n::G_OBJECT_PRONOUN), &rt::index(&v_words, &rt::sub(&v_back, &V::Int(1))?)?)?)))])?);
    }
    if rt::contains(&rt::g(n::G_CAUSES_A_STATE), &v_stands)? {
        return Ok({ let o135 = V::Bool(rt::lt(&v_back, &v_end)?); if rt::truthy(&o135) { o135 } else { self::_ends_a_state(&[v_after.clone(), V::Bool(false)])? } });
    }
    if (rt::contains(&rt::g(n::G_OBJECT_PRONOUN), &v_stands)? && rt::ge(&v_back, &V::Int(1))? && rt::contains(&rt::g(n::G_CAUSES_A_STATE), &rt::index(&v_words, &rt::sub(&v_back, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::eq_str(&v_stands, "my") && rt::ge(&v_back, &V::Int(1))? && rt::contains(&rt::g(n::G_CAUSES_A_STATE), &rt::index(&v_words, &rt::sub(&v_back, &V::Int(1))?)?)?) {
        return Ok(self::_ends_a_state(&[v_after.clone(), V::Bool(false)])?);
    }
    v_wide = v_back.clone();
    'l136: loop {
        if !(rt::ge(&v_wide, &V::Int(0))? && rt::truthy(&self::_measures_a_state(&[rt::index(&v_words, &v_wide)?, V::Bool(true)])?)) { break 'l136; }
        let z137 = V::Int(1);
        rt::isub(&mut v_wide, &z137)?;
    }
    if (rt::lt(&v_wide, &v_back)? && rt::ge(&v_wide, &V::Int(0))? && rt::contains(&rt::g(n::G_BE_BEFORE_A_STATE), &rt::index(&v_words, &v_wide)?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::lt(&v_wide, &v_back)? && rt::lt(&v_wide, &V::Int(0))?) {
        return Ok(self::_opens_a_state(&[v_after.clone()])?);
    }
    return Ok(V::Bool(false));
}
static SIG__where_a_state_stands: rt::Sig = rt::Sig { name: "_where_a_state_stands", params: &["before", "before_before", "after", "before_words"], positional: 4, vararg: false, kwarg: false };

/// True when what follows a state is where a state can end: nothing, a function word, a time.
///
/// `opening` is for the word that opens a line: there is nothing in front of it to say a state is
/// what the line is about, so a word that a thing can be followed by ("nappy after nappy") is not
/// taken as the end of one.
pub fn _ends_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    let mut v_opening = a[1].clone();
    if (rt::is_none(&v_after) || rt::eq_str(&v_after, "|") || rt::contains(&rt::g(n::G_AFTER_A_STATE), &v_after)?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&v_opening) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&rt::g(n::G_TIMES_A_STATE), &v_after)? || rt::contains(&rt::g(n::G_AFTER_A_TIME), &v_after)? || rt::contains(&rt::g(n::G_A_STATE_THEN_A_TIME), &v_after)?)));
}
static SIG__ends_a_state: rt::Sig = rt::Sig { name: "_ends_a_state", params: &["after", "opening"], positional: 2, vararg: false, kwarg: false };

/// True when what follows a word that opens a line is a state rather than a thing.
///
/// A state that opens a line is the whole of what they said ("exausted", "exausted from work",
/// "worrid about money", "nackered all the time"), so it is repaired; a word that opens a line
/// and is followed by a thing is part of that thing, so it is not ("nappy cream", "nappy rash",
/// "nappy change", "nappy bag", "nappy bin"). Only the word right after it decides, and every
/// function word - a preposition, a joiner, a time word, a determiner - says the line is about a
/// state, so the list of things does not have to be written down.
///
/// A word that says when is not one of those, because a thing is followed by one as easily as a
/// state is: "nappy yesterday" is a nappy, and the line would have to say a state some other way
/// ("i was nackered yesterday") before the word is read as one.
pub fn _opens_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    return Ok({ let o138 = self::_ends_a_state(&[v_after.clone(), V::Bool(true)])?; if rt::truthy(&o138) { o138 } else { V::Bool(rt::contains(&rt::g(n::G_NOT_A_THING), &v_after)?) } });
}
static SIG__opens_a_state: rt::Sig = rt::Sig { name: "_opens_a_state", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// True when this is a measure word spelt wrong ("completey exausted", "absolutley terified").
///
/// The measure words are ordinary words, so a slip in one of them is repaired anywhere; this is
/// only about the frame, which cannot see that the word in front of a state is still a measure
/// word with a letter missing. Only words long enough to be no other word with one letter
/// different, so "realy" and "completly" count and "to" and "so" do not.
///
/// The closed list is not the whole story, because the "-ly" is what says a word measures a state
/// (`_measures_a_state`) and the words in the list above are the ones people say, not the ones
/// they type. A slip that breaks the ending is then in neither: `absolutley`, `extremley`,
/// `genuinly` and `realy` are none of them one letter from a word of the list, and none of them
/// ends in "ly" any more, so `im absolutley terified` lost the feeling the spelled line keeps.
///
/// The ending itself is what gets typed wrong, and it is typed wrong in one of two ways: the "l"
/// and the "y" of "-ly" in the wrong order ("absolutley", "extremley") or a doubled "l" typed
/// once ("totaly", "realy"). Both leave a word ending in "y" with a single "l" among its last
/// three letters, which no other long word has - "safety", "memory", "quality", "mouldy",
/// "floppy", "turkey" all end in a letter that is not the "l" of the ending, and the short words
/// that do ("barley", "parsley", "trolley") are shorter than an adverb of that shape. The adverb
/// itself is often not in the vocabulary at all ("absolutely", "extremely" are made by an ending
/// rule rather than written down, and their stem is not either), so it is the shape of the ending
/// that is read, and no list of adverbs is asked for and none is kept.
pub fn _a_measure_spelt_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if !(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(6))? && rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
        return Ok(V::Bool(false));
    }
    if { let mut r139 = false;
    'g139: for x140 in rt::iter(&rt::g(n::G_AMOUNT_BEFORE_A_STATE))? {
    let v_measure = x140;
    if rt::truthy(&self::_one_letter_apart(&[v_word.clone(), v_measure.clone()])?) { r139 = true; break 'g139; }
    }
r139 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 60).clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o141 = V::Bool(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(9))?); if !rt::truthy(&o141) { o141 } else { rt::method(&v_word, "endswith", &[rt::k(K + 61 /* ley */).clone()], &[])? } });
}
static SIG__a_measure_spelt_wrong: rt::Sig = rt::Sig { name: "_a_measure_spelt_wrong", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when this word only says how much or how, not what.
///
/// The measure words are a closed list of the ones people type ("so", "very", "not", "dead",
/// "proper"), and any word made into an adverb with "-ly": "im absolutely exausted", "im
/// literally exausted", "im utterly exausted" are the same state as "im exausted", and a list
/// of intensifiers is a list somebody has to keep adding to (lilac-cherry, #5358). The "-ly"
/// is what says the word is about the state rather than a thing, so "im genuinely exausted"
/// reads without anybody naming "genuinely" here.
pub fn _measures_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_wide = a[1].clone();
    if (rt::truthy(&v_wide) && rt::contains(&rt::g(n::G_PHRASE_MEASURES), &v_word)?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o145 = V::Bool(rt::contains(&rt::g(n::G_AMOUNT_BEFORE_A_STATE), &v_word)?); if rt::truthy(&o145) { o145 } else { { let o144 = V::Bool(rt::contains(&rt::g(n::G_BARE_TO), &v_word)?); if rt::truthy(&o144) { o144 } else { { let o142 = { let o143 = V::Bool(rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))?); if !rt::truthy(&o143) { o143 } else { rt::method(&v_word, "endswith", &[rt::k(K + 12 /* ly */).clone()], &[])? } }; if rt::truthy(&o142) { o142 } else { self::_a_measure_spelt_wrong(&[v_word.clone()])? } } } } } });
}
static SIG__measures_a_state: rt::Sig = rt::Sig { name: "_measures_a_state", params: &["word", "wide"], positional: 2, vararg: false, kwarg: false };

/// The feeling a word is when one of its letters was typed twice, or None.
///
/// "im saad", "im maad", "im loow", "im shyy", "im lonelyy": the letter that came out twice is
/// one letter too many, and the word without it is a feeling. The one-edit reader in
/// `_one_letter_apart` refuses these on purpose - a letter typed into a word only counts when it
/// is a vowel, and a four letter word needs its feeling to be longer than it is, because a word
/// that short is as often a name - and the doubled letter is not always a vowel ("lonelyy").
/// Nothing is lost by reading the one slip on its own terms: the word being read is not in the
/// lexicon, and the word without the doubled letter is a feeling and not a name.
pub fn _a_letter_typed_twice(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_place = V::Undef;
    let mut v_shorter = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)?) {
        return Ok(V::None);
    }
    'l147: for x146 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_word)?), &V::Int(1))?], &[])?)? {
        v_place = x146;
        if !rt::eq(&rt::index(&v_word, &v_place)?, &rt::index(&v_word, &rt::add(&v_place, &V::Int(1))?)?) {
            continue 'l147;
        }
        v_shorter = rt::add(&rt::slice(&v_word, &V::None, &v_place, &V::None)?, &rt::slice(&v_word, &rt::add(&v_place, &V::Int(1))?, &V::None, &V::None)?)?;
        if rt::contains(&rt::g(crate::understanding::lexicon::n::G_FEELINGS), &v_shorter)? {
            return Ok(v_shorter.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_letter_typed_twice: rt::Sig = rt::Sig { name: "_a_letter_typed_twice", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when this word is the name a line introduces rather than a state it states.
///
/// The five shapes are the ones a person gives their name in, and none of them is a shape a
/// feeling comes in: a greeting in front of it, "this is X", an "X here" or "X from <place>"
/// tail, an age after it, or a word at the front of the line that the verb after it has as its
/// subject ("saad is my brother"): a state is what a line says about somebody, not what it
/// says about a word.
pub fn _an_introduction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_before_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_before_words = a[3].clone();
    let mut v_after_words = a[4].clone();
    let mut v_word = V::Undef;
    'l150: for x148 in rt::iter(&{ let o149 = v_before_words.clone(); if rt::truthy(&o149) { o149 } else { rt::k(K + 20).clone() } })? {
        v_word = x148;
        if rt::contains(&rt::g(n::G_INTRODUCING_A_PERSON), &v_word)? {
            return Ok(V::Bool(true));
        }
    }
    if rt::contains(&rt::g(n::G_INTRODUCING_AFTER), &v_after)? {
        return Ok(V::Bool(true));
    }
    if (rt::eq_str(&v_before, "is") && rt::contains(rt::k(K + 63), &v_before_before)?) {
        return Ok(V::Bool(true));
    }
    if (rt::eq_str(&v_after, "is") && rt::contains(rt::k(K + 64), &v_before)?) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(rt::k(K + 65), &v_after)? || rt::truthy(&rt::method(&{ let o151 = v_after.clone(); if rt::truthy(&o151) { o151 } else { rt::k(K + 0 /*  */).clone() } }, "isdigit", &[], &[])?)) {
        'l154: for x152 in rt::iter(&rt::slice(&rt::b(B::list, &[{ let o153 = v_after_words.clone(); if rt::truthy(&o153) { o153 } else { rt::k(K + 20).clone() } }], &[])?, &V::None, &V::Int(3), &V::None)?)? {
            v_word = x152;
            if rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__an_introduction: rt::Sig = rt::Sig { name: "_an_introduction", params: &["before", "before_before", "after", "before_words", "after_words"], positional: 5, vararg: false, kwarg: false };

/// The one state word `word` is a letter away from, or None.
///
/// This is a whole-letter test, not the vowel-only one `_a_slip_of_a_state` makes, and it is
/// only asked where the line itself says the word is how the person is: a letter typed wrong
/// is the ordinary slip of a state word ("hungy", "thisty", "colde"), and the state list is
/// the closed one, so nothing else in the language is a letter from one of them. The word has
/// to be the last word of the clause as well, because "been staring at a screen all day" is a
/// letter from "starving" and is not about hunger at all.
pub fn _a_letter_wrong_in_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_found = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)?) {
        return Ok(V::None);
    }
    v_found = V::set({ let mut t155 = rt::Set::default();
    for x156 in rt::iter(&rt::g(n::G_STATES_OF_A_PERSON))? {
    let v_state = x156;
    if !(rt::eq(&rt::slice(&v_state, &V::None, &V::Int(1), &V::None)?, &rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?) && rt::truthy(&self::_a_letter_apart(&[v_word.clone(), v_state.clone()])?)) { continue; }
    let y155 = v_state.clone();
    rt::set_put(&mut t155, y155)?;
    }
t155 });
    if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(rt::method(&v_found, "pop", &[], &[])?);
    }
    return Ok(V::None);
}
static SIG__a_letter_wrong_in_a_state: rt::Sig = rt::Sig { name: "_a_letter_wrong_in_a_state", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when one letter added, left out, doubled or swapped round makes the other word.
///
/// This is the feeling rule's own test (`_one_letter_apart`) with the consonant let in: people
/// do type "hungy" for hungry and "thisty" for thirsty, a consonant left out in the middle,
/// and "dizzzy" with one letter doubled. A letter on the front or the end of a whole word is
/// still not a slip, which is what keeps "im busy" out of it.
pub fn _a_letter_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    if rt::truthy(&self::_one_letter_apart(&[v_word.clone(), v_other.clone()])?) {
        return Ok(V::Bool(true));
    }
    if !rt::eq(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?))?], &[])?, &V::Int(1)) {
        return Ok(V::Bool(false));
    }
    let w157 = if rt::lt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_other)?))? { V::tuple(vec![v_word.clone(), v_other.clone()]) } else { V::tuple(vec![v_other.clone(), v_word.clone()]) };
    let u157 = rt::unpack(&w157, 2)?;
    v_short = u157[0].clone();
    v_long = u157[1].clone();
    return Ok(V::Bool({ let mut r158 = false;
    'g158: for x159 in rt::iter(&rt::b(B::range, &[V::Int(1), V::int(rt::len(&v_long)?)], &[])?)? {
    let v_i = x159;
    if rt::eq(&v_short, &rt::add(&rt::slice(&v_long, &V::None, &v_i, &V::None)?, &rt::slice(&v_long, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)?) { r158 = true; break 'g158; }
    }
r158 }));
}
static SIG__a_letter_apart: rt::Sig = rt::Sig { name: "_a_letter_apart", params: &["word", "other"], positional: 2, vararg: false, kwarg: false };

/// The feeling a misspelt feeling word names, or None.
///
/// A feeling word is a closed list, so one letter out is still that feeling: "knackerd" is
/// "knackered", "shatterd" is "shattered", "worrid" is "worried", "exausted" is
/// "exhausted". This is the class a general spell-fixer has to refuse, because next to an
/// ordinary word the shortest edit is another ordinary word; next to a feeling word there is
/// nothing to confuse it with. A word that could be two feelings is left alone.
///
/// Only where a state can stand: after a be-form, with at most one measure word between ("im so
/// exausted", "she was knackerd", "i feel awsome"). Every other feeling repair in this file is
/// framed like that and this one was not, so a real word the lexicon does not hold became the
/// feeling anywhere in the line: "how do i change a nappy" was read as "snappy" (four deck
/// lines, and the question reached the pool for a short temper), "my nappy bag is heavy" as
/// "snappy bag". The frame is the second guard, after the lexicon.
pub fn _near_a_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_before_before = a[2].clone();
    let mut v_after = a[3].clone();
    let mut v_alone = a[4].clone();
    let mut v_before_words = a[5].clone();
    let mut v_after_words = a[6].clone();
    let mut v_twice = V::Undef;
    let mut v_found = V::Undef;
    if (!rt::truthy(&v_alone) && !rt::truthy(&self::_where_a_state_stands(&[v_before.clone(), v_before_before.clone(), v_after.clone(), v_before_words.clone()])?)) {
        return Ok(V::None);
    }
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_NOT_A_FEELING), &v_word)?) {
        return Ok(V::None);
    }
    v_twice = self::_a_letter_typed_twice(&[v_word.clone()])?;
    if (rt::truthy(&v_twice) && !rt::truthy(&self::_an_introduction(&[v_before.clone(), v_before_before.clone(), v_after.clone(), v_before_words.clone(), v_after_words.clone()])?)) {
        return Ok(v_twice.clone());
    }
    if rt::eq(&V::int(rt::len(&v_word)?), &V::Int(4)) {
        if (!rt::is_none(&v_after) && !rt::eq_str(&v_after, "|")) {
            return Ok(V::None);
        }
        if rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)? {
            return Ok(V::None);
        }
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 66 /* cious */).clone()], &[])?) && rt::contains(&rt::g(crate::understanding::lexicon::n::G_FEELINGS), &rt::add(&rt::slice(&v_word, &V::None, &V::Int(-5), &V::None)?, rt::k(K + 67 /* xious */))?)?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-5), &V::None)?, rt::k(K + 67 /* xious */))?);
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 68 /* ctious */).clone()], &[])?) && rt::contains(&rt::g(crate::understanding::lexicon::n::G_FEELINGS), &rt::add(&rt::slice(&v_word, &V::None, &V::Int(-6), &V::None)?, rt::k(K + 67 /* xious */))?)?) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-6), &V::None)?, rt::k(K + 67 /* xious */))?);
    }
    v_found = rt::b(B::sorted, &[rt::generator({ let mut l160: Vec<V> = Vec::new();
    for x161 in rt::iter(&rt::g(crate::understanding::lexicon::n::G_FEELINGS))? {
    let v_feeling = x161;
    if !(rt::truthy(&self::_one_letter_apart(&[v_word.clone(), v_feeling.clone()])?) && (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(5))? || rt::eq(&V::int(rt::len(&v_feeling)?), &rt::add(&V::int(rt::len(&v_word)?), &V::Int(1))?)) && !rt::truthy(&self::_a_consonant_left_out_of_an_ing_word(&[v_word.clone(), v_feeling.clone()])?)) { continue; }
    l160.push(v_feeling.clone());
    }
l160 })], &[])?;
    if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(rt::method(&v_found, "pop", &[], &[])?);
    }
    if (rt::contains(rt::k(K + 64), &v_after)? && rt::truthy(&self::_the_state_is_the_whole_frame(&[v_before.clone(), v_before_before.clone(), v_before_words.clone()])?)) {
        return Ok(self::the_feeling_two_letters_are_gone_from(&[v_word.clone()])?);
    }
    return Ok(V::None);
}
static SIG__near_a_feeling: rt::Sig = rt::Sig { name: "_near_a_feeling", params: &["word", "before", "before_before", "after", "alone", "before_words", "after_words"], positional: 7, vararg: false, kwarg: false };

/// True when the only difference is a consonant missing from a word ending in "-ing".
///
/// A vowel is what people leave out of an "-ing" word when the keys are under the fingers
/// ("starvng", "annoyng", "depresing"), so a vowel is the whole of the slip the frame and the
/// closed feeling list were built to catch. A consonant left out of an "-ing" word is an
/// ordinary verb underneath instead, and the feeling on the list is another word: "staring" is
/// "stare" with "-ing" on it and only the "v" of "starving" makes it a state, so "been staring
/// at a screen all day" was read as "been starving at a screen all day". The frame cannot see
/// the difference - "ive been exausted" and "ive been staring" stand in the same place - so the
/// letter is what decides.
pub fn _a_consonant_left_out_of_an_ing_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_feeling = a[1].clone();
    let mut v_i = V::Undef;
    if (!rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) || !rt::eq(&V::int(rt::len(&v_feeling)?), &rt::add(&V::int(rt::len(&v_word)?), &V::Int(1))?)) {
        return Ok(V::Bool(false));
    }
    v_i = V::Int(0);
    'l162: loop {
        if !(rt::lt(&v_i, &V::int(rt::len(&v_word)?))? && rt::eq(&rt::index(&v_word, &v_i)?, &rt::index(&v_feeling, &v_i)?)) { break 'l162; }
        let z163 = V::Int(1);
        rt::iadd(&mut v_i, &z163)?;
    }
    return Ok(V::Bool((rt::eq(&rt::slice(&v_word, &v_i, &V::None, &V::None)?, &rt::slice(&v_feeling, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?) && !rt::contains(&rt::g(n::G_VOWEL_SET), &rt::index(&v_feeling, &v_i)?)?)));
}
static SIG__a_consonant_left_out_of_an_ing_word: rt::Sig = rt::Sig { name: "_a_consonant_left_out_of_an_ing_word", params: &["word", "feeling"], positional: 2, vararg: false, kwarg: false };

/// True when nothing but the person or the be-form stands in front of the state.
///
/// Two letters out is a long enough slip for two different words to be that close, and a state
/// said of a thing is where the two meet: "my phone screen is cracked" is a screen, "cracked"
/// being "crackered" by two letters. So this repair only reaches a line whose subject is the
/// person - "im stessd", "im so stessd", "she was stessd" - and stands down the moment a thing is
/// named in front of the be-form ("my phone screen is cracked", "the table leg is cracked").
pub fn _the_state_is_the_whole_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_before_before = a[1].clone();
    let mut v_before_words = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_back = V::Undef;
    v_words = V::list({ let mut l164: Vec<V> = Vec::new();
    for x165 in rt::iter(&if !rt::is_none(&v_before_words) { v_before_words.clone() } else { V::tuple(vec![v_before_before.clone(), v_before.clone()]) })? {
    let v_word = x165;
    if !rt::truthy(&v_word) { continue; }
    l164.push(v_word.clone());
    }
l164 });
    v_back = rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?;
    'l166: loop {
        if !(rt::ge(&v_back, &V::Int(0))? && rt::truthy(&self::_measures_a_state(&[rt::index(&v_words, &v_back)?, V::Bool(false)])?)) { break 'l166; }
        let z167 = V::Int(1);
        rt::isub(&mut v_back, &z167)?;
    }
    return Ok(V::Bool(rt::eq(&v_back, &V::Int(0))));
}
static SIG__the_state_is_the_whole_frame: rt::Sig = rt::Sig { name: "_the_state_is_the_whole_frame", params: &["before", "before_before", "before_words"], positional: 3, vararg: false, kwarg: false };

/// The feeling a long word has lost two letters of, or None: "stessd" is "stressed".
///
/// Its own function because the name store has to ask the same question: "im stessd" was read
/// as a state and answered "Hi Stessd", and the name was kept for the rest of the chat
/// ("whats my name" then said Stessd). A word this long has room for two letters, and the slip
/// is always the same shape - letters left out, never swapped - so the test is that the typed
/// word is the feeling with one or two letters taken out, first letter kept. Two candidates and
/// a common name are refused: "im sarah" and "im katie" are people, not a state.
pub fn the_feeling_two_letters_are_gone_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    if !rt::isa(&v_word, &[B::str]) {
        return Ok(V::None);
    }
    v_low = rt::lower(&rt::strip(&v_word)?)?;
    if (rt::lt(&V::int(rt::len(&v_low)?), &V::Int(6))? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_low)?) {
        return Ok(V::None);
    }
    v_found = rt::b(B::sorted, &[rt::generator({ let mut l168: Vec<V> = Vec::new();
    for x169 in rt::iter(&rt::g(crate::understanding::lexicon::n::G_FEELINGS))? {
    let v_feeling = x169;
    if !rt::truthy(&self::_two_letters_out(&[v_low.clone(), v_feeling.clone()])?) { continue; }
    l168.push(v_feeling.clone());
    }
l168 })], &[])?;
    return Ok(if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) { rt::index(&v_found, &V::Int(0))? } else { V::None });
}
static SIG_the_feeling_two_letters_are_gone_from: rt::Sig = rt::Sig { name: "the_feeling_two_letters_are_gone_from", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// `word` is `feeling` with one or two letters taken out of it, and nothing else changed.
pub fn _two_letters_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_feeling = a[1].clone();
    let mut v_rest = V::Undef;
    if (!rt::contains(rt::k(K + 69), &rt::sub(&V::int(rt::len(&v_feeling)?), &V::int(rt::len(&v_word)?))?)? || !rt::eq(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, &rt::slice(&v_feeling, &V::None, &V::Int(1), &V::None)?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_one_letter_apart(&[v_word.clone(), v_feeling.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::b(B::iter, &[v_feeling.clone()], &[])?;
    return Ok(V::Bool({ let mut r170 = true;
    'g170: for x171 in rt::iter(&v_word)? {
    let v_letter = x171;
    if !rt::contains(&v_rest, &v_letter)? { r170 = false; break 'g170; }
    }
r170 }));
}
static SIG__two_letters_out: rt::Sig = rt::Sig { name: "_two_letters_out", params: &["word", "feeling"], positional: 2, vararg: false, kwarg: false };

/// "confuse" is "confused": a feeling typed with its ending left off, or None.
///
/// "im confuse", "im annoy", "im bore" and "im excit" are how people type when the ending of
/// the word they mean does not come out, and they are words already ("confuse" is a verb), so
/// the misspelling fixer may not touch them - but next to "im" they are the feeling. The same
/// slip costs the last letter of "nervous", "anxious" and "miserable" ("im nervou", "im anxio",
/// "im miserabl"), and it can cost the whole of a longer ending - a whole "-ing", "-l" or
/// "-ty": "im gratefu", "im guil", "im awfu", "im anxie", "im dread", "im mourn" and
/// "im emotiona" were each answered "Nice to meet you, Gratefu". Only the closed feeling list
/// is consulted, and only the endings a feeling word takes, so a name is still a name
/// ("im matt", "im justin", "im anna").
pub fn _feeling_without_its_ending(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_known = V::Undef;
    let mut v_ending = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
        return Ok(V::None);
    }
    v_known = rt::bit_or(&rt::g(crate::understanding::lexicon::n::G_FEELINGS), &rt::g(crate::understanding::lexicon::n::G_A_STATE))?;
    if rt::contains(&v_known, &v_word)? {
        return Ok(V::None);
    }
    'l173: for x172 in rt::iter(rt::k(K + 70))? {
        v_ending = x172;
        if rt::contains(&v_known, &rt::add(&v_word, &v_ending)?)? {
            return Ok(rt::add(&v_word, &v_ending)?);
        }
    }
    return Ok(V::None);
}
static SIG__feeling_without_its_ending: rt::Sig = rt::Sig { name: "_feeling_without_its_ending", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when this word is a feeling word, or a slip of one the engine repairs.
///
/// The reading already lowers a misspelt feeling to that feeling, so a module that takes a
/// bare word for a name has to ask the same question, or a person typing one word about
/// themselves is welcomed by name: "im knackerd" was answered "Nice to meet you, Knackerd".
/// A name that the one-edit fixer would bend is still a name ("im matt", "im justin"), and so
/// is a word that only looks like a state.
pub fn reads_as_a_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    if !rt::isa(&v_word, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_low = rt::lower(&rt::method(&rt::strip(&v_word)?, "strip", &[rt::k(K + 71 /* .,!?;:'\"() */).clone()], &[])?)?;
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&v_low, "isalpha", &[], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_feeling_without_its_ending(&[v_low.clone()])?) || rt::truthy(&self::_a_letter_wrong_in_a_state(&[v_low.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_SOUNDS_LIKE_A_FEELING), &v_low)? {
        return Ok(V::Bool(true));
    }
    if { let mut r174 = false;
    'g174: for x175 in rt::iter(&self::_token(&[v_low.clone(), V::list(vec![]), V::None, V::None, V::None, V::Bool(true), V::None, V::None])?)? {
    let v_word = x175;
    if (rt::contains(&rt::g(crate::understanding::lexicon::n::G_FEELINGS), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_A_STATE), &v_word)? || rt::contains(&rt::g(n::G_STATES_OF_A_PERSON), &v_word)?) { r174 = true; break 'g174; }
    }
r174 } {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::bit_or(&rt::g(crate::understanding::lexicon::n::G_FEELINGS), &rt::g(crate::understanding::lexicon::n::G_A_STATE))?, &rt::add(&v_low, rt::k(K + 49 /* d */))?)? {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_a_vowel_left_out_of_a_state(&[v_low.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG_reads_as_a_feeling: rt::Sig = rt::Sig { name: "reads_as_a_feeling", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The state a short word had a vowel left out of, or None: "spnt" is "spent", "bet" is "beat".
///
/// Only a vowel that was never typed, never a letter changed: a short word with one letter
/// changed is usually another word and often somebody's name ("sid" is not "sad"), and no name
/// people are given is a state with a vowel missing - the one that looked like it, "don" for
/// "done", is on the common names list and is left alone. A word the lexicon knows keeps its
/// own meaning ("bat" is not "beat").
pub fn _a_vowel_left_out_of_a_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_found = V::Undef;
    if (!{ let c176_0 = V::Int(3); let c176_1 = V::int(rt::len(&v_word)?); rt::le(&c176_0, &c176_1)? && { let c176_2 = V::Int(5); rt::lt(&c176_1, &c176_2)? } } || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)?) {
        return Ok(V::None);
    }
    v_found = rt::b(B::sorted, &[rt::generator({ let mut l177: Vec<V> = Vec::new();
    for x178 in rt::iter(&rt::bit_or(&rt::g(crate::understanding::lexicon::n::G_FEELINGS), &rt::g(crate::understanding::lexicon::n::G_A_STATE))?)? {
    let v_state = x178;
    if !(rt::eq(&V::int(rt::len(&v_state)?), &rt::add(&V::int(rt::len(&v_word)?), &V::Int(1))?) && rt::contains(&self::_one_vowel_less(&[v_state.clone()])?, &v_word)?) { continue; }
    l177.push(v_state.clone());
    }
l177 })], &[])?;
    return Ok(if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) { rt::index(&v_found, &V::Int(0))? } else { V::None });
}
static SIG__a_vowel_left_out_of_a_state: rt::Sig = rt::Sig { name: "_a_vowel_left_out_of_a_state", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every way of leaving one vowel out of the word, as a set.
pub fn _one_vowel_less(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::set({ let mut t179 = rt::Set::default();
    for x180 in rt::iter(&rt::b(B::enumerate, &[v_word.clone()], &[])?)? {
    let u181 = rt::unpack(&x180, 2)?;
    let v_at = u181[0].clone();
    let v_letter = u181[1].clone();
    if !(rt::contains(&rt::g(n::G_VOWEL_SET), &v_letter)? && { let c182_0 = V::Int(0); let c182_1 = v_at.clone(); rt::lt(&c182_0, &c182_1)? && { let c182_2 = rt::sub(&V::int(rt::len(&v_word)?), &V::Int(1))?; rt::lt(&c182_1, &c182_2)? } }) { continue; }
    let y179 = rt::add(&rt::slice(&v_word, &V::None, &v_at, &V::None)?, &rt::slice(&v_word, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)?;
    rt::set_put(&mut t179, y179)?;
    }
t179 }));
}
static SIG__one_vowel_less: rt::Sig = rt::Sig { name: "_one_vowel_less", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the word is the sound of a feeling ("board" is bored), not its spelling.
///
/// A module that files a bare word as a name asks this as well, because "im board" is how
/// somebody says they are bored, not what they are called. It is a separate question from
/// `reads_as_a_feeling`, which is about the word as it is spelt, and it is the caller with the
/// whole line in front of it that decides: "my name is board" names a person.
pub fn reads_as_a_sound(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    if !rt::isa(&v_word, &[B::str]) {
        return Ok(V::Bool(false));
    }
    v_low = rt::lower(&rt::method(&rt::strip(&v_word)?, "strip", &[rt::k(K + 71 /* .,!?;:'\"() */).clone()], &[])?)?;
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&v_low, "isalpha", &[], &[])?)) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::understanding::ID, "kinds")?;
    return Ok(V::Bool(!rt::is_none(&crate::understanding::kinds::feeling_by_sound(&[v_low.clone()])?)));
}
static SIG_reads_as_a_sound: rt::Sig = rt::Sig { name: "reads_as_a_sound", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// What the engine reads this one token as, alone: "gd" is "good", "y" is "why".
///
/// A module holding its own list of words that cannot be a name asks this rather than the
/// private table, so "im gd" is caught by the same lists that hold "im good".
pub fn repaired_tokens(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    if !rt::isa(&v_word, &[B::str]) {
        return Ok(V::list(vec![]));
    }
    v_low = rt::lower(&rt::method(&rt::strip(&v_word)?, "strip", &[rt::k(K + 71 /* .,!?;:'\"() */).clone()], &[])?)?;
    if !rt::truthy(&v_low) {
        return Ok(V::list(vec![]));
    }
    return Ok(rt::b(B::list, &[self::_token(&[v_low.clone(), V::list(vec![]), V::None, V::None, V::None, V::Bool(true), V::None, V::None])?], &[])?);
}
static SIG_repaired_tokens: rt::Sig = rt::Sig { name: "repaired_tokens", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// What the engine's own tables read this one token as, or [] when only a guess would.
///
/// ``repaired_tokens`` also carries the fixer's guesses, and those need the "says more than
/// the word did" guard: a cut is not evidence ("ann" collapses to "an", and "an" is not a
/// reason to doubt somebody's name). A curated entry is evidence on its own - the table
/// says what the word stands for - so "hungrey" is "hungry" even though that is one letter
/// shorter, and a module that holds its own list of words asks this rather than re-reading
/// the tables.
pub fn spelled(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_table = V::Undef;
    if !rt::isa(&v_word, &[B::str]) {
        return Ok(V::list(vec![]));
    }
    v_low = rt::lower(&rt::method(&rt::strip(&v_word)?, "strip", &[rt::k(K + 71 /* .,!?;:'\"() */).clone()], &[])?)?;
    if !rt::truthy(&v_low) {
        return Ok(V::list(vec![]));
    }
    'l184: for x183 in rt::iter(&V::tuple(vec![rt::g(crate::understanding::lexicon::n::G_CHAT), rt::g(crate::understanding::lexicon::n::G_EXPAND), rt::g(crate::understanding::lexicon::n::G_US_SPELLINGS), rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), rt::g(crate::understanding::lexicon::n::G_URGENT_MISSPELLINGS)]))? {
        v_table = x183;
        if rt::contains(&v_table, &v_low)? {
            return Ok(rt::split(&rt::index(&v_table, &v_low)?)?);
        }
    }
    return Ok(V::list(vec![]));
}
static SIG_spelled: rt::Sig = rt::Sig { name: "spelled", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the only change is an un-doubled consonant in front of -ing, -ed, -er, -est.
///
/// Both spellings are English words and they say different things: "hopping" is not "hoping",
/// "taping" is not "tapping", "planed" is not "planned". Which one the person meant is nowhere
/// in the letters, so the doubled letter in front of an ending is left as it was typed rather
/// than guessed at - "island hopping in greece" was read as "island hoping".
pub fn _unsays_the_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_variant = a[1].clone();
    let mut v_ending = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_doubled = V::Undef;
    if rt::ge(&V::int(rt::len(&v_variant)?), &V::int(rt::len(&v_word)?))? {
        return Ok(V::Bool(false));
    }
    v_ending = 'n185: {     for x186 in rt::iter(rt::k(K + 72))? {
    let v_end = x186;
    if !rt::truthy(&rt::method(&v_variant, "endswith", &[v_end.clone()], &[])?) { continue; }
    break 'n185 v_end.clone();
    }
rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_ending) {
        return Ok(V::Bool(false));
    }
    v_stem = rt::slice(&v_variant, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
    if rt::lt(&V::int(rt::len(&v_stem)?), &V::Int(2))? {
        return Ok(V::Bool(false));
    }
    v_doubled = rt::add(&v_stem, &rt::index(&v_stem, &V::Int(-1))?)?;
    return Ok(V::Bool(rt::eq(&v_word, &rt::add(&v_doubled, &v_ending)?)));
}
static SIG__unsays_the_word: rt::Sig = rt::Sig { name: "_unsays_the_word", params: &["word", "variant"], positional: 2, vararg: false, kwarg: false };

/// Whether this is a word to repair *towards*: the lexicon, or a word the bot's own base writes.
///
/// The repair vocabulary used to be the lexicon alone, so a slip in a word only the bot's cards
/// use was left as typed. "rouitne" and "chloesterol" are one swapped pair from "routine" and
/// "cholesterol" - both of them things the bot has a card about, and neither of them an everyday
/// English word - so nothing was repaired, and the line was read as a word about nothing: the card
/// missed, or the slip was said back to the person ("Same for the drippign"). The words the bot
/// writes in its own keys and answers are spelled by construction (that is what
/// `_words_the_bot_writes` is for), so a slip one letter from one of them is a slip of that word.
pub fn _a_word_of_the_bots(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if rt::contains(&rt::g(n::G_NO_SWAP_TO), &v_word)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&rt::g(n::G_BASE), &v_word)? || rt::contains(&self::_words_the_bot_writes(&[])?, &v_word)?)));
}
static SIG__a_word_of_the_bots: rt::Sig = rt::Sig { name: "_a_word_of_the_bots", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// A high-confidence correction for a word that is not in the lexicon, or None.
///
/// Only typo classes that do not collide with ordinary words are used: a doubled or
/// un-doubled letter ("recomend", "untill"), an ie/ei swap ("recieve"), a left-off final
/// g ("mornin") and a dropped w ("kno"). A confident wrong correction is worse than none, so one-letter
/// substitutions and transpositions are left to the curated MISSPELLINGS map: with a
/// lexicon this size, "three" would otherwise become "there". A test keeps that honest: a
/// real word is never bent into the word the bot answers with ("stairs" is not "stars",
/// "swelling" is not "spelling").
pub fn fix_typo(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_shunned = V::Undef;
    let mut v_stopped = V::Undef;
    let mut v_short = V::Undef;
    let mut v_doubled_once = V::Undef;
    let mut v_best = V::Undef;
    let mut v_a_thing = V::Undef;
    let mut v_candidates = V::Undef;
    let mut v_dropped = V::Undef;
    let mut v_said_as_n = V::Undef;
    let mut v_flat_ed = V::Undef;
    let mut v_left_out = V::Undef;
    let mut v__a_silent_t_put_back = V::Undef;
    let mut v_typed_is_a_word = V::Undef;
    let mut v_words = V::Undef;
    if !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_BASE), &v_word)? {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_TYPED_WORDS), &v_word)? {
        return Ok(V::None);
    }
    if rt::contains(&self::_words_the_bot_writes(&[])?, &v_word)? {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_NOT_A_FEELING), &v_word)? {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_word)? {
        return Ok(V::None);
    }
    v_shunned = self::_shun_variant(&[v_word.clone()])?;
    if rt::truthy(&v_shunned) {
        return Ok(v_shunned.clone());
    }
    v_stopped = self::_stopped_th(&[v_word.clone()])?;
    if rt::truthy(&v_stopped) {
        return Ok(v_stopped.clone());
    }
    v_short = self::_short_double(&[v_word.clone()])?;
    if rt::truthy(&v_short) {
        return Ok(v_short.clone());
    }
    v_doubled_once = self::_doubled_letter_words(&[v_word.clone()])?;
    if (rt::eq(&V::int(rt::len(&v_word)?), &V::Int(3)) && rt::truthy(&v_doubled_once)) {
        v_best = rt::index(&rt::b(B::sorted, &[v_doubled_once.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["w"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
        let _depth = rt::enter()?;
        let mut v_w = a[0].clone();
        Ok(rt::method(&rt::g(n::G_COMMON_RANK), "get", &[v_w.clone(), rt::pow(&V::Int(10), &V::Int(6))?], &[])?)
}) })])?, &V::Int(0))?;
        if rt::lt(&rt::method(&rt::g(n::G_COMMON_RANK), "get", &[v_best.clone(), rt::pow(&V::Int(10), &V::Int(6))?], &[])?, &V::Int(2000))? {
            return Ok(v_best.clone());
        }
    }
    if rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? {
        return Ok(V::None);
    }
    v_a_thing = self::_a_thing_a_letter_short(&[v_word.clone()])?;
    if rt::truthy(&v_a_thing) {
        return Ok(v_a_thing.clone());
    }
    v_candidates = V::list({ let mut l187: Vec<V> = Vec::new();
    for x188 in rt::iter(&self::_double_variants(&[v_word.clone()])?)? {
    let v_w = x188;
    if !(rt::truthy(&self::_a_word_of_the_bots(&[v_w.clone()])?) && !rt::truthy(&self::_unsays_the_word(&[v_word.clone(), v_w.clone()])?)) { continue; }
    l187.push(v_w.clone());
    }
l187 });
    let z189 = v_doubled_once.clone();
    rt::iadd(&mut v_candidates, &z189)?;
    let z190 = V::list({ let mut l191: Vec<V> = Vec::new();
    for x192 in rt::iter(&self::_ie_variants(&[v_word.clone()])?)? {
    let v_w = x192;
    if !rt::truthy(&self::_a_word_of_the_bots(&[v_w.clone()])?) { continue; }
    l191.push(v_w.clone());
    }
l191 });
    rt::iadd(&mut v_candidates, &z190)?;
    v_dropped = self::_dropped_g(&[v_word.clone()])?;
    if rt::truthy(&v_dropped) {
        let _ = rt::method(&v_candidates, "append", &[v_dropped.clone()], &[])?;
    }
    v_said_as_n = self::_an_ing_said_as_n(&[v_word.clone()])?;
    if rt::truthy(&v_said_as_n) {
        let _ = rt::method(&v_candidates, "append", &[v_said_as_n.clone()], &[])?;
    }
    let z193 = V::list({ let mut l194: Vec<V> = Vec::new();
    for x195 in rt::iter(&self::_dropped_letter(&[v_word.clone()])?)? {
    let v_w = x195;
    if !rt::truthy(&self::_a_word_of_the_bots(&[v_w.clone()])?) { continue; }
    l194.push(v_w.clone());
    }
l194 });
    rt::iadd(&mut v_candidates, &z193)?;
    let z196 = V::list({ let mut l197: Vec<V> = Vec::new();
    for x198 in rt::iter(&self::_a_leading_h(&[v_word.clone()])?)? {
    let v_w = x198;
    if !rt::truthy(&self::_a_word_of_the_bots(&[v_w.clone()])?) { continue; }
    l197.push(v_w.clone());
    }
l197 });
    rt::iadd(&mut v_candidates, &z196)?;
    let z199 = V::list({ let mut l200: Vec<V> = Vec::new();
    for x201 in rt::iter(&self::_extra_vowel(&[v_word.clone()])?)? {
    let v_w = x201;
    if !rt::truthy(&self::_a_word_of_the_bots(&[v_w.clone()])?) { continue; }
    l200.push(v_w.clone());
    }
l200 });
    rt::iadd(&mut v_candidates, &z199)?;
    let z202 = V::list({ let mut l203: Vec<V> = Vec::new();
    for x204 in rt::iter(&self::_missing_vowel(&[v_word.clone()])?)? {
    let v_w = x204;
    if !rt::truthy(&self::_a_word_of_the_bots(&[v_w.clone()])?) { continue; }
    l203.push(v_w.clone());
    }
l203 });
    rt::iadd(&mut v_candidates, &z202)?;
    let z205 = V::list({ let mut l206: Vec<V> = Vec::new();
    for x207 in rt::iter(&self::_a_said_for_an_ending(&[v_word.clone()])?)? {
    let v_w = x207;
    if !(rt::contains(&rt::g(n::G_BASE), &v_w)? || (rt::truthy(&rt::method(&v_w, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_LEXICON), &v_w)?)) { continue; }
    l206.push(v_w.clone());
    }
l206 });
    rt::iadd(&mut v_candidates, &z205)?;
    let z208 = V::list({ let mut l209: Vec<V> = Vec::new();
    for x210 in rt::iter(&self::_swapped_pair(&[v_word.clone()])?)? {
    let v_w = x210;
    if !(rt::truthy(&self::_a_word_of_the_bots(&[v_w.clone()])?) || rt::contains(&rt::g(n::G_URGENT_WORDS), &v_w)?) { continue; }
    l209.push(v_w.clone());
    }
l209 });
    rt::iadd(&mut v_candidates, &z208)?;
    let z211 = V::list({ let mut l212: Vec<V> = Vec::new();
    for x213 in rt::iter(&self::_two_letters_the_wrong_way_round(&[v_word.clone()])?)? {
    let v_w = x213;
    if !rt::truthy(&self::_a_word_of_the_bots(&[v_w.clone()])?) { continue; }
    l212.push(v_w.clone());
    }
l212 });
    rt::iadd(&mut v_candidates, &z211)?;
    v_flat_ed = self::_missing_e(&[v_word.clone()])?;
    if rt::truthy(&v_flat_ed) {
        let _ = rt::method(&v_candidates, "append", &[v_flat_ed.clone()], &[])?;
    }
    let z214 = V::list({ let mut l215: Vec<V> = Vec::new();
    for x216 in rt::iter(&self::_e_kept_before_ing(&[v_word.clone()])?)? {
    let v_w = x216;
    if !rt::contains(&rt::g(n::G_LEXICON), &v_w)? { continue; }
    l215.push(v_w.clone());
    }
l215 });
    rt::iadd(&mut v_candidates, &z214)?;
    v_left_out = self::_an_emergency_word_left_out(&[v_word.clone()])?;
    if rt::truthy(&v_left_out) {
        let _ = rt::method(&v_candidates, "append", &[v_left_out.clone()], &[])?;
    }
    v__a_silent_t_put_back = { static SIG: rt::Sig = rt::Sig { name: "_a_silent_t_put_back", params: &["typed"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_ending = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    'l218: for x217 in rt::iter(rt::k(K + 73))? {
        v_ending = x217;
        if (rt::truthy(&rt::method(&v_typed, "endswith", &[v_ending.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_typed)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(1))?)?) {
            if rt::contains(&rt::g(n::G_VOWELS), &rt::index(&v_typed, &rt::sub(&rt::neg(&V::int(rt::len(&v_ending)?))?, &V::Int(1))?)?)? {
                continue 'l218;
            }
            yielded.push(rt::add(&rt::add(&rt::slice(&v_typed, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?, rt::k(K + 74 /* t */))?, &v_ending)?);
        }
    }
    Ok(rt::generator(yielded))
}) };
    let z219 = V::list({ let mut l220: Vec<V> = Vec::new();
    for x221 in rt::iter(&rt::call(&v__a_silent_t_put_back.clone(), &[v_word.clone()], &[])?)? {
    let v_w = x221;
    if !(rt::contains(&rt::g(n::G_BASE), &v_w)? || rt::contains(&rt::g(n::G_LEXICON), &v_w)?) { continue; }
    l220.push(v_w.clone());
    }
l220 });
    rt::iadd(&mut v_candidates, &z219)?;
    v_typed_is_a_word = V::Bool(rt::contains(&rt::g(n::G_BASE), &v_word)?);
    let z222 = V::list({ let mut l223: Vec<V> = Vec::new();
    for x224 in rt::iter(&self::_double_variants(&[v_word.clone()])?)? {
    let v_w = x224;
    if !(rt::contains(&rt::g(n::G_BASE), &v_w)? && !(rt::truthy(&v_typed_is_a_word) && rt::truthy(&self::_unsays_the_word(&[v_word.clone(), v_w.clone()])?))) { continue; }
    l223.push(v_w.clone());
    }
l223 });
    rt::iadd(&mut v_candidates, &z222)?;
    v_words = rt::b(B::sorted, &[rt::b(B::set, &[v_candidates.clone()], &[])?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["w"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_w = a[0].clone();
    Ok(rt::method(&rt::g(n::G_COMMON_RANK), "get", &[v_w.clone(), rt::pow(&V::Int(10), &V::Int(6))?], &[])?)
}) })])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) {
        return Ok(rt::index(&v_words, &V::Int(0))?);
    }
    if (rt::lt(&rt::method(&rt::g(n::G_COMMON_RANK), "get", &[rt::index(&v_words, &V::Int(0))?, rt::pow(&V::Int(10), &V::Int(6))?], &[])?, &V::Int(120))? && rt::gt(&rt::method(&rt::g(n::G_COMMON_RANK), "get", &[rt::index(&v_words, &V::Int(1))?, rt::pow(&V::Int(10), &V::Int(6))?], &[])?, &V::Int(900))?) {
        return Ok(rt::index(&v_words, &V::Int(0))?);
    }
    return Ok(V::None);
}
static SIG_fix_typo: rt::Sig = rt::Sig { name: "fix_typo", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// How `word` is one letter away from `opener`: "missing", "extra" or None.
///
/// A letter swapped for a different one is not counted: in a word this short a swap says
/// nothing ("who" and "why" are both one swap from "whn"), while a letter added or left out
/// is the shape people type at speed.
pub fn _slip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_opener = a[1].clone();
    let mut v_short = V::Undef;
    let mut v_long = V::Undef;
    let mut v_i = V::Undef;
    if (rt::eq(&v_word, &v_opener) || !rt::eq(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, &rt::slice(&v_opener, &V::None, &V::Int(1), &V::None)?) || !rt::eq(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_opener)?))?], &[])?, &V::Int(1))) {
        return Ok(V::None);
    }
    let w225 = if rt::lt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_opener)?))? { V::tuple(vec![v_word.clone(), v_opener.clone()]) } else { V::tuple(vec![v_opener.clone(), v_word.clone()]) };
    let u225 = rt::unpack(&w225, 2)?;
    v_short = u225[0].clone();
    v_long = u225[1].clone();
    v_i = V::Int(0);
    'l226: loop {
        if !(rt::lt(&v_i, &V::int(rt::len(&v_short)?))? && rt::eq(&rt::index(&v_short, &v_i)?, &rt::index(&v_long, &v_i)?)) { break 'l226; }
        let z227 = V::Int(1);
        rt::iadd(&mut v_i, &z227)?;
    }
    if !rt::eq(&rt::slice(&v_short, &v_i, &V::None, &V::None)?, &rt::slice(&v_long, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?) {
        return Ok(V::None);
    }
    return Ok(if rt::is(&v_short, &v_word) { rt::k(K + 75 /* missing */).clone() } else { rt::k(K + 76 /* extra */).clone() });
}
static SIG__slip: rt::Sig = rt::Sig { name: "_slip", params: &["word", "opener"], positional: 2, vararg: false, kwarg: false };

/// The opener word `word` is one letter away from, or None when none or two fit.
///
/// Openers of two letters are only reached by un-doubling a letter ("hii" -> "hi"), because
/// one letter means too little in a word that short. `normalise` only asks about a word
/// nothing else knows, and only where a clause begins.
pub fn fix_opener(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_doubled = V::Undef;
    let mut v_short = V::Undef;
    let mut v_fits = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_test = V::Undef;
    let mut v_kept = V::Undef;
    if (!rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    v_doubled = V::Bool((rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && rt::eq(&rt::index(&v_word, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?)));
    v_short = V::Bool(rt::eq(&V::int(rt::len(&v_word)?), &V::Int(2)));
    v_fits = V::list(vec![]);
    'l229: for x228 in rt::iter(&rt::g(n::G_OPENERS))? {
        v_opener = x228;
        v_shape = self::_slip(&[v_word.clone(), v_opener.clone()])?;
        if !rt::truthy(&v_shape) {
            continue 'l229;
        }
        if (rt::truthy(&v_short) && !rt::contains(&rt::g(n::G_WH_OPENERS), &v_opener)?) {
            continue 'l229;
        }
        if (rt::eq_str(&v_shape, "extra") && !rt::truthy(&v_doubled)) {
            continue 'l229;
        }
        let _ = rt::method(&v_fits, "append", &[V::tuple(vec![v_opener.clone(), v_shape.clone()])], &[])?;
    }
    'l232: for x230 in rt::iter(&V::tuple(vec![{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["opener"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_word = v_word.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_opener = a[0].clone();
    Ok(V::Bool(rt::eq(&rt::index(&v_opener, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-1))?)))
}) }, { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["opener"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_doubled = v_doubled.clone(); let v_word = v_word.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_opener = a[0].clone();
    Ok({ let o231 = v_doubled.clone(); if !rt::truthy(&o231) { o231 } else { V::Bool(rt::eq(&rt::index(&v_opener, &V::Int(-1))?, &rt::index(&v_word, &V::Int(-2))?)) } })
}) }]))? {
        v_test = x230;
        if rt::gt(&V::int(rt::len(&v_fits)?), &V::Int(1))? {
            v_kept = V::list({ let mut l233: Vec<V> = Vec::new();
            for x234 in rt::iter(&v_fits)? {
            let v_f = x234;
            if !rt::truthy(&rt::call(&v_test.clone(), &[rt::index(&v_f, &V::Int(0))?], &[])?) { continue; }
            l233.push(v_f.clone());
            }
l233 });
            v_fits = if rt::eq(&V::int(rt::len(&v_kept)?), &V::Int(1)) { v_kept.clone() } else { v_fits.clone() };
        }
        if rt::eq(&V::int(rt::len(&v_fits)?), &V::Int(1)) {
            break 'l232;
        }
    }
    return Ok(if rt::eq(&V::int(rt::len(&v_fits)?), &V::Int(1)) { rt::index(&rt::index(&v_fits, &V::Int(0))?, &V::Int(0))? } else { V::None });
}
static SIG_fix_opener: rt::Sig = rt::Sig { name: "fix_opener", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when this is a real word the engine knows, not something it only guessed at.
///
/// The lexicon also holds the ordinary endings of real words ("worries", "weres"), which is
/// what a typo must still be allowed to reach: "weres the best place to park" is "where is",
/// and only a word that is real on its own is left alone.
pub fn _plain_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((rt::contains(&rt::g(n::G_BASE), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)?)));
}
static SIG__plain_word: rt::Sig = rt::Sig { name: "_plain_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Fix a typo in the word a clause opens with, in place.
///
/// The opening word decides how the whole line is read: "whts the weather like tmrw" is a
/// question, "thnks" a thanks, "hii" a hello, and one misspelt letter otherwise leaves the
/// line looking like a statement. The repair stays very narrow: only a word no other rule
/// knows, only where a clause begins (after a discourse word too: "so wy is my boiler..."),
/// and only when exactly one opener is a single slip away.
pub fn _repair_openers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_fixes = a[1].clone();
    let mut v_clause = V::Undef;
    let mut v_start = V::Undef;
    let mut v_word = V::Undef;
    let mut v_fixed = V::Undef;
    'l236: for x235 in rt::iter(&v_clauses)? {
        v_clause = x235;
        'l238: for x237 in rt::iter(&rt::b(B::sorted, &[rt::set(vec![V::Int(0), rt::sub(&V::int(rt::len(&v_clause)?), &V::int(rt::len(&self::strip_leaders(&[v_clause.clone()])?)?))?])?], &[])?)? {
            v_start = x237;
            if rt::ge(&v_start, &V::int(rt::len(&v_clause)?))? {
                continue 'l238;
            }
            v_word = rt::index(&v_clause, &v_start)?;
            if rt::truthy(&self::_plain_word(&[v_word.clone()])?) {
                continue 'l238;
            }
            v_fixed = self::fix_opener(&[v_word.clone()])?;
            if rt::truthy(&v_fixed) {
                let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_fixed.clone()])], &[])?;
                let w239 = self::_token(&[v_fixed.clone(), v_fixes.clone(), V::None, V::None, V::None, V::Bool(false), V::None, V::None])?;
                rt::set_slice(&v_clause, &v_start, &rt::add(&v_start, &V::Int(1))?, &w239)?;
                break 'l238;
            }
        }
    }
    return Ok(v_clauses.clone());
}
static SIG__repair_openers: rt::Sig = rt::Sig { name: "_repair_openers", params: &["clauses", "fixes"], positional: 2, vararg: false, kwarg: false };

/// A leading 4 inside a word is "for": "4get", "4got", "4getting", "4give", "4ever".
///
/// People write the first syllable of a word with the digit, and the word then means
/// nothing to any reader: "i keep 4getting things" came back as an echo of the line where
/// "i keep forgetting things" answers. Only a 4 in front of a word the engine already knows
/// is spelled out, so "i have 4 cats" and "a table for 4" are untouched, and "4tunate"
/// stays as typed because "tunate" is not a word. One 4 per word is all people write
/// ("4give", never "4give4"), so the rest must be letters. The words this happens to put
/// the "for" in front of a g or a vowel ("forget", "forgot", "forgive", "forever"), which is
/// what keeps "4night" and "4ward" from being spelled into a word that does not exist.
pub fn _four_spells_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_rest = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 77 /* 4 */).clone()], &[])?) || !rt::truthy(&rt::method(&rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?, "isalpha", &[], &[])?)) {
        return Ok(V::None);
    }
    v_rest = rt::slice(&v_word, &V::Int(1), &V::None, &V::None)?;
    if !rt::contains(rt::k(K + 78 /* aeioug */), &rt::index(&v_rest, &V::Int(0))?)? {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_BASE), &v_rest)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_rest)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_rest)? || rt::contains(&rt::g(n::G_LEXICON), &v_rest)?) {
        return Ok(rt::add(rt::k(K + 79 /* for */), &v_rest)?);
    }
    return Ok(V::None);
}
static SIG__four_spells_for: rt::Sig = rt::Sig { name: "_four_spells_for", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// 'sooo' -> 'so', 'pleeease' -> 'please'; a variant that is a real word, else None.
///
/// A word stretched in two places still lands: settling every run at once would take
/// "heellooo" to "helo" and throw it away, so the runs are tried in every combination.
pub fn _collapse(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_runs = V::Undef;
    let mut v_choices = V::Undef;
    let mut v_lengths = V::Undef;
    let mut v_variant = V::Undef;
    let mut v_match = V::Undef;
    let mut v_length = V::Undef;
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 80 /* (.)\\1\\1 */).clone(), v_word.clone()], &[])?) {
        return Ok(V::None);
    }
    v_runs = rt::b(B::list, &[rt::b(B::re_finditer, &[rt::k(K + 81 /* (.)\\1+ */).clone(), v_word.clone()], &[])?], &[])?;
    if rt::gt(&V::int(rt::len(&v_runs)?), &V::Int(3))? {
        return Ok(V::None);
    }
    v_choices = V::list({ let mut l240: Vec<V> = Vec::new();
    for x241 in rt::iter(&v_runs)? {
    let v_match = x241;
    l240.push(rt::b(B::range, &[V::Int(1), rt::add(&rt::b(B::min, &[V::Int(3), V::int(rt::len(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?)], &[])?, &V::Int(1))?], &[])?);
    }
l240 });
    'l244: for x242 in rt::iter(&rt::b(B::itertools_product, &{ let mut i243: Vec<V> = Vec::new();
i243.extend(rt::collect(&v_choices)?); i243 }, &[])?)? {
        v_lengths = x242;
        v_variant = v_word.clone();
        'l246: for x245 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[rt::b(B::zip, &[v_runs.clone(), v_lengths.clone()], &[])?], &[])?], &[])?)? {
            let w247 = x245;
            let u247 = rt::unpack(&w247, 2)?;
            v_match = u247[0].clone();
            v_length = u247[1].clone();
            v_variant = rt::add(&rt::add(&rt::slice(&v_variant, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, &rt::mul(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, &v_length)?)?, &rt::slice(&v_variant, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
        }
        if (!rt::eq(&v_variant, &v_word) && rt::contains(&rt::g(n::G_LEXICON), &v_variant)?) {
            return Ok(v_variant.clone());
        }
    }
    return Ok(V::None);
}
static SIG__collapse: rt::Sig = rt::Sig { name: "_collapse", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Expand or settle one token that has an apostrophe.
pub fn _apostrophe(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_base = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_read = V::Undef;
    if !rt::contains(&v_word, rt::k(K + 82 /* ' */))? {
        return Ok(V::None);
    }
    let w248 = rt::method(&v_word, "partition", &[rt::k(K + 82 /* ' */).clone()], &[])?;
    let u248 = rt::unpack(&w248, 3)?;
    v_base = u248[0].clone();
    v__ = u248[1].clone();
    v_rest = u248[2].clone();
    if (rt::eq_str(&v_rest, "t") && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 83 /* n't */).clone()], &[])?)) {
        v_stem = rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?;
        if rt::eq_str(&v_stem, "ca") {
            return Ok(V::list(vec![rt::k(K + 85 /* can */).clone(), rt::k(K + 32 /* not */).clone()]));
        }
        if rt::eq_str(&v_stem, "wo") {
            return Ok(V::list(vec![rt::k(K + 87 /* will */).clone(), rt::k(K + 32 /* not */).clone()]));
        }
        if rt::eq_str(&v_stem, "sha") {
            return Ok(V::list(vec![rt::k(K + 89 /* shall */).clone(), rt::k(K + 32 /* not */).clone()]));
        }
        if rt::eq_str(&v_stem, "ai") {
            return Ok(V::list(vec![rt::k(K + 62 /* is */).clone(), rt::k(K + 32 /* not */).clone()]));
        }
        return Ok(if rt::truthy(&v_stem) { V::list(vec![v_stem.clone(), rt::k(K + 32 /* not */).clone()]) } else { V::None });
    }
    if rt::eq_str(&v_rest, "m") {
        return Ok(V::list(vec![v_base.clone(), rt::k(K + 92 /* am */).clone()]));
    }
    if rt::eq_str(&v_rest, "re") {
        return Ok(V::list(vec![v_base.clone(), rt::k(K + 94 /* are */).clone()]));
    }
    if rt::eq_str(&v_rest, "ve") {
        return Ok(V::list(vec![v_base.clone(), rt::k(K + 96 /* have */).clone()]));
    }
    if rt::eq_str(&v_rest, "ll") {
        return Ok(V::list(vec![v_base.clone(), rt::k(K + 87 /* will */).clone()]));
    }
    if rt::eq_str(&v_rest, "d") {
        return Ok(if rt::contains(&rt::g(n::G_PRONOUN_BASES), &v_base)? { V::list(vec![v_base.clone(), rt::k(K + 98 /* would */).clone()]) } else { V::list(vec![v_base.clone()]) });
    }
    if rt::eq_str(&v_rest, "s") {
        if rt::contains(&rt::g(n::G_PRONOUN_BASES), &v_base)? {
            return Ok(V::list(vec![v_base.clone(), rt::k(K + 62 /* is */).clone()]));
        }
        v_read = { let o251 = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_base)?; if rt::truthy(&o251) { o251 } else { { let o250 = rt::get(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_base)?; if rt::truthy(&o250) { o250 } else { { let o249 = rt::get(&rt::g(crate::understanding::lexicon::n::G_URGENT_MISSPELLINGS), &v_base)?; if rt::truthy(&o249) { o249 } else { rt::k(K + 0 /*  */).clone() } } } } } };
        if (rt::truthy(&v_read) && !rt::contains(&v_read, rt::k(K + 4 /*   */))?) {
            return Ok(V::list(vec![v_read.clone(), rt::k(K + 62 /* is */).clone()]));
        }
        return Ok(V::list(vec![v_base.clone()]));
    }
    return Ok(V::None);
}
static SIG__apostrophe: rt::Sig = rt::Sig { name: "_apostrophe", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a number `head tail` counts the head rather than meaning "for" it.
pub fn _counts_a_compound(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_tail = a[1].clone();
    if (!rt::truthy(&v_head) || !rt::truthy(&v_tail) || rt::eq_str(&v_head, "|") || rt::eq_str(&v_tail, "|")) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&v_head, "isdigit", &[], &[])?) || rt::truthy(&rt::method(&v_tail, "isdigit", &[], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_NOT_COUNTED_AFTER), &v_head)? || rt::contains(&rt::g(n::G_NOT_COUNTED_AFTER), &v_tail)?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_NOT_A_COMPOUND_HEAD), &v_head)? || rt::contains(&rt::g(n::G_NOT_A_COMPOUND_TAIL), &v_tail)?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&v_head, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) || rt::truthy(&rt::method(&v_tail, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__counts_a_compound: rt::Sig = rt::Sig { name: "_counts_a_compound", params: &["head", "tail"], positional: 2, vararg: false, kwarg: false };

/// Whether a number in front of this word is counting something.
pub fn _counts_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (!rt::truthy(&v_word) || rt::eq_str(&v_word, "|")) {
        return Ok(V::Bool(true));
    }
    v_word = rt::index(&{ let o252 = rt::split(&v_word)?; if rt::truthy(&o252) { o252 } else { V::list(vec![rt::k(K + 59 /* | */).clone()]) } }, &V::Int(0))?;
    if (rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?) || rt::contains(&rt::g(n::G_COUNT_UNITS), &v_word)? || rt::contains(&rt::g(n::G_NOT_COUNTED_AFTER), &v_word)?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o254 = V::Bool(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?); if !rt::truthy(&o254) { o254 } else { { let o253 = rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?; if !rt::truthy(&o253) { o253 } else { V::Bool(!rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 99).clone()], &[])?)) } } } });
}
static SIG__counts_a_thing: rt::Sig = rt::Sig { name: "_counts_a_thing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The word "2" or "4" stands for where it sits, or None to keep it a number.
///
/// The next word says which reading fits: "2 the shop" and "2 cook" are "to", "2 eggs" is
/// "two", "me 2" is "too", "4 lunch" is "for" and "4 eggs" is "four". The number is what
/// people mean most of the time, so it is the reading the digit keeps unless the next word
/// asks for another one: "i have 4 cats", "meet me at 4", "party of 4", "4 pm" and
/// "we are 4 today" are all counts.
pub fn _digit_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_after_after = a[3].clone();
    let mut v_spelled = V::Undef;
    let mut v_spoken_before = V::Undef;
    let mut v_number = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_head = V::Undef;
    if !rt::contains(rt::k(K + 100), &v_token)? {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 101), &rt::lower(&{ let o255 = v_after.clone(); if rt::truthy(&o255) { o255 } else { rt::k(K + 0 /*  */).clone() } })?)? {
        return Ok(if rt::eq_str(&v_token, "2") { rt::k(K + 103 /* two */).clone() } else { rt::k(K + 104 /* four */).clone() });
    }
    v_before = { let o256 = v_before.clone(); if rt::truthy(&o256) { o256 } else { rt::k(K + 59 /* | */).clone() } };
    v_spelled = { let o258 = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_before)?; if rt::truthy(&o258) { o258 } else { { let o257 = rt::get(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_before)?; if rt::truthy(&o257) { o257 } else { v_before.clone() } } } };
    v_spoken_before = rt::index(&{ let o259 = rt::split(&v_spelled)?; if rt::truthy(&o259) { o259 } else { V::list(vec![rt::k(K + 59 /* | */).clone()]) } }, &V::Int(-1))?;
    v_after = if rt::truthy(&v_after) { rt::method(&rt::g(crate::understanding::lexicon::n::G_CHAT), "get", &[v_after.clone(), v_after.clone()], &[])? } else { rt::k(K + 59 /* | */).clone() };
    v_after = rt::index(&{ let o260 = rt::split(&v_after)?; if rt::truthy(&o260) { o260 } else { V::list(vec![rt::k(K + 59 /* | */).clone()]) } }, &V::Int(0))?;
    v_number = if rt::eq_str(&v_token, "2") { rt::k(K + 103 /* two */).clone() } else { rt::k(K + 104 /* four */).clone() };
    if (rt::contains(&rt::g(n::G_OPERATORS), &v_after)? || rt::contains(&rt::g(n::G_OPERATORS), &v_before)?) {
        return Ok(v_number.clone());
    }
    if (rt::contains(&rt::g(n::G_COUNTS), &v_after)? && (rt::contains(&rt::g(n::G_BEFORE_VERB), &v_before)? || rt::contains(&rt::g(n::G_TOO_AFTER), &v_before)? || rt::eq_str(&v_before, "|"))) {
        v_tail = if rt::truthy(&v_after_after) { rt::method(&rt::g(crate::understanding::lexicon::n::G_CHAT), "get", &[v_after_after.clone(), v_after_after.clone()], &[])? } else { rt::k(K + 59 /* | */).clone() };
        v_tail = rt::index(&{ let o261 = rt::split(&v_tail)?; if rt::truthy(&o261) { o261 } else { V::list(vec![rt::k(K + 59 /* | */).clone()]) } }, &V::Int(0))?;
        if (rt::contains(&rt::g(n::G_A_PERIOD_FOLLOWS), &v_tail)? || rt::eq_str(&v_tail, "|")) {
            return Ok(v_number.clone());
        }
        return Ok(rt::k(K + 79 /* for */).clone());
    }
    if (rt::contains(&rt::g(n::G_A_LABEL_BEFORE), &v_spoken_before)? && !rt::truthy(&rt::method(&v_after, "isdigit", &[], &[])?)) {
        return Ok(v_number.clone());
    }
    if (rt::eq_str(&v_token, "2") && rt::contains(&rt::g(n::G_MOTION_BEFORE), &v_before)? && !rt::contains(&rt::g(n::G_A_PERIOD_FOLLOWS), &v_after)?) {
        return Ok(rt::k(K + 105 /* to */).clone());
    }
    if rt::contains(&rt::g(n::G_DEMONSTRATIVE), &v_after)? {
        v_after_after = if rt::truthy(&v_after_after) { rt::method(&rt::g(crate::understanding::lexicon::n::G_CHAT), "get", &[v_after_after.clone(), v_after_after.clone()], &[])? } else { rt::k(K + 59 /* | */).clone() };
        v_after_after = rt::index(&{ let o262 = rt::split(&v_after_after)?; if rt::truthy(&o262) { o262 } else { V::list(vec![rt::k(K + 59 /* | */).clone()]) } }, &V::Int(0))?;
        if rt::contains(&rt::g(n::G_A_PERIOD_FOLLOWS), &v_after_after)? {
            return Ok(v_number.clone());
        }
    }
    if rt::eq_str(&v_token, "2") {
        if (rt::contains(&rt::g(n::G_TO_AFTER), &v_before)? && (rt::eq_str(&v_after, "|") || rt::contains(&rt::g(n::G_UP_TO_TAGS), &v_after)?)) {
            return Ok(rt::k(K + 105 /* to */).clone());
        }
        if rt::eq_str(&v_after, "|") {
            return Ok(if rt::contains(&rt::g(n::G_TOO_AFTER), &v_before)? { rt::k(K + 106 /* too */).clone() } else { v_number.clone() });
        }
        if rt::contains(&rt::g(n::G_TOO_A), &v_after)? {
            return Ok(rt::k(K + 106 /* too */).clone());
        }
        if (rt::contains(&rt::g(n::G_BEFORE_WORD), &v_after)? || rt::contains(&rt::g(n::G_BEFORE_VERB), &v_after)?) {
            return Ok(rt::k(K + 105 /* to */).clone());
        }
        if (rt::contains(&rt::g(n::G_TOO_A_GRADED), &v_after)? && rt::contains(&rt::g(n::G_A_NEGATION_BEFORE), &v_spoken_before)?) {
            return Ok(rt::k(K + 106 /* too */).clone());
        }
        return Ok(v_number.clone());
    }
    if rt::contains(&rt::g(n::G_BE_VERBS), &v_before)? {
        return Ok(v_number.clone());
    }
    if rt::contains(&rt::g(n::G_FOR_A), &v_after)? {
        return Ok(rt::k(K + 79 /* for */).clone());
    }
    if (rt::contains(&rt::g(n::G_FOR_OBJECT), &v_after)? && (!rt::eq_str(&v_before, "|") || rt::contains(&rt::g(n::G_FOR_MEAL), &v_after)?)) {
        return Ok(rt::k(K + 79 /* for */).clone());
    }
    if (rt::truthy(&rt::method(&v_after, "isdigit", &[], &[])?) && !rt::truthy(&rt::method(&v_before, "isdigit", &[], &[])?)) {
        return Ok(rt::k(K + 79 /* for */).clone());
    }
    if !rt::is_none(&v_after_after) {
        v_head = v_after.clone();
        v_tail = if rt::truthy(&v_after_after) { rt::method(&rt::g(crate::understanding::lexicon::n::G_CHAT), "get", &[v_after_after.clone(), v_after_after.clone()], &[])? } else { rt::k(K + 59 /* | */).clone() };
        v_tail = rt::index(&{ let o263 = rt::split(&v_tail)?; if rt::truthy(&o263) { o263 } else { V::list(vec![rt::k(K + 59 /* | */).clone()]) } }, &V::Int(0))?;
        if (rt::contains(&rt::g(n::G_COMPOUND_HEADS), &v_head)? && rt::contains(&rt::g(n::G_COMPOUND_TAILS), &v_tail)?) {
            return Ok(v_number.clone());
        }
    }
    if (rt::contains(&rt::g(n::G_NUMBERS_BEFORE), &v_before)? && !rt::truthy(&self::_counts_a_thing(&[v_after.clone()])?)) {
        return Ok(v_number.clone());
    }
    if !rt::is_none(&v_after_after) {
        v_tail = if rt::truthy(&v_after_after) { rt::method(&rt::g(crate::understanding::lexicon::n::G_CHAT), "get", &[v_after_after.clone(), v_after_after.clone()], &[])? } else { rt::k(K + 59 /* | */).clone() };
        v_tail = rt::index(&{ let o264 = rt::split(&v_tail)?; if rt::truthy(&o264) { o264 } else { V::list(vec![rt::k(K + 59 /* | */).clone()]) } }, &V::Int(0))?;
        if rt::truthy(&self::_counts_a_compound(&[v_after.clone(), v_tail.clone()])?) {
            return Ok(v_number.clone());
        }
    }
    if !rt::truthy(&self::_counts_a_thing(&[v_after.clone()])?) {
        return Ok(rt::k(K + 79 /* for */).clone());
    }
    return Ok(v_number.clone());
}
static SIG__digit_word: rt::Sig = rt::Sig { name: "_digit_word", params: &["token", "before", "after", "after_after"], positional: 4, vararg: false, kwarg: false };

/// Drop a word typed twice in a row when it is one a line never says twice.
///
/// "i dunno" expands to "i i do not know" because the chat spelling carries its own "i", and
/// "the the" and "to to" are the same kind of slip. An adjective or a word like "very" is kept,
/// because people mean it twice.
pub fn _once_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_token = V::Undef;
    v_out = V::list(vec![]);
    'l266: for x265 in rt::iter(&v_tokens)? {
        v_token = x265;
        if (rt::truthy(&v_out) && rt::eq(&v_token, &rt::index(&v_out, &V::Int(-1))?) && rt::contains(&rt::g(n::G_REPEAT_ONCE), &v_token)?) {
            continue 'l266;
        }
        let _ = rt::method(&v_out, "append", &[v_token.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__once_only: rt::Sig = rt::Sig { name: "_once_only", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// True when `words[index]` is an auxiliary and nothing that can be its subject follows.
///
/// "am off to bed" and "was thinking of quitting" have no subject; "am i too late" and "was the
/// film good" do, so they are questions and are left alone.
pub fn opens_without_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_second = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_word_after = V::Undef;
    let mut v_at = V::Undef;
    let mut v_after = V::Undef;
    if (rt::ge(&v_index, &V::int(rt::len(&v_words)?))? || !rt::truthy(&rt::index(&v_words, &v_index)?)) {
        return Ok(V::Bool(false));
    }
    v_word = rt::index(&v_words, &v_index)?;
    if !rt::contains(&rt::g(n::G_AUX_OPENS), &v_word)? {
        return Ok(V::Bool(false));
    }
    v_rest = V::list({ let mut l267: Vec<V> = Vec::new();
    for x268 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)? {
    let v_w = x268;
    if !!rt::eq_str(&v_w, "|") { continue; }
    l267.push(v_w.clone());
    }
l267 });
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    v_second = rt::index(&v_rest, &V::Int(0))?;
    if rt::contains(&rt::g(n::G__SUBJECTS), &v_second)? {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&v_word, "am") {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G__PREDICATE_ONLY), &v_second)? {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G__SUBJECTLESS_AUX), &v_word)? {
        v_clause = V::list(vec![]);
        'l270: for x269 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)? {
            v_word_after = x269;
            if rt::eq_str(&v_word_after, "|") {
                break 'l270;
            }
            let _ = rt::method(&v_clause, "append", &[v_word_after.clone()], &[])?;
        }
        v_at = V::Int(0);
        'l271: loop {
            if !(rt::lt(&v_at, &V::int(rt::len(&v_clause)?))? && rt::contains(&rt::g(n::G__STATE_FILLER), &rt::index(&v_clause, &v_at)?)?) { break 'l271; }
            let z272 = V::Int(1);
            rt::iadd(&mut v_at, &z272)?;
        }
        if (rt::lt(&v_at, &V::int(rt::len(&v_clause)?))? && rt::contains(&rt::g(n::G__A_STATE_OF_THE_PERSON), &rt::index(&v_clause, &v_at)?)? && (rt::eq(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_clause)?)) || rt::contains(&rt::g(n::G__STATE_TAIL), &rt::index(&v_clause, &rt::add(&v_at, &V::Int(1))?)?)? || rt::contains(&rt::g(n::G__STATE_FILLER), &rt::index(&v_clause, &rt::add(&v_at, &V::Int(1))?)?)?)) {
            return Ok(V::Bool(true));
        }
    }
    if (rt::contains(&rt::g(n::G__HAVE_NEGATIONS), &v_second)? && rt::eq_str(&v_word, "have")) {
        return Ok(V::Bool(true));
    }
    if (rt::eq_str(&v_word, "have") && rt::contains(&rt::g(n::G__HAVE_PARTICIPLES), &v_second)? && rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(2))?) {
        return Ok(V::Bool((rt::contains(&rt::g(n::G__HAVE_THING), &rt::index(&v_rest, &V::Int(1))?)? && !rt::contains(&rt::g(n::G__HAVE_ASKING), &rt::index(&v_rest, &V::Int(2))?)? && !{ let mut r275 = false;
        'g275: for x276 in rt::iter(&rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?)? {
        let v_w = x276;
        if rt::contains(&rt::g(n::G_TIME_WORDS), &v_w)? { r275 = true; break 'g275; }
        }
r275 })));
    }
    if (rt::gt(&V::int(rt::len(&v_second)?), &V::Int(4))? && (rt::truthy(&rt::method(&v_second, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) || rt::truthy(&rt::method(&v_second, "endswith", &[rt::k(K + 14 /* ed */).clone()], &[])?))) {
        if rt::lt(&V::int(rt::len(&v_rest)?), &V::Int(2))? {
            return Ok(V::Bool(true));
        }
        if rt::contains(&rt::g(n::G__SUBJECTLESS_ONLY), &v_word)? {
            return Ok(V::Bool(rt::contains(&rt::g(n::G__AFTER_PARTICIPLE), &rt::index(&v_rest, &V::Int(1))?)?));
        }
        v_after = if rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(2))? { rt::index(&v_rest, &V::Int(2))? } else { rt::k(K + 0 /*  */).clone() };
        return Ok({ let o277 = V::Bool(rt::contains(&rt::g(n::G__AFTER_PARTICIPLE), &rt::index(&v_rest, &V::Int(1))?)?); if !rt::truthy(&o277) { o277 } else { rt::method(&v_after, "endswith", &[rt::k(K + 107).clone()], &[])? } });
    }
    return Ok(V::Bool(false));
}
static SIG_opens_without_subject: rt::Sig = rt::Sig { name: "opens_without_subject", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when this clause so far is nothing but filler ("so am off to bed").
///
/// "he banged his head and was knocked out" has a subject in front of the "and", so nothing was
/// dropped there and the line must be left alone.
pub fn _only_leaders_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_start = V::Undef;
    let mut v_i = V::Undef;
    v_start = V::Int(0);
    'l279: for x278 in rt::iter(&rt::b(B::range, &[v_index.clone()], &[])?)? {
        v_i = x278;
        if rt::eq_str(&rt::index(&v_words, &v_i)?, "|") {
            v_start = rt::add(&v_i, &V::Int(1))?;
        }
    }
    return Ok(V::Bool({ let mut r280 = true;
    'g280: for x281 in rt::iter(&rt::slice(&v_words, &v_start, &v_index, &V::None)?)? {
    let v_word = x281;
    if !rt::contains(&rt::g(n::G_LEADERS), &v_word)? { r280 = false; break 'g280; }
    }
r280 }));
}
static SIG__only_leaders_before: rt::Sig = rt::Sig { name: "_only_leaders_before", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// The next few tokens as the reading will have them ("thinkin" -> "thinking").
///
/// A line typed in a hurry leaves the subject off and misspells the word after it: "am thinkin
/// of jackin in me job". Whether the subject is missing depends on the word the reader will see,
/// not the one that was typed.
pub fn _lookahead(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_n = a[2].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_out = V::list(vec![]);
    'l283: for x282 in rt::iter(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&rt::add(&v_index, &V::Int(1))?, &v_n)?, &V::None)?)? {
        v_word = x282;
        if rt::eq_str(&v_word, "|") {
            break 'l283;
        }
        let _ = rt::method(&v_out, "append", &[if rt::truthy(&self::_token(&[v_word.clone(), V::list(vec![]), V::None, V::None, V::None, V::Bool(false), V::None, V::None])?) { rt::index(&self::_token(&[v_word.clone(), V::list(vec![]), V::None, V::None, V::None, V::Bool(false), V::None, V::None])?, &V::Int(0))? } else { v_word.clone() }], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__lookahead: rt::Sig = rt::Sig { name: "_lookahead", params: &["words", "index", "n"], positional: 3, vararg: false, kwarg: false };

/// True when the subject after this auxiliary was dropped and it was the person typing.
pub fn subject_missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    return Ok({ let o284 = V::Bool(rt::contains(&rt::g(n::G_DROPPED_SUBJECT_AUX), &rt::index(&v_words, &v_index)?)?); if !rt::truthy(&o284) { o284 } else { self::opens_without_subject(&[v_words.clone(), v_index.clone()])? } });
}
static SIG_subject_missing: rt::Sig = rt::Sig { name: "subject_missing", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// 'wots'/'whatz'/'whyz' -> ['what', 'is'] / ['why', 'is'], or None.
///
/// People run the "s" of "is" onto the question word and often spell the question word as
/// they say it: "wots the best way", "whyz my boiler losing pressure". Neither half is a
/// typo the other readers can find - "wots" is not one letter from an opener, and it is
/// not in the spelling tables - so the line reads as news and gets a "noted" back. The
/// stem is read the way the chat table reads it ("wot" -> "what"), and only a question
/// word is ever completed this way.
pub fn _opener_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_stem = V::Undef;
    let mut v_spelled = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::contains(rt::k(K + 108 /* sz */), &rt::index(&v_word, &V::Int(-1))?)?) {
        return Ok(V::None);
    }
    v_stem = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    if rt::contains(&rt::g(n::G_WH_OPENERS), &v_stem)? {
        return Ok(V::list(vec![v_stem.clone(), rt::k(K + 62 /* is */).clone()]));
    }
    v_spelled = rt::split(&{ let o287 = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_stem)?; if rt::truthy(&o287) { o287 } else { { let o286 = rt::get(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_stem)?; if rt::truthy(&o286) { o286 } else { { let o285 = rt::get(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_stem)?; if rt::truthy(&o285) { o285 } else { rt::k(K + 0 /*  */).clone() } } } } } })?;
    if (rt::eq(&V::int(rt::len(&v_spelled)?), &V::Int(1)) && rt::contains(&rt::g(n::G_WH_OPENERS), &rt::index(&v_spelled, &V::Int(0))?)?) {
        return Ok(V::list(vec![rt::index(&v_spelled, &V::Int(0))?, rt::k(K + 62 /* is */).clone()]));
    }
    return Ok(V::None);
}
static SIG__opener_is: rt::Sig = rt::Sig { name: "_opener_is", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a typed `cause` is the verb or the noun rather than the chat spelling of because.
///
/// A subject after it is "because" ("cause i was late", "cause my bus was late"), and so is the
/// end of a line with no article in front ("i did it just cause"). Anything else keeps the word.
pub fn _cause_in_place_is_the_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_after_words = a[2].clone();
    let mut v_rest = V::Undef;
    if rt::contains(&rt::g(n::G_CAUSE_BEFORE_A_VERB), &v_before)? {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_CAUSE_BEFORE_A_NOUN), &v_before)? {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_CAUSE_A_DEMONSTRATIVE), &v_after)? {
        v_rest = rt::slice(&rt::b(B::list, &[{ let o288 = v_after_words.clone(); if rt::truthy(&o288) { o288 } else { rt::k(K + 20).clone() } }], &[])?, &V::Int(1), &V::Int(2), &V::None)?;
        return Ok(V::Bool((!rt::truthy(&v_rest) || !rt::contains(&rt::g(n::G_CAUSE_A_SUBJECT_FOLLOWS), &rt::index(&v_rest, &V::Int(0))?)?)));
    }
    if rt::contains(&rt::g(n::G_CAUSE_A_SUBJECT_FOLLOWS), &v_after)? {
        return Ok(V::Bool(false));
    }
    if rt::is_none(&v_after) {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&v_after, "the") && { let mut r289 = false;
    'g289: for x290 in rt::iter(&rt::slice(&{ let o291 = v_after_words.clone(); if rt::truthy(&o291) { o291 } else { rt::k(K + 20).clone() } }, &V::Int(1), &V::Int(4), &V::None)?)? {
    let v_word = x290;
    if rt::contains(&rt::g(n::G_CAUSE_A_CLAUSE_VERB), &v_word)? { r289 = true; break 'g289; }
    }
r289 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__cause_in_place_is_the_verb: rt::Sig = rt::Sig { name: "_cause_in_place_is_the_verb", params: &["before", "after", "after_words"], positional: 3, vararg: false, kwarg: false };

/// Normalise one lower-case token to zero or more ordinary words.
///
/// `before` is the word it follows, for the few repairs that depend on where a word sits.
pub fn _token(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_fixes = a[1].clone();
    let mut v_before = a[2].clone();
    let mut v_before_before = a[3].clone();
    let mut v_after = a[4].clone();
    let mut v_alone = a[5].clone();
    let mut v_before_words = a[6].clone();
    let mut v_after_words = a[7].clone();
    let mut v_thing = V::Undef;
    let mut v_expanded = V::Undef;
    let mut v_for_spelled = V::Undef;
    let mut v_collapsed = V::Undef;
    let mut v_opened = V::Undef;
    let mut v_pluraled = V::Undef;
    let mut v_ached = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_fronted = V::Undef;
    let mut v_swapped_inside = V::Undef;
    let mut v_feeling = V::Undef;
    if (rt::eq_str(&v_word, "cause") && rt::truthy(&self::_cause_in_place_is_the_verb(&[v_before.clone(), v_after.clone(), v_after_words.clone()])?)) {
        return Ok(V::list(vec![v_word.clone()]));
    }
    if !rt::is_none(&v_before) {
        v_thing = self::_a_thing_where_a_thing_goes(&[v_word.clone(), v_before.clone()])?;
        if rt::truthy(&v_thing) {
            let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_thing.clone()])], &[])?;
            return Ok(V::list(vec![v_thing.clone()]));
        }
    }
    if rt::contains(&rt::g(n::G_DIGIT_WORDS), &v_word)? {
        return Ok(V::list(vec![rt::index(&rt::g(n::G_DIGIT_WORDS), &v_word)?]));
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)? {
        return Ok(rt::split(&rt::index(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)?)?);
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)? {
        return Ok(rt::split(&rt::index(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)?)?);
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_US_SPELLINGS), &v_word)? {
        return Ok(V::list(vec![rt::index(&rt::g(crate::understanding::lexicon::n::G_US_SPELLINGS), &v_word)?]));
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_word)? {
        return Ok(rt::split(&rt::index(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_word)?)?);
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_URGENT_MISSPELLINGS), &v_word)? {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), rt::index(&rt::g(crate::understanding::lexicon::n::G_URGENT_MISSPELLINGS), &v_word)?])], &[])?;
        return Ok(V::list(vec![rt::index(&rt::g(crate::understanding::lexicon::n::G_URGENT_MISSPELLINGS), &v_word)?]));
    }
    if rt::contains(&v_word, rt::k(K + 82 /* ' */))? {
        v_expanded = self::_apostrophe(&[v_word.clone()])?;
        if rt::truthy(&v_expanded) {
            return Ok(v_expanded.clone());
        }
    }
    v_for_spelled = self::_four_spells_for(&[v_word.clone()])?;
    if rt::truthy(&v_for_spelled) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_for_spelled.clone()])], &[])?;
        return Ok(V::list(vec![v_for_spelled.clone()]));
    }
    v_collapsed = self::_collapse(&[v_word.clone()])?;
    if rt::truthy(&v_collapsed) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_collapsed.clone()])], &[])?;
        return Ok(V::list(vec![v_collapsed.clone()]));
    }
    if (rt::contains(&rt::g(n::G_LEXICON), &v_word)? || !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(2))?) {
        return Ok(V::list(vec![v_word.clone()]));
    }
    v_opened = self::_opener_is(&[v_word.clone()])?;
    if rt::truthy(&v_opened) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), rt::index(&v_opened, &V::Int(0))?])], &[])?;
        return Ok(v_opened.clone());
    }
    v_pluraled = self::_z_for_s(&[v_word.clone()])?;
    if rt::truthy(&v_pluraled) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_pluraled.clone()])], &[])?;
        return Ok(V::list(vec![v_pluraled.clone()]));
    }
    v_ached = self::_ache_for_aike(&[v_word.clone()])?;
    if rt::truthy(&v_ached) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_ached.clone()])], &[])?;
        return Ok(V::list(vec![v_ached.clone()]));
    }
    v_corrected = self::fix_typo(&[v_word.clone()])?;
    if rt::truthy(&v_corrected) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_corrected.clone()])], &[])?;
        return Ok(V::list(vec![v_corrected.clone()]));
    }
    v_fronted = self::_said_with_an_f(&[v_word.clone()])?;
    if rt::truthy(&v_fronted) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_fronted.clone()])], &[])?;
        return Ok(V::list(vec![v_fronted.clone()]));
    }
    v_swapped_inside = self::_said_with_an_f_anywhere(&[v_word.clone()])?;
    if rt::truthy(&v_swapped_inside) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_swapped_inside.clone()])], &[])?;
        return Ok(V::list(vec![v_swapped_inside.clone()]));
    }
    v_feeling = self::_near_a_feeling(&[v_word.clone(), v_before.clone(), v_before_before.clone(), v_after.clone(), v_alone.clone(), v_before_words.clone(), v_after_words.clone()])?;
    if rt::truthy(&v_feeling) {
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_feeling.clone()])], &[])?;
        return Ok(V::list(vec![v_feeling.clone()]));
    }
    return Ok(V::list(vec![v_word.clone()]));
}
static SIG__token: rt::Sig = rt::Sig { name: "_token", params: &["word", "fixes", "before", "before_before", "after", "alone", "before_words", "after_words"], positional: 8, vararg: false, kwarg: false };

/// The foods written as two words set down as the one word the pantry and answers use.
pub fn _one_word_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_one = V::Undef;
    'l293: for x292 in rt::iter(&rt::g(n::G_ONE_WORD_FOODS))? {
        let w294 = x292;
        let u294 = rt::unpack(&w294, 2)?;
        v_pattern = u294[0].clone();
        v_one = u294[1].clone();
        v_clean = rt::method(&v_pattern, "sub", &[v_one.clone(), v_clean.clone()], &[])?;
    }
    return Ok(v_clean.clone());
}
static SIG__one_word_food: rt::Sig = rt::Sig { name: "_one_word_food", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words people write as one and say as two, set down as the two in `clean`.
///
/// Nothing here is a word, so there is nothing to lose by repairing it where it is written: the
/// fed-up reader matches on `clean`, so "im fedup with my job" used to be a shrug while "im fed up
/// with my job" got the fed-up reply.
pub fn _joined_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_JOINED_WORDS), "search", &[v_clean.clone()], &[])?) {
        return Ok(v_clean.clone());
    }
    return Ok(rt::method(&rt::g(n::G_JOINED_WORDS), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::index(&rt::g(crate::understanding::lexicon::n::G_JOINED_WORDS), &rt::method(&v_m, "group", &[V::Int(0)], &[])?)?)
}) }, v_clean.clone()], &[])?);
}
static SIG__joined_words: rt::Sig = rt::Sig { name: "_joined_words", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A plural written with a z, where the s is a word the engine knows: "ideaz", "dogz".
///
/// People type the plural with the letter that sounds like it - "ideaz 4 tea", "my kidz",
/// "thingz" - and the line reaches nothing, so a question about dinner comes back as a
/// search hedge. Only a z that stands where an s would is spelled, and only when the word
/// that makes is one the engine or the knowledge base already knows, so "jazz", "quiz",
/// "buzz" and every real word ending in z are left alone (a word the bot writes stops the
/// lookup, and a typed z-word that is a real word is not spelled).
///
/// The knowledge base is read as well as the lexicon because a plural is not always one of
/// the lexicon's own words: "ants" is the word the pest rows answer, while the lexicon only
/// holds "ant", so "antz" was left alone and "how do i get rid of antz" got the search hedge
/// that its correctly spelt twin does not.
pub fn _z_for_s(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_fixed = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 111 /* z */).clone()], &[])?)) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_LEXICON), &v_word)? || rt::truthy(&self::_a_word_the_bot_writes(&[v_word.clone()])?)) {
        return Ok(V::None);
    }
    v_fixed = rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 13 /* s */))?;
    return Ok(if (rt::contains(&rt::g(n::G_LEXICON), &v_fixed)? || rt::truthy(&self::_a_word_the_bot_writes(&[v_fixed.clone()])?)) { v_fixed.clone() } else { V::None });
}
static SIG__z_for_s: rt::Sig = rt::Sig { name: "_z_for_s", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// "headaike" is "headache": -ache written the way it is said.
///
/// Only the tail is read, and only where the word the tail makes is one the engine knows, so
/// a name or a place that happens to end in -aike is never bent into a body part.
pub fn _ache_for_aike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_tail = V::Undef;
    let mut v_fixed = V::Undef;
    'l296: for x295 in rt::iter(rt::k(K + 112))? {
        v_tail = x295;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_tail.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_tail)?))?) {
            v_fixed = rt::add(&rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?, rt::k(K + 113 /* ache */))?;
            if rt::contains(&rt::g(n::G_LEXICON), &v_fixed)? {
                return Ok(v_fixed.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__ache_for_aike: rt::Sig = rt::Sig { name: "_ache_for_aike", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The line with a contraction's two halves put back together, where the halves are its own.
///
/// "she s 84" is how "she's 84" is typed when the apostrophe is left out and the space is kept,
/// and the letters after the pronoun are never a word: no line says "she s" or "i m". The
/// apostrophe goes back with them, because the joined letters are a word of their own
/// elsewhere - "we re based in leeds" is not "were based in leeds". The
/// "not" half is joined only when the word it makes is one the engine knows, so "an t" and a
/// real word in front of a stray "t" keep their letters.
pub fn _a_contraction_typed_with_a_space(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_join_not = V::Undef;
    if (!rt::truthy(&rt::method(&rt::g(n::G_SPLIT_CONTRACTION), "search", &[v_clean.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SPLIT_NOT), "search", &[v_clean.clone()], &[])?)) {
        return Ok(v_clean.clone());
    }
    v_clean = rt::method(&rt::g(n::G_SPLIT_CONTRACTION), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::add(&rt::add(&rt::method(&v_m, "group", &[V::Int(1)], &[])?, rt::k(K + 82 /* ' */))?, &rt::method(&v_m, "group", &[V::Int(2)], &[])?)?)
}) }, v_clean.clone()], &[])?;
    v_join_not = { static SIG: rt::Sig = rt::Sig { name: "join_not", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    if !rt::contains(&rt::g(n::G_NOT_WORDS), &rt::add(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 74 /* t */))?)? {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok(rt::add(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 114 /* 't */))?);
}) };
    return Ok(rt::method(&rt::g(n::G_SPLIT_NOT), "sub", &[v_join_not.clone(), v_clean.clone()], &[])?);
}
static SIG__a_contraction_typed_with_a_space: rt::Sig = rt::Sig { name: "_a_contraction_typed_with_a_space", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// `what was it i said about the oven` -> `what did i say about the oven`.
///
/// The `saying` half keeps its tense and its word order, because "what was i saying about the
/// car" is the ask the store already answers and "what i was saying about the car" is not.
pub fn _the_ask_said_plainer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_SAID_IT), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["one"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    Ok(if rt::truthy(&rt::method(&v_one, "group", &[rt::k(K + 115 /* who */).clone()], &[])?) { { let mut s297 = String::new(); s297.push_str("what did "); rt::push_str(&mut s297, &rt::method(&v_one, "group", &[rt::k(K + 115 /* who */).clone()], &[])?); s297.push_str(" say"); V::from(s297) } } else { { let mut s298 = String::new(); s298.push_str("what "); rt::push_str(&mut s298, &if rt::eq_str(&rt::method(&v_one, "group", &[rt::k(K + 117 /* saying */).clone()], &[])?, "i") { rt::k(K + 118 /* was */).clone() } else { rt::k(K + 119 /* were */).clone() }); s298.push_str(" "); rt::push_str(&mut s298, &rt::method(&v_one, "group", &[rt::k(K + 117 /* saying */).clone()], &[])?); s298.push_str(" saying"); V::from(s298) } })
}) }, v_text.clone()], &[])?);
}
static SIG__the_ask_said_plainer: rt::Sig = rt::Sig { name: "_the_ask_said_plainer", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// `me ed in` and `me head in` -> `my head in`, the two shapes `possessive_me` misses.
///
/// The rest of the possessive "me" is that pass's job, with its own fences (a kin word after a
/// verb, the owning verbs, the prepositions), so nothing here overrides it: "she told me mum
/// died" and "give me car keys back" keep their "me" because this pass never sees them.
pub fn _me_for_my_pass(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::method(&rt::g(n::G__A_HEAD_IN_THE_IDIOM), "sub", &[rt::k(K + 120 /*  my head */).clone(), v_text.clone()], &[])?;
    return Ok(rt::method(&rt::g(n::G__A_CLIPPED_HEAD), "sub", &[rt::k(K + 120 /*  my head */).clone(), v_text.clone()], &[])?);
}
static SIG__me_for_my_pass: rt::Sig = rt::Sig { name: "_me_for_my_pass", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Replace whole phrases ("cn u", "b/c", "okey dokey") before words are split.
pub fn _phrase_pass(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_heart = V::Undef;
    let mut v_feeling = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_value = V::Undef;
    v_text = self::_me_for_my_pass(&[v_text.clone()])?;
    'l300: for x299 in rt::iter(&rt::g(n::G_HEART_SAID_AS_A_FEELING))? {
        let w301 = x299;
        let u301 = rt::unpack(&w301, 2)?;
        v_heart = u301[0].clone();
        v_feeling = u301[1].clone();
        if rt::truthy(&rt::method(&v_heart, "search", &[v_text.clone()], &[])?) {
            v_text = rt::method(&v_heart, "sub", &[v_feeling.clone(), v_text.clone()], &[])?;
        }
    }
    'l303: for x302 in rt::iter(&rt::g(n::G_SAID_AS_A_FEELING))? {
        let w304 = x302;
        let u304 = rt::unpack(&w304, 2)?;
        v_pattern = u304[0].clone();
        v_feeling = u304[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            v_text = rt::method(&v_pattern, "sub", &[v_feeling.clone(), v_text.clone()], &[])?;
        }
    }
    'l306: for x305 in rt::iter(&rt::g(n::G_PHRASES))? {
        let w307 = x305;
        let u307 = rt::unpack(&w307, 2)?;
        v_phrase = u307[0].clone();
        v_value = u307[1].clone();
        v_pattern = rt::add(&rt::add(rt::k(K + 121 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_phrase.clone()], &[])?)?, rt::k(K + 122 /* (?![a-z0-9]) */))?;
        if rt::truthy(&rt::b(B::re_search, &[v_pattern.clone(), v_text.clone()], &[])?) {
            v_text = rt::b(B::re_sub, &[v_pattern.clone(), rt::add(&rt::add(rt::k(K + 4 /*   */), &v_value)?, rt::k(K + 4 /*   */))?, v_text.clone()], &[])?;
        }
    }
    v_text = rt::method(&rt::g(n::G_UP_TOO_ASKS), "sub", &[rt::k(K + 123 /* \\1up to */).clone(), v_text.clone()], &[])?;
    v_text = self::_the_ask_said_plainer(&[v_text.clone()])?;
    return Ok(v_text.clone());
}
static SIG__phrase_pass: rt::Sig = rt::Sig { name: "_phrase_pass", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The number a typed amount stands for: "1,500" is 1500 and "1,50" is 1.5.
pub fn _the_figure(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_figure = a[0].clone();
    let mut v_decimal = V::Undef;
    let mut v_thousands = V::Undef;
    let mut v_value = V::Undef;
    if (rt::contains(&v_figure, rt::k(K + 124 /* , */))? && rt::contains(&v_figure, rt::k(K + 125 /* . */))?) {
        v_decimal = if rt::gt(&rt::method(&v_figure, "rfind", &[rt::k(K + 124 /* , */).clone()], &[])?, &rt::method(&v_figure, "rfind", &[rt::k(K + 125 /* . */).clone()], &[])?)? { rt::k(K + 124 /* , */).clone() } else { rt::k(K + 125 /* . */).clone() };
        v_thousands = if rt::eq_str(&v_decimal, ",") { rt::k(K + 125 /* . */).clone() } else { rt::k(K + 124 /* , */).clone() };
        v_figure = rt::method(&rt::method(&v_figure, "replace", &[v_thousands.clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[v_decimal.clone(), rt::k(K + 125 /* . */).clone()], &[])?;
    } else {
        if rt::contains(&v_figure, rt::k(K + 124 /* , */))? {
            v_figure = if rt::eq(&V::int(rt::len(&rt::index(&rt::method(&v_figure, "split", &[rt::k(K + 124 /* , */).clone()], &[])?, &V::Int(-1))?)?), &V::Int(3)) { rt::method(&v_figure, "replace", &[rt::k(K + 124 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])? } else { rt::method(&v_figure, "replace", &[rt::k(K + 124 /* , */).clone(), rt::k(K + 125 /* . */).clone()], &[])? };
        }
    }
    v_value = rt::b(B::float, &[v_figure.clone()], &[])?;
    return Ok(if rt::eq(&v_value, &rt::b(B::int, &[v_value.clone()], &[])?) { rt::rem(rt::k(K + 126 /* %d */), &v_value)? } else { rt::method(&rt::rem(rt::k(K + 127 /* %.2f */), &v_value)?, "rstrip", &[rt::k(K + 128 /* 0 */).clone()], &[])? });
}
static SIG__the_figure: rt::Sig = rt::Sig { name: "_the_figure", params: &["figure"], positional: 1, vararg: false, kwarg: false };

/// A currency sign in front of a figure becomes the word for it: "£20" is "20 quid".
pub fn _a_sign_is_a_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_spelled = V::Undef;
    v_spelled = { static SIG: rt::Sig = rt::Sig { name: "spelled", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_sign = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_scale = V::Undef;
    let mut v_value = V::Undef;
    let mut v_written = V::Undef;
    let p308_0 = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
    let p308_1 = rt::method(&v_match, "group", &[V::Int(2)], &[])?;
    let p308_2 = rt::lower(&{ let o309 = rt::method(&v_match, "group", &[V::Int(3)], &[])?; if rt::truthy(&o309) { o309 } else { rt::k(K + 0 /*  */).clone() } })?;
    v_sign = p308_0;
    v_figure = p308_1;
    v_scale = p308_2;
    v_value = rt::b(B::float, &[rt::method(&self::_the_figure(&[v_figure.clone()])?, "replace", &[rt::k(K + 124 /* , */).clone(), rt::k(K + 0 /*  */).clone()], &[])?], &[])?;
    if rt::truthy(&v_scale) {
        v_value = rt::mul(&v_value, &rt::index(&rt::g(n::G_CURRENCY_FACTOR), &v_scale)?)?;
    }
    v_written = if rt::eq(&v_value, &rt::b(B::int, &[v_value.clone()], &[])?) { rt::rem(rt::k(K + 126 /* %d */), &v_value)? } else { rt::rem(rt::k(K + 127 /* %.2f */), &v_value)? };
    return Ok(rt::add(&rt::add(&v_written, rt::k(K + 4 /*   */))?, &rt::index(&rt::g(n::G_CURRENCY_SIGNS), &v_sign)?)?);
}) };
    return Ok(rt::method(&rt::g(n::G_CURRENCY_SIGN), "sub", &[v_spelled.clone(), v_text.clone()], &[])?);
}
static SIG__a_sign_is_a_word: rt::Sig = rt::Sig { name: "_a_sign_is_a_word", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a word after a preposition is a verb, and so nothing "me" could own.
pub fn _is_doing_something(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    if rt::contains(&rt::g(n::G_DOING_NOT_THING), &v_word)? {
        return Ok(V::Bool(true));
    }
    'l311: for x310 in rt::iter(&rt::g(n::G_NOT_A_THING_ENDING))? {
        v_ending = x310;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) && rt::ge(&V::int(rt::len(&v_word)?), &rt::index(&rt::g(n::G_LONG_ENOUGH_TO_BE_A_VERB), &v_ending)?)?) {
            return Ok(V::Bool(!rt::contains(&rt::g(n::G_ING_THINGS), &v_word)?));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__is_doing_something: rt::Sig = rt::Sig { name: "_is_doing_something", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// 'me' used for 'my' in front of a thing: "me back is killing me", "me mum 4 xmas".
///
/// British informal writing uses "me" where "my" belongs, and it is the difference between a
/// line the bot can act on and one it cannot. Only taken when what follows the thing is a
/// be-word, an auxiliary, a number or a word of saying, when "me" opens the phrase it is in
/// (nothing in front of it, a joiner, or a preposition: "with me sister", "in me head"), or when
/// a question asks whose it is ("wheres me keys"), so an object "me" ("tell me more", "help me
/// plan", "gave me keys") is never touched. A kin word is the one exception to the verb: "he
/// rang me mum" and "she told me dad" own their person.
///
/// Public because the echo says a line back with the same repair (`bot.memory`'s you()), so
/// "i dont get on with me sister" is never said back as "you ... with you sister".
pub fn possessive_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_after = V::Undef;
    let mut v_before = V::Undef;
    let mut v_before_before = V::Undef;
    let mut v_asks_whose = V::Undef;
    let mut v_owns_a_person = V::Undef;
    let mut v_owns_the_thing = V::Undef;
    let mut v_how_or_when = V::Undef;
    v_out = V::list(vec![]);
    'l313: for x312 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w314 = x312;
        let u314 = rt::unpack(&w314, 2)?;
        v_index = u314[0].clone();
        v_token = u314[1].clone();
        if (rt::eq_str(&v_token, "me") && rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_tokens)?))?) {
            v_thing = rt::index(&v_tokens, &rt::add(&v_index, &V::Int(1))?)?;
            v_after = if rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_tokens)?))? { rt::index(&v_tokens, &rt::add(&v_index, &V::Int(2))?)? } else { V::None };
            v_before = if rt::truthy(&v_index) { rt::index(&v_tokens, &rt::sub(&v_index, &V::Int(1))?)? } else { V::None };
            v_before_before = if rt::ge(&v_index, &V::Int(2))? { rt::index(&v_tokens, &rt::sub(&v_index, &V::Int(2))?)? } else { V::None };
            v_asks_whose = { let o315 = V::Bool(rt::contains(&rt::g(n::G_ASKS_WHOSE), &v_before)?); if rt::truthy(&o315) { o315 } else { V::Bool((rt::contains(&rt::g(n::G_BE_WORDS), &v_before)? && rt::contains(&rt::g(n::G_ASKS_WHOSE), &v_before_before)?)) } };
            v_owns_a_person = { let o316 = V::Bool(rt::contains(&rt::g(n::G_KIN), &v_thing)?); if !rt::truthy(&o316) { o316 } else { V::Bool((rt::is_none(&v_after) || rt::contains(&rt::g(n::G_AFTER_A_THING), &v_after)? || rt::contains(&rt::g(n::G_BEFORE_A_THING), &v_after)? || rt::contains(&rt::g(n::G_TIME_WORDS), &v_after)? || rt::contains(&rt::g(n::G_PLACE_WORDS), &v_after)?)) } };
            v_owns_the_thing = { let o327 = V::Bool(rt::contains(&rt::g(n::G_AFTER_A_THING), &v_after)?); if rt::truthy(&o327) { o327 } else { { let o326 = V::Bool(rt::contains(&rt::g(n::G_OWNING_VERBS), &v_before)?); if rt::truthy(&o326) { o326 } else { { let o325 = v_owns_a_person.clone(); if rt::truthy(&o325) { o325 } else { { let o323 = { let o324 = V::Bool(rt::contains(&rt::g(crate::understanding::lexicon::n::G_PAIN_WORDS), &v_after)?); if !rt::truthy(&o324) { o324 } else { V::Bool((rt::is_none(&v_before) || rt::contains(&rt::g(n::G_BEFORE_A_THING), &v_before)?)) } }; if rt::truthy(&o323) { o323 } else { { let o320 = { let o322 = v_asks_whose.clone(); if !rt::truthy(&o322) { o322 } else { { let o321 = V::Bool(!rt::contains(&rt::g(n::G_NOT_A_THING_AFTER), &v_thing)?); if !rt::truthy(&o321) { o321 } else { V::Bool(!rt::truthy(&rt::method(&v_thing, "endswith", &[rt::k(K + 130).clone()], &[])?)) } } } }; if rt::truthy(&o320) { o320 } else { { let o319 = V::Bool((rt::is_none(&v_before) || rt::contains(&rt::g(n::G_BEFORE_A_THING), &v_before)?)); if !rt::truthy(&o319) { o319 } else { { let o318 = V::Bool(!rt::contains(&rt::g(n::G_NOT_A_THING_AFTER), &v_thing)?); if !rt::truthy(&o318) { o318 } else { { let o317 = V::Bool(!rt::truthy(&rt::method(&v_thing, "endswith", &[rt::k(K + 12 /* ly */).clone()], &[])?)); if !rt::truthy(&o317) { o317 } else { V::Bool(!(rt::contains(&rt::g(n::G_BEFORE_A_PREPOSITION), &v_before)? && rt::truthy(&self::_is_doing_something(&[v_thing.clone()])?))) } } } } } } } } } } } } } } } };
            v_how_or_when = V::Bool((rt::contains(&rt::g(n::G_TIME_WORDS), &v_thing)? || rt::contains(&rt::g(n::G_PLACE_WORDS), &v_thing)? || rt::contains(&rt::g(n::G_TIME_WORDS), &v_after)? || rt::contains(&rt::g(n::G_NOT_A_THING_PAIR), &{ let mut s329 = String::new(); rt::push_str(&mut s329, &v_thing); s329.push_str(" "); rt::push_str(&mut s329, &v_after); V::from(s329) })?));
            if (rt::truthy(&v_owns_the_thing) && rt::truthy(&rt::method(&v_thing, "isalpha", &[], &[])?) && rt::gt(&V::int(rt::len(&v_thing)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_NOT_A_THING), &v_thing)? && (rt::truthy(&v_owns_a_person) || !rt::truthy(&v_how_or_when))) {
                let _ = rt::method(&v_out, "append", &[rt::k(K + 57 /* my */).clone()], &[])?;
                continue 'l313;
            }
        }
        let _ = rt::method(&v_out, "append", &[v_token.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG_possessive_me: rt::Sig = rt::Sig { name: "possessive_me", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// '"my sun has got a temperature" is about a child, so after a possessive "sun" is "son".
///
/// "sun" and "son" are one sound, and a parent typing about a poorly child writes the star:
/// "my sun has got a tempreture of 39" found no person at all and came back as a shrug, where
/// "my son has ..." answers it. The star belongs to nobody - it is "the sun" - so a possessive
/// in front of it is the shape that says the person was meant.
///
/// The test is on the word after it, twice over. The star's own words fence it off ("my sun
/// cream", "our sun lounger", "her sun hat", "my sun burn"), and the person needs a verb or a
/// copula there ("my sun allergy" is the star on a person's skin, "my sun has a temperature" is
/// the person). The verb half is what keeps a noun nobody listed safe.
pub fn a_son_not_the_sun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_after = V::Undef;
    v_out = V::list(vec![]);
    'l331: for x330 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w332 = x330;
        let u332 = rt::unpack(&w332, 2)?;
        v_index = u332[0].clone();
        v_token = u332[1].clone();
        if (rt::contains(rt::k(K + 131), &v_token)? && rt::truthy(&v_index) && rt::contains(&rt::g(n::G_OWNING_A_PERSON), &rt::index(&v_tokens, &rt::sub(&v_index, &V::Int(1))?)?)?) {
            v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_tokens)?))? { rt::index(&v_tokens, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
            if (!rt::contains(&rt::g(n::G_SUN_WORDS), &v_after)? && rt::contains(&rt::g(n::G_SON_VERBS), &v_after)?) {
                let _ = rt::method(&v_out, "append", &[if rt::eq_str(&v_token, "sun") { rt::k(K + 133 /* son */).clone() } else { rt::k(K + 134 /* sons */).clone() }], &[])?;
                continue 'l331;
            }
        }
        let _ = rt::method(&v_out, "append", &[v_token.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG_a_son_not_the_sun: rt::Sig = rt::Sig { name: "a_son_not_the_sun", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// (tokens with the word meant in them, {as typed: the word meant}) for a line that has one.
///
/// Only the pairs above, and only where the line says which word was meant: this is the curated
/// route `fix_typo` leaves open for exactly this class, not a guesser.
pub fn _a_slip_that_is_a_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_lowered = V::Undef;
    let mut v_out = V::Undef;
    let mut v_slips = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_right = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_after_that = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_after_body = V::Undef;
    let mut v_place = V::Undef;
    let mut v_part = V::Undef;
    let mut v_before_body = V::Undef;
    let mut v_feels = V::Undef;
    let mut v_pain_frame = V::Undef;
    v_lowered = V::list({ let mut l333: Vec<V> = Vec::new();
    for x334 in rt::iter(&v_tokens)? {
    let v_token = x334;
    l333.push(rt::lower(&v_token)?);
    }
l333 });
    v_out = rt::b(B::list, &[v_tokens.clone()], &[])?;
    v_slips = V::dict(rt::Dict::default());
    'l337: for x336 in rt::iter(&rt::b(B::enumerate, &[v_lowered.clone()], &[])?)? {
        let w338 = x336;
        let u338 = rt::unpack(&w338, 2)?;
        v_index = u338[0].clone();
        v_token = u338[1].clone();
        v_right = V::None;
        v_before = if rt::truthy(&v_index) { rt::index(&v_lowered, &rt::sub(&v_index, &V::Int(1))?)? } else { V::None };
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_lowered)?))? { rt::index(&v_lowered, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
        v_after_that = if rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_lowered)?))? { rt::index(&v_lowered, &rt::add(&v_index, &V::Int(2))?)? } else { V::None };
        if rt::contains(&rt::g(n::G_A_PAIN_WORD), &v_token)? {
            v_kept = V::Bool((rt::contains(&rt::g(n::G_DETERMINERS), &v_before)? && rt::gt(&v_index, &V::Int(1))? && rt::contains(&rt::g(n::G_A_KEEPING_A_THING), &rt::index(&v_lowered, &rt::sub(&v_index, &V::Int(2))?)?)?));
            v_after_body = V::Bool(false);
            if rt::eq_str(&v_after, "in") {
                'l340: for x339 in rt::iter(&rt::b(B::range, &[rt::add(&v_index, &V::Int(2))?, rt::b(B::min, &[V::int(rt::len(&v_lowered)?), rt::add(&v_index, &V::Int(5))?], &[])?], &[])?)? {
                    v_place = x339;
                    v_part = rt::index(&v_lowered, &v_place)?;
                    if rt::contains(&rt::g(n::G_A_PART_THE_PAIN_IS_IN), &v_part)? {
                        v_after_body = V::Bool(true);
                        break 'l340;
                    }
                    if (rt::contains(&rt::g(n::G_A_PART_A_PERSON_OWNS), &v_part)? && rt::contains(&rt::g(n::G_OWNING_A_PERSON), &rt::index(&v_lowered, &rt::sub(&v_place, &V::Int(1))?)?)?) {
                        v_after_body = V::Bool(true);
                        break 'l340;
                    }
                }
            }
            v_before_body = { let o341 = V::Bool(rt::contains(&rt::g(n::G_A_PART_THE_PAIN_IS_IN), &v_before)?); if rt::truthy(&o341) { o341 } else { V::Bool((rt::contains(&rt::g(n::G_A_PART_A_PERSON_OWNS), &v_before)? && rt::gt(&v_index, &V::Int(1))? && rt::contains(&rt::g(n::G_OWNING_A_PERSON), &rt::index(&v_lowered, &rt::sub(&v_index, &V::Int(2))?)?)?)) } };
            v_feels = V::Bool((rt::contains(&rt::g(n::G_A_STATE_YOU_CAN_FEEL), &v_after)? || rt::contains(&rt::g(n::G_A_COPULA), &v_after)? || rt::contains(rt::k(K + 135), &v_after)?));
            v_pain_frame = { let o342 = { let o343 = v_before_body.clone(); if !rt::truthy(&o343) { o343 } else { v_feels.clone() } }; if rt::truthy(&o342) { o342 } else { v_after_body.clone() } };
            if (!rt::truthy(&v_kept) && !{ let mut r344 = false;
            'g344: for x345 in rt::iter(&v_lowered)? {
            let v_word = x345;
            if rt::contains(&rt::g(n::G_A_GLASS_OR_A_PAN), &v_word)? { r344 = true; break 'g344; }
            }
r344 } && rt::truthy(&v_pain_frame)) {
                v_right = rt::index(&rt::g(n::G_A_PAIN_WORD), &v_token)?;
            }
        } else {
            if (rt::eq_str(&v_token, "hart") && { let mut r346 = false;
            'g346: for x347 in rt::iter(&v_lowered)? {
            let v_word = x347;
            if rt::contains(&rt::g(n::G_THE_HEART_SAID_THE_OTHER_WAY), &v_word)? { r346 = true; break 'g346; }
            }
r346 }) {
                v_right = rt::k(K + 137 /* heart */).clone();
            } else {
                if (rt::contains(rt::k(K + 138), &v_token)? && !rt::contains(&rt::g(n::G_DETERMINERS), &v_after)? && { let mut r348 = false;
                'g348: for x349 in rt::iter(&v_lowered)? {
                let v_word = x349;
                if rt::contains(&rt::g(n::G_A_CHOKE_SAID_THE_OTHER_WAY), &v_word)? { r348 = true; break 'g348; }
                }
r348 }) {
                    v_right = if rt::eq_str(&v_token, "chocked") { rt::k(K + 140 /* choked */).clone() } else { rt::k(K + 141 /* chokes */).clone() };
                } else {
                    if (rt::contains(rt::k(K + 142), &v_token)? && { let mut r350 = false;
                    'g350: for x351 in rt::iter(&v_lowered)? {
                    let v_word = x351;
                    if rt::contains(&rt::g(n::G_A_THING_WORN), &v_word)? { r350 = true; break 'g350; }
                    }
r350 }) {
                        v_right = if rt::eq_str(&v_token, "ware") { rt::k(K + 144 /* wear */).clone() } else { rt::k(K + 145 /* wore */).clone() };
                    } else {
                        if (rt::eq_str(&v_token, "desert") && rt::eq_str(&v_before, "for")) {
                            v_right = rt::k(K + 147 /* dessert */).clone();
                        } else {
                            if (rt::eq_str(&v_token, "live") && rt::contains(&rt::g(n::G_BEFORE_A_JOB), &v_after)? && rt::contains(&rt::g(n::G_A_JOB), &v_after_that)? && rt::contains(&rt::bit_or(&rt::g(n::G_A_TIME_TO_LEAVE), &rt::const_set(rt::k(K + 64), false))?, &rt::index(&{ let o352 = rt::slice(&v_lowered, &rt::add(&v_index, &V::Int(3))?, &rt::add(&v_index, &V::Int(4))?, &V::None)?; if rt::truthy(&o352) { o352 } else { V::list(vec![V::None]) } }, &V::Int(0))?)?) {
                                v_right = rt::k(K + 149 /* leave */).clone();
                            } else {
                                if (rt::eq_str(&v_token, "saw") && rt::contains(&rt::g(n::G_A_COPULA), &v_before)? && { let mut r353 = false;
                                'g353: for x354 in rt::iter(&v_lowered)? {
                                let v_part = x354;
                                if rt::contains(&rt::g(n::G_A_PART_THE_PAIN_IS_IN), &v_part)? { r353 = true; break 'g353; }
                                }
r353 }) {
                                    v_right = rt::k(K + 151 /* sore */).clone();
                                } else {
                                    if (rt::eq_str(&v_token, "felling") && rt::contains(&rt::g(n::G_A_STATE_YOU_CAN_FEEL), &v_after)?) {
                                        v_right = rt::k(K + 153 /* feeling */).clone();
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if (rt::truthy(&v_right) && !rt::eq(&v_right, &v_token)) {
            let w355 = v_right.clone();
            rt::set_index(&v_out, &v_index, w355)?;
            let w356 = v_right.clone();
            rt::set_index(&v_slips, &rt::index(&v_tokens, &v_index)?, w356)?;
        }
    }
    return Ok(V::tuple(vec![v_out.clone(), v_slips.clone()]));
}
static SIG__a_slip_that_is_a_word: rt::Sig = rt::Sig { name: "_a_slip_that_is_a_word", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// '"i need to loose weight" is "lose weight": nobody is loose while putting on trousers.
pub fn loose_is_lose(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_step = V::Undef;
    let mut v_after = V::Undef;
    v_out = V::list(vec![]);
    'l358: for x357 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w359 = x357;
        let u359 = rt::unpack(&w359, 2)?;
        v_index = u359[0].clone();
        v_token = u359[1].clone();
        v_fixed = rt::get(&rt::g(n::G_LOOSE_FOR_LOSE), &v_token)?;
        if rt::truthy(&v_fixed) {
            let mut else361 = true;
            'l361: for x360 in rt::iter(rt::k(K + 154))? {
                v_step = x360;
                v_after = if rt::lt(&rt::add(&v_index, &v_step)?, &V::int(rt::len(&v_tokens)?))? { rt::index(&v_tokens, &rt::add(&v_index, &v_step)?)? } else { V::None };
                if rt::is_none(&v_after) {
                    else361 = false;
                    break 'l361;
                }
                if rt::contains(&rt::g(n::G_THE_LOSING), &v_after)? {
                    let _ = rt::method(&v_out, "append", &[v_fixed.clone()], &[])?;
                    else361 = false;
                    break 'l361;
                }
                if (!rt::contains(&rt::g(n::G_BEFORE_THE_LOSING), &v_after)? && !rt::truthy(&rt::method(&v_after, "isdigit", &[], &[])?)) {
                    else361 = false;
                    break 'l361;
                }
            }
            if else361 {
                let _ = rt::method(&v_out, "append", &[v_token.clone()], &[])?;
                continue 'l358;
            }
            if (rt::truthy(&v_out) && rt::eq(&rt::index(&v_out, &V::Int(-1))?, &v_fixed)) {
                continue 'l358;
            }
        }
        let _ = rt::method(&v_out, "append", &[v_token.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG_loose_is_lose: rt::Sig = rt::Sig { name: "loose_is_lose", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// Whether the word after a "bin" is what a thing that has been somewhere says next.
pub fn _the_thing_has_been(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    v_plain = if rt::truthy(&v_word) { self::_plain_chat(&[v_word.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if !rt::truthy(&v_plain) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_BEEN_WORDS), &v_plain)? || rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 107).clone()], &[])?)) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o363 = V::Bool(!rt::eq_str(&v_plain, "in")); if !rt::truthy(&o363) { o363 } else { { let o362 = rt::method(&v_plain, "endswith", &[rt::k(K + 34 /* in */).clone()], &[])?; if !rt::truthy(&o362) { o362 } else { V::Bool(!rt::contains(&rt::g(n::G_IN_NOUNS), &v_plain)?) } } } });
}
static SIG__the_thing_has_been: rt::Sig = rt::Sig { name: "_the_thing_has_been", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when this token names the person a "bin" belongs to: "mums", "hes", "my dad".
pub fn _is_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_bare = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_spelled = V::Undef;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    v_bare = rt::method(&rt::method(&v_word, "replace", &[rt::k(K + 82 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 155 /* ’ */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if (rt::contains(&rt::g(n::G_PERSON_WORDS), &v_bare)? || rt::contains(&rt::g(n::G_PERSON_WORDS), &rt::method(&v_bare, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?)?) {
        return Ok(V::Bool(true));
    }
    v_plain = self::_plain_chat(&[v_word.clone()])?;
    if rt::contains(&rt::g(n::G_PERSON_WORDS), &v_plain)? {
        return Ok(V::Bool(true));
    }
    v_spelled = rt::split(&{ let o365 = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)?; if rt::truthy(&o365) { o365 } else { { let o364 = rt::get(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)?; if rt::truthy(&o364) { o364 } else { rt::k(K + 0 /*  */).clone() } } } })?;
    return Ok(V::Bool((rt::truthy(&v_spelled) && rt::contains(&rt::g(n::G_PERSON_WORDS), &rt::index(&v_spelled, &V::Int(0))?)?)));
}
static SIG__is_person: rt::Sig = rt::Sig { name: "_is_person", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The first word a chat spelling stands for: "shud" -> "should", "ive" -> "i".
pub fn _plain_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_spelled = V::Undef;
    if !rt::truthy(&v_word) {
        return Ok(rt::k(K + 0 /*  */).clone());
    }
    v_spelled = { let o367 = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)?; if rt::truthy(&o367) { o367 } else { { let o366 = rt::get(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)?; if rt::truthy(&o366) { o366 } else { v_word.clone() } } } };
    return Ok(rt::index(&rt::split(&v_spelled)?, &V::Int(0))?);
}
static SIG__plain_chat: rt::Sig = rt::Sig { name: "_plain_chat", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the token in front is a helper or a "to" once its chat spelling is undone.
///
/// "b" is the quick way of writing "be" ("gona b late", "ill b there", "will b fine"), but it
/// is a letter people also name ("plan b", "vitamin b", "b side"), so it only becomes a verb
/// where a verb has to be: after a helper, a form of have or be, "to", or "not".
pub fn _spells_a_helper(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_spelled = V::Undef;
    let mut v_last = V::Undef;
    if (!rt::truthy(&v_word) || rt::eq_str(&v_word, "|")) {
        return Ok(V::Bool(false));
    }
    v_spelled = rt::split(&{ let o369 = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)?; if rt::truthy(&o369) { o369 } else { { let o368 = rt::get(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)?; if rt::truthy(&o368) { o368 } else { v_word.clone() } } } })?;
    if !rt::truthy(&v_spelled) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_spelled, &V::Int(-1))?;
    return Ok(V::Bool((rt::contains(&rt::g(n::G_MODAL_FORMS), &v_last)? || rt::contains(&rt::g(n::G_BE_FORMS), &v_last)? || rt::contains(&rt::g(n::G_HAVE_FORMS), &v_last)? || rt::contains(rt::k(K + 156), &v_last)?)));
}
static SIG__spells_a_helper: rt::Sig = rt::Sig { name: "_spells_a_helper", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the token in front is a form of "be", chat spelling or contraction included.
pub fn _is_be(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_spelled = V::Undef;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_BE_FORMS), &v_word)? {
        return Ok(V::Bool(true));
    }
    v_spelled = { let o370 = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)?; if rt::truthy(&o370) { o370 } else { rt::get(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)? } };
    return Ok(V::Bool((rt::truthy(&v_spelled) && rt::contains(&rt::g(n::G_BE_FORMS), &rt::index(&rt::split(&v_spelled)?, &V::Int(-1))?)?)));
}
static SIG__is_be: rt::Sig = rt::Sig { name: "_is_be", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether this word is the verb a modal helper's "of" is standing in for "have" before.
pub fn _is_participle(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    if (!rt::truthy(&v_word) || rt::contains(rt::k(K + 157), &v_word)? || rt::eq_str(&v_word, "or")) {
        return Ok(V::Bool(false));
    }
    v_plain = self::_plain_chat(&[v_word.clone()])?;
    if (rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 14 /* ed */).clone()], &[])?) || rt::contains(&rt::g(n::G_IRREGULAR_PARTICIPLES), &v_plain)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__is_participle: rt::Sig = rt::Sig { name: "_is_participle", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when "-ing" is what the person is doing rather than the first half of a noun.
///
/// "my dads working late" and "my mums coming to stay" are verb phrases; "my mums living room is
/// tiny", "my dads sitting room needs painting" and "my mums waiting list is long" are things
/// that belong to them, and an "is" in front reads as nonsense.
pub fn _a_gerund_reads_as_a_verb(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_after_after = a[1].clone();
    if (!rt::isa(&v_word, &[B::str]) || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(rt::k(K + 159), &v_after_after)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_CAN_FOLLOW_A_VERB), &v_after_after)?));
}
static SIG__a_gerund_reads_as_a_verb: rt::Sig = rt::Sig { name: "_a_gerund_reads_as_a_verb", params: &["word", "after_after"], positional: 2, vararg: false, kwarg: false };

/// The family word a dropped-apostrophe possessive stands for, with its helper.
///
/// "my mums got a chest infection" is "my mum has got a chest infection", and "my dads on his
/// own" is "my dad is on his own". Only where the possessive opens the clause or follows a
/// leader ("and my dads on his own"), and only in front of a word that needs a helper, so a noun
/// coming next keeps the possessive as it was typed ("my mums car").
pub fn _kin_needs_a_helper(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_opens_the_clause = a[3].clone();
    let mut v_after_after = a[4].clone();
    if (!rt::truthy(&v_opens_the_clause) || !rt::eq_str(&v_before, "my")) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G_KIN_SINGULAR), &v_token)? {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_KIN_HAS), &v_after)? {
        return Ok(V::list(vec![rt::index(&rt::g(n::G_KIN_SINGULAR), &v_token)?, rt::k(K + 160 /* has */).clone()]));
    }
    if (rt::contains(&rt::g(n::G_KIN_IS), &v_after)? || rt::eq_str(&v_after, "not") || rt::truthy(&rt::method(&{ let o371 = v_after.clone(); if rt::truthy(&o371) { o371 } else { rt::k(K + 0 /*  */).clone() } }, "isdigit", &[], &[])?)) {
        if (rt::contains(&rt::g(n::G_KIN_IS), &v_after)? && !rt::truthy(&self::_a_gerund_reads_as_a_verb(&[v_after.clone(), v_after_after.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(V::list(vec![rt::index(&rt::g(n::G_KIN_SINGULAR), &v_token)?, rt::k(K + 62 /* is */).clone()]));
    }
    if (rt::contains(&rt::g(n::G_KIN_FILLERS), &v_after)? && (rt::contains(&rt::g(n::G_KIN_IS), &v_after_after)? || rt::contains(&rt::g(n::G_KIN_HAS), &v_after_after)? || rt::eq_str(&v_after_after, "not"))) {
        return Ok(V::list(vec![rt::index(&rt::g(n::G_KIN_SINGULAR), &v_token)?, if rt::contains(&rt::g(n::G_KIN_HAS), &v_after_after)? { rt::k(K + 160 /* has */).clone() } else { rt::k(K + 62 /* is */).clone() }]));
    }
    return Ok(V::None);
}
static SIG__kin_needs_a_helper: rt::Sig = rt::Sig { name: "_kin_needs_a_helper", params: &["token", "before", "after", "opens_the_clause", "after_after"], positional: 5, vararg: false, kwarg: false };

/// The family word a clipped initial stands for, or None to keep the letters.
///
/// "my oh", "her mil" and "my dh" are the partner and the in-laws, and the expansion is what
/// lets every entry that keys on "husband" or "daughter" answer a line typed in a hurry: "my
/// dd wont sleep" was read as the person not sleeping and answered "Annoying. Is it every
/// time". Only after a possessive, and only for an initial that cannot be the thing of that
/// name in the line ("my ds wont charge" is a console, "my dd is in june" a due date).
pub fn _family_short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_after_after = a[3].clone();
    let mut v_things = V::Undef;
    if (!rt::contains(&rt::g(n::G_FAMILY_SHRT), &v_token)? || !rt::truthy(&self::_is_possessive(&[v_before.clone()])?)) {
        return Ok(V::None);
    }
    v_things = rt::get(&rt::g(n::G_SHRT_THINGS), &v_token)?;
    if (rt::truthy(&v_things) && (rt::contains(&v_things, &v_after)? || rt::contains(&v_things, &v_after_after)?)) {
        return Ok(V::None);
    }
    return Ok(rt::b(B::list, &[rt::index(&rt::g(n::G_FAMILY_SHRT), &v_token)?], &[])?);
}
static SIG__family_short: rt::Sig = rt::Sig { name: "_family_short", params: &["token", "before", "after", "after_after"], positional: 4, vararg: false, kwarg: false };

/// Whether this word is a length of time, so "thats bin 3 wks" is "that has been 3 weeks".
pub fn _counts_a_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::g(n::G_PERIOD_COUNTS), &self::_plain_chat(&[{ let o372 = v_word.clone(); if rt::truthy(&o372) { o372 } else { rt::k(K + 0 /*  */).clone() } }])?)?));
}
static SIG__counts_a_period: rt::Sig = rt::Sig { name: "_counts_a_period", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether this word is how many, so the clipped unit after it is the unit.
pub fn _is_a_count(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    v_plain = self::_plain_chat(&[{ let o373 = v_word.clone(); if rt::truthy(&o373) { o373 } else { rt::k(K + 0 /*  */).clone() } }])?;
    return Ok({ let o374 = rt::method(&v_plain, "isdigit", &[], &[])?; if rt::truthy(&o374) { o374 } else { V::Bool(rt::contains(&rt::g(n::G_A_COUNT), &v_plain)?) } });
}
static SIG__is_a_count: rt::Sig = rt::Sig { name: "_is_a_count", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the word after "hr" says it is the department and not an hour.
pub fn _hr_is_the_department(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_after = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::g(n::G_HR_IS_THE_DEPARTMENT_AFTER), &self::_plain_chat(&[{ let o375 = v_after.clone(); if rt::truthy(&o375) { o375 } else { rt::k(K + 0 /*  */).clone() } }])?)?));
}
static SIG__hr_is_the_department: rt::Sig = rt::Sig { name: "_hr_is_the_department", params: &["after"], positional: 1, vararg: false, kwarg: false };

/// Whether this word in front of a length of time makes it one: "next yr", "a 3 hr flight".
pub fn _says_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    v_plain = self::_plain_chat(&[{ let o376 = v_word.clone(); if rt::truthy(&o376) { o376 } else { rt::k(K + 0 /*  */).clone() } }])?;
    return Ok(V::Bool((rt::contains(rt::k(K + 161), &v_plain)? || rt::contains(&rt::g(n::G_A_PARTS_OF_A_PERIOD), &v_plain)?)));
}
static SIG__says_one: rt::Sig = rt::Sig { name: "_says_one", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the clipped word beside this one is the thing it stands for.
///
/// "my rads are noisy" and "the rad is cold" say something about it; "bleed a rad" ends with it
/// after a determiner. "thats rad mate", "pretty rad" and "a rad new bike" are how somebody
/// rates something, so the word after them is not one of the things said about a thing.
pub fn _is_a_thing_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_after_after = a[2].clone();
    let mut v_said_after = V::Undef;
    v_said_after = rt::method(&rt::lower(&{ let o377 = v_after.clone(); if rt::truthy(&o377) { o377 } else { rt::k(K + 0 /*  */).clone() } })?, "strip", &[rt::k(K + 59 /* | */).clone()], &[])?;
    if rt::contains(&rt::g(n::G_THING_AFTER), &v_said_after)? {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_THING_JOIN), &v_said_after)? {
        return Ok(V::Bool(rt::contains(&rt::g(n::G_THING_SUBJECT), &self::_plain_chat(&[{ let o378 = v_before.clone(); if rt::truthy(&o378) { o378 } else { rt::k(K + 0 /*  */).clone() } }])?)?));
    }
    if rt::contains(&rt::g(n::G_THING_PLACE_AFTER), &v_said_after)? {
        if !rt::contains(&rt::g(n::G_THING_DETERMINER), &self::_plain_chat(&[{ let o379 = v_before.clone(); if rt::truthy(&o379) { o379 } else { rt::k(K + 0 /*  */).clone() } }])?)? {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(rt::contains(&rt::g(n::G_THING_PLACE_WORDS), &rt::method(&rt::lower(&{ let o380 = v_after_after.clone(); if rt::truthy(&o380) { o380 } else { rt::k(K + 0 /*  */).clone() } })?, "strip", &[rt::k(K + 59 /* | */).clone()], &[])?)?));
    }
    return Ok(V::Bool((!rt::truthy(&v_said_after) && rt::contains(&rt::g(n::G_THING_SUBJECT), &self::_plain_chat(&[{ let o382 = v_before.clone(); if rt::truthy(&o382) { o382 } else { rt::k(K + 0 /*  */).clone() } }])?)?)));
}
static SIG__is_a_thing_here: rt::Sig = rt::Sig { name: "_is_a_thing_here", params: &["before", "after", "after_after"], positional: 3, vararg: false, kwarg: false };

/// The full word for a clipped thing, plural when the line says so.
pub fn _clipped_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_one = V::Undef;
    let mut v_many = V::Undef;
    let w383 = rt::index(&rt::g(n::G_CLIPPED_THINGS), &v_token)?;
    let u383 = rt::unpack(&w383, 2)?;
    v_one = u383[0].clone();
    v_many = u383[1].clone();
    return Ok(if rt::truthy(&rt::method(&v_token, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) { v_many.clone() } else { v_one.clone() });
}
static SIG__clipped_thing: rt::Sig = rt::Sig { name: "_clipped_thing", params: &["token"], positional: 1, vararg: false, kwarg: false };

/// Whether the clipped unit in front of this word is qualifying a noun: "a 3 hr flight".
pub fn _is_before_a_noun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_after = a[1].clone();
    if (rt::truthy(&rt::method(&v_token, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) || !rt::truthy(&v_after) || rt::eq_str(&v_after, "|")) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_NOT_BEFORE_A_NOUN), &self::_plain_chat(&[v_after.clone()])?)?));
}
static SIG__is_before_a_noun: rt::Sig = rt::Sig { name: "_is_before_a_noun", params: &["token", "after"], positional: 2, vararg: false, kwarg: false };

/// Whether this word is what somebody has been: a verb with its ending on, or a state.
///
/// "my mums bin in hospital" is a "bin" that is the "been" it sounds like, and so is "my cats
/// bin sick" and "bin thinkin bout it". A bare noun is not: "the bin day", "a bin lorry".
pub fn _is_said_of_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_plain = V::Undef;
    if (!rt::truthy(&v_word) || rt::contains(rt::k(K + 157), &v_word)? || rt::contains(&rt::g(n::G_PERSON_PREPS), &v_word)?) {
        return Ok(V::Bool(false));
    }
    v_plain = self::_plain_chat(&[v_word.clone()])?;
    if (rt::gt(&V::int(rt::len(&v_plain)?), &V::Int(3))? && (rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) || rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 14 /* ed */).clone()], &[])?) || rt::truthy(&rt::method(&v_plain, "endswith", &[rt::k(K + 34 /* in */).clone()], &[])?))) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&rt::g(n::G_IRREGULAR_PARTICIPLES), &v_plain)? || rt::contains(&rt::g(n::G_BEEN_WORDS), &v_plain)?)));
}
static SIG__is_said_of_a_person: rt::Sig = rt::Sig { name: "_is_said_of_a_person", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the token in front owns what comes next: "my", "her", "your mums".
pub fn _is_possessive(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_bare = V::Undef;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    v_bare = rt::method(&rt::method(&v_word, "replace", &[rt::k(K + 82 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 155 /* ’ */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    return Ok(V::Bool(rt::contains(&rt::g(n::G_POSSESSIVES), &v_bare)?));
}
static SIG__is_possessive: rt::Sig = rt::Sig { name: "_is_possessive", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The feeling this word sounds like, in the place a feeling goes, or None.
///
/// "im board" is "i'm bored" and "im tried" is "i'm tired". Both words are ordinary ones, so
/// nothing repairs them anywhere else; the position is what makes the reading safe.
pub fn _sounds_like_a_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_before_before = a[3].clone();
    if rt::contains(&rt::g(n::G_BEFORE_A_FEELING), &v_before)? {
        v_before = v_before_before.clone();
    }
    if (!rt::contains(&rt::g(n::G_FIRST_PERSON_BE), &v_before)? || !rt::contains(&rt::g(crate::understanding::lexicon::n::G_SOUNDS_LIKE_A_FEELING), &v_token)?) {
        return Ok(V::None);
    }
    if (rt::truthy(&v_after) && !rt::contains(&rt::g(n::G_A_FEELING_CAN_BE_FOLLOWED), &v_after)?) {
        return Ok(V::None);
    }
    return Ok(rt::index(&rt::g(crate::understanding::lexicon::n::G_SOUNDS_LIKE_A_FEELING), &v_token)?);
}
static SIG__sounds_like_a_feeling: rt::Sig = rt::Sig { name: "_sounds_like_a_feeling", params: &["token", "before", "after", "before_before"], positional: 4, vararg: false, kwarg: false };

/// What "were" at the front of a line stands for, or None to keep it as it was typed.
///
/// The front of a line is where a question puts "were" too, so the word after it decides which
/// word was meant. In front of a finite verb it can only be "where" ("were is my wallet", "were
/// do i put it", "were have you been"), because that word is the verb and not a subject. In
/// front of a state or a doing it is "we are" with the apostrophe left off ("were shattered",
/// "were thinking of getting a cat"), and a lead-in word is looked through for the same thing
/// ("were so tired", "were all gutted", "were not happy"). Every other word keeps the "were" it
/// was typed with, because a question about a thing is asked the same way: "were dogs allowed",
/// "were parking available", "were the kids ok", "were you at the party".
///
/// "Were" further into the line is the past tense of the plural ("they were late", "so were
/// gutted") and is never touched: only the front of a line, or the front of a clause.
pub fn _were_for_another_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_after_after = a[2].clone();
    if !rt::contains(rt::k(K + 64), &v_before)? {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 64), &v_after)? {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G__A_QUESTION_VERB), &v_after)? {
        return Ok(V::list(vec![rt::k(K + 162 /* where */).clone()]));
    }
    if (rt::contains(&rt::g(n::G__WERE_STATE), &v_after)? || rt::contains(&rt::g(n::G__WERE_DOING), &v_after)? || rt::contains(&rt::g(n::G__WERE_ARE), &v_after)?) {
        return Ok(V::list(vec![rt::k(K + 163 /* we */).clone(), rt::k(K + 94 /* are */).clone()]));
    }
    if rt::contains(&rt::g(n::G__WERE_LEAD_IN), &v_after)? {
        if (rt::contains(&rt::g(n::G__WERE_STATE), &v_after_after)? || rt::contains(&rt::g(n::G__WERE_DOING), &v_after_after)?) {
            return Ok(V::list(vec![rt::k(K + 163 /* we */).clone(), rt::k(K + 94 /* are */).clone()]));
        }
        if (!rt::is_none(&v_after_after) && rt::truthy(&self::_a_doing(&[v_after_after.clone()])?)) {
            return Ok(V::list(vec![rt::k(K + 163 /* we */).clone(), rt::k(K + 94 /* are */).clone()]));
        }
        if rt::contains(&rt::g(n::G__AFTER_A_LEAD_IN_SUBJECT), &v_after_after)? {
            return Ok(V::list(vec![rt::k(K + 119 /* were */).clone()]));
        }
        return Ok(V::None);
    }
    if (rt::truthy(&self::_a_doing(&[v_after.clone()])?) && (rt::is_none(&v_after_after) || rt::contains(&rt::g(n::G__AFTER_A_DOING), &v_after_after)?)) {
        return Ok(V::list(vec![rt::k(K + 163 /* we */).clone(), rt::k(K + 94 /* are */).clone()]));
    }
    if (rt::contains(&rt::g(n::G__WERE_PLACE), &v_after)? && !rt::contains(&rt::g(n::G__WERE_IN_THE_PAST), &v_after_after)?) {
        return Ok(V::list(vec![rt::k(K + 163 /* we */).clone(), rt::k(K + 94 /* are */).clone()]));
    }
    return Ok(V::None);
}
static SIG__were_for_another_word: rt::Sig = rt::Sig { name: "_were_for_another_word", params: &["before", "after", "after_after"], positional: 3, vararg: false, kwarg: false };

/// Whether a word ending in -ing is a doing rather than a thing: "breaking", "selling".
///
/// Only a word the engine knows is read this way, and the g may be left off the way people type
/// it ("were goin out tonight"). What follows decides which of the two it is; this says only
/// that the word itself could be the doing.
pub fn _a_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_bare = V::Undef;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    v_bare = rt::method(&v_word, "replace", &[rt::k(K + 82 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&rt::method(&v_bare, "endswith", &[rt::k(K + 10 /* ing */).clone()], &[])?) {
        return Ok(V::Bool((rt::contains(&rt::g(n::G_LEXICON), &v_bare)? || rt::contains(&rt::g(n::G_LEXICON), &rt::slice(&v_bare, &V::None, &V::Int(-3), &V::None)?)?)));
    }
    if (rt::truthy(&rt::method(&v_bare, "endswith", &[rt::k(K + 34 /* in */).clone()], &[])?) && rt::ge(&V::int(rt::len(&v_bare)?), &V::Int(6))?) {
        return Ok(V::Bool((rt::contains(&rt::g(n::G_LEXICON), &v_bare)? || rt::contains(&rt::g(n::G_LEXICON), &rt::slice(&v_bare, &V::None, &V::Int(-2), &V::None)?)?)));
    }
    return Ok(V::Bool(false));
}
static SIG__a_doing: rt::Sig = rt::Sig { name: "_a_doing", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the words a glued token would be cut into are a name rather than a question.
///
/// "dodo wont eat" is "do do wont eat" and "isis is my cat" is "is is is my cat": a question
/// never says its first two words the same, so a split that does is a name. "didi is coming
/// round" is "did i is coming round": no do-form is followed by a be-form or a modal, so the
/// opener there is a name too. A pet or a person typed lower case keeps its line as the news
/// it was.
pub fn _a_doubtful_split(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_pieces = a[0].clone();
    let mut v_after = a[1].clone();
    if (rt::gt(&V::int(rt::len(&v_pieces)?), &V::Int(1))? && rt::eq(&rt::index(&v_pieces, &V::Int(0))?, &rt::index(&v_pieces, &V::Int(1))?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&rt::g(n::G_GLUED_DO), &rt::index(&v_pieces, &V::Int(0))?)? && rt::isa(&v_after, &[B::str]) && rt::contains(&rt::g(n::G_GLUED_AFTER_A_DO), &v_after)?)));
}
static SIG__a_doubtful_split: rt::Sig = rt::Sig { name: "_a_doubtful_split", params: &["pieces", "after"], positional: 2, vararg: false, kwarg: false };

/// True when the whole token is a place the bot knows, so it is not a pronoun and a verb.
///
/// "iran is in the news" is a country, and only by accident "i" + "ran"; the same is true of any
/// country whose name happens to start with a pronoun. The list is the bot's own, so a verb added
/// to `I_GLUED` later cannot take a country with it, and a name from `COMMON_NAMES` is refused the
/// same way.
pub fn _a_place_said_whole(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_bare = a[0].clone();
    let mut v_places = V::Undef;
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_bare)? {
        return Ok(V::Bool(true));
    }
    v_places = rt::index(&rt::g(n::G__PLACES_SAID_WHOLE), &V::Int(0))?;
    if rt::is_none(&v_places) {
        let r384: Result<(), rt::Exc> = 't384: {
            let _ = rt::tr!('t384, rt::import_from(crate::knowledge::geography::ID, "COUNTRIES"));
            v_places = rt::tr!('t384, rt::b(B::frozenset, &[rt::g(crate::knowledge::geography::n::G_COUNTRIES)], &[]));
            Ok(())
        };
        if let Err(e384) = r384 {
            {
                v_places = rt::b(B::frozenset, &[], &[])?;
            }
        }
        let w385 = v_places.clone();
        rt::set_index(&rt::g(n::G__PLACES_SAID_WHOLE), &V::Int(0), w385)?;
    }
    return Ok(V::Bool(rt::contains(&v_places, &v_bare)?));
}
static SIG__a_place_said_whole: rt::Sig = rt::Sig { name: "_a_place_said_whole", params: &["bare"], positional: 1, vararg: false, kwarg: false };

/// The pronoun and the word it is typed onto, or None.
///
/// The apostrophe is kept, because that is how the person typed it and the readers already know
/// "can't" and "don't": "ican't go on" is "i can't go on", which is the crisis line, while the
/// glued token was no line at all.
pub fn _a_pronoun_said_together(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_bare = V::Undef;
    let mut v_who = V::Undef;
    let mut v_after = V::Undef;
    v_bare = rt::method(&rt::method(&v_token, "replace", &[rt::k(K + 82 /* ' */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 155 /* ’ */).clone(), rt::k(K + 0 /*  */).clone()], &[])?;
    if rt::truthy(&self::_a_place_said_whole(&[v_bare.clone()])?) {
        return Ok(V::None);
    }
    'l387: for x386 in rt::iter(&rt::method(&rt::g(n::G_A_PRONOUN_STATE), "items", &[], &[])?)? {
        let w388 = x386;
        let u388 = rt::unpack(&w388, 2)?;
        v_who = u388[0].clone();
        v_after = u388[1].clone();
        if (rt::truthy(&rt::method(&v_bare, "startswith", &[v_who.clone()], &[])?) && rt::contains(&v_after, &rt::slice(&v_bare, &V::int(rt::len(&v_who)?), &V::None, &V::None)?)?) {
            return Ok(V::list(vec![v_who.clone(), rt::slice(&v_bare, &V::int(rt::len(&v_who)?), &V::None, &V::None)?]));
        }
    }
    'l390: for x389 in rt::iter(&rt::g(n::G_A_PRONOUN_GLUED))? {
        v_who = x389;
        if (rt::truthy(&rt::method(&v_bare, "startswith", &[v_who.clone()], &[])?) && rt::gt(&V::int(rt::len(&v_bare)?), &V::int(rt::len(&v_who)?))? && rt::contains(&rt::g(n::G_I_GLUED), &rt::slice(&v_bare, &V::int(rt::len(&v_who)?), &V::None, &V::None)?)?) {
            return Ok(V::list(vec![v_who.clone(), if rt::truthy(&rt::method(&v_token, "startswith", &[v_who.clone()], &[])?) { rt::slice(&v_token, &V::int(rt::len(&v_who)?), &V::None, &V::None)? } else { rt::slice(&v_bare, &V::int(rt::len(&v_who)?), &V::None, &V::None)? }]));
        }
    }
    return Ok(V::None);
}
static SIG__a_pronoun_said_together: rt::Sig = rt::Sig { name: "_a_pronoun_said_together", params: &["token"], positional: 1, vararg: false, kwarg: false };

/// The state typed onto the "im", or None: "imsad" is "im sad", "imexhausted" is tired.
///
/// The token has to be one no reader knows (the guard in `_glued_words`), so "image", "impact",
/// "import", "improve", "imagine" and "immune" keep their meaning: each of them is a word. What
/// is left over after the "im" has to be a state the reading already knows, which is why
/// "improv" and "impressed" are left alone here and read elsewhere.
pub fn _a_state_typed_onto_im(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_rest = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_token)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_token, "startswith", &[rt::k(K + 164 /* im */).clone()], &[])?) || !rt::truthy(&rt::method(&v_token, "islower", &[], &[])?)) {
        return Ok(V::None);
    }
    v_rest = rt::slice(&v_token, &V::Int(2), &V::None, &V::None)?;
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_STATES_SAID_ONTO_IM), &v_rest)? {
        return Ok(V::list(vec![rt::k(K + 164 /* im */).clone(), v_rest.clone()]));
    }
    return Ok(V::None);
}
static SIG__a_state_typed_onto_im: rt::Sig = rt::Sig { name: "_a_state_typed_onto_im", params: &["token"], positional: 1, vararg: false, kwarg: false };

/// The two words a glued opener stands for, or None when the token is a word of its own.
///
/// Only a token that is not in the lexicon at all is a candidate, which is what keeps "island",
/// "issue", "washer", "dinner" and "cannon" whole: each of them is already a word, and a word
/// keeps its meaning. The split is tried left to right by the length of the opener, so the
/// longest opener that fits wins ("doesit" before "do" + "seit"). `after` is the next word of
/// the line, which is what tells a name's split from a question's (_a_doubtful_split).
pub fn _glued_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_said_together = V::Undef;
    let mut v_a_state = V::Undef;
    let mut v_half = V::Undef;
    let mut v_odd = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_second = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_token)?), &V::Int(4))? || rt::contains(&rt::g(n::G_LEXICON), &v_token)? || !rt::truthy(&rt::method(&v_token, "islower", &[], &[])?)) {
        return Ok(V::None);
    }
    v_said_together = self::_a_pronoun_said_together(&[v_token.clone()])?;
    if rt::truthy(&v_said_together) {
        return Ok(v_said_together.clone());
    }
    v_a_state = self::_a_state_typed_onto_im(&[v_token.clone()])?;
    if rt::truthy(&v_a_state) {
        return Ok(v_a_state.clone());
    }
    let w391 = rt::b(B::divmod, &[V::int(rt::len(&v_token)?), V::Int(2)], &[])?;
    let u391 = rt::unpack(&w391, 2)?;
    v_half = u391[0].clone();
    v_odd = u391[1].clone();
    if (!rt::truthy(&v_odd) && rt::eq(&rt::slice(&v_token, &V::None, &v_half, &V::None)?, &rt::slice(&v_token, &v_half, &V::None, &V::None)?)) {
        return Ok(V::None);
    }
    'l393: for x392 in rt::iter(rt::k(K + 165))? {
        v_cut = x392;
        if !rt::contains(&rt::g(n::G_GLUED_LEFT), &rt::slice(&v_token, &V::None, &v_cut, &V::None)?)? {
            continue 'l393;
        }
        v_rest = rt::slice(&v_token, &v_cut, &V::None, &V::None)?;
        if rt::contains(&rt::g(n::G_GLUED_RIGHT), &v_rest)? {
            v_pieces = V::list(vec![rt::slice(&v_token, &V::None, &v_cut, &V::None)?, v_rest.clone()]);
            return Ok(if rt::truthy(&self::_a_doubtful_split(&[v_pieces.clone(), v_after.clone()])?) { V::None } else { v_pieces.clone() });
        }
        if rt::contains(&rt::g(n::G_GLUED_COLLAPSE), &v_rest)? {
            return Ok(rt::add(&V::list(vec![rt::slice(&v_token, &V::None, &v_cut, &V::None)?]), &rt::index(&rt::g(n::G_GLUED_COLLAPSE), &v_rest)?)?);
        }
        'l395: for x394 in rt::iter(rt::k(K + 166))? {
            v_second = x394;
            if (rt::contains(&rt::g(n::G_GLUED_RIGHT), &rt::slice(&v_rest, &V::None, &v_second, &V::None)?)? && rt::contains(&rt::g(n::G_GLUED_RIGHT), &rt::slice(&v_rest, &v_second, &V::None, &V::None)?)?) {
                v_pieces = V::list(vec![rt::slice(&v_token, &V::None, &v_cut, &V::None)?, rt::slice(&v_rest, &V::None, &v_second, &V::None)?, rt::slice(&v_rest, &v_second, &V::None, &V::None)?]);
                return Ok(if rt::truthy(&self::_a_doubtful_split(&[v_pieces.clone(), v_after.clone()])?) { V::None } else { v_pieces.clone() });
            }
        }
    }
    return Ok(V::None);
}
static SIG__glued_words: rt::Sig = rt::Sig { name: "_glued_words", params: &["token", "after"], positional: 2, vararg: false, kwarg: false };

/// A wife said as "the mrs", left alone where "mrs" is a title in front of a name.
pub fn _the_mrs_is_the_wife(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_MRS_IS_THE_WIFE), "sub", &[rt::k(K + 167 /* \\1 wife */).clone(), v_text.clone()], &[])?);
}
static SIG__the_mrs_is_the_wife: rt::Sig = rt::Sig { name: "_the_mrs_is_the_wife", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A chat word spelled out in the line the readers match on.
///
/// "i dont know what i wanna do" is the same statement as "i dont know what i want to do", and
/// the readers that answer it are written on the words the person meant. The reading already
/// spells these out (`norm`), but a reader matching on `clean` - the line as it was typed -
/// never met the phrase, so the same line typed two ways got two different replies. Only the
/// words in `lexicon.PLAIN_EXPANDS` are spelled out: a word that is not a word at all, whose
/// repair is the phrase a reader is looking for. A contraction stays as it was typed ("dont" is
/// how people write "do not", and the patterns are written on it), and so does a word whose
/// spelling is somebody's name.
pub fn _chat_words_said_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_spelled = V::Undef;
    let mut v_before = V::Undef;
    if !rt::truthy(&v_clean) {
        return Ok(v_clean.clone());
    }
    v_out = V::list(vec![]);
    'l397: for x396 in rt::iter(&rt::split(&v_clean)?)? {
        v_word = x396;
        v_spelled = rt::get(&rt::g(n::G_SAID_OUT), &v_word)?;
        v_before = if rt::truthy(&v_out) { rt::split(&rt::method(&rt::g(n::G_SAID_OUT), "get", &[rt::lower(&rt::index(&v_out, &V::Int(-1))?)?, rt::lower(&rt::index(&v_out, &V::Int(-1))?)?], &[])?)? } else { V::list(vec![]) };
        if (rt::truthy(&v_spelled) && rt::truthy(&v_before) && rt::contains(&rt::g(n::G__SUBJECT_SAID), &rt::index(&v_before, &V::Int(-1))?)? && rt::truthy(&rt::method(&v_spelled, "startswith", &[rt::k(K + 168).clone()], &[])?)) {
            v_spelled = rt::index(&rt::method(&v_spelled, "split", &[rt::k(K + 4 /*   */).clone(), V::Int(1)], &[])?, &V::Int(1))?;
        }
        let _ = rt::method(&v_out, "append", &[{ let o398 = v_spelled.clone(); if rt::truthy(&o398) { o398 } else { v_word.clone() } }], &[])?;
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__chat_words_said_out: rt::Sig = rt::Sig { name: "_chat_words_said_out", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line with a hello typed as initials, or with its tail bitten off, read as a hello.
pub fn _a_hello_said_short(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_typed = V::Undef;
    let mut v_meant = V::Undef;
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    if !rt::truthy(&v_clean) {
        return Ok(v_clean.clone());
    }
    'l400: for x399 in rt::iter(&rt::g(n::G_HELLO_SAID_SHORT))? {
        let w401 = x399;
        let u401 = rt::unpack(&w401, 2)?;
        v_typed = u401[0].clone();
        v_meant = u401[1].clone();
        if rt::eq(&v_clean, &v_typed) {
            return Ok(v_meant.clone());
        }
        if !(rt::truthy(&rt::method(&v_clean, "startswith", &[rt::add(&v_typed, rt::k(K + 4 /*   */))?], &[])?) || rt::truthy(&rt::method(&v_clean, "startswith", &[rt::add(&v_typed, rt::k(K + 124 /* , */))?], &[])?) || rt::truthy(&rt::method(&v_clean, "startswith", &[rt::add(&v_typed, rt::k(K + 169 /* ! */))?], &[])?)) {
            continue 'l400;
        }
        v_words = rt::split(&rt::method(&rt::slice(&v_clean, &V::int(rt::len(&v_typed)?), &V::None, &V::None)?, "strip", &[rt::k(K + 170 /*  ,!. */).clone()], &[])?)?;
        'l402: loop {
            if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_HELLO_TAIL), &rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 171 /* ,.! */).clone()], &[])?)?) { break 'l402; }
            let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
        }
        v_rest = rt::method(&rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 170 /*  ,!. */).clone()], &[])?;
        return Ok({ let o403 = v_rest.clone(); if rt::truthy(&o403) { o403 } else { v_meant.clone() } });
    }
    return Ok(v_clean.clone());
}
static SIG__a_hello_said_short: rt::Sig = rt::Sig { name: "_a_hello_said_short", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line with every glued question opener put back into the words it stands for.
///
/// A shortened opener is spelled out on the way: "whatsthe best way" is "what is the best way",
/// not "whats the best way", because the modules read the words of the line and "whats" means
/// nothing to them, while "what is" is the same two words the spaced line carries.
pub fn _glued_said_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_spread = V::Undef;
    v_out = V::list(vec![]);
    v_words = rt::split(&v_clean)?;
    'l405: for x404 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w406 = x404;
        let u406 = rt::unpack(&w406, 2)?;
        v_index = u406[0].clone();
        v_token = u406[1].clone();
        v_pieces = self::_glued_words(&[v_token.clone(), if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { V::None }])?;
        if rt::truthy(&v_pieces) {
            v_spread = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &rt::index(&v_pieces, &V::Int(0))?)?;
            if (rt::truthy(&v_spread) && rt::contains(&v_spread, rt::k(K + 4 /*   */))?) {
                v_pieces = rt::add(&rt::split(&v_spread)?, &rt::slice(&v_pieces, &V::Int(1), &V::None, &V::None)?)?;
            }
        }
        let _ = rt::method(&v_out, "extend", &[if rt::truthy(&v_pieces) { v_pieces.clone() } else { V::list(vec![v_token.clone()]) }], &[])?;
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__glued_said_apart: rt::Sig = rt::Sig { name: "_glued_said_apart", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words a line typed without spaces is made of, or None when the token is not one.
pub fn _said_run_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_best = V::Undef;
    let mut v_start = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_end = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_here = V::Undef;
    let mut v_there = V::Undef;
    let mut v_split = V::Undef;
    if !rt::truthy(&rt::method(&v_token, "isalpha", &[], &[])?) {
        return Ok(V::None);
    }
    v_token = rt::lower(&v_token)?;
    if rt::lt(&V::int(rt::len(&v_token)?), &rt::g(n::G_RUN_ON_SHORTEST))? {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_LEXICON), &v_token)? {
        return Ok(V::None);
    }
    v_best = { let mut d407 = rt::Dict::default();
rt::dict_put(&mut d407, V::Int(0), rt::k(K + 20).clone())?;
V::dict(d407) };
    'l409: for x408 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_token)?)], &[])?)? {
        v_start = x408;
        v_pieces = rt::get(&v_best, &v_start)?;
        if rt::is_none(&v_pieces) {
            continue 'l409;
        }
        'l411: for x410 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_token)?), v_start.clone(), V::Int(-1)], &[])?)? {
            v_end = x410;
            v_piece = rt::slice(&v_token, &v_start, &v_end, &V::None)?;
            if !rt::contains(&rt::g(n::G_RUN_ON_WORDS), &v_piece)? {
                continue 'l411;
            }
            v_here = rt::add(&v_pieces, &V::tuple(vec![v_piece.clone()]))?;
            v_there = rt::get(&v_best, &v_end)?;
            if (rt::is_none(&v_there) || rt::lt(&V::int(rt::len(&v_here)?), &V::int(rt::len(&v_there)?))?) {
                let w412 = v_here.clone();
                rt::set_index(&v_best, &v_end, w412)?;
            }
        }
    }
    v_split = rt::get(&v_best, &V::int(rt::len(&v_token)?))?;
    if (!rt::truthy(&v_split) || rt::lt(&V::int(rt::len(&v_split)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_RUN_ON_LAST_PIECES), &rt::index(&v_split, &V::Int(-1))?)? {
        return Ok(V::None);
    }
    if rt::gt(&rt::b(B::sum, &[rt::generator({ let mut l413: Vec<V> = Vec::new();
    for x414 in rt::iter(&v_split)? {
    let v_piece = x414;
    if !rt::eq(&V::int(rt::len(&v_piece)?), &V::Int(1)) { continue; }
    l413.push(V::Int(1));
    }
l413 })], &[])?, &V::Int(1))? {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_RUN_ON_SELF), &rt::index(&v_split, &V::Int(0))?)? || rt::contains(&rt::g(n::G_RUN_ON_MINE), &rt::index(&v_split, &V::Int(0))?)?) {
        if (rt::lt(&V::int(rt::len(&v_token)?), &rt::g(n::G_RUN_ON_SELF_LONGEST))? || rt::lt(&V::int(rt::len(&v_split)?), &V::Int(3))?) {
            return Ok(V::None);
        }
        return Ok(rt::b(B::list, &[v_split.clone()], &[])?);
    }
    if rt::contains(&rt::g(n::G_RUN_ON_OPENERS), &rt::index(&v_split, &V::Int(0))?)? {
        if !{ let mut r415 = false;
        'g415: for x416 in rt::iter(&v_split)? {
        let v_piece = x416;
        if rt::contains(&rt::g(n::G_RUN_ON_PEOPLE), &v_piece)? { r415 = true; break 'g415; }
        }
r415 } {
            return Ok(V::None);
        }
        return Ok(rt::b(B::list, &[v_split.clone()], &[])?);
    }
    return Ok(V::None);
}
static SIG__said_run_on: rt::Sig = rt::Sig { name: "_said_run_on", params: &["token"], positional: 1, vararg: false, kwarg: false };

/// A token as (what comes before the letters, the letters, what comes after them).
///
/// The letters of a run are the letters wherever a phone put a capital or a person put a
/// question mark: "WhatShouldIDo" and "whatshouldido?" are the same five words as
/// "whatshouldido", and all three were answered with a line that says nothing.
pub fn _a_run_and_what_surrounds_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    v_start = V::Int(0);
    'l417: loop {
        if !(rt::lt(&v_start, &V::int(rt::len(&v_token)?))? && !rt::truthy(&rt::method(&rt::index(&v_token, &v_start)?, "isalpha", &[], &[])?)) { break 'l417; }
        let z418 = V::Int(1);
        rt::iadd(&mut v_start, &z418)?;
    }
    v_end = V::int(rt::len(&v_token)?);
    'l419: loop {
        if !(rt::gt(&v_end, &v_start)? && !rt::truthy(&rt::method(&rt::index(&v_token, &rt::sub(&v_end, &V::Int(1))?)?, "isalpha", &[], &[])?)) { break 'l419; }
        let z420 = V::Int(1);
        rt::isub(&mut v_end, &z420)?;
    }
    return Ok(V::tuple(vec![rt::slice(&v_token, &V::None, &v_start, &V::None)?, rt::slice(&v_token, &v_start, &v_end, &V::None)?, rt::slice(&v_token, &v_end, &V::None, &V::None)?]));
}
static SIG__a_run_and_what_surrounds_it: rt::Sig = rt::Sig { name: "_a_run_and_what_surrounds_it", params: &["token"], positional: 1, vararg: false, kwarg: false };

/// The line with any run of words typed as one long word put back into its words.
pub fn _typed_without_spaces(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_token = V::Undef;
    let mut v_before = V::Undef;
    let mut v_letters = V::Undef;
    let mut v_after = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_spread = V::Undef;
    v_out = V::list(vec![]);
    'l422: for x421 in rt::iter(&rt::split(&v_clean)?)? {
        v_token = x421;
        let w423 = self::_a_run_and_what_surrounds_it(&[v_token.clone()])?;
        let u423 = rt::unpack(&w423, 3)?;
        v_before = u423[0].clone();
        v_letters = u423[1].clone();
        v_after = u423[2].clone();
        v_pieces = self::_said_run_on(&[v_letters.clone()])?;
        if rt::truthy(&v_pieces) {
            v_spread = rt::get(&rt::g(crate::understanding::lexicon::n::G_CHAT), &rt::index(&v_pieces, &V::Int(0))?)?;
            if (rt::truthy(&v_spread) && rt::contains(&v_spread, rt::k(K + 4 /*   */))?) {
                v_pieces = rt::add(&rt::split(&v_spread)?, &rt::slice(&v_pieces, &V::Int(1), &V::None, &V::None)?)?;
            }
            let _ = rt::method(&v_out, "extend", &[v_pieces.clone()], &[])?;
            if rt::truthy(&v_after) {
                let w424 = rt::add(&rt::index(&v_out, &V::Int(-1))?, &v_after)?;
                rt::set_index(&v_out, &V::Int(-1), w424)?;
            }
            if rt::truthy(&v_before) {
                let w425 = rt::add(&v_before, &rt::index(&v_out, &V::Int(0))?)?;
                rt::set_index(&v_out, &V::Int(0), w425)?;
            }
        } else {
            let _ = rt::method(&v_out, "append", &[v_token.clone()], &[])?;
        }
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[v_out.clone()], &[])?);
}
static SIG__typed_without_spaces: rt::Sig = rt::Sig { name: "_typed_without_spaces", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// ({pieces: the word}, one pattern) for the contractions that can be typed as two words.
///
/// Every way of splitting the known contraction spellings into two or three pieces, kept only
/// where one piece is a single letter, so the pattern can never claim two ordinary words.
pub fn _the_said_apart_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_base = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_one = V::Undef;
    v_forms = V::dict(rt::Dict::default());
    'l428: for x427 in rt::iter(&rt::add(&rt::b(B::tuple, &[rt::g(crate::understanding::lexicon::n::G_EXPAND)], &[])?, &rt::b(B::tuple, &[rt::g(crate::understanding::lexicon::n::G_TYPED_CONTRACTIONS)], &[])?)?)? {
        v_joined = x427;
        if (!rt::truthy(&rt::method(&v_joined, "isalpha", &[], &[])?) || !{ let c429_0 = V::Int(2); let c429_1 = V::int(rt::len(&v_joined)?); rt::le(&c429_0, &c429_1)? && { let c429_2 = V::Int(10); rt::le(&c429_1, &c429_2)? } }) {
            continue 'l428;
        }
        'l431: for x430 in rt::iter(&self::_the_ways_a_word_is_typed_apart(&[v_joined.clone()])?)? {
            v_pieces = x430;
            let _ = rt::method(&v_forms, "setdefault", &[v_pieces.clone(), v_joined.clone()], &[])?;
        }
    }
    'l433: for x432 in rt::iter(&rt::g(n::G_APOSTROPHE_BASES))? {
        v_base = x432;
        'l435: for x434 in rt::iter(&rt::g(n::G_APOSTROPHE_TAILS))? {
            v_tail = x434;
            if rt::contains(&rt::g(n::G_APOSTROPHE_NOT), &V::tuple(vec![v_base.clone(), v_tail.clone()]))? {
                continue 'l435;
            }
            v_one = rt::add(&rt::add(&v_base, rt::k(K + 82 /* ' */))?, &v_tail)?;
            if rt::truthy(&self::_apostrophe(&[v_one.clone()])?) {
                let _ = rt::method(&v_forms, "setdefault", &[V::tuple(vec![v_base.clone(), v_tail.clone()]), v_one.clone()], &[])?;
            }
        }
    }
    return Ok(v_forms.clone());
}
static SIG__the_said_apart_forms: rt::Sig = rt::Sig { name: "_the_said_apart_forms", params: &[], positional: 0, vararg: false, kwarg: false };

/// The ways this one word arrives as two or three tokens: "dont" is "don t" or "d ont".
pub fn _the_ways_a_word_is_typed_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_joined = a[0].clone();
    let mut v_ways = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_first = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_first_cut = V::Undef;
    let mut v_second_cut = V::Undef;
    let mut v_pieces = V::Undef;
    v_ways = V::list(vec![]);
    'l437: for x436 in rt::iter(&rt::b(B::range, &[V::Int(1), V::int(rt::len(&v_joined)?)], &[])?)? {
        v_cut = x436;
        let p438_0 = rt::slice(&v_joined, &V::None, &v_cut, &V::None)?;
        let p438_1 = rt::slice(&v_joined, &v_cut, &V::None, &V::None)?;
        v_first = p438_0;
        v_rest = p438_1;
        if (rt::eq(&V::int(rt::len(&v_first)?), &V::Int(1)) || rt::eq(&V::int(rt::len(&v_rest)?), &V::Int(1))) {
            let _ = rt::method(&v_ways, "append", &[V::tuple(vec![v_first.clone(), v_rest.clone()])], &[])?;
        }
    }
    'l440: for x439 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::sub(&V::int(rt::len(&v_joined)?), &V::Int(1))?], &[])?)? {
        v_first_cut = x439;
        'l442: for x441 in rt::iter(&rt::b(B::range, &[rt::add(&v_first_cut, &V::Int(1))?, V::int(rt::len(&v_joined)?)], &[])?)? {
            v_second_cut = x441;
            v_pieces = V::tuple(vec![rt::slice(&v_joined, &V::None, &v_first_cut, &V::None)?, rt::slice(&v_joined, &v_first_cut, &v_second_cut, &V::None)?, rt::slice(&v_joined, &v_second_cut, &V::None, &V::None)?]);
            if rt::contains(&rt::generator({ let mut l443: Vec<V> = Vec::new();
            for x444 in rt::iter(&v_pieces)? {
            let v_piece = x444;
            l443.push(V::int(rt::len(&v_piece)?));
            }
l443 }), &V::Int(1))? {
                let _ = rt::method(&v_ways, "append", &[v_pieces.clone()], &[])?;
            }
        }
    }
    return Ok(v_ways.clone());
}
static SIG__the_ways_a_word_is_typed_apart: rt::Sig = rt::Sig { name: "_the_ways_a_word_is_typed_apart", params: &["joined"], positional: 1, vararg: false, kwarg: false };

/// The contractions typed with a space in place of the apostrophe, put back together.
pub fn _said_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_put_together = V::Undef;
    if rt::lt(&V::int(rt::len(&v_tokens)?), &V::Int(2))? {
        return Ok(v_tokens.clone());
    }
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[v_tokens.clone()], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_SAID_APART), "search", &[v_said.clone()], &[])?) {
        return Ok(v_tokens.clone());
    }
    v_put_together = { static SIG: rt::Sig = rt::Sig { name: "put_together", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_said = v_said.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_before = V::Undef;
    v_before = rt::split(&rt::slice(&v_said, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?;
    if (rt::truthy(&v_before) && rt::contains(&rt::g(n::G_A_LETTER_AFTER), &rt::index(&v_before, &V::Int(-1))?)?) {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    return Ok(rt::index(&rt::g(n::G_SAID_APART_FORMS), &rt::b(B::tuple, &[rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?)?);
}) };
    return Ok(rt::split(&rt::method(&rt::g(n::G_SAID_APART), "sub", &[v_put_together.clone(), v_said.clone()], &[])?)?);
}
static SIG__said_apart: rt::Sig = rt::Sig { name: "_said_apart", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// The line with a contraction typed as two words put back together: "she s" -> "she's".
///
/// A module that matches English words rather than the engine's reading calls this so that the
/// one word people typed as two arrives as one, the same shape the reading has.
pub fn said_apart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_line = rt::str(&{ let o445 = v_line.clone(); if rt::truthy(&o445) { o445 } else { rt::k(K + 0 /*  */).clone() } });
    v_words = rt::split(&v_line)?;
    if rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? {
        return Ok(v_line.clone());
    }
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[self::_said_apart(&[v_words.clone()])?], &[])?);
}
static SIG_said_apart: rt::Sig = rt::Sig { name: "said_apart", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// ["i", "will"] for an "ill" with a verb after it that needs a subject, or None.
pub fn _ill_is_i_will_going(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    if (!rt::eq_str(&v_token, "ill") || !rt::contains(&rt::g(n::G_ILL_GOES_ON), &v_after)?) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_before) && !rt::eq_str(&v_before, "|") && !rt::contains(&rt::g(n::G_LEADERS), &v_before)?) {
        return Ok(V::None);
    }
    return Ok(V::list(vec![rt::k(K + 116 /* i */).clone(), rt::k(K + 87 /* will */).clone()]));
}
static SIG__ill_is_i_will_going: rt::Sig = rt::Sig { name: "_ill_is_i_will_going", params: &["token", "before", "after"], positional: 3, vararg: false, kwarg: false };

/// `clean` with an "ill" that can only be "i will" set down as the two words.
///
/// The readers that answer match on `clean` and `words`, so the contraction has to be put right
/// where the line is written or the knowledge base still sees somebody who is ill. The same test
/// as `_ill_is_i_will_going`: the verb after it needs a subject, and nothing in front of the "ill"
/// is one.
pub fn _an_ill_that_is_i_will(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    v_words = rt::split(&v_clean)?;
    v_changed = V::Bool(false);
    'l447: for x446 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w448 = x446;
        let u448 = rt::unpack(&w448, 2)?;
        v_index = u448[0].clone();
        v_word = u448[1].clone();
        if (!rt::eq_str(&v_word, "ill") || rt::ge(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))?) {
            continue 'l447;
        }
        if !rt::contains(&rt::g(n::G_ILL_GOES_ON), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)? {
            continue 'l447;
        }
        v_before = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { V::None };
        if (!rt::is_none(&v_before) && !rt::eq_str(&v_before, "|") && !rt::contains(&rt::g(n::G_LEADERS), &v_before)?) {
            continue 'l447;
        }
        let w449 = rt::k(K + 173 /* i will */).clone();
        rt::set_index(&v_words, &v_index, w449)?;
        v_changed = V::Bool(true);
    }
    return Ok(if rt::truthy(&v_changed) { rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])? } else { v_clean.clone() });
}
static SIG__an_ill_that_is_i_will: rt::Sig = rt::Sig { name: "_an_ill_that_is_i_will", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The two words a contraction written without its apostrophe stands for, or None.
///
/// The next word has to be one only the contraction can be followed by, and the word in
/// front must leave the plain reading out: "were going to spain" reads as the contraction,
/// while "we were late", "how were things" and "were you there" keep their words.
pub fn _left_off_contraction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_before_before = a[3].clone();
    let mut v_words = V::Undef;
    let mut v_leaders_only = V::Undef;
    v_words = rt::get(&rt::g(n::G_LEFT_OFF_CONTRACTION), &v_token)?;
    if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G_CONTRACTION_NEXT), &v_after)?) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_before) && !rt::eq_str(&v_before, "|")) {
        v_leaders_only = { let o450 = V::Bool(rt::contains(&rt::g(n::G_LEADERS), &v_before)?); if !rt::truthy(&o450) { o450 } else { V::Bool((rt::contains(rt::k(K + 64), &v_before_before)? || rt::contains(&rt::g(n::G_LEADERS), &v_before_before)?)) } };
        if !rt::truthy(&v_leaders_only) {
            return Ok(V::None);
        }
    }
    return Ok(rt::b(B::list, &[v_words.clone()], &[])?);
}
static SIG__left_off_contraction: rt::Sig = rt::Sig { name: "_left_off_contraction", params: &["token", "before", "after", "before_before"], positional: 4, vararg: false, kwarg: false };

/// The part a typed s on one of a kind stands for: "my backs" -> "my back", or None.
///
/// Only after a possessive, and only when the word behind it says what the one part is doing,
/// so a real plural keeps its s: "my knees have been playing up" and "our backs are aching" are
/// untouched, and "my backs playing up" is read as the back it is.
pub fn _one_of_the_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    if (!rt::truthy(&rt::method(&v_token, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) || rt::lt(&V::int(rt::len(&v_token)?), &V::Int(4))? || !rt::contains(&rt::g(n::G_ONE_OF_A_KIND), &rt::slice(&v_token, &V::None, &V::Int(-1), &V::None)?)?) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_is_possessive(&[v_before.clone()])?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_ONE_PART_AFTER), &v_after)? || rt::truthy(&rt::method(&{ let o451 = v_after.clone(); if rt::truthy(&o451) { o451 } else { rt::k(K + 0 /*  */).clone() } }, "endswith", &[rt::k(K + 174).clone()], &[])?)) {
        return Ok(rt::slice(&v_token, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(V::None);
}
static SIG__one_of_the_parts: rt::Sig = rt::Sig { name: "_one_of_the_parts", params: &["token", "before", "after"], positional: 3, vararg: false, kwarg: false };

/// The two words a typed "wers" stands for, from the word in front of it.
///
/// "wers" is the e and the apostrophe gone from "where's" and the a gone from "wears", and no
/// word list can say which: "wers my keys" is the lost keys, "she wers a red coat" is what she
/// wears. The word in front decides, because the verb has to have a person doing the wearing
/// in front of it and the question has to be at the front of its clause: after a person it is
/// "wears", at the front of a line or a clause or after a lead-in word ("so wers my keys") it
/// is "where is".
pub fn _wers_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    if (rt::contains(rt::k(K + 64), &v_before)? || rt::contains(&rt::g(n::G_LEADERS), &v_before)?) {
        return Ok(V::list(vec![rt::k(K + 162 /* where */).clone(), rt::k(K + 62 /* is */).clone()]));
    }
    if (rt::contains(&rt::g(n::G_WEARS_AFTER), &self::_plain_chat(&[v_before.clone()])?)? || rt::truthy(&self::_is_person(&[v_before.clone()])?)) {
        return Ok(V::list(vec![rt::k(K + 175 /* wears */).clone()]));
    }
    return Ok(V::list(vec![rt::k(K + 162 /* where */).clone(), rt::k(K + 62 /* is */).clone()]));
}
static SIG__wers_word: rt::Sig = rt::Sig { name: "_wers_word", params: &["before"], positional: 1, vararg: false, kwarg: false };

/// The word a typed "sum" stands for, from the words around it.
///
/// "sum" is "some" with the o left out, and it is also the arithmetic noun and the verb of
/// adding up, and the maths reading was winning everywhere: "i gotta loose sum weight b4 the
/// weddin" was read as a line about numbers, so the topic was maths-and-numbers and the "loose"
/// in front of it was not repaired to "lose". A determiner or the name of a lump of money in
/// front is the noun; "up", "it", "things" or a demonstrative behind is the verb ("to sum up",
/// "let me sum it up", "sum up what happened"); anything else is "some" ("i need sum help with
/// my cv", "can i get sum milk", "sum of us are going").
pub fn _sum_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_before = a[0].clone();
    let mut v_after = a[1].clone();
    let mut v_spelled = V::Undef;
    let mut v_behind = V::Undef;
    v_spelled = if !rt::contains(rt::k(K + 64), &v_before)? { self::_plain_chat(&[v_before.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::contains(&rt::g(n::G_SUM_THE_NOUN), &v_spelled)? {
        return Ok(V::list(vec![rt::k(K + 176 /* sum */).clone()]));
    }
    v_behind = if !rt::contains(rt::k(K + 64), &v_after)? { self::_plain_chat(&[v_after.clone()])? } else { rt::k(K + 0 /*  */).clone() };
    if rt::contains(&rt::g(n::G_SUM_STAYS_AFTER), &v_behind)? {
        return Ok(V::list(vec![rt::k(K + 176 /* sum */).clone()]));
    }
    if (rt::contains(rt::k(K + 177), &v_spelled)? && !rt::contains(&rt::g(n::G_SUM_STAYS_AFTER), &v_behind)?) {
        return Ok(V::list(vec![rt::k(K + 176 /* sum */).clone()]));
    }
    return Ok(V::list(vec![rt::k(K + 178 /* some */).clone()]));
}
static SIG__sum_word: rt::Sig = rt::Sig { name: "_sum_word", params: &["before", "after"], positional: 2, vararg: false, kwarg: false };

/// The word a quickly typed token stands for, from where it sits, or the token itself.
///
/// "w" on its own is not a word and is "with"; "2" and "4" are "to" and "for" in front of a
/// phrase opener, and in front of a demonstrative unless a period follows it; "no" is "know"
/// between a subject and what a verb takes; "were" at the front of a line is "where" in front
/// of a verb and "we are" in front of anything else.
pub fn _positional_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_after_after = a[3].clone();
    let mut v_before_before = a[4].clone();
    let mut v_before_words = a[5].clone();
    let mut v_spelled = V::Undef;
    let mut v_one = V::Undef;
    let mut v_many = V::Undef;
    let mut v_contraction = V::Undef;
    let mut v_going = V::Undef;
    let mut v_feeling = V::Undef;
    let mut v_read = V::Undef;
    let mut v_one_part = V::Undef;
    let mut v_after_read = V::Undef;
    let mut v_before_read = V::Undef;
    let mut v_state = V::Undef;
    let mut v_kin = V::Undef;
    let mut v_family = V::Undef;
    if (rt::contains(&rt::g(n::G_UP_TO_SPELLINGS), &v_token)? && (rt::is_none(&v_before) || rt::eq_str(&v_before, "|") || rt::contains(&rt::g(n::G_UP_TO_LEADS), &v_before)?) && (rt::is_none(&v_after) || rt::eq_str(&v_after, "|") || rt::contains(&rt::g(n::G_UP_TO_TAGS), &v_after)?) && (rt::is_none(&v_after_after) || rt::eq_str(&v_after_after, "|"))) {
        return Ok(V::list(vec![rt::k(K + 179 /* what */).clone(), rt::k(K + 180 /* you */).clone(), rt::k(K + 181 /* up */).clone(), rt::k(K + 105 /* to */).clone()]));
    }
    if (rt::contains(&rt::g(n::G_WHAT_ARE_YOU_SPELLINGS), &v_token)? && rt::contains(&rt::g(n::G_WHAT_ARE_YOU_AFTER), &v_after)?) {
        return Ok(V::list(vec![rt::k(K + 179 /* what */).clone(), rt::k(K + 180 /* you */).clone()]));
    }
    if rt::eq_str(&v_token, "w") {
        return Ok(V::list(vec![rt::k(K + 182 /* with */).clone()]));
    }
    if (rt::eq_str(&v_token, "c") && rt::contains(&rt::g(n::G_LETTER_C_IS_SEE), &v_after)?) {
        return Ok(V::list(vec![rt::k(K + 184 /* see */).clone()]));
    }
    if rt::eq_str(&v_token, "wers") {
        return Ok(self::_wers_word(&[v_before.clone()])?);
    }
    if rt::eq_str(&v_token, "sum") {
        return Ok(self::_sum_word(&[v_before.clone(), v_after.clone()])?);
    }
    if rt::eq_str(&v_token, "were") {
        v_spelled = self::_were_for_another_word(&[v_before.clone(), v_after.clone(), v_after_after.clone()])?;
        if rt::truthy(&v_spelled) {
            return Ok(v_spelled.clone());
        }
    }
    if (rt::contains(&rt::g(n::G_CLIPPED_THINGS), &v_token)? && rt::truthy(&self::_is_a_thing_here(&[v_before.clone(), v_after.clone(), v_after_after.clone()])?)) {
        return Ok(V::list(vec![self::_clipped_thing(&[v_token.clone()])?]));
    }
    if (rt::contains(&rt::g(n::G_CLIPPED_UNITS), &v_token)? && (rt::truthy(&self::_is_a_count(&[v_before.clone()])?) || rt::truthy(&self::_says_one(&[v_before.clone()])?))) {
        let w452 = rt::index(&rt::g(n::G_CLIPPED_UNITS), &v_token)?;
        let u452 = rt::unpack(&w452, 2)?;
        v_one = u452[0].clone();
        v_many = u452[1].clone();
        if (rt::eq_str(&v_token, "hr") && rt::truthy(&self::_hr_is_the_department(&[v_after.clone()])?)) {
            return Ok(V::list(vec![v_token.clone()]));
        }
        if (rt::truthy(&self::_says_one(&[v_before.clone()])?) || rt::truthy(&self::_is_before_a_noun(&[v_token.clone(), v_after.clone()])?)) {
            return Ok(V::list(vec![v_one.clone()]));
        }
        return Ok(V::list(vec![v_many.clone()]));
    }
    v_contraction = self::_left_off_contraction(&[v_token.clone(), v_before.clone(), v_after.clone(), v_before_before.clone()])?;
    if rt::truthy(&v_contraction) {
        return Ok(v_contraction.clone());
    }
    v_going = self::_ill_is_i_will_going(&[v_token.clone(), v_before.clone(), v_after.clone()])?;
    if rt::truthy(&v_going) {
        return Ok(v_going.clone());
    }
    v_feeling = self::_sounds_like_a_feeling(&[v_token.clone(), v_before.clone(), v_after.clone(), v_before_before.clone()])?;
    if rt::truthy(&v_feeling) {
        return Ok(V::list(vec![v_feeling.clone()]));
    }
    v_read = self::_digit_word(&[v_token.clone(), v_before.clone(), v_after.clone(), v_after_after.clone()])?;
    if rt::truthy(&v_read) {
        return Ok(V::list(vec![v_read.clone()]));
    }
    if (rt::eq_str(&v_token, "wdyt") && rt::truthy(&v_after) && !rt::eq_str(&v_after, "|")) {
        return Ok(V::list(vec![rt::k(K + 179 /* what */).clone(), rt::k(K + 188 /* do */).clone(), rt::k(K + 180 /* you */).clone(), rt::k(K + 189 /* think */).clone()]));
    }
    v_one_part = self::_one_of_the_parts(&[v_token.clone(), v_before.clone(), v_after.clone()])?;
    if rt::truthy(&v_one_part) {
        return Ok(V::list(vec![v_one_part.clone()]));
    }
    if (rt::eq_str(&v_token, "ow") && rt::contains(&rt::g(n::G_HOW_FOLLOWS), &v_after)?) {
        return Ok(V::list(vec![rt::k(K + 191 /* how */).clone()]));
    }
    if (rt::eq_str(&v_token, "bout") && !rt::contains(&rt::g(n::G_DETERMINERS), &v_before)?) {
        return Ok(V::list(vec![rt::k(K + 56 /* about */).clone()]));
    }
    if (rt::eq_str(&v_token, "no") && (rt::contains(&rt::g(n::G_KNOW_SUBJECT), &v_before)? || rt::contains(&rt::g(n::G_NOT_BEFORE_KNOW), &v_before)?)) {
        v_after_read = if (rt::truthy(&v_after) && !rt::eq_str(&v_after, "|")) { self::_plain_chat(&[v_after.clone()])? } else { v_after.clone() };
        if (rt::is_none(&v_after) || rt::eq_str(&v_after, "|") || rt::contains(&rt::g(n::G_A_VERB_CAN_FOLLOW), &v_after)? || rt::contains(&rt::g(n::G_A_VERB_CAN_FOLLOW), &v_after_read)?) {
            return Ok(V::list(vec![rt::k(K + 194 /* know */).clone()]));
        }
    }
    if rt::eq_str(&v_token, "hv") {
        v_before_read = if rt::truthy(&v_before) { self::_plain_chat(&[v_before.clone()])? } else { rt::k(K + 0 /*  */).clone() };
        v_after_read = if rt::truthy(&v_after) { self::_plain_chat(&[v_after.clone()])? } else { rt::k(K + 0 /*  */).clone() };
        if rt::contains(&rt::g(n::G_DETERMINERS), &v_before_read)? {
            return Ok(V::list(vec![v_token.clone()]));
        }
        if (rt::contains(&rt::g(n::G_HV_SUBJECTS), &v_before_read)? || rt::contains(&rt::g(n::G_HV_HELPERS), &v_before_read)? || rt::eq_str(&v_after_read, "to")) {
            return Ok(V::list(vec![rt::k(K + 96 /* have */).clone()]));
        }
        if rt::contains(&rt::g(n::G_HV_SUBJECTS), &v_after_read)? {
            return Ok(V::list(vec![rt::k(K + 96 /* have */).clone()]));
        }
    }
    if rt::eq_str(&v_token, "bin") {
        if (rt::contains(&rt::g(n::G_HAVE_FORMS), &v_before)? || rt::truthy(&rt::method(&{ let o453 = v_before.clone(); if rt::truthy(&o453) { o453 } else { rt::k(K + 0 /*  */).clone() } }, "endswith", &[rt::k(K + 95 /* ve */).clone()], &[])?)) {
            return Ok(V::list(vec![rt::k(K + 197 /* been */).clone()]));
        }
        if (rt::truthy(&self::_is_person(&[v_before.clone()])?) && (rt::contains(&rt::g(n::G_PERSON_PREPS), &v_after)? || rt::truthy(&self::_is_participle(&[v_after.clone()])?) || rt::truthy(&self::_is_said_of_a_person(&[v_after.clone()])?))) {
            return Ok(V::list(vec![rt::k(K + 197 /* been */).clone()]));
        }
        if (rt::contains(&rt::g(n::G_THING_POSSESSIVES), &v_before_before)? && !rt::contains(&rt::g(n::G_BIN_CONTAINERS), &if rt::truthy(&v_before) { self::_plain_chat(&[v_before.clone()])? } else { rt::k(K + 0 /*  */).clone() })? && rt::truthy(&self::_the_thing_has_been(&[v_after.clone()])?)) {
            return Ok(V::list(vec![rt::k(K + 197 /* been */).clone()]));
        }
        if ((rt::contains(&rt::g(n::G_BEEN_SUBJECT), &v_before)? || rt::contains(&rt::g(n::G_BE_FORMS), &v_before)? || rt::contains(rt::k(K + 64), &v_before)?) && (rt::truthy(&self::_is_said_of_a_person(&[v_after.clone()])?) || rt::truthy(&rt::method(&{ let o454 = v_after.clone(); if rt::truthy(&o454) { o454 } else { rt::k(K + 0 /*  */).clone() } }, "isdigit", &[], &[])?) || rt::truthy(&self::_counts_a_period(&[v_after.clone()])?) || rt::truthy(&self::_counts_a_period(&[v_after_after.clone()])?) || (rt::contains(&rt::g(n::G_BEEN_SUBJECT), &v_before)? && rt::contains(rt::k(K + 198), &v_after)?))) {
            return Ok(V::list(vec![rt::k(K + 197 /* been */).clone()]));
        }
    }
    if (rt::eq_str(&v_token, "of") && rt::contains(&rt::g(n::G_MODAL_FORMS), &self::_plain_chat(&[v_before.clone()])?)? && rt::truthy(&self::_is_participle(&[v_after.clone()])?) && !rt::contains(&rt::g(n::G_DETERMINERS), &v_before_before)?) {
        return Ok(V::list(vec![rt::k(K + 96 /* have */).clone()]));
    }
    if rt::contains(&rt::g(n::G_AINT_FORMS), &v_token)? {
        if (rt::truthy(&self::_is_participle(&[v_after.clone()])?) || rt::contains(&rt::g(n::G_PAST_AS_PARTICIPLE), &v_after)?) {
            return Ok(if rt::contains(&rt::g(n::G_HAS_SUBJECT), &v_before)? { V::list(vec![rt::k(K + 160 /* has */).clone(), rt::k(K + 32 /* not */).clone()]) } else { V::list(vec![rt::k(K + 96 /* have */).clone(), rt::k(K + 32 /* not */).clone()]) });
        }
        if rt::eq_str(&self::_plain_chat(&[v_before.clone()])?, "i") {
            return Ok(V::list(vec![rt::k(K + 92 /* am */).clone(), rt::k(K + 32 /* not */).clone()]));
        }
        if rt::contains(&rt::g(n::G_AINT_PLURAL), &self::_plain_chat(&[v_before.clone()])?)? {
            return Ok(V::list(vec![rt::k(K + 94 /* are */).clone(), rt::k(K + 32 /* not */).clone()]));
        }
        return Ok(V::list(vec![rt::k(K + 62 /* is */).clone(), rt::k(K + 32 /* not */).clone()]));
    }
    if (rt::eq_str(&v_token, "of") && rt::eq_str(&v_after, "to") && rt::truthy(&self::_is_be(&[v_before.clone()])?)) {
        return Ok(V::list(vec![rt::k(K + 200 /* off */).clone()]));
    }
    if (rt::eq_str(&v_token, "b") && rt::truthy(&self::_spells_a_helper(&[v_before.clone()])?)) {
        return Ok(V::list(vec![rt::k(K + 202 /* be */).clone()]));
    }
    if ((rt::is_none(&v_after) || rt::eq_str(&v_after, "|")) && rt::truthy(&self::_where_a_state_stands(&[v_before.clone(), v_before_before.clone(), v_after.clone(), v_before_words.clone()])?)) {
        v_state = self::_a_letter_wrong_in_a_state(&[v_token.clone()])?;
        if rt::truthy(&v_state) {
            return Ok(V::list(vec![v_state.clone()]));
        }
    }
    if (rt::contains(&rt::g(n::G_FIRST_PERSON_BE), &v_before)? || (rt::contains(&rt::g(n::G_FIRST_PERSON_BE), &v_before_before)? && rt::contains(&rt::g(n::G_AMOUNT_BEFORE_A_STATE), &v_before)?)) {
        v_feeling = self::_feeling_without_its_ending(&[v_token.clone()])?;
        if rt::truthy(&v_feeling) {
            return Ok(V::list(vec![v_feeling.clone()]));
        }
    }
    v_kin = self::_kin_needs_a_helper(&[v_token.clone(), v_before.clone(), v_after.clone(), V::Bool((rt::is_none(&v_before_before) || rt::eq_str(&v_before_before, "|") || rt::contains(&rt::g(n::G_LEADERS), &v_before_before)?)), v_after_after.clone()])?;
    if rt::truthy(&v_kin) {
        return Ok(v_kin.clone());
    }
    if (rt::contains(rt::k(K + 101), &v_token)? && rt::truthy(&rt::method(&{ let o455 = v_before.clone(); if rt::truthy(&o455) { o455 } else { rt::k(K + 0 /*  */).clone() } }, "isdigit", &[], &[])?)) {
        return Ok(V::list(vec![if (rt::truthy(&rt::method(&v_token, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) || rt::eq_str(&v_after, "old")) { rt::k(K + 204 /* years */).clone() } else { rt::k(K + 205 /* year */).clone() }]));
    }
    v_family = self::_family_short(&[v_token.clone(), v_before.clone(), v_after.clone(), v_after_after.clone()])?;
    if rt::truthy(&v_family) {
        return Ok(v_family.clone());
    }
    if (rt::eq_str(&v_token, "veggies") && rt::contains(&rt::g(n::G_VEGGIES_AFTER), &v_before)?) {
        return Ok(V::list(vec![rt::k(K + 207 /* vegetables */).clone()]));
    }
    if (rt::contains(rt::k(K + 208), &v_token)? && rt::truthy(&v_after) && rt::contains(&rt::g(n::G_YOU_ARE_AFTER), &v_after)?) {
        return Ok(V::list(vec![rt::k(K + 209 /* you're */).clone()]));
    }
    if (rt::eq_str(&v_token, "mi") && rt::contains(&rt::g(n::G_MI_IS_ME_AFTER), &v_after)?) {
        return Ok(V::list(vec![rt::k(K + 129 /* me */).clone()]));
    }
    if (rt::eq_str(&v_token, "mi") && rt::contains(&rt::g(n::G_MI_IS_A_NAME_AFTER), &v_before)?) {
        return Ok(V::list(vec![v_token.clone()]));
    }
    if (rt::eq_str(&v_token, "mi") && rt::contains(&rt::g(n::G_MI_IS_ME_BEFORE), &v_after)?) {
        return Ok(V::list(vec![rt::k(K + 129 /* me */).clone()]));
    }
    if (rt::eq_str(&v_token, "mi") && rt::eq_str(&v_after, "back") && rt::contains(&rt::g(n::G_MI_BACK_VERBS), &v_before)?) {
        return Ok(V::list(vec![rt::k(K + 129 /* me */).clone()]));
    }
    if (rt::eq_str(&v_token, "mi") && (rt::is_none(&v_after) || rt::eq_str(&v_after, "|"))) {
        return Ok(V::list(vec![rt::k(K + 129 /* me */).clone()]));
    }
    if (rt::eq_str(&v_token, "mi") && !(rt::contains(&rt::g(n::G_SOLFEGE), &v_before)? && (rt::is_none(&v_after) || rt::eq_str(&v_after, "|") || rt::contains(&rt::g(n::G_SOLFEGE), &v_after)?))) {
        if (!rt::is_none(&v_before) && !rt::eq_str(&v_before, "|") && !rt::contains(&rt::g(n::G_LEXICON), &v_before)?) {
            return Ok(V::list(vec![v_token.clone()]));
        }
        return Ok(V::list(vec![rt::k(K + 57 /* my */).clone()]));
    }
    return Ok(V::list(vec![v_token.clone()]));
}
static SIG__positional_word: rt::Sig = rt::Sig { name: "_positional_word", params: &["token", "before", "after", "after_after", "before_before", "before_words"], positional: 6, vararg: false, kwarg: false };

/// A chat word typed in pieces stays one word: "any1", "l8r", "2nite", and "i d k".
///
/// The tokeniser keeps a measure together ("5kg", "1.5kg") but splits a letter run from a
/// digit run, so the digit spelling of a chat word arrives in two or three pieces ("l" + "8r",
/// "2" + "nite") and never reaches the chat table. Pieces are joined only into a word the
/// lexicon knows, so an ordinary digit pair ("i have 4 cats", "a table for 2") is left alone,
/// and a measure ("1.5kg", "20mg") is one token already and never a candidate.
///
/// Somebody typing with one hand writes the same chat word with a space between every letter:
/// "i d k", "o m g", "n e 1". Nothing read those runs, so `i d k` came out as "i'd k" and the
/// line reached no card at all. Three or four one-character pieces that spell a chat word are
/// joined the same way, and a run that spells nothing the lexicon knows ("c a t", "i have 4
/// cats") is left exactly as typed.
pub fn _join_chat_digits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_joined = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_following = V::Undef;
    let mut v_spelt = V::Undef;
    v_joined = V::list(vec![]);
    v_index = V::Int(0);
    'l456: loop {
        if !rt::lt(&v_index, &V::int(rt::len(&v_tokens)?))? { break 'l456; }
        v_token = rt::index(&v_tokens, &v_index)?;
        v_following = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_tokens)?))? { rt::index(&v_tokens, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
        if (!rt::is_none(&v_following) && (rt::truthy(&rt::method(&rt::slice(&v_following, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?) || rt::truthy(&rt::method(&v_token, "isdigit", &[], &[])?)) && (rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &rt::add(&v_token, &v_following)?)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &rt::add(&v_token, &v_following)?)?)) {
            let _ = rt::method(&v_joined, "append", &[rt::add(&v_token, &v_following)?], &[])?;
            let z457 = V::Int(2);
            rt::iadd(&mut v_index, &z457)?;
            continue 'l456;
        }
        v_spelt = self::_said_apart_as_one(&[v_tokens.clone(), v_index.clone()])?;
        if !rt::is_none(&v_spelt) {
            let _ = rt::method(&v_joined, "append", &[rt::index(&v_spelt, &V::Int(0))?], &[])?;
            v_index = rt::index(&v_spelt, &V::Int(1))?;
            continue 'l456;
        }
        let _ = rt::method(&v_joined, "append", &[v_token.clone()], &[])?;
        let z458 = V::Int(1);
        rt::iadd(&mut v_index, &z458)?;
    }
    return Ok(v_joined.clone());
}
static SIG__join_chat_digits: rt::Sig = rt::Sig { name: "_join_chat_digits", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// Join "i d k" into "idk", and only when the run spells a word the lexicon knows.
///
/// Longest first, so "n e 1" is read as "ne1" and not as a shorter piece of it. Two pieces are
/// deliberately left alone: "i m", "didn t" and "c section" are read by the tables that expect
/// them, and joining them here would take those lines away from those readers.
pub fn _said_apart_as_one_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_join = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__SPACED_RUN), "search", &[v_clean.clone()], &[])?) {
        return Ok(v_clean.clone());
    }
    v_join = { static SIG: rt::Sig = rt::Sig { name: "join", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_pieces = V::Undef;
    let mut v_length = V::Undef;
    let mut v_word = V::Undef;
    v_pieces = rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?;
    'l460: for x459 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_pieces)?), V::Int(2), V::Int(-1)], &[])?)? {
        v_length = x459;
        v_word = rt::lower(&rt::method(rt::k(K + 0 /*  */), "join", &[rt::slice(&v_pieces, &V::None, &v_length, &V::None)?], &[])?)?;
        if (rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_word)?) {
            return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&V::list(vec![v_word.clone()]), &rt::slice(&v_pieces, &v_length, &V::None, &V::None)?)?], &[])?);
        }
    }
    return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
}) };
    return Ok(rt::method(&rt::g(n::G__SPACED_RUN), "sub", &[v_join.clone(), v_clean.clone()], &[])?);
}
static SIG__said_apart_as_one_word: rt::Sig = rt::Sig { name: "_said_apart_as_one_word", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The chat word at this position and the index after it, or None.
///
/// Longest first, so "n e 1" is "ne1" and never a shorter piece of it, and never more than four
/// pieces, because five one-character words in a row is a spelling and not a chat word.
pub fn _said_apart_as_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_length = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G__SPACED_PIECE), "match", &[rt::index(&v_tokens, &v_start)?], &[])?) {
        return Ok(V::None);
    }
    'l462: for x461 in rt::iter(rt::k(K + 212))? {
        v_length = x461;
        v_pieces = rt::slice(&v_tokens, &v_start, &rt::add(&v_start, &v_length)?, &V::None)?;
        if (rt::lt(&V::int(rt::len(&v_pieces)?), &v_length)? || !{ let mut r463 = true;
        'g463: for x464 in rt::iter(&v_pieces)? {
        let v_piece = x464;
        if !rt::truthy(&rt::method(&rt::g(n::G__SPACED_PIECE), "match", &[v_piece.clone()], &[])?) { r463 = false; break 'g463; }
        }
r463 }) {
            continue 'l462;
        }
        v_word = rt::method(rt::k(K + 0 /*  */), "join", &[v_pieces.clone()], &[])?;
        if (rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_word)?) {
            return Ok(V::tuple(vec![v_word.clone(), rt::add(&v_start, &v_length)?]));
        }
    }
    return Ok(V::None);
}
static SIG__said_apart_as_one: rt::Sig = rt::Sig { name: "_said_apart_as_one", params: &["tokens", "start"], positional: 2, vararg: false, kwarg: false };

/// Whether the line is about the docs on a screen rather than a visit to the surgery.
pub fn _docs_on_a_screen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if { let mut r465 = false;
    'g465: for x466 in rt::iter(&v_words)? {
    let v_word = x466;
    if rt::contains(&rt::g(n::G_DOCS_SCREEN), &v_word)? { r465 = true; break 'g465; }
    }
r465 } {
        return Ok(V::Bool(true));
    }
    'l468: for x467 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w469 = x467;
        let u469 = rt::unpack(&w469, 2)?;
        v_index = u469[0].clone();
        v_word = u469[1].clone();
        if rt::contains(rt::k(K + 213), &v_word)? {
            if { let mut r470 = false;
            'g470: for x471 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(2))?], &[])?, &v_index, &V::None)?)? {
            let v_back = x471;
            if rt::contains(&rt::g(n::G_DOCS_ON), &v_back)? { r470 = true; break 'g470; }
            }
r470 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__docs_on_a_screen: rt::Sig = rt::Sig { name: "_docs_on_a_screen", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The meal a misspelt word names, or None.
///
/// Only in the slot a meal goes in (behind "for", "after", "before", ...), and only one letter
/// out from one of the meals: "tae", "taa", "tay", "dinnar", "sunner". A word the lexicon knows
/// is left alone, so "for two", "at tea", "for the launch" and a golf tee are untouched.
///
/// The position is what keeps a real sentence out: the misspelt meal has to end the line or sit
/// in front of a time word, because that is where a meal stands ("whats for tae", "whats for
/// brea tomorrow"). Behind "for" alone it is far too easy - "ask for branch details", "for
/// upper floor", "for inner peace", "for bunch of flowers" are all one letter from a meal and
/// all words of their own, most of them outside the lexicon.
pub fn _near_a_meal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    let mut v_meal = V::Undef;
    let mut v_found = V::Undef;
    if (!rt::truthy(&v_word) || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G_LEXICON), &v_word)?) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G_FOOD_SLOT_LEAD), &self::_plain_chat(&[v_before.clone()])?)? {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_after) && !rt::contains(&rt::g(n::G_TIME_AFTER_MEAL), &self::_plain_chat(&[v_after.clone()])?)?) {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_NOT_A_MEAL_TYPO), &v_word)? {
        return Ok(V::None);
    }
    'l473: for x472 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_MEAL_WORDS)], &[])?)? {
        v_meal = x472;
        if (rt::ge(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_meal, "startswith", &[v_word.clone()], &[])?)) {
            return Ok(v_meal.clone());
        }
    }
    v_found = rt::b(B::sorted, &[rt::generator({ let mut l474: Vec<V> = Vec::new();
    for x475 in rt::iter(&rt::g(n::G_MEAL_WORDS))? {
    let v_meal = x475;
    if !rt::truthy(&self::_one_letter_apart(&[v_word.clone(), v_meal.clone()])?) { continue; }
    l474.push(v_meal.clone());
    }
l474 })], &[])?;
    return Ok(if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) { rt::index(&v_found, &V::Int(0))? } else { V::None });
}
static SIG__near_a_meal: rt::Sig = rt::Sig { name: "_near_a_meal", params: &["word", "before", "after"], positional: 3, vararg: false, kwarg: false };

/// Put a meal word typed at speed back in the line, in `clean` as well as the reading.
///
/// It is repaired in `clean` for the reason the "docs" repair is: the kitchen's rows are keyed
/// on the meal, so a reading fixed on its own would leave the reply where it was. The slot is
/// what makes it safe - the word in front has to be the preposition a meal goes behind, and
/// what follows has to be the end of the line or the time it is for - and that is what keeps a
/// name out of it ("tae is coming over", "me and tae went out"). A name can sit behind "for"
/// ("im waiting for tae" reads as the meal), so it is the position, not the name, that decides.
pub fn _a_meal_word_misspelt(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_places = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_meal = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_last = V::Undef;
    let mut v_match = V::Undef;
    v_places = V::dict(rt::Dict::default());
    'l478: for x477 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w479 = x477;
        let u479 = rt::unpack(&w479, 2)?;
        v_index = u479[0].clone();
        v_word = u479[1].clone();
        if !rt::truthy(&v_index) {
            continue 'l478;
        }
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
        v_meal = self::_near_a_meal(&[v_word.clone(), rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?, v_after.clone()])?;
        if rt::truthy(&v_meal) {
            let w480 = v_meal.clone();
            rt::set_index(&v_places, &v_index, w480)?;
        }
    }
    if !rt::truthy(&v_places) {
        return Ok(V::tuple(vec![v_clean.clone(), v_words.clone()]));
    }
    let p481_0 = V::list(vec![]);
    let p481_1 = V::Int(0);
    v_pieces = p481_0;
    v_last = p481_1;
    'l483: for x482 in rt::iter(&rt::b(B::enumerate, &[rt::method(&rt::g(n::G_RAW_WORD), "finditer", &[v_clean.clone()], &[])?], &[])?)? {
        let w484 = x482;
        let u484 = rt::unpack(&w484, 2)?;
        v_index = u484[0].clone();
        v_match = u484[1].clone();
        let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_clean, &v_last, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?;
        let _ = rt::method(&v_pieces, "append", &[rt::method(&v_places, "get", &[v_index.clone(), rt::method(&v_match, "group", &[V::Int(0)], &[])?], &[])?], &[])?;
        v_last = rt::method(&v_match, "end", &[], &[])?;
    }
    let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_clean, &v_last, &V::None, &V::None)?], &[])?;
    'l486: for x485 in rt::iter(&rt::method(&v_places, "items", &[], &[])?)? {
        let w487 = x485;
        let u487 = rt::unpack(&w487, 2)?;
        v_index = u487[0].clone();
        v_meal = u487[1].clone();
        let w488 = v_meal.clone();
        rt::set_index(&v_words, &v_index, w488)?;
    }
    return Ok(V::tuple(vec![rt::method(rt::k(K + 0 /*  */), "join", &[v_pieces.clone()], &[])?, v_words.clone()]));
}
static SIG__a_meal_word_misspelt: rt::Sig = rt::Sig { name: "_a_meal_word_misspelt", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// "Docs" is read as the doctor where the line is about the surgery, and left as it is.
///
/// Only the two spellings people type for it, `doc` and `docs`, and only when a verb of going
/// or ringing is within a few words on either side and the line names no paperwork at all. A
/// line naming neither stays as typed: guessing one way would be worse than not guessing.
///
/// It is the one repair made in `clean` rather than only in `plain`, because no table anywhere
/// is keyed on "docs": the health answers hold "doctor" and the paperwork ones hold "pdf",
/// "folder", "invoice". Repairing `plain` alone moves the reading and leaves the reply alone,
/// which is where this line stood. The usual cost of repairing `clean` - a cue list that holds
/// the typed form loses its match - cannot be paid here, because no list holds this one.
pub fn _docs_doctor(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_places = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_near = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_last = V::Undef;
    let mut v_match = V::Undef;
    if !{ let mut r489 = false;
    'g489: for x490 in rt::iter(&v_words)? {
    let v_word = x490;
    if rt::contains(rt::k(K + 214), &v_word)? { r489 = true; break 'g489; }
    }
r489 } {
        return Ok(V::tuple(vec![v_clean.clone(), v_words.clone()]));
    }
    if { let mut r491 = false;
    'g491: for x492 in rt::iter(&v_words)? {
    let v_word = x492;
    if rt::contains(&rt::g(n::G_DOCS_PAPER), &v_word)? { r491 = true; break 'g491; }
    }
r491 } {
        return Ok(V::tuple(vec![v_clean.clone(), v_words.clone()]));
    }
    if rt::truthy(&self::_docs_on_a_screen(&[v_words.clone()])?) {
        return Ok(V::tuple(vec![v_clean.clone(), v_words.clone()]));
    }
    v_places = rt::b(B::set, &[], &[])?;
    'l494: for x493 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w495 = x493;
        let u495 = rt::unpack(&w495, 2)?;
        v_index = u495[0].clone();
        v_word = u495[1].clone();
        if !rt::contains(rt::k(K + 214), &v_word)? {
            continue 'l494;
        }
        v_near = rt::add(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(4))?], &[])?, &v_index, &V::None)?, &rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(3))?, &V::None)?)?;
        if { let mut r496 = false;
        'g496: for x497 in rt::iter(&v_near)? {
        let v_other = x497;
        if rt::contains(&rt::g(n::G_DOCS_VISIT), &v_other)? { r496 = true; break 'g496; }
        }
r496 } {
            let _ = rt::method(&v_places, "add", &[v_index.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_places) {
        return Ok(V::tuple(vec![v_clean.clone(), v_words.clone()]));
    }
    let p498_0 = V::list(vec![]);
    let p498_1 = V::Int(0);
    v_pieces = p498_0;
    v_last = p498_1;
    'l500: for x499 in rt::iter(&rt::b(B::enumerate, &[rt::method(&rt::g(n::G_RAW_WORD), "finditer", &[v_clean.clone()], &[])?], &[])?)? {
        let w501 = x499;
        let u501 = rt::unpack(&w501, 2)?;
        v_index = u501[0].clone();
        v_match = u501[1].clone();
        let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_clean, &v_last, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?;
        let _ = rt::method(&v_pieces, "append", &[if rt::contains(&v_places, &v_index)? { rt::k(K + 215 /* doctor */).clone() } else { rt::method(&v_match, "group", &[V::Int(0)], &[])? }], &[])?;
        v_last = rt::method(&v_match, "end", &[], &[])?;
    }
    let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_clean, &v_last, &V::None, &V::None)?], &[])?;
    'l503: for x502 in rt::iter(&v_places)? {
        v_index = x502;
        let w504 = rt::k(K + 215 /* doctor */).clone();
        rt::set_index(&v_words, &v_index, w504)?;
    }
    return Ok(V::tuple(vec![rt::method(rt::k(K + 0 /*  */), "join", &[v_pieces.clone()], &[])?, v_words.clone()]));
}
static SIG__docs_doctor: rt::Sig = rt::Sig { name: "_docs_doctor", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// "my throat is sor" is "my throat is sore", and "i am sor about that" is left alone.
pub fn a_sor_bit_is_sore(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_token = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_fills = V::Undef;
    v_out = V::list(vec![]);
    'l506: for x505 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w507 = x505;
        let u507 = rt::unpack(&w507, 2)?;
        v_index = u507[0].clone();
        v_token = u507[1].clone();
        if rt::eq_str(&v_token, "sor") {
            v_before = if rt::truthy(&v_index) { rt::index(&v_tokens, &rt::sub(&v_index, &V::Int(1))?)? } else { V::None };
            v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_tokens)?))? { rt::index(&v_tokens, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
            v_fills = V::Bool((rt::gt(&v_index, &V::Int(1))? && rt::contains(&rt::g(n::G_SORE_FILLERS), &v_before)? && rt::contains(&rt::g(n::G_SORE_IN_FRONT), &rt::index(&v_tokens, &rt::sub(&v_index, &V::Int(2))?)?)?));
            if ((!rt::is_none(&v_before) && (rt::contains(&rt::g(n::G_SORE_IN_FRONT), &v_before)? || rt::truthy(&v_fills))) || (!rt::is_none(&v_after) && rt::contains(&rt::g(n::G_SORE_PARTS), &v_after)?)) {
                let _ = rt::method(&v_out, "append", &[rt::k(K + 151 /* sore */).clone()], &[])?;
                continue 'l506;
            }
        }
        let _ = rt::method(&v_out, "append", &[v_token.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG_a_sor_bit_is_sore: rt::Sig = rt::Sig { name: "a_sor_bit_is_sore", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// "my mums got a bad chest" is "my mum has got a bad chest".
///
/// The possessive left out its "'s", so the relation is the subject on its own: the "s" on it
/// is the "has" or the "is" of the line and not a plural, and it goes when a verb that takes
/// one person follows it. A verb that takes a "has" in front of it gets the "has" back, which
/// is the way the line would be spelt out: "my mums had a fall" is "my mum has had a fall".
pub fn _one_relation_says(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_read = V::Undef;
    v_out = V::list(vec![]);
    'l509: for x508 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w510 = x508;
        let u510 = rt::unpack(&w510, 2)?;
        v_index = u510[0].clone();
        v_word = u510[1].clone();
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
        if (rt::truthy(&v_index) && rt::truthy(&v_after) && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?) && rt::contains(&rt::g(n::G_ONE_RELATION), &rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?)? && rt::truthy(&self::_is_possessive(&[rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?])?)) {
            v_read = self::_plain_chat(&[v_after.clone()])?;
            if (rt::contains(&rt::g(n::G_ONE_RELATION_VERBS), &v_read)? || rt::contains(&rt::g(n::G_HAVE_FORMS), &v_read)? || rt::contains(&rt::g(n::G_BE_FORMS), &v_read)? || rt::contains(&rt::g(n::G_MODAL_FORMS), &v_read)?) {
                let _ = rt::method(&v_out, "append", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
                if rt::contains(&rt::g(n::G_HAS_FORMS), &v_read)? {
                    let _ = rt::method(&v_out, "append", &[rt::k(K + 160 /* has */).clone()], &[])?;
                }
                continue 'l509;
            }
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__one_relation_says: rt::Sig = rt::Sig { name: "_one_relation_says", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Where an ask begins inside a clause that did not open with one, or None.
///
/// Only shapes that read as a real question are taken: a question word with an auxiliary
/// or a degree word after it ("what could be wrong", "how long until he sleeps"), or an
/// auxiliary with a subject after it ("... can i take ibuprofen"). A question word that
/// introduces a reported clause ("i do not know what to do", "what to do next", "the book
/// which i read") is left alone, so a feeling is still a feeling.
pub fn _ask_start(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_start = V::Undef;
    let mut v_token = V::Undef;
    let mut v_following = V::Undef;
    let mut v_after = V::Undef;
    if (!rt::truthy(&v_clause) || rt::contains(&rt::g(n::G_WH_WORDS), &rt::index(&v_clause, &V::Int(0))?)? || rt::contains(&rt::g(n::G_AUX_WORDS), &rt::index(&v_clause, &V::Int(0))?)?) {
        return Ok(V::None);
    }
    'l512: for x511 in rt::iter(&rt::b(B::range, &[V::Int(1), V::int(rt::len(&v_clause)?)], &[])?)? {
        v_start = x511;
        v_token = rt::index(&v_clause, &v_start)?;
        v_following = if rt::lt(&rt::add(&v_start, &V::Int(1))?, &V::int(rt::len(&v_clause)?))? { rt::index(&v_clause, &rt::add(&v_start, &V::Int(1))?)? } else { V::None };
        v_after = if rt::lt(&rt::add(&v_start, &V::Int(2))?, &V::int(rt::len(&v_clause)?))? { rt::index(&v_clause, &rt::add(&v_start, &V::Int(2))?)? } else { V::None };
        if rt::is_none(&v_following) {
            continue 'l512;
        }
        if rt::contains(&rt::g(n::G_WH_WORDS), &v_token)? {
            if (rt::contains(&rt::g(n::G_AUX_WORDS), &v_following)? || rt::truthy(&self::_a_word_between_the_ask_and_its_aux(&[v_clause.clone(), v_start.clone()])?)) {
                if rt::truthy(&self::_reported(&[v_clause.clone(), v_start.clone()])?) {
                    continue 'l512;
                }
                return Ok(v_start.clone());
            }
            if (rt::contains(&rt::g(n::G_HOW_DEGREE), &v_following)? || (rt::contains(&rt::g(n::G_ASK_NOUNS), &v_following)? && rt::contains(&rt::g(n::G_AUX_WORDS), &v_after)?)) {
                if rt::truthy(&self::_reported(&[v_clause.clone(), v_start.clone()])?) {
                    continue 'l512;
                }
                return Ok(v_start.clone());
            }
        } else {
            if (rt::contains(&rt::g(n::G_AUX_WORDS), &v_token)? && rt::contains(&rt::g(n::G_SUBJECT_WORDS), &v_following)?) {
                if rt::contains(&rt::g(n::G_NO_ASK_AFTER), &rt::index(&v_clause, &rt::sub(&v_start, &V::Int(1))?)?)? {
                    continue 'l512;
                }
                if rt::contains(&rt::g(n::G_SUBJECT_WORDS), &rt::index(&v_clause, &rt::sub(&v_start, &V::Int(1))?)?)? {
                    continue 'l512;
                }
                if rt::contains(&rt::g(n::G_BE_WORDS), &v_token)? {
                    continue 'l512;
                }
                return Ok(v_start.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__ask_start: rt::Sig = rt::Sig { name: "_ask_start", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the question word at clause[start] reaches an auxiliary over a few words.
///
/// "what present would she like", "what sort of shoes do i need", "what party games would he
/// like": the words between belong to the question, and the auxiliary that follows asks it. A
/// pronoun, a determiner or a second verb between them means the question word is reported or
/// relative, so that is left alone.
pub fn _a_word_between_the_ask_and_its_aux(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_span = V::Undef;
    let mut v_offset = V::Undef;
    let mut v_word = V::Undef;
    let mut v_crossed = V::Undef;
    let mut v_subject = V::Undef;
    v_span = rt::slice(&v_clause, &rt::add(&v_start, &V::Int(1))?, &rt::add(&v_start, &V::Int(6))?, &V::None)?;
    'l514: for x513 in rt::iter(&rt::b(B::enumerate, &[v_span.clone()], &[])?)? {
        let w515 = x513;
        let u515 = rt::unpack(&w515, 2)?;
        v_offset = u515[0].clone();
        v_word = u515[1].clone();
        if rt::contains(&rt::g(n::G_AUX_WORDS), &v_word)? {
            v_crossed = V::list({ let mut l516: Vec<V> = Vec::new();
            for x517 in rt::iter(&rt::slice(&v_span, &V::None, &v_offset, &V::None)?)? {
            let v_w = x517;
            if !(!rt::contains(&rt::g(n::G_WH_QUANTIFIERS), &v_w)? && !rt::contains(rt::k(K + 217), &v_w)?) { continue; }
            l516.push(v_w.clone());
            }
l516 });
            v_subject = if rt::lt(&rt::add(&rt::add(&v_start, &V::Int(2))?, &v_offset)?, &V::int(rt::len(&v_clause)?))? { rt::index(&v_clause, &rt::add(&rt::add(&v_start, &V::Int(2))?, &v_offset)?)? } else { V::None };
            return Ok(V::Bool((rt::le(&V::int(rt::len(&v_crossed)?), &V::Int(2))? && !rt::meets(&rt::b(B::set, &[v_crossed.clone()], &[])?, &rt::g(n::G_NOT_IN_A_QUESTION_PHRASE))? && rt::contains(&rt::g(n::G_AFTER_AN_INVERTED_AUX), &v_subject)?)));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_word_between_the_ask_and_its_aux: rt::Sig = rt::Sig { name: "_a_word_between_the_ask_and_its_aux", params: &["clause", "start"], positional: 2, vararg: false, kwarg: false };

/// True when the relative word is really the question: "who should i see".
pub fn _inverted_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_after = V::Undef;
    v_after = rt::slice(&v_clause, &rt::add(&v_start, &V::Int(1))?, &rt::add(&v_start, &V::Int(3))?, &V::None)?;
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_after)?), &V::Int(1))? && rt::contains(&rt::g(n::G_RELATIVE_ASKS), &rt::index(&v_after, &V::Int(0))?)? && rt::contains(&rt::g(n::G_SUBJECT_WORDS), &rt::index(&v_after, &V::Int(1))?)?)));
}
static SIG__inverted_ask: rt::Sig = rt::Sig { name: "_inverted_ask", params: &["clause", "start"], positional: 2, vararg: false, kwarg: false };

/// True when the question word at clause[start] reports or names rather than asks.
pub fn _reported(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_before = V::Undef;
    v_before = rt::slice(&v_clause, &rt::b(B::max, &[V::Int(0), rt::sub(&v_start, &V::Int(2))?], &[])?, &v_start, &V::None)?;
    if !rt::truthy(&v_before) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[v_before.clone()], &[])?, &rt::g(n::G_REPORTING))? {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_RELATIVE), &rt::index(&v_clause, &v_start)?)? && !rt::truthy(&self::_inverted_ask(&[v_clause.clone(), v_start.clone()])?) && !rt::contains(&rt::g(n::G_AUX_WORDS), &rt::index(&v_before, &V::Int(-1))?)? && !rt::contains(&rt::g(n::G_WH_WORDS), &rt::index(&v_before, &V::Int(-1))?)? && !rt::contains(&rt::g(n::G_REPORTING), &rt::index(&v_before, &V::Int(-1))?)? && (rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_before, &V::Int(-1))?)? || (rt::gt(&V::int(rt::len(&v_before)?), &V::Int(1))? && (rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_before, &V::Int(-2))?)? || rt::contains(&rt::g(n::G_NOMINAL_BEFORE_COPULA), &rt::index(&v_before, &V::Int(-2))?)?)))) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o518 = V::Bool(rt::contains(&rt::g(n::G_COPULAS), &rt::index(&v_before, &V::Int(-1))?)?); if !rt::truthy(&o518) { o518 } else { V::Bool((rt::lt(&V::int(rt::len(&v_before)?), &V::Int(2))? || rt::contains(&rt::g(n::G_NOMINAL_BEFORE_COPULA), &rt::index(&v_before, &V::Int(-2))?)?)) } });
}
static SIG__reported: rt::Sig = rt::Sig { name: "_reported", params: &["clause", "start"], positional: 2, vararg: false, kwarg: false };

/// Clauses with an ask that sits inside one moved out into a clause of its own.
///
/// "im knackered all the time what could be wrong" becomes two clauses, so the focus, the
/// kind and every module that reads the ask see the question rather than the news.
pub fn _split_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_start = V::Undef;
    v_out = V::list(vec![]);
    'l520: for x519 in rt::iter(&v_clauses)? {
        v_clause = x519;
        v_start = self::_ask_start(&[v_clause.clone()])?;
        if (rt::is_none(&v_start) || rt::ge(&v_start, &rt::sub(&V::int(rt::len(&v_clause)?), &V::Int(1))?)?) {
            let _ = rt::method(&v_out, "append", &[v_clause.clone()], &[])?;
            continue 'l520;
        }
        let _ = rt::method(&v_out, "append", &[rt::slice(&v_clause, &V::None, &v_start, &V::None)?], &[])?;
        let _ = rt::method(&v_out, "append", &[rt::slice(&v_clause, &v_start, &V::None, &V::None)?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__split_ask: rt::Sig = rt::Sig { name: "_split_ask", params: &["clauses"], positional: 1, vararg: false, kwarg: false };

/// Can a clause of its own begin with this word?
pub fn _opens_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    return Ok(V::Bool((rt::contains(&rt::g(n::G_CLAUSE_OPENERS), &v_token)? || rt::contains(&rt::g(n::G_SUBJECT_WORDS), &v_token)? || rt::contains(&rt::g(n::G_WH_WORDS), &v_token)? || rt::contains(&rt::g(n::G_BREAKS), &v_token)? || rt::contains(&rt::g(n::G_LEADERS), &v_token)?)));
}
static SIG__opens_clause: rt::Sig = rt::Sig { name: "_opens_clause", params: &["token"], positional: 1, vararg: false, kwarg: false };

/// "she is got a cold" -> "she has got a cold": a pronoun, an "is" and a participle.
///
/// "gone" counts only with a word after it: "she is gone to the doctors" is "she has gone to
/// the doctors", while a bare "she is gone" is a person who is dead or away, which is a state
/// and stays as it was typed.
pub fn _says_has(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_after = V::Undef;
    'l522: for x521 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?], &[])?)? {
        v_index = x521;
        if (!rt::eq_str(&rt::index(&v_words, &v_index)?, "is") || !rt::contains(&rt::g(n::G_HAS_SUBJECTS), &rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?)?) {
            continue 'l522;
        }
        v_after = rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?;
        if (rt::contains(&rt::g(n::G_HAS_AFTER), &v_after)? || (rt::eq_str(&v_after, "gone") && rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_words)?))?)) {
            let w523 = rt::k(K + 160 /* has */).clone();
            rt::set_index(&v_words, &v_index, w523)?;
        }
    }
    return Ok(v_words.clone());
}
static SIG__says_has: rt::Sig = rt::Sig { name: "_says_has", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Split a run-on line into clauses at punctuation and discourse markers.
///
/// A marker only opens a clause when a clause can begin after it. "my landlord still has
/// not fixed the boiler" and "i wanted to go but could not afford it" keep it: there the
/// marker is part of the clause, and cutting it off left "has not fixed the boiler" and
/// "could not afford it", which read as yes/no questions.
pub fn _clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_current = V::Undef;
    let mut v_n = V::Undef;
    let mut v_token = V::Undef;
    let mut v_following = V::Undef;
    let p524_0 = V::list(vec![]);
    let p524_1 = V::list(vec![]);
    v_out = p524_0;
    v_current = p524_1;
    'l526: for x525 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w527 = x525;
        let u527 = rt::unpack(&w527, 2)?;
        v_n = u527[0].clone();
        v_token = u527[1].clone();
        if rt::eq_str(&v_token, "|") {
            if rt::truthy(&v_current) {
                let _ = rt::method(&v_out, "append", &[v_current.clone()], &[])?;
                v_current = V::list(vec![]);
            }
            continue 'l526;
        }
        v_following = if rt::lt(&rt::add(&v_n, &V::Int(1))?, &V::int(rt::len(&v_tokens)?))? { rt::index(&v_tokens, &rt::add(&v_n, &V::Int(1))?)? } else { V::None };
        if (rt::contains(&rt::g(n::G_BREAKS), &v_token)? && rt::ge(&V::int(rt::len(&v_current)?), &V::Int(2))? && rt::truthy(&v_following) && rt::truthy(&self::_opens_clause(&[v_following.clone()])?)) {
            let _ = rt::method(&v_out, "append", &[v_current.clone()], &[])?;
            v_current = V::list(vec![]);
            continue 'l526;
        }
        let _ = rt::method(&v_current, "append", &[v_token.clone()], &[])?;
    }
    if rt::truthy(&v_current) {
        let _ = rt::method(&v_out, "append", &[v_current.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__clauses: rt::Sig = rt::Sig { name: "_clauses", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// "like my cat wont eat" is about the cat, so the "like" is not part of the line.
///
/// People open a line with "like" the way they open it with "so" or "well", and the word is a
/// real one, so it was read as a comparison and the line lost its answer: "like my cat wont
/// eat" was noted back and "like my broadband keeps dropping out" got the warm line where "my
/// broadband keeps dropping out" gets the router answer. Only a clause opener after it makes
/// it the filler, which is what keeps a comparison out of it.
pub fn _a_leading_like_is_a_filler(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_head = V::Undef;
    let mut v__ = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_after = V::Undef;
    let w528 = rt::method(&v_clean, "partition", &[rt::k(K + 4 /*   */).clone()], &[])?;
    let u528 = rt::unpack(&w528, 3)?;
    v_head = u528[0].clone();
    v__ = u528[1].clone();
    v_rest = u528[2].clone();
    if (!rt::eq_str(&rt::method(&v_head, "strip", &[rt::k(K + 220 /* ,.!? */).clone()], &[])?, "like") || !rt::truthy(&v_rest)) {
        return Ok(v_clean.clone());
    }
    v_after = rt::method(&rt::index(&rt::method(&v_rest, "split", &[rt::k(K + 4 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 220 /* ,.!? */).clone()], &[])?;
    if !rt::contains(&rt::g(n::G_LIKE_STARTS_A_CLAUSE), &v_after)? {
        return Ok(v_clean.clone());
    }
    return Ok(v_rest.clone());
}
static SIG__a_leading_like_is_a_filler: rt::Sig = rt::Sig { name: "_a_leading_like_is_a_filler", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line without the exasperation it opens on: "god i hate mondays" is "i hate mondays".
///
/// Public because the composer says a line back in its own words and works from the line as it
/// was typed, not from `clean`: "god i hate mondays" came back as "Noted: god you hate mondays."
pub fn without_a_leading_exclamation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(self::_an_exclamation_in_front(&[v_clean.clone()])?);
}
static SIG_without_a_leading_exclamation: rt::Sig = rt::Sig { name: "without_a_leading_exclamation", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line without the exasperation it opens on: "god i hate mondays" is "i hate mondays".
pub fn _an_exclamation_in_front(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v__ = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_head = V::Undef;
    let mut v_after = V::Undef;
    'l530: for x529 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x529;
        v_phrase = rt::method(&rt::g(n::G_EXCLAMATION_PHRASE), "match", &[v_clean.clone()], &[])?;
        if rt::truthy(&v_phrase) {
            v_rest = rt::slice(&v_clean, &rt::method(&v_phrase, "end", &[], &[])?, &V::None, &V::None)?;
            if (rt::truthy(&v_rest) && rt::contains(&rt::g(n::G__EXCLAMATION_SUBJECTS), &rt::method(&rt::index(&rt::method(&v_rest, "split", &[rt::k(K + 4 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 221 /* ,.!?;:-| */).clone()], &[])?)?) {
                v_clean = v_rest.clone();
                continue 'l530;
            }
            return Ok(v_clean.clone());
        }
        let w531 = rt::method(&v_clean, "partition", &[rt::k(K + 4 /*   */).clone()], &[])?;
        let u531 = rt::unpack(&w531, 3)?;
        v_head = u531[0].clone();
        v__ = u531[1].clone();
        v_rest = u531[2].clone();
        if (!rt::truthy(&v_rest) || !rt::contains(&rt::g(n::G_EXCLAMATION_OPENS), &rt::method(&v_head, "strip", &[rt::k(K + 221 /* ,.!?;:-| */).clone()], &[])?)?) {
            return Ok(v_clean.clone());
        }
        v_after = rt::method(&rt::index(&rt::method(&v_rest, "split", &[rt::k(K + 4 /*   */).clone(), V::Int(1)], &[])?, &V::Int(0))?, "strip", &[rt::k(K + 221 /* ,.!?;:-| */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G__EXCLAMATION_SUBJECTS), &v_after)? || rt::contains(&rt::g(n::G_EXCLAMATION_OPENS), &v_after)?) {
            v_clean = v_rest.clone();
            continue 'l530;
        }
        return Ok(v_clean.clone());
    }
    return Ok(v_clean.clone());
}
static SIG__an_exclamation_in_front: rt::Sig = rt::Sig { name: "_an_exclamation_in_front", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line without the surprise after a question word: "what on earth" is "what".
///
/// "wtf" is expanded to "what" (lexicon.CHAT_SPEAK), which is the same repair from the other
/// side: the question about the boiler, not a warning about the planet. This one holds for the
/// phrase typed out - "what on earth do i do about my boiler".
pub fn _an_exclamation_is_not_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_EXCLAIMED_AFTER_A_QUESTION), "sub", &[rt::k(K + 222 /* \\1 */).clone(), v_clean.clone()], &[])?);
}
static SIG__an_exclamation_is_not_a_thing: rt::Sig = rt::Sig { name: "_an_exclamation_is_not_a_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// A clause without the filler it opens with.
pub fn strip_leaders(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_start = V::Undef;
    v_start = V::Int(0);
    'l532: loop {
        if !(rt::lt(&v_start, &rt::sub(&V::int(rt::len(&v_clause)?), &V::Int(1))?)? && rt::contains(&rt::g(n::G_LEADERS), &rt::index(&v_clause, &v_start)?)?) { break 'l532; }
        let z533 = V::Int(1);
        rt::iadd(&mut v_start, &z533)?;
    }
    return Ok(rt::slice(&v_clause, &v_start, &V::None, &V::None)?);
}
static SIG_strip_leaders: rt::Sig = rt::Sig { name: "strip_leaders", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The line without the filler it opens with: "oh and my son is 9" -> "my son is 9".
pub fn without_leaders(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_said = rt::str(&{ let o534 = v_text.clone(); if rt::truthy(&o534) { o534 } else { rt::k(K + 0 /*  */).clone() } });
    'l535: loop {
        v_match = rt::method(&rt::g(n::G__LEADER_WORD), "match", &[v_said.clone()], &[])?;
        if (!rt::truthy(&v_match) || !rt::contains(&rt::g(n::G_LEADERS), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)?) {
            return Ok(v_said.clone());
        }
        v_rest = rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
        if !rt::truthy(&rt::strip(&v_rest)?) {
            return Ok(v_said.clone());
        }
        v_said = v_rest.clone();
    }
}
static SIG_without_leaders: rt::Sig = rt::Sig { name: "without_leaders", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The position just past the clause that opens at `index`.
///
/// A clause ends where the next one may open: at a conjunction, or at a question of its own.
/// "it started last summer after a picnic, what should i do" gives the picnic in the background
/// and leaves the ask alone.
pub fn _clause_stop(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_stop = V::Undef;
    v_stop = rt::add(&v_index, &V::Int(1))?;
    'l536: loop {
        if !(rt::lt(&v_stop, &V::int(rt::len(&v_norm)?))? && !rt::contains(&rt::g(crate::understanding::lexicon::n::G_CLAUSE_BREAKS), &rt::index(&v_norm, &v_stop)?)? && !rt::contains(&rt::g(n::G__WH_QUESTIONS), &rt::index(&v_norm, &v_stop)?)?) { break 'l536; }
        let z537 = V::Int(1);
        rt::iadd(&mut v_stop, &z537)?;
    }
    return Ok(v_stop.clone());
}
static SIG__clause_stop: rt::Sig = rt::Sig { name: "_clause_stop", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// The positions a clause saying WHEN or WHERE something happened takes up, or an empty set.
///
/// A line that says when or where it happened gives that time or place in a clause of its own:
/// "it started this morning when i was in the garden" is about whatever started. Only a clause
/// with the line's own words before it counts; a line that opens on the subordinator asks about
/// it ("when should i plant tomatoes"), a reporting verb in front of it makes it the thing being
/// asked about ("no i mean where did i move from"), and a line with a subject of its own keeps
/// its own clauses ("the garden flooded when it rained"). The clause stops where the next one
/// opens, so it never covers an ask of its own ("my feet smell even after washing what helps").
pub fn background_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_norm = rt::b(B::list, &[v_norm.clone()], &[])?;
    'l539: for x538 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w540 = x538;
        let u540 = rt::unpack(&w540, 2)?;
        v_index = u540[0].clone();
        v_word = u540[1].clone();
        if (!rt::truthy(&v_index) || !rt::contains(&rt::g(crate::understanding::lexicon::n::G_BACKGROUND_STARTS), &v_word)?) {
            continue 'l539;
        }
        if rt::contains(&rt::g(n::G_REPORTING), &rt::index(&v_norm, &rt::sub(&v_index, &V::Int(1))?)?)? {
            continue 'l539;
        }
        return Ok(rt::b(B::set, &[rt::b(B::range, &[v_index.clone(), self::_clause_stop(&[v_norm.clone(), v_index.clone()])?], &[])?], &[])?);
    }
    return Ok(rt::b(B::set, &[], &[])?);
}
static SIG_background_clause: rt::Sig = rt::Sig { name: "background_clause", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The positions a clause giving the reason for the line takes up, or an empty set.
///
/// Only a clause with the line's own words before it counts, so a line that opens on the
/// subordinator ("since when do i need a licence") keeps its own reading.
pub fn reason_positions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_norm = rt::b(B::list, &[v_norm.clone()], &[])?;
    'l542: for x541 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w543 = x541;
        let u543 = rt::unpack(&w543, 2)?;
        v_index = u543[0].clone();
        v_word = u543[1].clone();
        if (!rt::truthy(&v_index) || !rt::contains(&rt::g(n::G_REASON_STARTS), &v_word)?) {
            continue 'l542;
        }
        return Ok(rt::b(B::set, &[rt::b(B::range, &[v_index.clone(), self::_clause_stop(&[v_norm.clone(), v_index.clone()])?], &[])?], &[])?);
    }
    return Ok(rt::b(B::set, &[], &[])?);
}
static SIG_reason_positions: rt::Sig = rt::Sig { name: "reason_positions", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The positions in this line taken by words that only say WHERE it happened.
///
/// Those words are not what the line is about: "it started at work in the garden centre" is
/// about whatever started, not about the garden, and "it started this morning when i was in the
/// garden" says the same with the place inside a when-clause. Only a place phrase counts - a
/// preposition and the thing it introduces - so the rest of the clause keeps its meaning:
/// "i get a rash when i eat strawberries" is a health line, and "how do i stop shaking before a
/// talk" is about the talk.
pub fn background_positions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_skip = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_start = V::Undef;
    let mut v_stop = V::Undef;
    let mut v_anywhere = V::Undef;
    let mut v_index = V::Undef;
    let mut v_taken = V::Undef;
    v_norm = rt::b(B::list, &[v_norm.clone()], &[])?;
    v_skip = rt::b(B::set, &[], &[])?;
    v_spans = V::list(vec![]);
    if (rt::eq(&rt::slice(&v_norm, &V::None, &V::Int(1), &V::None)?, &V::list(vec![rt::k(K + 223 /* it */).clone()])) && rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(1))? && rt::contains(&rt::g(crate::understanding::lexicon::n::G_START_VERBS), &rt::index(&v_norm, &V::Int(1))?)?) {
        let _ = rt::method(&v_spans, "append", &[V::tuple(vec![V::Int(0), self::_clause_stop(&[v_norm.clone(), V::Int(1)])?, V::Bool(true)])], &[])?;
    }
    v_clause = self::background_clause(&[v_norm.clone()])?;
    if rt::truthy(&v_clause) {
        let _ = rt::method(&v_spans, "append", &[V::tuple(vec![rt::b(B::min, &[v_clause.clone()], &[])?, rt::add(&rt::b(B::max, &[v_clause.clone()], &[])?, &V::Int(1))?, V::Bool(false)])], &[])?;
    }
    'l545: for x544 in rt::iter(&v_spans)? {
        let w546 = x544;
        let u546 = rt::unpack(&w546, 3)?;
        v_start = u546[0].clone();
        v_stop = u546[1].clone();
        v_anywhere = u546[2].clone();
        v_index = v_start.clone();
        'l547: loop {
            if !rt::lt(&v_index, &v_stop)? { break 'l547; }
            if !rt::contains(&rt::g(crate::understanding::lexicon::n::G_PLACE_PREPS), &rt::index(&v_norm, &v_index)?)? {
                let z548 = V::Int(1);
                rt::iadd(&mut v_index, &z548)?;
                continue 'l547;
            }
            if (!rt::truthy(&v_anywhere) && rt::truthy(&v_index) && !(rt::contains(&rt::g(n::G__PLACE_LEADS), &rt::index(&v_norm, &rt::sub(&v_index, &V::Int(1))?)?)? || rt::contains(&v_skip, &rt::sub(&v_index, &V::Int(1))?)?)) {
                let z549 = V::Int(1);
                rt::iadd(&mut v_index, &z549)?;
                continue 'l547;
            }
            let z550 = V::Int(1);
            rt::iadd(&mut v_index, &z550)?;
            v_taken = V::Int(0);
            'l551: loop {
                if !(rt::lt(&v_index, &v_stop)? && rt::lt(&v_taken, &V::Int(3))? && !rt::contains(&rt::g(crate::understanding::lexicon::n::G_CLAUSE_BREAKS), &rt::index(&v_norm, &v_index)?)? && !rt::contains(&rt::g(n::G__PLACE_STOP), &rt::index(&v_norm, &v_index)?)? && !rt::contains(&rt::g(crate::understanding::lexicon::n::G_PLACE_PREPS), &rt::index(&v_norm, &v_index)?)?) { break 'l551; }
                let _ = rt::method(&v_skip, "add", &[v_index.clone()], &[])?;
                let z552 = V::Int(1);
                rt::iadd(&mut v_index, &z552)?;
                let z553 = V::Int(1);
                rt::iadd(&mut v_taken, &z553)?;
            }
        }
    }
    return Ok(v_skip.clone());
}
static SIG_background_positions: rt::Sig = rt::Sig { name: "background_positions", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for a clause that is only a measure word, with or without its noun.
///
/// "how long", "how much water", "how many hours sleep": the second word is the measure, and
/// whatever follows it inside the clause is the thing measured, so the whole clause belongs to
/// the ask that comes after it. A leading "and" or "so" is a leader, not part of the measure:
/// "and how long do they stay on" is the same ask as "how long do they stay on".
pub fn _the_measure_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_stripped = V::Undef;
    v_stripped = self::strip_leaders(&[v_clause.clone()])?;
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_stripped)?), &V::Int(1))? && rt::eq_str(&rt::index(&v_stripped, &V::Int(0))?, "how") && rt::contains(&rt::g(n::G_HOW_DEGREE), &rt::index(&v_stripped, &V::Int(1))?)?)));
}
static SIG__the_measure_clause: rt::Sig = rt::Sig { name: "_the_measure_clause", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The clause that asks, with the measure word it was said with.
///
/// `focus` is the clause carrying the ask, and for "how long do they stay on" that is "do they
/// stay on": the measure word sits in the clause before it. A reader that reads the ask - the
/// shape of the answer, or the thing the question attaches to - needs the word that says which
/// measure is wanted, or a how-long reads as a yes/no. So the measure clause in front of the
/// focus is joined to it here, once, rather than by every reader of the ask.
///
/// Nothing else is added: a line with no measure word gets its focus back unchanged.
pub fn _asking(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_focus = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_index = V::Undef;
    let mut v_clause = V::Undef;
    if !rt::truthy(&v_focus) {
        return Ok(V::list(vec![]));
    }
    v_at = V::None;
    'l555: for x554 in rt::iter(&rt::b(B::enumerate, &[v_clauses.clone()], &[])?)? {
        let w556 = x554;
        let u556 = rt::unpack(&w556, 2)?;
        v_index = u556[0].clone();
        v_clause = u556[1].clone();
        if rt::is(&v_clause, &v_focus) {
            v_at = v_index.clone();
            break 'l555;
        }
    }
    if rt::is_none(&v_at) {
        'l558: for x557 in rt::iter(&rt::b(B::enumerate, &[v_clauses.clone()], &[])?)? {
            let w559 = x557;
            let u559 = rt::unpack(&w559, 2)?;
            v_index = u559[0].clone();
            v_clause = u559[1].clone();
            if rt::eq(&v_clause, &v_focus) {
                v_at = v_index.clone();
                break 'l558;
            }
        }
    }
    if (rt::truthy(&v_at) && rt::truthy(&self::_the_measure_clause(&[rt::index(&v_clauses, &rt::sub(&v_at, &V::Int(1))?)?])?)) {
        return Ok(rt::add(&rt::b(B::list, &[rt::index(&v_clauses, &rt::sub(&v_at, &V::Int(1))?)?], &[])?, &rt::b(B::list, &[v_focus.clone()], &[])?)?);
    }
    return Ok(rt::b(B::list, &[v_focus.clone()], &[])?);
}
static SIG__asking: rt::Sig = rt::Sig { name: "_asking", params: &["clauses", "focus"], positional: 2, vararg: false, kwarg: false };

/// The clause that carries the ask: the last one that opens like a question, else the
/// last one that asks for something, else the last one with something in it.
pub fn _focus(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_clause = V::Undef;
    let mut v_stripped = V::Undef;
    'l561: for x560 in rt::iter(&rt::b(B::reversed, &[v_clauses.clone()], &[])?)? {
        v_clause = x560;
        v_stripped = self::strip_leaders(&[v_clause.clone()])?;
        if (rt::truthy(&v_stripped) && rt::contains(&rt::g(n::G_ASK_WORDS), &rt::index(&v_stripped, &V::Int(0))?)?) {
            return Ok(v_clause.clone());
        }
    }
    'l563: for x562 in rt::iter(&rt::b(B::reversed, &[v_clauses.clone()], &[])?)? {
        v_clause = x562;
        if { let mut r564 = false;
        'g564: for x565 in rt::iter(&v_clause)? {
        let v_token = x565;
        if rt::contains(&rt::g(n::G_WANT_WORDS), &v_token)? { r564 = true; break 'g564; }
        }
r564 } {
            return Ok(v_clause.clone());
        }
    }
    'l567: for x566 in rt::iter(&rt::b(B::reversed, &[v_clauses.clone()], &[])?)? {
        v_clause = x566;
        v_stripped = self::strip_leaders(&[v_clause.clone()])?;
        if rt::truthy(&v_stripped) {
            return Ok(v_clause.clone());
        }
    }
    return Ok(if rt::truthy(&v_clauses) { rt::index(&v_clauses, &V::Int(-1))? } else { V::list(vec![]) });
}
static SIG__focus: rt::Sig = rt::Sig { name: "_focus", params: &["clauses"], positional: 1, vararg: false, kwarg: false };

/// The same line with every accent mark taken off ("crème" -> "creme").
///
/// A keyboard often cannot type the accent, and one that arrives by copy or by a foreign
/// keyboard used to cut the word in two at the accent ("creme fraiche" typed with accents
/// read as "cr me fra che"), so the word matched nothing and the line read as a shrug.
/// NFKD splits a letter from its accent and the combining marks are dropped, for every
/// script, not just the words we happen to know.
pub fn _unaccent(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_split = V::Undef;
    v_split = rt::b(B::unicodedata_normalize, &[rt::k(K + 224 /* NFKD */).clone(), rt::method(&v_text, "translate", &[rt::g(n::G_LETTERS)], &[])?], &[])?;
    return Ok(rt::join(rt::k(K + 0 /*  */), { let mut l568: Vec<V> = Vec::new();
    for x569 in rt::iter(&v_split)? {
    let v_char = x569;
    if !!rt::truthy(&rt::b(B::unicodedata_combining, &[v_char.clone()], &[])?) { continue; }
    l568.push(v_char.clone());
    }
l568 })?);
}
static SIG__unaccent: rt::Sig = rt::Sig { name: "_unaccent", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Where the "on earth" / "the hell" in the line sits, as indices into `norm`.
///
/// The noun in the phrase is not a thing the line is about, so the reading gives its place to
/// the caller that keeps the words nothing answers on (`background`). Only the phrase right
/// after a question word counts, so "life on earth" and "the biggest thing on earth" keep
/// theirs.
pub fn intensifier_positions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_positions = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_size = V::Undef;
    let mut v_phrase = V::Undef;
    v_positions = rt::b(B::set, &[], &[])?;
    'l571: for x570 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w572 = x570;
        let u572 = rt::unpack(&w572, 2)?;
        v_index = u572[0].clone();
        v_word = u572[1].clone();
        if !rt::contains(&rt::g(n::G_WH_ANY), &v_word)? {
            continue 'l571;
        }
        'l574: for x573 in rt::iter(rt::k(K + 225))? {
            v_size = x573;
            v_phrase = rt::slice(&v_norm, &rt::add(&v_index, &V::Int(1))?, &rt::add(&rt::add(&v_index, &V::Int(1))?, &v_size)?, &V::None)?;
            if (rt::eq(&V::int(rt::len(&v_phrase)?), &v_size) && rt::truthy(&rt::method(&rt::g(n::G_WH_INTENSIFIER), "match", &[rt::method(rt::k(K + 4 /*   */), "join", &[v_phrase.clone()], &[])?], &[])?)) {
                let _ = rt::method(&v_positions, "update", &[rt::b(B::range, &[rt::add(&v_index, &V::Int(1))?, rt::add(&rt::add(&v_index, &V::Int(1))?, &v_size)?], &[])?], &[])?;
                break 'l574;
            }
        }
    }
    return Ok(v_positions.clone());
}
static SIG_intensifier_positions: rt::Sig = rt::Sig { name: "intensifier_positions", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The words of the surprise after a question word, as the line was typed.
///
/// "what on earth is happening" and "what on earth's going on" both hand over "on" and "earth",
/// with the clipped is taken off: the reading no longer holds the phrase, and a caller that
/// wants to know which surprise the line used has nothing else to ask.
pub fn _the_surprise_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    v_flat = rt::b(B::re_sub, &[rt::k(K + 226 /* [^a-z']+ */).clone(), rt::k(K + 4 /*   */).clone(), rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 155 /* ’ */).clone(), rt::k(K + 82 /* ' */).clone()], &[])?], &[])?;
    v_flat = rt::b(B::re_sub, &[rt::k(K + 227 /* \\b(?:wtf|wth|wtaf)\\b */).clone(), rt::k(K + 228 /* what on earth */).clone(), v_flat.clone()], &[])?;
    v_words = V::list(vec![]);
    'l576: for x575 in rt::iter(&rt::method(&rt::g(n::G__TYPED_SURPRISE), "finditer", &[v_flat.clone()], &[])?)? {
        v_match = x575;
        'l578: for x577 in rt::iter(&rt::slice(&rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?, &V::Int(1), &V::None, &V::None)?)? {
            v_word = x577;
            v_word = if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 229 /* 's */).clone()], &[])?) { rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)? } else { v_word.clone() };
            if !rt::contains(&v_words, &v_word)? {
                let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
            }
        }
    }
    return Ok(v_words.clone());
}
static SIG__the_surprise_typed: rt::Sig = rt::Sig { name: "_the_surprise_typed", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The reading with "on earth" / "the hell" taken out from after a question word.
///
/// The words are not what the line is about, so every reader that matches English words gets
/// the line without them: "what on earth is happening" is a question about the person's day,
/// not about the planet.
pub fn _without_the_intensifier(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_end = V::Undef;
    v_out = V::list(vec![]);
    v_index = V::Int(0);
    'l579: loop {
        if !rt::lt(&v_index, &V::int(rt::len(&v_norm)?))? { break 'l579; }
        v_word = rt::index(&v_norm, &v_index)?;
        if (rt::contains(&rt::g(n::G_WH_ANY), &v_word)? && rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_norm)?))?) {
            v_phrases = self::intensifier_positions(&[v_norm.clone()])?;
            if rt::contains(&v_phrases, &rt::add(&v_index, &V::Int(1))?)? {
                v_end = rt::add(&v_index, &V::Int(1))?;
                'l580: loop {
                    if !(rt::lt(&v_end, &V::int(rt::len(&v_norm)?))? && rt::contains(&v_phrases, &v_end)?) { break 'l580; }
                    let z581 = V::Int(1);
                    rt::iadd(&mut v_end, &z581)?;
                }
                let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
                v_index = v_end.clone();
                continue 'l579;
            }
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
        let z582 = V::Int(1);
        rt::iadd(&mut v_index, &z582)?;
    }
    return Ok(v_out.clone());
}
static SIG__without_the_intensifier: rt::Sig = rt::Sig { name: "_without_the_intensifier", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The reading with a clip's repair taken back when the line names nothing it is about.
///
/// The vowel class repairs "mon" to "moon" wherever it stands, and a line about a parent loses
/// its subject to it. The repair is kept when any word of the line is a cue for the long word,
/// and taken back - out of the plain line, the reading and the list of repairs - when none is.
pub fn _a_clip_kept_only_with_its_cue(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plain = a[0].clone();
    let mut v_norm = a[1].clone();
    let mut v_fixes = a[2].clone();
    let mut v_line = a[3].clone();
    let mut v_bent = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_longer = V::Undef;
    let mut v_cues = V::Undef;
    v_bent = rt::b(B::dict, &[v_fixes.clone()], &[])?;
    'l584: for x583 in rt::iter(&rt::method(&rt::g(n::G__A_CLIP), "items", &[], &[])?)? {
        let w585 = x583;
        let u585 = rt::unpack(&w585, 2)?;
        v_typed = u585[0].clone();
        let w586 = u585[1].clone();
        let u586 = rt::unpack(&w586, 2)?;
        v_longer = u586[0].clone();
        v_cues = u586[1].clone();
        if (!rt::eq(&rt::get(&v_bent, &v_typed)?, &v_longer) || { let mut r587 = false;
        'g587: for x588 in rt::iter(&v_line)? {
        let v_word = x588;
        if rt::contains(&v_cues, &v_word)? { r587 = true; break 'g587; }
        }
r587 }) {
            continue 'l584;
        }
        v_fixes = V::list({ let mut l589: Vec<V> = Vec::new();
        for x590 in rt::iter(&v_fixes)? {
        let v_pair = x590;
        if !!rt::eq(&rt::index(&v_pair, &V::Int(0))?, &v_typed) { continue; }
        l589.push(v_pair.clone());
        }
l589 });
        v_plain = V::list({ let mut l591: Vec<V> = Vec::new();
        for x592 in rt::iter(&v_plain)? {
        let v_word = x592;
        l591.push(if rt::eq(&v_word, &v_longer) { v_typed.clone() } else { v_word.clone() });
        }
l591 });
        v_norm = V::list({ let mut l593: Vec<V> = Vec::new();
        for x594 in rt::iter(&v_norm)? {
        let v_word = x594;
        l593.push(if rt::eq(&v_word, &v_longer) { v_typed.clone() } else { v_word.clone() });
        }
l593 });
    }
    return Ok(V::tuple(vec![v_plain.clone(), v_norm.clone(), v_fixes.clone()]));
}
static SIG__a_clip_kept_only_with_its_cue: rt::Sig = rt::Sig { name: "_a_clip_kept_only_with_its_cue", params: &["plain", "norm", "fixes", "line"], positional: 4, vararg: false, kwarg: false };

/// A "bin" read as "been" gets the helper English needs: "he is been" is "he has been",
/// "she been in hospital" is "she has been in hospital". Nothing else is touched: a "been"
/// with a helper already ("has been", "have been") is left exactly as it is.
pub fn _fix_auxiliaries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_tokens = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_last = V::Undef;
    let mut v_before_it = V::Undef;
    if !rt::contains(&v_tokens, rt::k(K + 197 /* been */))? {
        return Ok(v_tokens.clone());
    }
    v_out = V::list(vec![]);
    'l596: for x595 in rt::iter(&rt::b(B::enumerate, &[v_tokens.clone()], &[])?)? {
        let w597 = x595;
        let u597 = rt::unpack(&w597, 2)?;
        v_index = u597[0].clone();
        v_word = u597[1].clone();
        if (rt::eq_str(&v_word, "been") && rt::truthy(&v_out)) {
            v_last = rt::index(&v_out, &V::Int(-1))?;
            if rt::contains(&rt::g(n::G_BE_FORMS), &v_last)? {
                let w598 = if (rt::gt(&V::int(rt::len(&v_out)?), &V::Int(1))? && rt::contains(&rt::g(n::G_PLURAL_SUBJECTS), &rt::index(&v_out, &V::Int(-2))?)?) { rt::k(K + 96 /* have */).clone() } else { rt::k(K + 160 /* has */).clone() };
                rt::set_index(&v_out, &V::Int(-1), w598)?;
            } else {
                if (rt::contains(&rt::g(n::G_PLURAL_SUBJECTS), &v_last)? || rt::contains(&rt::g(n::G_THIRD_PERSON), &v_last)?) {
                    v_before_it = if rt::gt(&V::int(rt::len(&v_out)?), &V::Int(1))? { rt::index(&v_out, &V::Int(-2))? } else { V::None };
                    if (!rt::contains(&rt::g(n::G_HAVE_FORMS), &v_before_it)? && !rt::contains(&rt::g(n::G_BE_FORMS), &v_before_it)? && !rt::contains(&rt::g(n::G_MODAL_FORMS), &v_before_it)? && !rt::eq_str(&v_before_it, "not")) {
                        let _ = rt::method(&v_out, "append", &[if rt::contains(&rt::g(n::G_PLURAL_SUBJECTS), &v_last)? { rt::k(K + 96 /* have */).clone() } else { rt::k(K + 160 /* has */).clone() }], &[])?;
                    }
                }
            }
        }
        let _ = rt::method(&v_out, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__fix_auxiliaries: rt::Sig = rt::Sig { name: "_fix_auxiliaries", params: &["tokens"], positional: 1, vararg: false, kwarg: false };

/// The line without the clause that only announces a change of subject, and whether it went.
pub fn _change_of_subject_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_seen = V::Undef;
    let mut v_rest = V::Undef;
    v_seen = rt::method(&rt::g(n::G_CHANGE_OF_SUBJECT), "match", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_seen) {
        return Ok(V::tuple(vec![v_clean.clone(), V::Bool(false)]));
    }
    v_rest = rt::slice(&v_clean, &rt::method(&v_seen, "end", &[], &[])?, &V::None, &V::None)?;
    if rt::lt(&V::int(rt::len(&rt::method(&rt::g(n::G_RAW_WORD), "findall", &[v_rest.clone()], &[])?)?), &V::Int(2))? {
        return Ok(V::tuple(vec![v_clean.clone(), V::Bool(false)]));
    }
    return Ok(V::tuple(vec![v_rest.clone(), V::Bool(true)]));
}
static SIG__change_of_subject_off: rt::Sig = rt::Sig { name: "_change_of_subject_off", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// `clean` without the tags at its end, and the tags that came off.
pub fn _without_a_tag_at_the_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_dropped = V::Undef;
    v_words = rt::split(&rt::str(&{ let o599 = v_clean.clone(); if rt::truthy(&o599) { o599 } else { rt::k(K + 0 /*  */).clone() } }))?;
    v_asks = V::Bool(((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_TAG_QUESTION_LEADS), &rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 231 /* .,!? */).clone()], &[])?)?) || rt::contains(&v_clean, rt::k(K + 230 /* ? */))?));
    v_dropped = V::list(vec![]);
    'l600: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_TAG_WORDS), &rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 231 /* .,!? */).clone()], &[])?)?) { break 'l600; }
        if rt::contains(&rt::g(n::G_TAG_GUARD_BEFORE), &rt::method(&rt::index(&v_words, &V::Int(-2))?, "strip", &[rt::k(K + 231 /* .,!? */).clone()], &[])?)? {
            break 'l600;
        }
        let _ = rt::method(&v_dropped, "insert", &[V::Int(0), rt::method(&v_words, "pop", &[], &[])?], &[])?;
    }
    'l601: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_TAG_PLEASE), &rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 231 /* .,!? */).clone()], &[])?)? && rt::truthy(&v_asks)) { break 'l601; }
        let _ = rt::method(&v_dropped, "insert", &[V::Int(0), rt::method(&v_words, "pop", &[], &[])?], &[])?;
    }
    'l602: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(crate::understanding::lexicon::n::G_LAUGHTER), &rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 231 /* .,!? */).clone()], &[])?)? && rt::truthy(&v_asks)) { break 'l602; }
        let _ = rt::method(&v_dropped, "insert", &[V::Int(0), rt::method(&v_words, "pop", &[], &[])?], &[])?;
    }
    'l603: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(3))? && rt::contains(&rt::g(n::G_TAG_THANKS), &rt::method(&rt::index(&v_words, &V::Int(-1))?, "strip", &[rt::k(K + 231 /* .,!? */).clone()], &[])?)? && rt::truthy(&v_asks)) { break 'l603; }
        let _ = rt::method(&v_dropped, "insert", &[V::Int(0), rt::method(&v_words, "pop", &[], &[])?], &[])?;
    }
    return Ok(V::tuple(vec![rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?, v_dropped.clone()]));
}
static SIG__without_a_tag_at_the_end: rt::Sig = rt::Sig { name: "_without_a_tag_at_the_end", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True when these two words are spellings or forms of the same word.
pub fn _spellings_of_one_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_short = V::Undef;
    let mut v_longer = V::Undef;
    if (!rt::truthy(&v_one) || !rt::truthy(&v_other)) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&v_one, &v_other) {
        return Ok(V::Bool(true));
    }
    let w604 = if rt::le(&V::int(rt::len(&v_one)?), &V::int(rt::len(&v_other)?))? { V::tuple(vec![v_one.clone(), v_other.clone()]) } else { V::tuple(vec![v_other.clone(), v_one.clone()]) };
    let u604 = rt::unpack(&w604, 2)?;
    v_short = u604[0].clone();
    v_longer = u604[1].clone();
    if (rt::lt(&V::int(rt::len(&v_short)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_longer, "startswith", &[v_short.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_SPELLING_ENDINGS), &rt::slice(&v_longer, &V::int(rt::len(&v_short)?), &V::None, &V::None)?)?));
}
static SIG__spellings_of_one_word: rt::Sig = rt::Sig { name: "_spellings_of_one_word", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a letter a few words from a slip it repaired.
pub fn _names_a_letter_beside_a_slip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_fixed = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_near = V::Undef;
    if !rt::truthy(&v_fixed) {
        return Ok(V::Bool(false));
    }
    'l606: for x605 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w607 = x605;
        let u607 = rt::unpack(&w607, 2)?;
        v_at = u607[0].clone();
        v_word = u607[1].clone();
        if !rt::contains(&v_fixed, &v_word)? {
            continue 'l606;
        }
        v_near = rt::method(rt::k(K + 4 /*   */), "join", &[rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(4))?], &[])?, &rt::add(&v_at, &V::Int(5))?, &V::None)?], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_NAMED_LETTER), "search", &[v_near.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_letter_beside_a_slip: rt::Sig = rt::Sig { name: "_names_a_letter_beside_a_slip", params: &["words", "fixed"], positional: 2, vararg: false, kwarg: false };

/// True when a short chat form is being named, not said: "a u turn", "the letter u".
///
/// "u" is both the chat form of "you" and a letter with its own words around it, and the two
/// are told apart by what stands beside it: "do a u turn", "the letter u is silent", "a u-boat",
/// "what u's do i need for the exam". Everything else is the word: "how r u", "what are u
/// reading", "how do i write a thank u letter".
pub fn _a_short_word_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_short = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_after = a[2].clone();
    if (rt::contains(&rt::g(n::G__A_SHORT_WORD_IS_NAMED_BEFORE), &v_before)? || rt::contains(&rt::g(n::G__A_SHORT_WORD_IS_NAMED_AFTER), &v_after)?) {
        return Ok(V::Bool(true));
    }
    return Ok({ let o609 = V::Bool(!rt::is_none(&v_after)); if !rt::truthy(&o609) { o609 } else { { let o608 = rt::method(&v_after, "endswith", &[rt::k(K + 229 /* 's */).clone()], &[])?; if !rt::truthy(&o608) { o608 } else { V::Bool(rt::eq_str(&v_short, "u")) } } } });
}
static SIG__a_short_word_named: rt::Sig = rt::Sig { name: "_a_short_word_named", params: &["short", "before", "after"], positional: 3, vararg: false, kwarg: false };

/// True when the typed spelling is what the line is asking about, so it is not put right.
///
/// Two shapes carry it, and both name the slip as the subject:
///
/// - the question is about spelling at all: "how do you spell recieve", "how do i spell
///   embarased". The spelling answers are reached from the word as it was typed, so a repaired
///   word is a word they can no longer see.
/// - the line offers two spellings of one word: "is it definately or definitely", "which is
///   right, seperate or separate". Only a repair with the other spelling beside it counts, so
///   "im tiered or just bored" is still read as tired.
pub fn _asks_the_spelling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_fixed = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    if !rt::truthy(&v_fixed) {
        return Ok(V::Bool(false));
    }
    if { let mut r610 = false;
    'g610: for x611 in rt::iter(&v_words)? {
    let v_word = x611;
    if rt::contains(&rt::g(n::G_SPELLING_ASK), &v_word)? { r610 = true; break 'g610; }
    }
r610 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_names_a_letter_beside_a_slip(&[v_words.clone(), v_fixed.clone()])?) {
        return Ok(V::Bool(true));
    }
    'l613: for x612 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w614 = x612;
        let u614 = rt::unpack(&w614, 2)?;
        v_at = u614[0].clone();
        v_word = u614[1].clone();
        if !rt::eq_str(&v_word, "or") {
            continue 'l613;
        }
        v_before = if rt::truthy(&v_at) { rt::index(&v_words, &rt::sub(&v_at, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
        v_after = if rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
        if (rt::contains(&v_fixed, &v_before)? && rt::contains(&V::tuple(vec![rt::index(&v_fixed, &v_before)?, v_before.clone()]), &v_after)?) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&v_fixed, &v_after)? && rt::contains(&V::tuple(vec![rt::index(&v_fixed, &v_after)?, v_after.clone()]), &v_before)?) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&v_fixed, &v_before)? && rt::truthy(&self::_spellings_of_one_word(&[rt::index(&v_fixed, &v_before)?, v_after.clone()])?)) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&v_fixed, &v_after)? && rt::truthy(&self::_spellings_of_one_word(&[rt::index(&v_fixed, &v_after)?, v_before.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_the_spelling: rt::Sig = rt::Sig { name: "_asks_the_spelling", params: &["words", "fixed"], positional: 2, vararg: false, kwarg: false };

/// The line with a "can not" typed as two words written as the one word "cant".
pub fn _can_not_as_one_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_CAN_NOT), "sub", &[rt::k(K + 233 /* cant */).clone(), v_clean.clone()], &[])?);
}
static SIG__can_not_as_one_word: rt::Sig = rt::Sig { name: "_can_not_as_one_word", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The same line with the day's name put back in the clause that only names its owner.
pub fn _the_day_left_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_named = V::Undef;
    let mut v_day = V::Undef;
    let mut v_pieces = V::Undef;
    let mut v_last = V::Undef;
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    v_named = rt::method(&rt::g(n::G_DAY_NAMED), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_named) {
        return Ok(v_text.clone());
    }
    v_day = rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?;
    v_pieces = V::list(vec![]);
    v_last = V::Int(0);
    'l616: for x615 in rt::iter(&rt::method(&rt::g(n::G_OWNER_WITHOUT_THE_DAY), "finditer", &[v_text.clone()], &[])?)? {
        v_found = x615;
        if rt::lt(&rt::method(&v_found, "start", &[], &[])?, &rt::method(&v_named, "end", &[], &[])?)? {
            continue 'l616;
        }
        v_tail = rt::split(&rt::index(&rt::b(B::re_split, &[rt::k(K + 234 /* [,.;:!?] */).clone(), rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, V::Int(1)], &[])?, &V::Int(0))?)?;
        if { let mut r617 = false;
        'g617: for x618 in rt::iter(&v_tail)? {
        let v_word = x618;
        if !rt::contains(&rt::g(n::G_TAIL_OF_A_DAY), &rt::lower(&v_word)?)? { r617 = true; break 'g617; }
        }
r617 } {
            continue 'l616;
        }
        let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_text, &v_last, &rt::method(&v_found, "end", &[], &[])?, &V::None)?], &[])?;
        let _ = rt::method(&v_pieces, "append", &[rt::add(rt::k(K + 4 /*   */), &v_day)?], &[])?;
        v_last = rt::method(&v_found, "end", &[], &[])?;
    }
    if !rt::truthy(&v_pieces) {
        return Ok(v_text.clone());
    }
    let _ = rt::method(&v_pieces, "append", &[rt::slice(&v_text, &v_last, &V::None, &V::None)?], &[])?;
    return Ok(rt::method(rt::k(K + 0 /*  */), "join", &[v_pieces.clone()], &[])?);
}
static SIG__the_day_left_out: rt::Sig = rt::Sig { name: "_the_day_left_out", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The same line with the day moved onto the person the clause before it named.
pub fn _a_day_named_as_not_mine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_negated = V::Undef;
    let mut v_day = V::Undef;
    let mut v_owner = V::Undef;
    let mut v_found = V::Undef;
    let mut v_whole = V::Undef;
    v_negated = rt::method(&rt::g(n::G_NOT_MY_OWN_DAY), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_negated) {
        return Ok(v_text.clone());
    }
    v_day = rt::lower(&rt::method(&v_negated, "group", &[V::Int(1)], &[])?)?;
    v_owner = V::None;
    'l620: for x619 in rt::iter(&rt::method(&rt::g(n::G_A_NUMBER_OF_SOMEONES_DAY), "finditer", &[rt::slice(&v_text, &V::None, &rt::method(&v_negated, "start", &[], &[])?, &V::None)?], &[])?)? {
        v_found = x619;
        if rt::contains(&rt::g(n::G_KIN), &rt::method(&rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, "rstrip", &[rt::k(K + 13 /* s */).clone()], &[])?)? {
            v_owner = v_found.clone();
        }
    }
    if rt::is_none(&v_owner) {
        return Ok(v_text.clone());
    }
    v_whole = rt::add(&rt::add(&rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_owner, "end", &[], &[])?, &V::None)?, rt::k(K + 4 /*   */))?, &v_day)?, &rt::slice(&v_text, &rt::method(&v_owner, "end", &[], &[])?, &rt::method(&v_negated, "start", &[], &[])?, &V::None)?)?, &rt::slice(&v_text, &rt::method(&v_negated, "end", &[], &[])?, &V::None, &V::None)?)?;
    return Ok(rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&v_whole)?], &[])?);
}
static SIG__a_day_named_as_not_mine: rt::Sig = rt::Sig { name: "_a_day_named_as_not_mine", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for "3", "2nd", "two", "a few" - the number in front of the day words.
pub fn _a_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__NUMBER_SHAPE), "match", &[v_word.clone()], &[])?) || rt::contains(&rt::g(n::G__SMALL_NUMBERS), &v_word)?)));
}
static SIG__a_number: rt::Sig = rt::Sig { name: "_a_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// {"place", "time"} when the line says a thing has already been kept, else None.
///
/// The place is the word the thing sat in ("fridge", "cupboard", "out") or None when the line
/// names only the thing that was kept ("leftover rice after 3 days"). The time is the phrase
/// that says how long ("3 days", "overnight", "since monday"). A line with a time and no place
/// and no kept thing is not this reading: "i start my new job in 3 days" is a date.
pub fn _kept_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_flat = a[0].clone();
    let mut v_time = V::Undef;
    let mut v_at = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_place = V::Undef;
    if !rt::truthy(&v_flat) {
        return Ok(V::None);
    }
    v_time = V::None;
    v_at = V::None;
    'l622: for x621 in rt::iter(&rt::b(B::enumerate, &[v_flat.clone()], &[])?)? {
        let w623 = x621;
        let u623 = rt::unpack(&w623, 2)?;
        v_index = u623[0].clone();
        v_word = u623[1].clone();
        if (rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_flat)?))? && rt::truthy(&self::_a_number(&[v_word.clone()])?) && rt::contains(&rt::g(n::G__DAY_WORDS), &rt::index(&v_flat, &rt::add(&v_index, &V::Int(1))?)?)?) {
            let p624_0 = rt::rem(rt::k(K + 235 /* %s %s */), &V::tuple(vec![v_word.clone(), rt::index(&v_flat, &rt::add(&v_index, &V::Int(1))?)?]))?;
            let p624_1 = v_index.clone();
            v_time = p624_0;
            v_at = p624_1;
            break 'l622;
        }
        if rt::contains(&rt::g(n::G__KEPT_ALREADY), &v_word)? {
            v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_flat)?))? { rt::index(&v_flat, &rt::add(&v_index, &V::Int(1))?)? } else { rt::k(K + 0 /*  */).clone() };
            v_time = if (rt::eq_str(&v_word, "since") && rt::truthy(&v_after)) { rt::strip(&rt::add(&rt::add(&v_word, rt::k(K + 4 /*   */))?, &v_after)?)? } else { v_word.clone() };
            v_at = v_index.clone();
            break 'l622;
        }
    }
    if rt::is_none(&v_time) {
        return Ok(V::None);
    }
    v_place = V::None;
    'l626: for x625 in rt::iter(&rt::b(B::enumerate, &[v_flat.clone()], &[])?)? {
        let w627 = x625;
        let u627 = rt::unpack(&w627, 2)?;
        v_index = u627[0].clone();
        v_word = u627[1].clone();
        if rt::contains(&rt::g(n::G__KEEPING_PLACES), &v_word)? {
            v_place = v_word.clone();
            break 'l626;
        }
    }
    if !rt::is_none(&v_place) {
        if rt::le(&rt::b(B::abs, &[rt::sub(&v_at, &rt::bound(&v_index, "index")?)?], &[])?, &V::Int(10))? {
            return Ok({ let mut d628 = rt::Dict::default();
rt::dict_put(&mut d628, rt::k(K + 237 /* place */).clone(), v_place.clone())?;
rt::dict_put(&mut d628, rt::k(K + 238 /* time */).clone(), v_time.clone())?;
V::dict(d628) });
        }
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G__KEPT_THINGS), "intersection", &[v_flat.clone()], &[])?) {
        return Ok({ let mut d629 = rt::Dict::default();
rt::dict_put(&mut d629, rt::k(K + 237 /* place */).clone(), V::None)?;
rt::dict_put(&mut d629, rt::k(K + 238 /* time */).clone(), v_time.clone())?;
V::dict(d629) });
    }
    return Ok(V::None);
}
static SIG__kept_for: rt::Sig = rt::Sig { name: "_kept_for", params: &["flat"], positional: 1, vararg: false, kwarg: false };

/// True when the repair puts back a copy of a letter the person typed once.
///
/// People do type one of a doubled letter ("recomend", "hapened") and the corrector puts it
/// back, but the same guess is how a word becomes a different word: "mons" was read as "moons",
/// "thres" as "threes" and "moning" as "mooning". A vowel put back where the line has three
/// consonants in a row ("wndow", "kittn", "brdge") is a shape no English word has, so that
/// repair is one the reader can be sure of; a doubled letter is a letter the person may never
/// have meant, so it is left to `plain` and the word the readers match on stays as it was typed
/// unless a misspelling list vouches for it.
pub fn _only_doubles_a_letter(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_mended = a[1].clone();
    if !rt::eq(&V::int(rt::len(&v_mended)?), &rt::add(&V::int(rt::len(&v_typed)?), &V::Int(1))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r630 = false;
    'g630: for x631 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_mended)?), &V::Int(1))?], &[])?)? {
    let v_at = x631;
    if (rt::eq(&rt::index(&v_mended, &v_at)?, &rt::index(&v_mended, &rt::add(&v_at, &V::Int(1))?)?) && rt::eq(&rt::add(&rt::slice(&v_mended, &V::None, &v_at, &V::None)?, &rt::slice(&v_mended, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)?, &v_typed)) { r630 = true; break 'g630; }
    }
r630 }));
}
static SIG__only_doubles_a_letter: rt::Sig = rt::Sig { name: "_only_doubles_a_letter", params: &["typed", "mended"], positional: 2, vararg: false, kwarg: false };

/// {"text", "clean", "words", "plain", "norm", "norm_text", "fixes", "clauses", "focus",
/// "asking", "signals"} for one line.
///
/// "plain" is the line as it was typed with each word repaired in place - the same order, the
/// same punctuation, no clause splitting - so a reader that matches on words gets the spelling
/// the writer meant without losing anything else. "norm" is the fuller reading: clauses split,
/// chat-speak and contractions expanded, digits read out.
pub fn normalise(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_tags_at_the_end = V::Undef;
    let mut v_change_of_subject = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_fixes = V::Undef;
    let mut v_norm = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_fixed = V::Undef;
    let mut v_subject_put_back = V::Undef;
    let mut v_sentence_ends = V::Undef;
    let mut v_tokens = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_slips = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_meant = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_after_after = V::Undef;
    let mut v_before_before = V::Undef;
    let mut v_before_words = V::Undef;
    let mut v_after_words = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_spelled = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_intensifier = V::Undef;
    let mut v_intensifier_left = V::Undef;
    let mut v_mended = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_flat = V::Undef;
    let mut v_focus = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_signals = V::Undef;
    let mut v_keep = V::Undef;
    let mut v_settled = V::Undef;
    let mut v_mended_word = V::Undef;
    v_text = if rt::isa(&v_text, &[B::str]) { v_text.clone() } else { rt::k(K + 0 /*  */).clone() };
    v_clean = self::_glued_said_apart(&[rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&self::_unaccent(&[v_text.clone()])?)?], &[])?])?;
    v_clean = self::_typed_without_spaces(&[v_clean.clone()])?;
    v_clean = self::_said_apart_as_one_word(&[v_clean.clone()])?;
    v_clean = self::_the_mrs_is_the_wife(&[v_clean.clone()])?;
    v_clean = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_clean)?)?], &[])?;
    v_clean = self::_can_not_as_one_word(&[v_clean.clone()])?;
    v_clean = self::_the_day_left_out(&[v_clean.clone()])?;
    v_clean = self::_a_day_named_as_not_mine(&[v_clean.clone()])?;
    v_clean = rt::method(&rt::g(n::G_THOUSANDS), "sub", &[rt::k(K + 222 /* \\1 */).clone(), v_clean.clone()], &[])?;
    v_clean = rt::method(&rt::g(n::G_THOUSANDS_SAID_WITH_A_SPACE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::add(&rt::method(&v_m, "group", &[V::Int(1)], &[])?, &rt::method(&rt::method(&rt::method(&v_m, "group", &[V::Int(2)], &[])?, "replace", &[rt::k(K + 4 /*   */).clone(), rt::k(K + 0 /*  */).clone()], &[])?, "replace", &[rt::k(K + 239 /* \u{a0} */).clone(), rt::k(K + 0 /*  */).clone()], &[])?)?)
}) }, v_clean.clone()], &[])?;
    v_clean = self::_one_word_food(&[v_clean.clone()])?;
    v_clean = self::_a_leading_like_is_a_filler(&[v_clean.clone()])?;
    v_clean = self::_joined_words(&[v_clean.clone()])?;
    v_clean = self::_a_contraction_typed_with_a_space(&[v_clean.clone()])?;
    v_clean = self::_an_exclamation_in_front(&[v_clean.clone()])?;
    v_clean = self::_an_exclamation_is_not_a_thing(&[v_clean.clone()])?;
    v_clean = self::_a_hello_said_short(&[v_clean.clone()])?;
    v_clean = self::_chat_words_said_out(&[v_clean.clone()])?;
    v_clean = self::_an_ill_that_is_i_will(&[v_clean.clone()])?;
    let w632 = self::_without_a_tag_at_the_end(&[v_clean.clone()])?;
    let u632 = rt::unpack(&w632, 2)?;
    v_clean = u632[0].clone();
    v_tags_at_the_end = u632[1].clone();
    let w633 = self::_change_of_subject_off(&[v_clean.clone()])?;
    let u633 = rt::unpack(&w633, 2)?;
    v_clean = u633[0].clone();
    v_change_of_subject = u633[1].clone();
    let w634 = self::_a_meal_word_misspelt(&[v_clean.clone(), rt::method(&rt::g(n::G_RAW_WORD), "findall", &[v_clean.clone()], &[])?])?;
    let u634 = rt::unpack(&w634, 2)?;
    v_clean = u634[0].clone();
    v_words = u634[1].clone();
    let w635 = self::_docs_doctor(&[v_clean.clone(), v_words.clone()])?;
    let u635 = rt::unpack(&w635, 2)?;
    v_clean = u635[0].clone();
    v_words = u635[1].clone();
    v_said = self::_a_sign_is_a_word(&[v_clean.clone()])?;
    v_words = rt::method(&rt::g(n::G_RAW_WORD), "findall", &[v_said.clone()], &[])?;
    v_fixes = V::list(vec![]);
    v_norm = V::list(vec![]);
    v_plain = V::list(vec![]);
    v_fixed = V::dict(rt::Dict::default());
    v_subject_put_back = V::Bool(false);
    v_sentence_ends = rt::method(&rt::g(n::G_SENTENCE_END), "sub", &[rt::k(K + 240 /*  |  */).clone(), self::_phrase_pass(&[v_said.clone()])?], &[])?;
    v_tokens = rt::method(&rt::g(n::G_TOKEN), "findall", &[rt::method(&rt::g(n::G_PUNCT_BREAK), "sub", &[rt::k(K + 240 /*  |  */).clone(), v_sentence_ends.clone()], &[])?], &[])?;
    v_joined = self::_one_relation_says(&[self::a_son_not_the_sun(&[self::a_sor_bit_is_sore(&[self::loose_is_lose(&[self::possessive_me(&[self::_said_apart(&[self::_join_chat_digits(&[v_tokens.clone()])?])?])?])?])?])?])?;
    let w637 = self::_a_slip_that_is_a_word(&[v_joined.clone()])?;
    let u637 = rt::unpack(&w637, 2)?;
    v_joined = u637[0].clone();
    v_slips = u637[1].clone();
    'l639: for x638 in rt::iter(&rt::method(&v_slips, "items", &[], &[])?)? {
        let w640 = x638;
        let u640 = rt::unpack(&w640, 2)?;
        v_typed = u640[0].clone();
        v_meant = u640[1].clone();
        let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_typed.clone(), v_meant.clone()])], &[])?;
        let w641 = v_meant.clone();
        rt::set_index(&v_fixed, &v_typed, w641)?;
    }
    'l643: for x642 in rt::iter(&rt::b(B::enumerate, &[v_joined.clone()], &[])?)? {
        let w644 = x642;
        let u644 = rt::unpack(&w644, 2)?;
        v_index = u644[0].clone();
        v_word = u644[1].clone();
        v_before = if rt::truthy(&v_index) { rt::index(&v_joined, &rt::sub(&v_index, &V::Int(1))?)? } else { V::None };
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_joined)?))? { rt::index(&v_joined, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
        if ((rt::is_none(&v_before) || rt::eq_str(&v_before, "|") || (rt::contains(&rt::g(n::G_LEADERS), &v_before)? && rt::truthy(&self::_only_leaders_before(&[v_joined.clone(), v_index.clone()])?))) && rt::contains(&rt::g(n::G_DROPPED_SUBJECT_AUX), &v_word)? && rt::truthy(&self::subject_missing(&[rt::add(&V::list(vec![v_word.clone()]), &self::_lookahead(&[v_joined.clone(), v_index.clone(), V::Int(3)])?)?, V::Int(0)])?)) {
            let _ = rt::method(&v_norm, "extend", &[rt::add(&V::list(vec![rt::k(K + 116 /* i */).clone()]), &self::_token(&[v_word.clone(), v_fixes.clone(), v_before.clone(), V::None, V::None, V::Bool(false), V::None, V::None])?)?], &[])?;
            let _ = rt::method(&v_plain, "append", &[v_word.clone()], &[])?;
            v_subject_put_back = V::Bool(true);
            continue 'l643;
        }
        v_after_after = if rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_joined)?))? { rt::index(&v_joined, &rt::add(&v_index, &V::Int(2))?)? } else { V::None };
        v_before_before = if rt::ge(&v_index, &V::Int(2))? { rt::index(&v_joined, &rt::sub(&v_index, &V::Int(2))?)? } else { V::None };
        if rt::truthy(&self::_a_name_slot(&[v_before.clone(), v_before_before.clone(), v_word.clone()])?) {
            let _ = rt::method(&v_norm, "append", &[v_word.clone()], &[])?;
            let _ = rt::method(&v_plain, "append", &[v_word.clone()], &[])?;
            continue 'l643;
        }
        v_before_words = rt::slice(&v_joined, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(5))?], &[])?, &v_index, &V::None)?;
        v_after_words = rt::slice(&v_joined, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(4))?, &V::None)?;
        v_verb = self::_a_core_verb_typed_wrong(&[v_word.clone(), v_before.clone(), v_after.clone()])?;
        if rt::truthy(&v_verb) {
            let _ = rt::method(&v_fixes, "append", &[V::tuple(vec![v_word.clone(), v_verb.clone()])], &[])?;
            let w645 = v_verb.clone();
            rt::set_index(&v_fixed, &v_word, w645)?;
        }
        'l647: for x646 in rt::iter(&if rt::truthy(&v_verb) { V::list(vec![v_verb.clone()]) } else { self::_positional_word(&[v_word.clone(), v_before.clone(), v_after.clone(), v_after_after.clone(), v_before_before.clone(), v_before_words.clone()])? })? {
            v_spelled = x646;
            v_parts = self::_token(&[v_spelled.clone(), v_fixes.clone(), v_before.clone(), v_before_before.clone(), v_after.clone(), V::Bool(false), v_before_words.clone(), v_after_words.clone()])?;
            if (rt::truthy(&v_parts) && rt::truthy(&v_norm) && rt::eq(&rt::index(&v_parts, &V::Int(0))?, &rt::index(&v_norm, &V::Int(-1))?) && rt::contains(&rt::g(n::G_REPEAT_ONCE), &rt::index(&v_parts, &V::Int(0))?)?) {
                v_parts = rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?;
            } else {
                if (rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? && rt::truthy(&v_norm) && rt::eq_str(&rt::index(&v_parts, &V::Int(0))?, "i") && rt::eq_str(&rt::index(&v_parts, &V::Int(1))?, "do") && rt::contains(&rt::g(n::G_REPEAT_ONCE_SUBJECTS), &rt::index(&v_norm, &V::Int(-1))?)?) {
                    v_parts = rt::slice(&v_parts, &V::Int(1), &V::None, &V::None)?;
                }
            }
            if !rt::truthy(&v_parts) {
                continue 'l647;
            }
            let _ = rt::method(&v_norm, "extend", &[v_parts.clone()], &[])?;
            if (rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(1))? && rt::contains(&rt::g(crate::understanding::lexicon::n::G_PLAIN_EXPANDS), &v_spelled)?) {
                let _ = rt::method(&v_plain, "append", &[rt::method(rt::k(K + 4 /*   */), "join", &[v_parts.clone()], &[])?], &[])?;
            } else {
                if (rt::eq(&V::int(rt::len(&v_parts)?), &V::Int(1)) && !rt::contains(&rt::g(n::G_DIGIT_WORDS), &v_spelled)? && !rt::contains(&rt::g(crate::understanding::lexicon::n::G_US_SPELLINGS), &v_spelled)?) {
                    let _ = rt::method(&v_plain, "append", &[rt::index(&v_parts, &V::Int(0))?], &[])?;
                    if (!rt::eq(&rt::index(&v_parts, &V::Int(0))?, &v_spelled) && (rt::contains(&rt::g(crate::understanding::lexicon::n::G_MISSPELLINGS), &v_spelled)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_URGENT_MISSPELLINGS), &v_spelled)? || (rt::contains(&rt::g(crate::understanding::lexicon::n::G_SAID_SHORT), &v_spelled)? && !rt::truthy(&self::_a_short_word_named(&[v_spelled.clone(), v_before.clone(), v_after.clone()])?)))) {
                        let w648 = rt::index(&v_parts, &V::Int(0))?;
                        rt::set_index(&v_fixed, &v_spelled, w648)?;
                    } else {
                        if (!rt::eq(&v_spelled, &v_word) && rt::contains(&rt::g(crate::understanding::lexicon::n::G_STATES_WITHOUT_G), &v_word)?) {
                            let w649 = v_spelled.clone();
                            rt::set_index(&v_fixed, &v_word, w649)?;
                        } else {
                            if (rt::eq_str(&v_word, "bin") && rt::eq_str(&rt::index(&v_parts, &V::Int(0))?, "been")) {
                                let w650 = rt::index(&v_parts, &V::Int(0))?;
                                rt::set_index(&v_fixed, &v_word, w650)?;
                            }
                        }
                    }
                } else {
                    let _ = rt::method(&v_plain, "append", &[rt::method(&rt::g(crate::understanding::lexicon::n::G_TYPED_CONTRACTIONS), "get", &[v_spelled.clone(), v_spelled.clone()], &[])?], &[])?;
                }
            }
        }
    }
    v_norm = self::_fix_auxiliaries(&[self::_says_has(&[v_norm.clone()])?])?;
    v_intensifier = self::_the_surprise_typed(&[v_text.clone()])?;
    v_intensifier_left = V::list({ let mut l651: Vec<V> = Vec::new();
    for x652 in rt::iter(&rt::b(B::sorted, &[self::intensifier_positions(&[v_norm.clone()])?], &[])?)? {
    let v_index = x652;
    l651.push(rt::index(&v_norm, &v_index)?);
    }
l651 });
    if !rt::truthy(&v_intensifier) {
        v_intensifier = rt::b(B::list, &[v_intensifier_left.clone()], &[])?;
    }
    if rt::truthy(&v_intensifier_left) {
        v_norm = self::_without_the_intensifier(&[v_norm.clone()])?;
    }
    let w653 = self::_a_game_named_another_way(&[v_norm.clone(), v_words.clone()])?;
    let u653 = rt::unpack(&w653, 2)?;
    v_norm = u653[0].clone();
    v_words = u653[1].clone();
    v_norm = self::_parts_that_hurt(&[v_norm.clone(), v_fixes.clone()])?;
    if { let mut r654 = false;
    'g654: for x655 in rt::iter(&v_norm)? {
    let v_word = x655;
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_PAIN_WORDS), &v_word)? { r654 = true; break 'g654; }
    }
r654 } {
        v_mended = rt::b(B::dict, &[v_fixes.clone()], &[])?;
        v_plain = V::list({ let mut l656: Vec<V> = Vec::new();
        for x657 in rt::iter(&v_plain)? {
        let v_word = x657;
        l656.push(rt::method(&v_mended, "get", &[v_word.clone(), v_word.clone()], &[])?);
        }
l656 });
    }
    let w658 = self::_a_clip_kept_only_with_its_cue(&[v_plain.clone(), v_norm.clone(), v_fixes.clone(), v_joined.clone()])?;
    let u658 = rt::unpack(&w658, 3)?;
    v_plain = u658[0].clone();
    v_norm = u658[1].clone();
    v_fixes = u658[2].clone();
    v_clauses = self::_split_ask(&[self::_repair_openers(&[self::_clauses(&[v_norm.clone()])?, v_fixes.clone()])?])?;
    v_flat = V::list({ let mut l659: Vec<V> = Vec::new();
    for x660 in rt::iter(&v_clauses)? {
    let v_clause = x660;
    for x661 in rt::iter(&v_clause)? {
    let v_word = x661;
    l659.push(v_word.clone());
    }
    }
l659 });
    v_focus = self::_focus(&[v_clauses.clone()])?;
    v_asking = self::_asking(&[v_clauses.clone(), v_focus.clone()])?;
    v_signals = { let mut d662 = rt::Dict::default();
rt::dict_put(&mut d662, rt::k(K + 241 /* question_mark */).clone(), V::Bool(rt::contains(&v_text, rt::k(K + 230 /* ? */))?))?;
rt::dict_put(&mut d662, rt::k(K + 242 /* shout */).clone(), V::Bool(rt::gt(&rt::b(B::sum, &[rt::generator({ let mut l663: Vec<V> = Vec::new();
    for x664 in rt::iter(&rt::split(&v_text)?)? {
    let v_w = x664;
    if !(rt::gt(&V::int(rt::len(&v_w)?), &V::Int(2))? && rt::truthy(&rt::method(&v_w, "isupper", &[], &[])?)) { continue; }
    l663.push(V::Int(1));
    }
l663 })], &[])?, &V::Int(0))?))?;
rt::dict_put(&mut d662, rt::k(K + 243 /* laughter */).clone(), V::Bool(({ let mut r665 = false;
    'g665: for x666 in rt::iter(&rt::add(&v_norm, &v_tags_at_the_end)?)? {
    let v_w = x666;
    if rt::truthy(&crate::understanding::lexicon::is_a_laugh(&[v_w.clone()])?) { r665 = true; break 'g665; }
    }
r665 } || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 244 /* \\b(?:ha\\s*){2,}|\\b(?:heh\\s*){2,} */).clone(), v_text.clone()], &[])?))))?;
rt::dict_put(&mut d662, rt::k(K + 245 /* ellipsis */).clone(), V::Bool((rt::contains(&v_text, rt::k(K + 247 /* ... */))? || rt::contains(&v_text, rt::k(K + 246 /* .. */))?)))?;
rt::dict_put(&mut d662, rt::k(K + 248 /* exclamation */).clone(), V::Bool(rt::contains(&v_text, rt::k(K + 169 /* ! */))?))?;
rt::dict_put(&mut d662, rt::k(K + 249 /* empty */).clone(), V::Bool(!rt::truthy(&v_words)))?;
V::dict(d662) };
    v_keep = self::_asks_the_spelling(&[v_words.clone(), v_fixed.clone()])?;
    v_settled = rt::b(B::dict, &[v_fixed.clone()], &[])?;
    'l668: for x667 in rt::iter(&v_fixes)? {
        let w669 = x667;
        let u669 = rt::unpack(&w669, 2)?;
        v_typed = u669[0].clone();
        v_mended_word = u669[1].clone();
        if (!rt::eq(&v_typed, &v_mended_word) && !rt::contains(&v_mended_word, rt::k(K + 4 /*   */))? && (rt::contains(&v_fixed, &v_typed)? || !rt::truthy(&self::_only_doubles_a_letter(&[v_typed.clone(), v_mended_word.clone()])?))) {
            let _ = rt::method(&v_settled, "setdefault", &[v_typed.clone(), v_mended_word.clone()], &[])?;
        }
    }
    return Ok({ let mut d670 = rt::Dict::default();
rt::dict_put(&mut d670, rt::k(K + 250 /* text */).clone(), v_text.clone())?;
rt::dict_put(&mut d670, rt::k(K + 251 /* clean */).clone(), v_clean.clone())?;
rt::dict_put(&mut d670, rt::k(K + 252 /* words */).clone(), if rt::truthy(&v_keep) { rt::b(B::list, &[v_words.clone()], &[])? } else { V::list({ let mut l671: Vec<V> = Vec::new();
    for x672 in rt::iter(&v_words)? {
    let v_word = x672;
    l671.push(rt::method(&v_settled, "get", &[v_word.clone(), v_word.clone()], &[])?);
    }
l671 }) })?;
rt::dict_put(&mut d670, rt::k(K + 253 /* plain */).clone(), rt::method(&rt::b(B::re_sub, &[rt::k(K + 254 /* \\s*\\| */).clone(), rt::k(K + 124 /* , */).clone(), rt::method(rt::k(K + 4 /*   */), "join", &[v_plain.clone()], &[])?], &[])?, "strip", &[rt::k(K + 255 /*  , */).clone()], &[])?)?;
rt::dict_put(&mut d670, rt::k(K + 256 /* norm */).clone(), v_flat.clone())?;
rt::dict_put(&mut d670, rt::k(K + 257 /* norm_text */).clone(), if rt::truthy(&v_clauses) { rt::join(rt::k(K + 240 /*  |  */), { let mut l673: Vec<V> = Vec::new();
    for x674 in rt::iter(&v_clauses)? {
    let v_clause = x674;
    l673.push(rt::method(rt::k(K + 4 /*   */), "join", &[v_clause.clone()], &[])?);
    }
l673 })? } else { rt::k(K + 0 /*  */).clone() })?;
rt::dict_put(&mut d670, rt::k(K + 258 /* fixes */).clone(), rt::b(B::dict, &[v_fixes.clone()], &[])?)?;
rt::dict_put(&mut d670, rt::k(K + 259 /* intensifier */).clone(), v_intensifier.clone())?;
rt::dict_put(&mut d670, rt::k(K + 260 /* intensifier_left */).clone(), v_intensifier_left.clone())?;
rt::dict_put(&mut d670, rt::k(K + 261 /* clauses */).clone(), v_clauses.clone())?;
rt::dict_put(&mut d670, rt::k(K + 262 /* focus */).clone(), v_focus.clone())?;
rt::dict_put(&mut d670, rt::k(K + 263 /* asking */).clone(), v_asking.clone())?;
rt::dict_put(&mut d670, rt::k(K + 264 /* signals */).clone(), v_signals.clone())?;
rt::dict_put(&mut d670, rt::k(K + 265 /* dropped_subject */).clone(), v_subject_put_back.clone())?;
rt::dict_put(&mut d670, rt::k(K + 266 /* change_of_subject */).clone(), v_change_of_subject.clone())?;
rt::dict_put(&mut d670, rt::k(K + 267 /* kept */).clone(), self::_kept_for(&[v_flat.clone()])?)?;
V::dict(d670) });
}
static SIG_normalise: rt::Sig = rt::Sig { name: "normalise", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _the_feeling_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)?], &[])?;
    return Ok(rt::method(&rt::g(n::G__FEELING_WORD), "get", &[v_said.clone(), rt::k(K + 268 /* upset */).clone()], &[])?);
}
static SIG__the_feeling_word: rt::Sig = rt::Sig { name: "_the_feeling_word", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// `clean` with "sick with worry" read as the feeling it stands for, for the body readers.
pub fn without_the_figure_of_speech(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    v_clean = rt::method(&rt::g(n::G_FEELING_BEFORE_SICK), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["m"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_m = a[0].clone();
    Ok(rt::index(&rt::split(&rt::method(&v_m, "group", &[V::Int(0)], &[])?)?, &V::Int(0))?)
}) }, rt::str(&{ let o675 = v_clean.clone(); if rt::truthy(&o675) { o675 } else { rt::k(K + 0 /*  */).clone() } })], &[])?;
    return Ok(rt::method(&rt::g(n::G_SICK_AS_FEELING), "sub", &[rt::g(n::G__the_feeling_word), v_clean.clone()], &[])?);
}
static SIG_without_the_figure_of_speech: rt::Sig = rt::Sig { name: "without_the_figure_of_speech", params: &["clean"], positional: 1, vararg: false, kwarg: false };

pub fn _the_part_that_is_bad(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_link = V::Undef;
    let mut v_verb = V::Undef;
    v_part = rt::lower(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?;
    v_plural = { let o676 = rt::method(&v_part, "endswith", &[rt::k(K + 13 /* s */).clone()], &[])?; if rt::truthy(&o676) { o676 } else { V::Bool(rt::contains(&rt::g(n::G_THE_ODD_PLURALS), &v_part)?) } };
    v_link = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o677 = rt::method(&v_match, "group", &[rt::k(K + 269 /* link */).clone()], &[])?; if rt::truthy(&o677) { o677 } else { rt::k(K + 0 /*  */).clone() } }))?)?], &[])?;
    if rt::contains(rt::k(K + 270), &v_link)? {
        v_verb = if rt::truthy(&v_plural) { rt::k(K + 271 /* have been hurting */).clone() } else { rt::k(K + 272 /* has been hurting */).clone() };
        return Ok(rt::rem(rt::k(K + 273 /* %s %s %s */), &V::tuple(vec![rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?, v_verb.clone()]))?);
    }
    v_verb = if rt::truthy(&v_plural) { rt::k(K + 274 /* hurt */).clone() } else { rt::k(K + 275 /* hurts */).clone() };
    return Ok(rt::rem(rt::k(K + 273 /* %s %s %s */), &V::tuple(vec![rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?, v_verb.clone()]))?);
}
static SIG__the_part_that_is_bad: rt::Sig = rt::Sig { name: "_the_part_that_is_bad", params: &["match"], positional: 1, vararg: false, kwarg: false };

/// `clean` with "my back is a joke" said as "my back hurts", for the health readers.
pub fn _the_part_that_hurts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_PART_THAT_IS_BAD), "sub", &[rt::g(n::G__the_part_that_is_bad), rt::str(&{ let o678 = v_clean.clone(); if rt::truthy(&o678) { o678 } else { rt::k(K + 0 /*  */).clone() } })], &[])?);
}
static SIG__the_part_that_hurts: rt::Sig = rt::Sig { name: "_the_part_that_hurts", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// `clean` with "my sugar was low" said as "my blood sugar was low", for the health readers.
pub fn _the_sugar_that_is_blood(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_rewrite = V::Undef;
    v_rewrite = { static SIG: rt::Sig = rt::Sig { name: "rewrite", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    let mut v_tail = V::Undef;
    let mut v_near = V::Undef;
    let mut v_level = V::Undef;
    let mut v_following = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    v_tail = V::list({ let mut l679: Vec<V> = Vec::new();
    for x680 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[V::Int(2)], &[])?)?)? {
    let v_word = x680;
    l679.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 231 /* .,!? */).clone()], &[])?)?);
    }
l679 });
    if { let mut r681 = false;
    'g681: for x682 in rt::iter(&v_tail)? {
    let v_word = x682;
    if rt::truthy(&rt::method(&rt::g(n::G_SUGAR_PRICE_SHAPE), "match", &[v_word.clone()], &[])?) { r681 = true; break 'g681; }
    }
r681 } {
        return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
    }
    if { let mut r683 = false;
    'g683: for x684 in rt::iter(&v_tail)? {
    let v_word = x684;
    if rt::truthy(&rt::method(&rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?) { r683 = true; break 'g683; }
    }
r683 } {
        return Ok(rt::rem(rt::k(K + 276 /* %s blood sugar%s */), &V::tuple(vec![rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?]))?);
    }
    v_near = rt::slice(&v_tail, &V::None, &V::Int(3), &V::None)?;
    v_level = V::list({ let mut l685: Vec<V> = Vec::new();
    for x686 in rt::iter(&v_near)? {
    let v_word = x686;
    if !rt::contains(&rt::g(n::G_SUGAR_LEVEL), &v_word)? { continue; }
    l685.push(v_word.clone());
    }
l685 });
    if rt::eq(&v_level, &V::list(vec![rt::k(K + 277 /* rose */).clone()])) {
        v_following = rt::slice(&v_tail, &rt::add(&rt::method(&v_tail, "index", &[rt::k(K + 277 /* rose */).clone()], &[])?, &V::Int(1))?, &V::None, &V::None)?;
        if (rt::truthy(&v_following) && !rt::contains(&rt::g(n::G_SUGAR_AFTER_ROSE), &rt::index(&v_following, &V::Int(0))?)? && !rt::truthy(&rt::method(&rt::slice(&rt::index(&v_following, &V::Int(0))?, &V::None, &V::Int(1), &V::None)?, "isdigit", &[], &[])?)) {
            v_level = V::list(vec![]);
        }
    }
    if rt::truthy(&v_level) {
        'l688: for x687 in rt::iter(&rt::b(B::enumerate, &[v_tail.clone()], &[])?)? {
            let w689 = x687;
            let u689 = rt::unpack(&w689, 2)?;
            v_at = u689[0].clone();
            v_word = u689[1].clone();
            if (rt::contains(&rt::g(n::G_SUGAR_LEVEL), &v_word)? && rt::meets(&rt::g(n::G_SUGAR_PRICE), &rt::b(B::set, &[rt::slice(&v_tail, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(4))?, &V::None)?], &[])?)?) {
                return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
            }
        }
        return Ok(rt::rem(rt::k(K + 276 /* %s blood sugar%s */), &V::tuple(vec![rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::method(&v_match, "group", &[V::Int(2)], &[])?]))?);
    }
    return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
}) };
    return Ok(rt::method(&rt::g(n::G_SUGAR_FIRST_PERSON), "sub", &[v_rewrite.clone(), rt::str(&{ let o690 = v_clean.clone(); if rt::truthy(&o690) { o690 } else { rt::k(K + 0 /*  */).clone() } })], &[])?);
}
static SIG__the_sugar_that_is_blood: rt::Sig = rt::Sig { name: "_the_sugar_that_is_blood", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words a glued token stands for, or None - the name a module reads.
///
/// The reading splits these tokens for its own line, and a module that reads the line another
/// way (the safety module does, in `safety._norm`) reads the same table rather than keeping one
/// of its own: "whatsthe point" is the crisis line "whats the point" is, and "iwant to die" is
/// "i want to die".
pub fn glued_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_token = a[0].clone();
    let mut v_after = a[1].clone();
    return Ok(self::_glued_words(&[v_token.clone(), v_after.clone()])?);
}
static SIG_glued_words: rt::Sig = rt::Sig { name: "glued_words", params: &["token", "after"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G__MEASURE, rt::k(K + 278).clone());
    rt::gset(n::G_WORD, rt::pattern(&rt::g_checked(n::G__MEASURE, "_MEASURE")?, &V::Int(0))?);
    rt::gset(n::G_SAID_OUT, { let mut d691 = rt::Dict::default();
    for x692 in rt::iter(&rt::bit_or(&rt::g_checked(crate::understanding::lexicon::n::G_PLAIN_EXPANDS, "PLAIN_EXPANDS")?, &rt::g_checked(crate::understanding::lexicon::n::G_PLAIN_ONE_WORD, "PLAIN_ONE_WORD")?)?)? {
    let v_word = x692;
    if !(rt::contains(&rt::g_checked(crate::understanding::lexicon::n::G_CHAT, "CHAT")?, &v_word)? && !rt::contains(&rt::g_checked(crate::understanding::lexicon::n::G_EXPAND, "EXPAND")?, &v_word)?) { continue; }
    let (a691, b691) = (v_word.clone(), rt::index(&rt::g_checked(crate::understanding::lexicon::n::G_CHAT, "CHAT")?, &v_word)?);
    rt::dict_put(&mut d691, a691, b691)?;
    }
V::dict(d691) });
    rt::gset(n::G_CHAT_KEPT_AS_TYPED, rt::b(B::frozenset, &[rt::split(rt::k(K + 279))?], &[])?);
    rt::gset(n::G_CHAT_AS_ONE_WORD, { let mut d693 = rt::Dict::default();
    for x694 in rt::iter(&rt::method(&rt::g_checked(crate::understanding::lexicon::n::G_CHAT, "CHAT")?, "items", &[], &[])?)? {
    let u695 = rt::unpack(&x694, 2)?;
    let v_word = u695[0].clone();
    let v_meaning = u695[1].clone();
    if !(!rt::contains(&v_meaning, rt::k(K + 4 /*   */))? && !rt::contains(&rt::g_checked(n::G_CHAT_KEPT_AS_TYPED, "CHAT_KEPT_AS_TYPED")?, &v_word)? && !rt::contains(&rt::g_checked(n::G_SAID_OUT, "SAID_OUT")?, &v_word)?) { continue; }
    let (a693, b693) = (v_word.clone(), v_meaning.clone());
    rt::dict_put(&mut d693, a693, b693)?;
    }
V::dict(d693) });
    let _ = rt::method(&rt::g_checked(n::G_SAID_OUT, "SAID_OUT")?, "update", &[rt::g_checked(n::G_CHAT_AS_ONE_WORD, "CHAT_AS_ONE_WORD")?], &[])?;
    rt::gset(n::G_RAW_WORD, rt::pattern(&rt::g_checked(n::G__MEASURE, "_MEASURE")?, &V::Int(0))?);
    rt::gset(n::G_URGENT_WORDS, rt::bit_or(&rt::b(B::frozenset, &[rt::method(&rt::g_checked(crate::understanding::lexicon::n::G_URGENT_MISSPELLINGS, "URGENT_MISSPELLINGS")?, "values", &[], &[])?], &[])?, &rt::b(B::frozenset, &[rt::k(K + 280).clone()], &[])?)?);
    rt::gset(n::G__ANY_WORD, rt::pattern(rt::k(K + 281 /* [a-z]+(?:'[a-z]+)* */), &V::Int(2))?);
    rt::gset(n::G_respell_urgent, rt::def(&SIG_respell_urgent, vec![], self::respell_urgent));
    rt::gset(n::G_CLIPPED_FAMILY, rt::pattern(rt::k(K + 282), &V::Int(2))?);
    rt::gset(n::G__family_put_back, rt::def(&SIG__family_put_back, vec![], self::_family_put_back));
    rt::gset(n::G__doubles_its_last_letter, rt::def(&SIG__doubles_its_last_letter, vec![], self::_doubles_its_last_letter));
    rt::gset(n::G_VOWEL_SET, rt::b(B::frozenset, &[rt::k(K + 5 /* aeiou */).clone()], &[])?);
    rt::gset(n::G_VOWEL_SET_OR_Y, rt::bit_or(&rt::g_checked(n::G_VOWEL_SET, "VOWEL_SET")?, &rt::b(B::frozenset, &[rt::k(K + 11 /* y */).clone()], &[])?)?);
    rt::gset(n::G__drops_a_final_e, rt::def(&SIG__drops_a_final_e, vec![], self::_drops_a_final_e));
    rt::gset(n::G__keeps_its_e_before_ing, rt::def(&SIG__keeps_its_e_before_ing, vec![], self::_keeps_its_e_before_ing));
    rt::gset(n::G__ing_form, rt::def(&SIG__ing_form, vec![], self::_ing_form));
    rt::gset(n::G__inflections, rt::def(&SIG__inflections, vec![], self::_inflections));
    rt::gset(n::G__BASE, rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_COMMON, "COMMON")?)?, &rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_CORE, "CORE")?)?)?, &rt::split(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::method(&rt::g_checked(crate::understanding::lexicon::n::G_CHAT, "CHAT")?, "values", &[], &[])?], &[])?)?)?, &rt::split(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::method(&rt::g_checked(crate::understanding::lexicon::n::G_EXPAND, "EXPAND")?, "values", &[], &[])?], &[])?)?)?, &rt::split(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::method(&rt::g_checked(crate::understanding::lexicon::n::G_MISSPELLINGS, "MISSPELLINGS")?, "values", &[], &[])?], &[])?)?)?, &rt::split(&rt::method(rt::k(K + 4 /*   */), "join", &[rt::g_checked(crate::understanding::lexicon::n::G_REAL_WORDS, "REAL_WORDS")?], &[])?)?)?);
    rt::gset(n::G_BASE, rt::b(B::frozenset, &[rt::g_checked(n::G__BASE, "_BASE")?], &[])?);
    rt::gset(n::G_LEXICON, rt::bit_or(&rt::g_checked(n::G_BASE, "BASE")?, &rt::freeze({ let mut t696 = rt::Set::default();
    for x697 in rt::iter(&rt::g_checked(n::G__BASE, "_BASE")?)? {
    let v_word = x697;
    for x698 in rt::iter(&self::_inflections(&[v_word.clone()])?)? {
    let v_f = x698;
    let y696 = v_f.clone();
    rt::set_put(&mut t696, y696)?;
    }
    }
t696 }))?);
    rt::gset(n::G_COMMON_RANK, { let mut d699 = rt::Dict::default();
    for x700 in rt::iter(&rt::b(B::enumerate, &[rt::add(&rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_CORE, "CORE")?)?, &rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_COMMON, "COMMON")?)?)?], &[])?)? {
    let u701 = rt::unpack(&x700, 2)?;
    let v_i = u701[0].clone();
    let v_word = u701[1].clone();
    let (a699, b699) = (v_word.clone(), v_i.clone());
    rt::dict_put(&mut d699, a699, b699)?;
    }
V::dict(d699) });
    rt::gset(n::G_ME_FOR_MY_CLOSES, rt::b(B::frozenset, &[rt::split(rt::k(K + 283))?], &[])?);
    rt::gset(n::G_THING_WORDS_BY_LENGTH, V::dict(rt::Dict::default()));
    rt::gset(n::G_THING_WORDS, rt::b(B::set, &[], &[])?);
    rt::gset(n::G_learn_thing_words, rt::def(&SIG_learn_thing_words, vec![], self::learn_thing_words));
    rt::gset(n::G_PHRASES, rt::b(B::sorted, &[rt::bit_or(&rt::method(&{ let mut d703 = rt::Dict::default();
    for x704 in rt::iter(&rt::method(&rt::g_checked(crate::understanding::lexicon::n::G_CHAT, "CHAT")?, "items", &[], &[])?)? {
    let u705 = rt::unpack(&x704, 2)?;
    let v_k = u705[0].clone();
    let v_v = u705[1].clone();
    if !(rt::contains(&v_k, rt::k(K + 4 /*   */))? || rt::contains(&v_k, rt::k(K + 284 /* / */))? || rt::contains(&v_k, rt::k(K + 285 /* & */))?) { continue; }
    let (a703, b703) = (v_k.clone(), v_v.clone());
    rt::dict_put(&mut d703, a703, b703)?;
    }
V::dict(d703) }, "items", &[], &[])?, &rt::method(&{ let mut d706 = rt::Dict::default();
    for x707 in rt::iter(&rt::method(&rt::g_checked(crate::understanding::lexicon::n::G_MISSPELLINGS, "MISSPELLINGS")?, "items", &[], &[])?)? {
    let u708 = rt::unpack(&x707, 2)?;
    let v_k = u708[0].clone();
    let v_v = u708[1].clone();
    if !rt::contains(&v_k, rt::k(K + 4 /*   */))? { continue; }
    let (a706, b706) = (v_k.clone(), v_v.clone());
    rt::dict_put(&mut d706, a706, b706)?;
    }
V::dict(d706) }, "items", &[], &[])?)?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    Ok(rt::neg(&V::int(rt::len(&rt::index(&v_item, &V::Int(0))?)?))?)
}) })])?);
    rt::gset(n::G_BREAKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 286))?], &[])?);
    rt::gset(n::G_PRONOUN_BASES, rt::b(B::frozenset, &[rt::split(rt::k(K + 287))?], &[])?);
    rt::gset(n::G_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 288))?], &[])?);
    rt::gset(n::G_WANT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 289))?], &[])?);
    rt::gset(n::G_WH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 290 /* what why when where who which whose */))?], &[])?);
    rt::gset(n::G_AUX_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 291))?], &[])?);
    rt::gset(n::G_BE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 292 /* is are was were am */))?], &[])?);
    rt::gset(n::G_SUBJECT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 293 /* i we you they he she */))?], &[])?);
    rt::gset(n::G_HOW_DEGREE, rt::b(B::frozenset, &[rt::split(rt::k(K + 294))?], &[])?);
    rt::gset(n::G_NO_ASK_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 295 /* that if whether what why when where who which whose how */))?], &[])?);
    rt::gset(n::G_ASK_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 296))?], &[])?);
    rt::gset(n::G_REPORTING, rt::b(B::frozenset, &[rt::split(rt::k(K + 297))?], &[])?);
    rt::gset(n::G_COPULAS, rt::b(B::frozenset, &[rt::split(rt::k(K + 298 /* is are was were am be been being */))?], &[])?);
    rt::gset(n::G_NOMINAL_BEFORE_COPULA, rt::b(B::frozenset, &[rt::split(rt::k(K + 299))?], &[])?);
    rt::gset(n::G_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 300))?], &[])?);
    rt::gset(n::G_RELATIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 301 /* who which whose */))?], &[])?);
    rt::gset(n::G_RELATIVE_ASKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 302 /* could can should would will shall do does did */))?], &[])?);
    rt::gset(n::G_FREQUENT, rt::b(B::frozenset, &[rt::slice(&rt::split(&rt::add(&rt::add(&rt::g_checked(crate::understanding::lexicon::n::G_CORE, "CORE")?, rt::k(K + 4 /*   */))?, &rt::g_checked(crate::understanding::lexicon::n::G_COMMON, "COMMON")?)?)?, &V::None, &V::Int(420), &V::None)?], &[])?);
    rt::gset(n::G_AEIOU, rt::b(B::frozenset, &[rt::k(K + 5 /* aeiou */).clone()], &[])?);
    rt::gset(n::G_VOWELS, rt::k(K + 5 /* aeiou */).clone());
    rt::gset(n::G__double_variants, rt::def(&SIG__double_variants, vec![], self::_double_variants));
    rt::gset(n::G__a_doubled_letter_typed_once, rt::def(&SIG__a_doubled_letter_typed_once, vec![], self::_a_doubled_letter_typed_once));
    rt::gset(n::G__three_of_a_letter, rt::def(&SIG__three_of_a_letter, vec![], self::_three_of_a_letter));
    rt::gset(n::G__doubled_letter_words, rt::def(&SIG__doubled_letter_words, vec![], self::_doubled_letter_words));
    rt::gset(n::G__ie_variants, rt::def(&SIG__ie_variants, vec![], self::_ie_variants));
    rt::gset(n::G_S_CLUSTERS, rt::k(K + 303 /* tpskmlnwhqc */).clone());
    rt::gset(n::G__missing_vowel, rt::def(&SIG__missing_vowel, vec![], self::_missing_vowel));
    rt::gset(n::G__extra_vowel, rt::def(&SIG__extra_vowel, vec![], self::_extra_vowel));
    rt::gset(n::G__A_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 304 /* cola tuna mocha salsa karma pasta data area idea */))?], &[])?);
    rt::gset(n::G__a_said_for_an_ending, rt::def(&SIG__a_said_for_an_ending, vec![], self::_a_said_for_an_ending));
    rt::gset(n::G__dropped_letter, rt::def(&SIG__dropped_letter, vec![], self::_dropped_letter));
    rt::gset(n::G__an_ing_said_as_n, rt::def(&SIG__an_ing_said_as_n, vec![], self::_an_ing_said_as_n));
    rt::gset(n::G__a_leading_h, rt::def(&SIG__a_leading_h, vec![], self::_a_leading_h));
    rt::gset(n::G_E_KEPT_WORDS, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 305), true)], &[])?);
    rt::gset(n::G__e_kept_before_ing, rt::def(&SIG__e_kept_before_ing, vec![], self::_e_kept_before_ing));
    rt::gset(n::G__swapped_pair, rt::def(&SIG__swapped_pair, vec![], self::_swapped_pair));
    rt::gset(n::G__two_letters_the_wrong_way_round, rt::def(&SIG__two_letters_the_wrong_way_round, vec![], self::_two_letters_the_wrong_way_round));
    rt::gset(n::G_NO_SWAP_TO, rt::b(B::frozenset, &[rt::k(K + 306).clone()], &[])?);
    rt::gset(n::G__A_WORD_THE_BOT_WRITES, V::None);
    rt::gset(n::G__words_the_bot_writes, rt::def(&SIG__words_the_bot_writes, vec![], self::_words_the_bot_writes));
    rt::gset(n::G__a_word_the_bot_writes, rt::def(&SIG__a_word_the_bot_writes, vec![], self::_a_word_the_bot_writes));
    rt::gset(n::G__bones, rt::def(&SIG__bones, vec![], self::_bones));
    rt::gset(n::G__longest_consonant_run, rt::def(&SIG__longest_consonant_run, vec![], self::_longest_consonant_run));
    rt::gset(n::G_URGENT_BONES, V::dict(rt::Dict::default()));
    rt::gset(n::G__an_emergency_word_left_out, rt::def(&SIG__an_emergency_word_left_out, vec![], self::_an_emergency_word_left_out));
    rt::gset(n::G_NAME_FRAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 307 /* called named */))?], &[])?);
    rt::gset(n::G_CHAT_NAMES, rt::freeze({ let mut t710 = rt::Set::default();
    for x711 in rt::iter(&rt::g_checked(crate::understanding::lexicon::n::G_CHAT, "CHAT")?)? {
    let v_word = x711;
    if !rt::contains(&rt::g_checked(crate::understanding::lexicon::n::G_COMMON_NAMES, "COMMON_NAMES")?, &v_word)? { continue; }
    let y710 = v_word.clone();
    rt::set_put(&mut t710, y710)?;
    }
t710 }));
    rt::gset(n::G_NAME_ROLL, rt::b(B::frozenset, &[rt::split(rt::k(K + 308 /* names name named go goes going by im am i'm */))?], &[])?);
    rt::gset(n::G_NAME_CALLS, rt::b(B::frozenset, &[rt::split(rt::k(K + 309 /* call calls called calling callin name names named */))?], &[])?);
    rt::gset(n::G__a_name_slot, rt::def(&SIG__a_name_slot, vec![], self::_a_name_slot));
    rt::gset(n::G__dropped_g, rt::def(&SIG__dropped_g, vec![], self::_dropped_g));
    rt::gset(n::G_STOPPED_TH_STEMS, rt::k(K + 310).clone());
    rt::gset(n::G__stopped_th, rt::def(&SIG__stopped_th, vec![], self::_stopped_th));
    rt::gset(n::G_SHION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 311))?], &[])?);
    rt::gset(n::G__shun_variant, rt::def(&SIG__shun_variant, vec![], self::_shun_variant));
    rt::gset(n::G_F_TYPED_FOR_TH, rt::k(K + 312).clone());
    rt::gset(n::G__said_with_an_f, rt::def(&SIG__said_with_an_f, vec![], self::_said_with_an_f));
    rt::gset(n::G_A_THING_TYPED_AS_A_LITTLE_WORD, rt::k(K + 313).clone());
    rt::gset(n::G_A_THING_GOES_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 109 /* the */))?], &[])?);
    rt::gset(n::G__said_with_an_f_anywhere, rt::def(&SIG__said_with_an_f_anywhere, vec![], self::_said_with_an_f_anywhere));
    rt::gset(n::G__a_thing_where_a_thing_goes, rt::def(&SIG__a_thing_where_a_thing_goes, vec![], self::_a_thing_where_a_thing_goes));
    rt::gset(n::G__missing_e, rt::def(&SIG__missing_e, vec![], self::_missing_e));
    rt::gset(n::G__short_double, rt::def(&SIG__short_double, vec![], self::_short_double));
    rt::gset(n::G__one_letter_apart, rt::def(&SIG__one_letter_apart, vec![], self::_one_letter_apart));
    rt::gset(n::G_CORE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 314))?], &[])?);
    rt::gset(n::G_AFTER_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 315 /* up off out in on back over down away */))?], &[])?);
    rt::gset(n::G_BEFORE_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 316 /* i we they you he she */))?], &[])?);
    rt::gset(n::G__one_letter_wrong, rt::def(&SIG__one_letter_wrong, vec![], self::_one_letter_wrong));
    rt::gset(n::G__a_word_the_reading_knows, rt::def(&SIG__a_word_the_reading_knows, vec![], self::_a_word_the_reading_knows));
    rt::gset(n::G__known_word, rt::def(&SIG__known_word, vec![], self::_known_word));
    rt::gset(n::G__stems_of, rt::def(&SIG__stems_of, vec![], self::_stems_of));
    rt::gset(n::G__a_thing_a_letter_short, rt::def(&SIG__a_thing_a_letter_short, vec![], self::_a_thing_a_letter_short));
    rt::gset(n::G__a_core_verb_typed_wrong, rt::def(&SIG__a_core_verb_typed_wrong, vec![V::Undef, V::Undef, V::None], self::_a_core_verb_typed_wrong));
    rt::gset(n::G__its_vowels_typed_wrong, rt::def(&SIG__its_vowels_typed_wrong, vec![], self::_its_vowels_typed_wrong));
    rt::gset(n::G__near_a_part, rt::def(&SIG__near_a_part, vec![], self::_near_a_part));
    rt::gset(n::G_PART_REACH, V::Int(3));
    rt::gset(n::G_A_SIDE, rt::b(B::frozenset, &[rt::split(rt::k(K + 317 /* five six seven eight nine */))?], &[])?);
    rt::gset(n::G_ABOUT_THE_FORM, rt::pattern(rt::k(K + 318), &rt::bit_or(&V::Int(64), &V::Int(2))?)?);
    rt::gset(n::G_FINDING_A_TEAM, rt::pattern(rt::k(K + 319), &rt::bit_or(&V::Int(64), &V::Int(2))?)?);
    rt::gset(n::G__a_game_named_another_way, rt::def(&SIG__a_game_named_another_way, vec![], self::_a_game_named_another_way));
    rt::gset(n::G__parts_that_hurt, rt::def(&SIG__parts_that_hurt, vec![], self::_parts_that_hurt));
    rt::gset(n::G__where_a_state_stands, rt::def(&SIG__where_a_state_stands, vec![V::Undef, V::Undef, V::Undef, V::None], self::_where_a_state_stands));
    rt::gset(n::G_CAUSES_A_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 320))?], &[])?);
    rt::gset(n::G_OBJECT_PRONOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 321))?], &[])?);
    rt::gset(n::G_PHRASE_MEASURES, rt::b(B::frozenset, &[rt::split(rt::k(K + 322))?], &[])?);
    rt::gset(n::G_TIMES_A_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 323))?], &[])?);
    rt::gset(n::G_AFTER_A_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 324))?], &[])?);
    rt::gset(n::G__ends_a_state, rt::def(&SIG__ends_a_state, vec![V::Undef, V::Bool(false)], self::_ends_a_state));
    rt::gset(n::G__opens_a_state, rt::def(&SIG__opens_a_state, vec![], self::_opens_a_state));
    rt::gset(n::G__a_measure_spelt_wrong, rt::def(&SIG__a_measure_spelt_wrong, vec![], self::_a_measure_spelt_wrong));
    rt::gset(n::G__measures_a_state, rt::def(&SIG__measures_a_state, vec![V::Undef, V::Bool(false)], self::_measures_a_state));
    rt::gset(n::G__a_letter_typed_twice, rt::def(&SIG__a_letter_typed_twice, vec![], self::_a_letter_typed_twice));
    rt::gset(n::G_INTRODUCING_A_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 325))?], &[])?);
    rt::gset(n::G_INTRODUCING_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 326 /* here from */))?], &[])?);
    rt::gset(n::G__an_introduction, rt::def(&SIG__an_introduction, vec![V::Undef, V::Undef, V::Undef, V::None, V::None], self::_an_introduction));
    rt::gset(n::G_STATES_OF_A_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 327))?], &[])?);
    rt::gset(n::G__a_letter_wrong_in_a_state, rt::def(&SIG__a_letter_wrong_in_a_state, vec![], self::_a_letter_wrong_in_a_state));
    rt::gset(n::G__a_letter_apart, rt::def(&SIG__a_letter_apart, vec![], self::_a_letter_apart));
    rt::gset(n::G__near_a_feeling, rt::def(&SIG__near_a_feeling, vec![V::Undef, V::None, V::None, V::None, V::Bool(false), V::None, V::None], self::_near_a_feeling));
    rt::gset(n::G__a_consonant_left_out_of_an_ing_word, rt::def(&SIG__a_consonant_left_out_of_an_ing_word, vec![], self::_a_consonant_left_out_of_an_ing_word));
    rt::gset(n::G__the_state_is_the_whole_frame, rt::def(&SIG__the_state_is_the_whole_frame, vec![V::Undef, V::Undef, V::None], self::_the_state_is_the_whole_frame));
    rt::gset(n::G_the_feeling_two_letters_are_gone_from, rt::def(&SIG_the_feeling_two_letters_are_gone_from, vec![], self::the_feeling_two_letters_are_gone_from));
    rt::gset(n::G__two_letters_out, rt::def(&SIG__two_letters_out, vec![], self::_two_letters_out));
    rt::gset(n::G__feeling_without_its_ending, rt::def(&SIG__feeling_without_its_ending, vec![], self::_feeling_without_its_ending));
    rt::gset(n::G_reads_as_a_feeling, rt::def(&SIG_reads_as_a_feeling, vec![], self::reads_as_a_feeling));
    rt::gset(n::G__a_vowel_left_out_of_a_state, rt::def(&SIG__a_vowel_left_out_of_a_state, vec![], self::_a_vowel_left_out_of_a_state));
    rt::gset(n::G__one_vowel_less, rt::def(&SIG__one_vowel_less, vec![], self::_one_vowel_less));
    rt::gset(n::G_reads_as_a_sound, rt::def(&SIG_reads_as_a_sound, vec![], self::reads_as_a_sound));
    rt::gset(n::G_repaired_tokens, rt::def(&SIG_repaired_tokens, vec![], self::repaired_tokens));
    rt::gset(n::G_spelled, rt::def(&SIG_spelled, vec![], self::spelled));
    rt::gset(n::G__unsays_the_word, rt::def(&SIG__unsays_the_word, vec![], self::_unsays_the_word));
    rt::gset(n::G__a_word_of_the_bots, rt::def(&SIG__a_word_of_the_bots, vec![], self::_a_word_of_the_bots));
    rt::gset(n::G_fix_typo, rt::def(&SIG_fix_typo, vec![], self::fix_typo));
    rt::gset(n::G_OPENERS, rt::b(B::frozenset, &[rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_OPENERS, "OPENERS")?)?], &[])?);
    rt::gset(n::G_WH_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 328 /* what why when where who which whose how */))?], &[])?);
    rt::gset(n::G__slip, rt::def(&SIG__slip, vec![], self::_slip));
    rt::gset(n::G_fix_opener, rt::def(&SIG_fix_opener, vec![], self::fix_opener));
    rt::gset(n::G__plain_word, rt::def(&SIG__plain_word, vec![], self::_plain_word));
    rt::gset(n::G__repair_openers, rt::def(&SIG__repair_openers, vec![], self::_repair_openers));
    rt::gset(n::G__four_spells_for, rt::def(&SIG__four_spells_for, vec![], self::_four_spells_for));
    rt::gset(n::G__collapse, rt::def(&SIG__collapse, vec![], self::_collapse));
    rt::gset(n::G__apostrophe, rt::def(&SIG__apostrophe, vec![], self::_apostrophe));
    rt::gset(n::G_DIGIT_WORDS, rt::b(B::dict, &[rt::b(B::zip, &[rt::k(K + 329 /* 0123456789 */).clone(), rt::split(rt::k(K + 330 /* zero one two three four five six seven eight nine */))?], &[])?], &[])?);
    let _ = rt::method(&rt::g_checked(n::G_DIGIT_WORDS, "DIGIT_WORDS")?, "update", &[{ let mut d712 = rt::Dict::default();
    for x713 in rt::iter(&rt::b(B::zip, &[rt::b(B::range, &[V::Int(10), V::Int(21)], &[])?, rt::split(rt::k(K + 331))?], &[])?)? {
    let u714 = rt::unpack(&x713, 2)?;
    let v_n = u714[0].clone();
    let v_w = u714[1].clone();
    let (a712, b712) = (rt::str(&v_n), v_w.clone());
    rt::dict_put(&mut d712, a712, b712)?;
    }
V::dict(d712) }], &[])?;
    rt::gset(n::G_BEFORE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 332))?], &[])?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_BEFORE_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 333))?], &[])?);
    rt::gset(n::G_FOR_A, rt::b(B::frozenset, &[rt::split(rt::k(K + 334))?], &[])?);
    rt::gset(n::G_FOR_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 335))?], &[])?);
    rt::gset(n::G_FOR_MEAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 336))?], &[])?);
    rt::gset(n::G_BE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 337 /* am is are was were */))?], &[])?);
    rt::gset(n::G_TOO_A, rt::b(B::frozenset, &[rt::split(rt::k(K + 338))?], &[])?);
    rt::gset(n::G_TOO_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 339 /* me you us him her them i we they it */))?], &[])?);
    rt::gset(n::G_TO_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 340 /* up down over back out round through along */))?], &[])?);
    rt::gset(n::G_A_NEGATION_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 32 /* not */))?], &[])?);
    rt::gset(n::G_TOO_A_GRADED, rt::bit_or(&rt::g_checked(n::G_TOO_A, "TOO_A")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 341))?], &[])?)?);
    rt::gset(n::G_OPERATORS, rt::b(B::frozenset, &[rt::split(rt::k(K + 342 /* x * / + - plus minus times divided squared */))?], &[])?);
    rt::gset(n::G_COUNTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 343 /* a an per each */))?], &[])?);
    rt::gset(n::G_COUNT_UNITS, rt::b(B::frozenset, &[rt::split(rt::k(K + 344))?], &[])?);
    rt::gset(n::G_COMPOUND_HEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 345 /* bed class bay birth seat */))?], &[])?);
    rt::gset(n::G_COMPOUND_TAILS, rt::b(B::frozenset, &[rt::split(rt::k(K + 346))?], &[])?);
    rt::gset(n::G_NOT_COUNTED_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 347))?], &[])?);
    rt::gset(n::G_NOT_A_COMPOUND_HEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 348))?], &[])?);
    rt::gset(n::G_NOT_A_COMPOUND_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 349))?], &[])?);
    rt::gset(n::G__counts_a_compound, rt::def(&SIG__counts_a_compound, vec![], self::_counts_a_compound));
    rt::gset(n::G_A_LABEL_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 350))?], &[])?);
    rt::gset(n::G_NUMBERS_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 351))?], &[])?);
    rt::gset(n::G__counts_a_thing, rt::def(&SIG__counts_a_thing, vec![], self::_counts_a_thing));
    rt::gset(n::G__digit_word, rt::def(&SIG__digit_word, vec![V::Undef, V::Undef, V::Undef, V::None], self::_digit_word));
    rt::gset(n::G_REPEAT_ONCE, rt::b(B::frozenset, &[rt::split(rt::k(K + 352))?], &[])?);
    rt::gset(n::G_REPEAT_ONCE_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 353 /* i you we they he she it u */))?], &[])?);
    rt::gset(n::G__once_only, rt::def(&SIG__once_only, vec![], self::_once_only));
    rt::gset(n::G_AUX_OPENS, rt::b(B::frozenset, &[rt::split(rt::k(K + 354 /* am is are was were have has had been */))?], &[])?);
    rt::gset(n::G_DROPPED_SUBJECT_AUX, rt::b(B::frozenset, &[rt::split(rt::k(K + 355 /* am was have */))?], &[])?);
    rt::gset(n::G__SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 356))?], &[])?);
    rt::gset(n::G__PREDICATE_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 357))?], &[])?);
    rt::gset(n::G__A_STATE_OF_THE_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 358))?], &[])?);
    rt::gset(n::G__SUBJECTLESS_AUX, rt::b(B::frozenset, &[rt::split(rt::k(K + 359 /* am was were */))?], &[])?);
    rt::gset(n::G__STATE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 360))?], &[])?);
    rt::gset(n::G__STATE_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 361))?], &[])?);
    rt::gset(n::G__SUBJECTLESS_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 362 /* am was */))?], &[])?);
    rt::gset(n::G__HAVE_NEGATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 363 /* no none nothing */))?], &[])?);
    rt::gset(n::G__HAVE_PARTICIPLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 364 /* got had been seen made taken spent */))?], &[])?);
    rt::gset(n::G__HAVE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 365 /* a an the my our his her their your some this that */))?], &[])?);
    rt::gset(n::G__HAVE_ASKING, rt::b(B::frozenset, &[rt::split(rt::k(K + 366 /* minute moment sec second mo chance word */))?], &[])?);
    rt::gset(n::G__AFTER_PARTICIPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 367))?], &[])?);
    rt::gset(n::G_opens_without_subject, rt::def(&SIG_opens_without_subject, vec![], self::opens_without_subject));
    rt::gset(n::G__only_leaders_before, rt::def(&SIG__only_leaders_before, vec![], self::_only_leaders_before));
    rt::gset(n::G__lookahead, rt::def(&SIG__lookahead, vec![V::Undef, V::Undef, V::Int(3)], self::_lookahead));
    rt::gset(n::G_subject_missing, rt::def(&SIG_subject_missing, vec![], self::subject_missing));
    rt::gset(n::G__opener_is, rt::def(&SIG__opener_is, vec![], self::_opener_is));
    rt::gset(n::G_CAUSE_A_SUBJECT_FOLLOWS, rt::b(B::frozenset, &[rt::split(rt::k(K + 368))?], &[])?);
    rt::gset(n::G_CAUSE_A_CLAUSE_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 369))?], &[])?);
    rt::gset(n::G_CAUSE_BEFORE_A_NOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 370))?], &[])?);
    rt::gset(n::G_CAUSE_BEFORE_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 371))?], &[])?);
    rt::gset(n::G_CAUSE_A_DEMONSTRATIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 372 /* this that these those */))?], &[])?);
    rt::gset(n::G__cause_in_place_is_the_verb, rt::def(&SIG__cause_in_place_is_the_verb, vec![V::Undef, V::Undef, V::None], self::_cause_in_place_is_the_verb));
    rt::gset(n::G__token, rt::def(&SIG__token, vec![V::Undef, V::Undef, V::None, V::None, V::None, V::Bool(false), V::None, V::None], self::_token));
    rt::gset(n::G_ONE_WORD_FOODS, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 373 /* (?<![a-z])chick pea(?![a-z]) */), &V::Int(0))?, rt::k(K + 374 /* chickpea */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 375 /* (?<![a-z])chick peas(?![a-z]) */), &V::Int(0))?, rt::k(K + 376 /* chickpeas */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 377 /* (?<![a-z])sweet corn(?![a-z]) */), &V::Int(0))?, rt::k(K + 378 /* sweetcorn */).clone()])]));
    rt::gset(n::G__one_word_food, rt::def(&SIG__one_word_food, vec![], self::_one_word_food));
    rt::gset(n::G_JOINED_WORDS, rt::pattern(&rt::rem(rt::k(K + 379 /* (?<![a-z])(?:%s)(?![a-z]) */), &rt::method(rt::k(K + 59 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::understanding::lexicon::n::G_JOINED_WORDS, "JOINED_WORDS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, &V::Int(0))?);
    rt::gset(n::G__joined_words, rt::def(&SIG__joined_words, vec![], self::_joined_words));
    rt::gset(n::G__z_for_s, rt::def(&SIG__z_for_s, vec![], self::_z_for_s));
    rt::gset(n::G__ache_for_aike, rt::def(&SIG__ache_for_aike, vec![], self::_ache_for_aike));
    rt::gset(n::G_SPLIT_CONTRACTION, rt::pattern(rt::k(K + 380), &V::Int(2))?);
    rt::gset(n::G_SPLIT_NOT, rt::pattern(rt::k(K + 381 /* \\b([a-z]{2,}n)\\s+t\\b(?=\\s|[.,!?;:)]|$) */), &V::Int(2))?);
    rt::gset(n::G_NOT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 382))?], &[])?);
    rt::gset(n::G__a_contraction_typed_with_a_space, rt::def(&SIG__a_contraction_typed_with_a_space, vec![], self::_a_contraction_typed_with_a_space));
    rt::gset(n::G_UP_TOO_ASKS, rt::pattern(rt::k(K + 383), &V::Int(0))?);
    rt::gset(n::G_HEART_MEASURES, rt::split(rt::k(K + 384))?);
    rt::gset(n::G_HEART_FEELINGS, rt::k(K + 385).clone());
    rt::gset(n::G_HEART_SAID_AS_A_FEELING, V::tuple({ let mut l715: Vec<V> = Vec::new();
    for x716 in rt::iter(&rt::g_checked(n::G_HEART_FEELINGS, "HEART_FEELINGS")?)? {
    let u717 = rt::unpack(&x716, 2)?;
    let v_feeling = u717[0].clone();
    let v_states = u717[1].clone();
    l715.push(V::tuple(vec![rt::pattern(&rt::rem(rt::k(K + 386), &V::tuple(vec![rt::join(rt::k(K + 59 /* | */), { let mut l718: Vec<V> = Vec::new();
    for x719 in rt::iter(&rt::g_checked(n::G_HEART_MEASURES, "HEART_MEASURES")?)? {
    let v_word = x719;
    l718.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l718 })?, rt::join(rt::k(K + 59 /* | */), { let mut l720: Vec<V> = Vec::new();
    for x721 in rt::iter(&v_states)? {
    let v_word = x721;
    l720.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l720 })?]))?, &V::Int(0))?, rt::add(&rt::add(rt::k(K + 387 /*  i am  */), &v_feeling)?, rt::k(K + 4 /*   */))?]));
    }
l715 }));
    rt::gset(n::G_SAID_AS_A_FEELING, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 388 /* (?<![a-z0-9])broken[\\s-]?hearted(?![a-z0-9]) */), &V::Int(0))?, rt::k(K + 389 /*  heartbroken  */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 390 /* (?<![a-z0-9])broken[\\s-]?heart(?![a-z0-9]) */), &V::Int(0))?, rt::k(K + 389 /*  heartbroken  */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 391 /* (?<![a-z0-9])heart[\\s-]?broken(?![a-z0-9]) */), &V::Int(0))?, rt::k(K + 389 /*  heartbroken  */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 392), &V::Int(0))?, rt::k(K + 393 /*  i am sad  */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 394), &V::Int(0))?, rt::k(K + 395 /*  i am nervous  */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 396), &V::Int(0))?, rt::k(K + 393 /*  i am sad  */).clone()])]));
    rt::gset(n::G_SAID_IT, rt::pattern(rt::k(K + 397), &V::Int(0))?);
    rt::gset(n::G__the_ask_said_plainer, rt::def(&SIG__the_ask_said_plainer, vec![], self::_the_ask_said_plainer));
    rt::gset(n::G__A_CLOSING_WORD, rt::method(rt::k(K + 59 /* | */), "join", &[rt::b(B::sorted, &[rt::generator({ let mut l722: Vec<V> = Vec::new();
    for x723 in rt::iter(&rt::g_checked(n::G_ME_FOR_MY_CLOSES, "ME_FOR_MY_CLOSES")?)? {
    let v_word = x723;
    l722.push(rt::b(B::re_escape, &[v_word.clone()], &[])?);
    }
l722 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?);
    rt::gset(n::G__A_HEAD_IN_THE_IDIOM, rt::pattern(rt::k(K + 398 /* (?<![a-z0-9])me head(?=\\s+in(?![a-z0-9])) */), &V::Int(0))?);
    rt::gset(n::G__A_CLIPPED_HEAD, rt::pattern(&rt::add(&rt::add(rt::k(K + 399 /* (?<![a-z0-9])(?:me|my) (?:ed|ead)(?!s?(?:[a-z0-9]))(?=\\s+(?: */), &rt::g_checked(n::G__A_CLOSING_WORD, "_A_CLOSING_WORD")?)?, rt::k(K + 400 /* )(?![a-z0-9])|\\s*$|\\s*[,.;:!?]) */))?, &V::Int(0))?);
    rt::gset(n::G__me_for_my_pass, rt::def(&SIG__me_for_my_pass, vec![], self::_me_for_my_pass));
    rt::gset(n::G__phrase_pass, rt::def(&SIG__phrase_pass, vec![], self::_phrase_pass));
    rt::gset(n::G_PUNCT_BREAK, rt::pattern(rt::k(K + 401 /* \\s*[,;:!?]\\s* */), &V::Int(0))?);
    rt::gset(n::G_SENTENCE_END, rt::pattern(rt::k(K + 402 /* (?<=[a-z0-9]{2})\\.(?=\\s|$) */), &V::Int(0))?);
    rt::gset(n::G_TOKEN, rt::pattern(&rt::add(&rt::g_checked(n::G__MEASURE, "_MEASURE")?, rt::k(K + 403 /* |\\| */))?, &V::Int(0))?);
    rt::gset(n::G_THOUSANDS, rt::pattern(rt::k(K + 404 /* (\\d),(?=\\d\\d\\d\\b) */), &V::Int(0))?);
    rt::gset(n::G_THOUSANDS_SAID_WITH_A_SPACE, rt::pattern(rt::k(K + 405 /* (?<!\\d)(?<!\\d{4} )(\\d{1,3})((?:[ \\u00a0]\\d{3})+)(?!\\d) */), &V::Int(0))?);
    rt::gset(n::G_CURRENCY_SIGNS, rt::k(K + 406).clone());
    rt::gset(n::G_CURRENCY_SIGN, rt::pattern(rt::k(K + 407 /* ([\\u00a3$\\u20ac])\\s*(\\d+(?:[.,]\\d+)*)\\s*([km])?(?![\\w]) */), &V::Int(2))?);
    rt::gset(n::G_CURRENCY_FACTOR, rt::k(K + 408).clone());
    rt::gset(n::G__the_figure, rt::def(&SIG__the_figure, vec![], self::_the_figure));
    rt::gset(n::G__a_sign_is_a_word, rt::def(&SIG__a_sign_is_a_word, vec![], self::_a_sign_is_a_word));
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 409))?], &[])?);
    rt::gset(n::G_AFTER_A_THING, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_BE_WORDS, "BE_WORDS")?, &rt::g_checked(n::G_AUX_WORDS, "AUX_WORDS")?)?, &rt::g_checked(n::G_REPORTING, "REPORTING")?)?, &rt::b(B::frozenset, &[rt::g_checked(n::G_DIGIT_WORDS, "DIGIT_WORDS")?], &[])?)?);
    rt::gset(n::G_BEFORE_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 410))?], &[])?);
    rt::gset(n::G_BEFORE_A_PREPOSITION, rt::b(B::frozenset, &[rt::split(rt::k(K + 411))?], &[])?);
    rt::gset(n::G_NOT_A_THING_ENDING, rt::k(K + 412).clone());
    rt::gset(n::G_LONG_ENOUGH_TO_BE_A_VERB, rt::k(K + 413).clone());
    rt::gset(n::G_ING_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 414))?], &[])?);
    rt::gset(n::G_DOING_NOT_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 415))?], &[])?);
    rt::gset(n::G__is_doing_something, rt::def(&SIG__is_doing_something, vec![], self::_is_doing_something));
    rt::gset(n::G_KIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 416))?], &[])?);
    rt::gset(n::G_NOT_A_THING_AFTER, rt::bit_or(&rt::g_checked(n::G_NOT_A_THING, "NOT_A_THING")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 417))?], &[])?)?);
    rt::gset(n::G_TIME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 418))?], &[])?);
    rt::gset(n::G_PLACE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 419))?], &[])?);
    rt::gset(n::G_NOT_A_THING_PAIR, rt::b(B::frozenset, &[rt::k(K + 420).clone()], &[])?);
    rt::gset(n::G_OWNING_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 421))?], &[])?);
    rt::gset(n::G_ASKS_WHOSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 422 /* where wheres what whats wher whers wer wers */))?], &[])?);
    rt::gset(n::G_possessive_me, rt::def(&SIG_possessive_me, vec![], self::possessive_me));
    rt::gset(n::G_SUN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 423))?], &[])?);
    rt::gset(n::G_OWNING_A_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 424 /* my our their your his her me */))?], &[])?);
    rt::gset(n::G_SON_VERBS, rt::bit_or(&rt::g_checked(n::G_AUX_WORDS, "AUX_WORDS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 425))?], &[])?)?);
    rt::gset(n::G_a_son_not_the_sun, rt::def(&SIG_a_son_not_the_sun, vec![], self::a_son_not_the_sun));
    rt::gset(n::G_LOOSE_FOR_LOSE, rt::k(K + 426).clone());
    rt::gset(n::G_THE_LOSING, rt::b(B::frozenset, &[rt::split(rt::k(K + 427))?], &[])?);
    rt::gset(n::G_BEFORE_THE_LOSING, rt::b(B::frozenset, &[rt::split(rt::k(K + 428))?], &[])?);
    rt::gset(n::G_A_PART_THE_PAIN_IS_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 429))?], &[])?);
    rt::gset(n::G_A_GLASS_OR_A_PAN, rt::b(B::frozenset, &[rt::split(rt::k(K + 430))?], &[])?);
    rt::gset(n::G_A_PART_A_PERSON_OWNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 431))?], &[])?);
    rt::gset(n::G_A_PAIN_WORD, rt::k(K + 432).clone());
    rt::gset(n::G_A_KEEPING_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 433))?], &[])?);
    rt::gset(n::G_THE_HEART_SAID_THE_OTHER_WAY, rt::b(B::frozenset, &[rt::split(rt::k(K + 434))?], &[])?);
    rt::gset(n::G_A_CHOKE_SAID_THE_OTHER_WAY, rt::b(B::frozenset, &[rt::split(rt::k(K + 435))?], &[])?);
    rt::gset(n::G_A_THING_WORN, rt::b(B::frozenset, &[rt::split(rt::k(K + 436))?], &[])?);
    rt::gset(n::G_A_STATE_YOU_CAN_FEEL, rt::b(B::frozenset, &[rt::split(rt::k(K + 437))?], &[])?);
    rt::gset(n::G_A_COPULA, rt::b(B::frozenset, &[rt::split(rt::k(K + 438))?], &[])?);
    rt::gset(n::G_BEFORE_A_JOB, rt::b(B::frozenset, &[rt::k(K + 439).clone()], &[])?);
    rt::gset(n::G_A_JOB, rt::b(B::frozenset, &[rt::split(rt::k(K + 440))?], &[])?);
    rt::gset(n::G_A_TIME_TO_LEAVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 441))?], &[])?);
    rt::gset(n::G__a_slip_that_is_a_word, rt::def(&SIG__a_slip_that_is_a_word, vec![], self::_a_slip_that_is_a_word));
    rt::gset(n::G_loose_is_lose, rt::def(&SIG_loose_is_lose, vec![], self::loose_is_lose));
    rt::gset(n::G_DIGIT_AS_WORD, rt::k(K + 442).clone());
    rt::gset(n::G_MOTION_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 443))?], &[])?);
    rt::gset(n::G_DEMONSTRATIVE, rt::b(B::frozenset, &[rt::k(K + 444).clone()], &[])?);
    rt::gset(n::G_A_PERIOD_FOLLOWS, rt::b(B::frozenset, &[rt::split(rt::k(K + 445))?], &[])?);
    rt::gset(n::G_A_WORD_CAN_FOLLOW, rt::b(B::frozenset, &[rt::k(K + 446).clone()], &[])?);
    rt::gset(n::G_KNOW_SUBJECT, rt::b(B::frozenset, &[rt::k(K + 447).clone()], &[])?);
    rt::gset(n::G_NOT_BEFORE_KNOW, rt::b(B::frozenset, &[rt::k(K + 448).clone()], &[])?);
    rt::gset(n::G_A_VERB_CAN_FOLLOW, rt::b(B::frozenset, &[rt::k(K + 449).clone()], &[])?);
    rt::gset(n::G_BE_FORMS, rt::b(B::frozenset, &[rt::split(rt::k(K + 337 /* am is are was were */))?], &[])?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_HAVE_FORMS, rt::b(B::frozenset, &[rt::split(rt::k(K + 450 /* have has had having */))?], &[])?);
    rt::gset(n::G_MODAL_FORMS, rt::b(B::frozenset, &[rt::split(rt::k(K + 451 /* could would should must might may ought shall will can */))?], &[])?);
    rt::gset(n::G_LEFT_OFF_CONTRACTION, rt::k(K + 452).clone());
    rt::gset(n::G_CONTRACTION_NEXT, rt::bit_or(&rt::g_checked(n::G_BEFORE_VERB, "BEFORE_VERB")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 453))?], &[])?)?);
    rt::gset(n::G_PLURAL_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 454 /* i you we they */))?], &[])?);
    rt::gset(n::G_THIRD_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 455 /* he she it */))?], &[])?);
    rt::gset(n::G_PERSON_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 456))?], &[])?);
    rt::gset(n::G_PERSON_PREPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 457))?], &[])?);
    rt::gset(n::G_HOW_FOLLOWS, rt::b(B::frozenset, &[rt::split(rt::k(K + 458))?], &[])?);
    rt::gset(n::G_BEEN_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 459))?], &[])?);
    rt::gset(n::G_BEEN_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 460))?], &[])?);
    rt::gset(n::G_THING_POSSESSIVES, rt::b(B::frozenset, &[rt::split(rt::k(K + 461 /* my our your his her their its */))?], &[])?);
    rt::gset(n::G_IN_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 462))?], &[])?);
    rt::gset(n::G_BIN_CONTAINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 463))?], &[])?);
    rt::gset(n::G__the_thing_has_been, rt::def(&SIG__the_thing_has_been, vec![], self::_the_thing_has_been));
    rt::gset(n::G__is_person, rt::def(&SIG__is_person, vec![], self::_is_person));
    rt::gset(n::G__plain_chat, rt::def(&SIG__plain_chat, vec![], self::_plain_chat));
    rt::gset(n::G__spells_a_helper, rt::def(&SIG__spells_a_helper, vec![], self::_spells_a_helper));
    rt::gset(n::G__is_be, rt::def(&SIG__is_be, vec![], self::_is_be));
    rt::gset(n::G_IRREGULAR_PARTICIPLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 464))?], &[])?);
    rt::gset(n::G__is_participle, rt::def(&SIG__is_participle, vec![], self::_is_participle));
    rt::gset(n::G_KIN_SINGULAR, rt::k(K + 465).clone());
    rt::gset(n::G_KIN_HAS, rt::b(B::frozenset, &[rt::split(rt::k(K + 466 /* got had been gone */))?], &[])?);
    rt::gset(n::G_KIN_IS, rt::b(B::frozenset, &[rt::split(rt::k(K + 467))?], &[])?);
    rt::gset(n::G_KIN_FILLERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 468))?], &[])?);
    rt::gset(n::G_CAN_FOLLOW_A_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 469))?], &[])?);
    rt::gset(n::G__a_gerund_reads_as_a_verb, rt::def(&SIG__a_gerund_reads_as_a_verb, vec![], self::_a_gerund_reads_as_a_verb));
    rt::gset(n::G__kin_needs_a_helper, rt::def(&SIG__kin_needs_a_helper, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::None], self::_kin_needs_a_helper));
    rt::gset(n::G_FAMILY_SHRT, rt::k(K + 470).clone());
    rt::gset(n::G_SHRT_THINGS, { let mut d724 = rt::Dict::default();
rt::dict_put(&mut d724, rt::k(K + 471 /* ds */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 472))?], &[])?)?;
rt::dict_put(&mut d724, rt::k(K + 473 /* dd */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 474))?], &[])?)?;
V::dict(d724) });
    rt::gset(n::G_POSSESSIVES, rt::b(B::frozenset, &[rt::split(rt::k(K + 475 /* my your his her our their ur me mums dads sons daughters */))?], &[])?);
    rt::gset(n::G__family_short, rt::def(&SIG__family_short, vec![], self::_family_short));
    rt::gset(n::G_PERIOD_COUNTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 476 /* week weeks month months year years hour hours minute minutes */))?], &[])?);
    rt::gset(n::G_CLIPPED_UNITS, rt::k(K + 477).clone());
    rt::gset(n::G_CLIPPED_THINGS, rt::k(K + 478).clone());
    rt::gset(n::G_THING_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 479))?], &[])?);
    rt::gset(n::G_THING_JOIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 480 /* and but so though although because when if then */))?], &[])?);
    rt::gset(n::G_THING_PLACE_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 481 /* in on at */))?], &[])?);
    rt::gset(n::G_THING_DETERMINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 482))?], &[])?);
    rt::gset(n::G_THING_PLACE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 483 /* a an the my our your his her their its this these those that */))?], &[])?);
    rt::gset(n::G_THING_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 484))?], &[])?);
    rt::gset(n::G_A_COUNT, rt::b(B::frozenset, &[rt::split(rt::k(K + 485))?], &[])?);
    rt::gset(n::G__counts_a_period, rt::def(&SIG__counts_a_period, vec![], self::_counts_a_period));
    rt::gset(n::G__is_a_count, rt::def(&SIG__is_a_count, vec![], self::_is_a_count));
    rt::gset(n::G_A_PARTS_OF_A_PERIOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 486 /* next last this every each per past coming previous\n    whole */))?], &[])?);
    rt::gset(n::G_HR_IS_THE_DEPARTMENT_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 487))?], &[])?);
    rt::gset(n::G__hr_is_the_department, rt::def(&SIG__hr_is_the_department, vec![], self::_hr_is_the_department));
    rt::gset(n::G__says_one, rt::def(&SIG__says_one, vec![], self::_says_one));
    rt::gset(n::G_NOT_BEFORE_A_NOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 488))?], &[])?);
    rt::gset(n::G__is_a_thing_here, rt::def(&SIG__is_a_thing_here, vec![V::Undef, V::Undef, V::None], self::_is_a_thing_here));
    rt::gset(n::G__clipped_thing, rt::def(&SIG__clipped_thing, vec![], self::_clipped_thing));
    rt::gset(n::G__is_before_a_noun, rt::def(&SIG__is_before_a_noun, vec![], self::_is_before_a_noun));
    rt::gset(n::G__is_said_of_a_person, rt::def(&SIG__is_said_of_a_person, vec![], self::_is_said_of_a_person));
    rt::gset(n::G__is_possessive, rt::def(&SIG__is_possessive, vec![], self::_is_possessive));
    rt::gset(n::G_A_FEELING_CAN_BE_FOLLOWED, rt::b(B::frozenset, &[rt::split(rt::k(K + 489))?], &[])?);
    rt::gset(n::G_BEFORE_A_FEELING, rt::b(B::frozenset, &[rt::split(rt::k(K + 490))?], &[])?);
    rt::gset(n::G__sounds_like_a_feeling, rt::def(&SIG__sounds_like_a_feeling, vec![V::Undef, V::Undef, V::Undef, V::None], self::_sounds_like_a_feeling));
    rt::gset(n::G_AINT_FORMS, rt::b(B::frozenset, &[rt::k(K + 491).clone()], &[])?);
    rt::gset(n::G_HAS_SUBJECT, rt::bit_or(&rt::g_checked(n::G_THIRD_PERSON, "THIRD_PERSON")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 492 /* this that there everyone somebody someone nobody */))?], &[])?)?);
    rt::gset(n::G_AINT_PLURAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 493 /* you we they ye these those */))?], &[])?);
    rt::gset(n::G_MISSING_E_AFTER, rt::b(B::frozenset, &[rt::k(K + 494 /* ktvpsmfgxzcjq */).clone()], &[])?);
    rt::gset(n::G_PAST_AS_PARTICIPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 495))?], &[])?);
    rt::gset(n::G_HV_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 496 /* i we you they u ye */))?], &[])?);
    rt::gset(n::G_HV_HELPERS, rt::bit_or(&rt::g_checked(n::G_MODAL_FORMS, "MODAL_FORMS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 497 /* to do does did not */))?], &[])?)?);
    rt::gset(n::G_FIRST_PERSON_BE, rt::b(B::frozenset, &[rt::k(K + 498).clone()], &[])?);
    rt::gset(n::G_AMOUNT_BEFORE_A_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 499))?], &[])?);
    rt::gset(n::G_BE_BEFORE_A_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 500 /* im i'm i’m m am i been being feel feels feeling feelin felt */))?], &[])?);
    rt::gset(n::G_THIRD_PERSON_BE, rt::b(B::frozenset, &[rt::split(rt::k(K + 501))?], &[])?);
    rt::gset(n::G_BARE_TO, rt::b(B::frozenset, &[rt::k(K + 502).clone()], &[])?);
    rt::gset(n::G_DETERMINER_IN_FRONT, rt::b(B::frozenset, &[rt::split(rt::k(K + 503))?], &[])?);
    rt::gset(n::G_POSSESSIVE_IN_FRONT, rt::b(B::frozenset, &[rt::split(rt::k(K + 504 /* my your his her its our their */))?], &[])?);
    rt::gset(n::G_AFTER_A_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 505))?], &[])?);
    rt::gset(n::G_A_STATE_THEN_A_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 506))?], &[])?);
    rt::gset(n::G__WERE_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 507))?], &[])?);
    rt::gset(n::G__WERE_ARE, rt::b(B::frozenset, &[rt::split(rt::k(K + 508 /* gonna gunna */))?], &[])?);
    rt::gset(n::G__WERE_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 509))?], &[])?);
    rt::gset(n::G__AFTER_A_DOING, rt::b(B::frozenset, &[rt::split(rt::k(K + 510))?], &[])?);
    rt::gset(n::G__WERE_PLACE, rt::b(B::frozenset, &[rt::split(rt::k(K + 511 /* in at near up down out over round around on inside outside */))?], &[])?);
    rt::gset(n::G__WERE_IN_THE_PAST, rt::b(B::frozenset, &[rt::split(rt::k(K + 512))?], &[])?);
    rt::gset(n::G__AFTER_A_LEAD_IN_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 513 /* i you we they he she it them us him her me of */))?], &[])?);
    rt::gset(n::G__WERE_LEAD_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 514))?], &[])?);
    rt::gset(n::G__A_QUESTION_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 515))?], &[])?);
    rt::gset(n::G__were_for_another_word, rt::def(&SIG__were_for_another_word, vec![V::Undef, V::Undef, V::None], self::_were_for_another_word));
    rt::gset(n::G__a_doing, rt::def(&SIG__a_doing, vec![], self::_a_doing));
    rt::gset(n::G_UP_TO_SPELLINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 516 /* wuu2 wu2 wyu2 wuut */))?], &[])?);
    rt::gset(n::G_WHAT_ARE_YOU_SPELLINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 517 /* watcha whatcha wotcha watchu whatchu watchya whatchya */))?], &[])?);
    rt::gset(n::G_WHAT_ARE_YOU_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 518 /* up doing doin do been */))?], &[])?);
    rt::gset(n::G_LETTER_C_IS_SEE, rt::b(B::frozenset, &[rt::split(rt::k(K + 519 /* u ya you yeah yah */))?], &[])?);
    rt::gset(n::G_UP_TO_LEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 520))?], &[])?);
    rt::gset(n::G_UP_TO_TAGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 521))?], &[])?);
    rt::gset(n::G_GLUED_LEFT, rt::b(B::frozenset, &[rt::split(rt::k(K + 522))?], &[])?);
    rt::gset(n::G_GLUED_RIGHT, rt::b(B::frozenset, &[rt::split(rt::k(K + 523))?], &[])?);
    rt::gset(n::G_GLUED_COLLAPSE, rt::k(K + 524).clone());
    rt::gset(n::G_GLUED_DO, rt::b(B::frozenset, &[rt::split(rt::k(K + 525 /* do does did */))?], &[])?);
    rt::gset(n::G_GLUED_AFTER_A_DO, rt::b(B::frozenset, &[rt::split(rt::k(K + 526))?], &[])?);
    rt::gset(n::G__a_doubtful_split, rt::def(&SIG__a_doubtful_split, vec![V::Undef, V::None], self::_a_doubtful_split));
    rt::gset(n::G_I_GLUED, rt::b(B::frozenset, &[rt::split(rt::k(K + 527))?], &[])?);
    rt::gset(n::G_A_PRONOUN_GLUED, rt::k(K + 528).clone());
    rt::gset(n::G_A_PRONOUN_STATE, { let mut d725 = rt::Dict::default();
rt::dict_put(&mut d725, rt::k(K + 164 /* im */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 529))?], &[])?)?;
rt::dict_put(&mut d725, rt::k(K + 530 /* ive */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 531))?], &[])?)?;
V::dict(d725) });
    rt::gset(n::G__PLACES_SAID_WHOLE, rt::k(K + 532).clone());
    rt::gset(n::G__a_place_said_whole, rt::def(&SIG__a_place_said_whole, vec![], self::_a_place_said_whole));
    rt::gset(n::G__a_pronoun_said_together, rt::def(&SIG__a_pronoun_said_together, vec![], self::_a_pronoun_said_together));
    rt::gset(n::G__a_state_typed_onto_im, rt::def(&SIG__a_state_typed_onto_im, vec![], self::_a_state_typed_onto_im));
    rt::gset(n::G__glued_words, rt::def(&SIG__glued_words, vec![V::Undef, V::None], self::_glued_words));
    rt::gset(n::G_MRS_IS_THE_WIFE, rt::pattern(rt::k(K + 533 /* \\b(the|my|our|his|her)\\s+([Mm]rs)\\b\\.?(?!\\s+[A-Z]) */), &V::Int(0))?);
    rt::gset(n::G__the_mrs_is_the_wife, rt::def(&SIG__the_mrs_is_the_wife, vec![], self::_the_mrs_is_the_wife));
    rt::gset(n::G__SUBJECT_SAID, rt::b(B::frozenset, &[rt::k(K + 534).clone()], &[])?);
    rt::gset(n::G__chat_words_said_out, rt::def(&SIG__chat_words_said_out, vec![], self::_chat_words_said_out));
    rt::gset(n::G_HELLO_SAID_SHORT, rt::k(K + 535).clone());
    rt::gset(n::G_HELLO_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 536 /* all everyone everybody guys folks friends there you mate to */))?], &[])?);
    rt::gset(n::G__a_hello_said_short, rt::def(&SIG__a_hello_said_short, vec![], self::_a_hello_said_short));
    rt::gset(n::G__glued_said_apart, rt::def(&SIG__glued_said_apart, vec![], self::_glued_said_apart));
    rt::gset(n::G_RUN_ON_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 537))?], &[])?);
    rt::gset(n::G_RUN_ON_SELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 538))?], &[])?);
    rt::gset(n::G_RUN_ON_MINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 539 /* my your his her our their */))?], &[])?);
    rt::gset(n::G_RUN_ON_WORDS, rt::bit_or(&rt::g_checked(n::G_LEXICON, "LEXICON")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 540))?], &[])?)?);
    rt::gset(n::G_RUN_ON_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 541))?], &[])?);
    rt::gset(n::G_RUN_ON_SELF_LONGEST, V::Int(9));
    rt::gset(n::G_RUN_ON_SHORTEST, V::Int(8));
    rt::gset(n::G_RUN_ON_LAST_PIECES, rt::b(B::frozenset, &[rt::split(rt::k(K + 542 /* ever ether soever */))?], &[])?);
    rt::gset(n::G__said_run_on, rt::def(&SIG__said_run_on, vec![], self::_said_run_on));
    rt::gset(n::G__a_run_and_what_surrounds_it, rt::def(&SIG__a_run_and_what_surrounds_it, vec![], self::_a_run_and_what_surrounds_it));
    rt::gset(n::G__typed_without_spaces, rt::def(&SIG__typed_without_spaces, vec![], self::_typed_without_spaces));
    rt::gset(n::G_APOSTROPHE_TAILS, rt::b(B::frozenset, &[rt::split(rt::k(K + 543 /* m re ve ll d s */))?], &[])?);
    rt::gset(n::G_APOSTROPHE_BASES, rt::b(B::frozenset, &[rt::split(rt::k(K + 544))?], &[])?);
    rt::gset(n::G_APOSTROPHE_NOT, rt::b(B::frozenset, &[rt::k(K + 545).clone()], &[])?);
    rt::gset(n::G__the_said_apart_forms, rt::def(&SIG__the_said_apart_forms, vec![], self::_the_said_apart_forms));
    rt::gset(n::G__the_ways_a_word_is_typed_apart, rt::def(&SIG__the_ways_a_word_is_typed_apart, vec![], self::_the_ways_a_word_is_typed_apart));
    rt::gset(n::G_SAID_APART_FORMS, self::_the_said_apart_forms(&[])?);
    rt::gset(n::G_SAID_APART, rt::pattern(&rt::rem(rt::k(K + 379 /* (?<![a-z])(?:%s)(?![a-z]) */), &rt::join(rt::k(K + 59 /* | */), { let mut l726: Vec<V> = Vec::new();
    for x727 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G_SAID_APART_FORMS, "SAID_APART_FORMS")?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pieces"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pieces = a[0].clone();
    Ok(rt::neg(&rt::b(B::sum, &[rt::generator({ let mut l728: Vec<V> = Vec::new();
    for x729 in rt::iter(&v_pieces)? {
    let v_p = x729;
    l728.push(V::int(rt::len(&v_p)?));
    }
l728 })], &[])?)?)
}) })])?)? {
    let v_pieces = x727;
    l726.push(rt::method(rt::k(K + 546 /* \\s+ */), "join", &[v_pieces.clone()], &[])?);
    }
l726 })?)?, &V::Int(0))?);
    rt::gset(n::G_A_LETTER_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 547))?], &[])?);
    rt::gset(n::G__said_apart, rt::def(&SIG__said_apart, vec![], self::_said_apart));
    rt::gset(n::G_said_apart, rt::def(&SIG_said_apart, vec![], self::said_apart));
    rt::gset(n::G_SOLFEGE, rt::b(B::frozenset, &[rt::split(rt::k(K + 548 /* do re mi fa sol la ti so */))?], &[])?);
    rt::gset(n::G_MI_IS_ME_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 549 /* and n or nor & too either neither also */))?], &[])?);
    rt::gset(n::G_MI_IS_ME_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 550))?], &[])?);
    rt::gset(n::G_MI_IS_A_NAME_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 551 /* the a an this that these those another */))?], &[])?);
    rt::gset(n::G_MI_BACK_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 552))?], &[])?);
    rt::gset(n::G_ILL_GOES_ON, rt::b(B::frozenset, &[rt::split(rt::k(K + 553 /* go take catch */))?], &[])?);
    rt::gset(n::G__ill_is_i_will_going, rt::def(&SIG__ill_is_i_will_going, vec![], self::_ill_is_i_will_going));
    rt::gset(n::G__an_ill_that_is_i_will, rt::def(&SIG__an_ill_that_is_i_will, vec![], self::_an_ill_that_is_i_will));
    rt::gset(n::G__left_off_contraction, rt::def(&SIG__left_off_contraction, vec![], self::_left_off_contraction));
    rt::gset(n::G_ONE_OF_A_KIND, rt::b(B::frozenset, &[rt::split(rt::k(K + 554))?], &[])?);
    rt::gset(n::G_ONE_PART_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 555))?], &[])?);
    rt::gset(n::G__one_of_the_parts, rt::def(&SIG__one_of_the_parts, vec![], self::_one_of_the_parts));
    rt::gset(n::G_VEGGIES_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 556))?], &[])?);
    rt::gset(n::G_WEARS_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 557))?], &[])?);
    rt::gset(n::G__wers_word, rt::def(&SIG__wers_word, vec![], self::_wers_word));
    rt::gset(n::G_SUM_THE_NOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 558))?], &[])?);
    rt::gset(n::G_SUM_STAYS_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 559 /* up it things that this them total */))?], &[])?);
    rt::gset(n::G__sum_word, rt::def(&SIG__sum_word, vec![V::Undef, V::None], self::_sum_word));
    rt::gset(n::G__positional_word, rt::def(&SIG__positional_word, vec![V::Undef, V::Undef, V::Undef, V::None, V::None, V::None], self::_positional_word));
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_YOU_ARE_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 560))?], &[])?);
    rt::gset(n::G__join_chat_digits, rt::def(&SIG__join_chat_digits, vec![], self::_join_chat_digits));
    rt::gset(n::G__SPACED_RUN, rt::pattern(rt::k(K + 561 /* (?<![\\w'])([a-z0-9](?:[ \\t]+[a-z0-9]){2,3})(?![\\w']) */), &V::Int(2))?);
    rt::gset(n::G__said_apart_as_one_word, rt::def(&SIG__said_apart_as_one_word, vec![], self::_said_apart_as_one_word));
    rt::gset(n::G__SPACED_PIECE, rt::pattern(rt::k(K + 562 /* ^[a-z0-9]$ */), &V::Int(0))?);
    rt::gset(n::G__said_apart_as_one, rt::def(&SIG__said_apart_as_one, vec![], self::_said_apart_as_one));
    rt::gset(n::G_DOCS_VISIT, rt::b(B::frozenset, &[rt::split(rt::k(K + 563))?], &[])?);
    rt::gset(n::G_DOCS_PAPER, rt::b(B::frozenset, &[rt::split(rt::k(K + 564))?], &[])?);
    rt::gset(n::G_DOCS_SCREEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 565))?], &[])?);
    rt::gset(n::G_DOCS_ON, rt::b(B::frozenset, &[rt::k(K + 566).clone()], &[])?);
    rt::gset(n::G__docs_on_a_screen, rt::def(&SIG__docs_on_a_screen, vec![], self::_docs_on_a_screen));
    rt::gset(n::G_MEAL_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 567 /* tea dinner supper lunch breakfast brunch snack food */))?], &[])?);
    rt::gset(n::G_FOOD_SLOT_LEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 568 /* for at after before til till until round over about */))?], &[])?);
    rt::gset(n::G_NOT_A_MEAL_TYPO, rt::b(B::frozenset, &[rt::k(K + 569).clone()], &[])?);
    rt::gset(n::G_TIME_AFTER_MEAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 570 /* time tonight tomorrow today now later */))?], &[])?);
    rt::gset(n::G__near_a_meal, rt::def(&SIG__near_a_meal, vec![V::Undef, V::Undef, V::None], self::_near_a_meal));
    rt::gset(n::G__a_meal_word_misspelt, rt::def(&SIG__a_meal_word_misspelt, vec![], self::_a_meal_word_misspelt));
    rt::gset(n::G__docs_doctor, rt::def(&SIG__docs_doctor, vec![], self::_docs_doctor));
    rt::gset(n::G_ONE_RELATION, rt::b(B::frozenset, &[rt::split(rt::k(K + 571))?], &[])?);
    rt::gset(n::G_HAS_FORMS, rt::b(B::frozenset, &[rt::k(K + 572).clone()], &[])?);
    rt::gset(n::G_ONE_RELATION_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 573))?], &[])?);
    rt::gset(n::G_SORE_IN_FRONT, rt::b(B::frozenset, &[rt::split(rt::k(K + 574 /* is are was were been feels feel felt gets get got still */))?], &[])?);
    rt::gset(n::G_SORE_FILLERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 575 /* so very really bit little too pretty quiet that */))?], &[])?);
    rt::gset(n::G_SORE_PARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 576))?], &[])?);
    rt::gset(n::G_a_sor_bit_is_sore, rt::def(&SIG_a_sor_bit_is_sore, vec![], self::a_sor_bit_is_sore));
    rt::gset(n::G__one_relation_says, rt::def(&SIG__one_relation_says, vec![], self::_one_relation_says));
    rt::gset(n::G__ask_start, rt::def(&SIG__ask_start, vec![], self::_ask_start));
    rt::gset(n::G_WH_QUANTIFIERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 577))?], &[])?);
    rt::gset(n::G_NOT_IN_A_QUESTION_PHRASE, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 578))?], &[])?, &rt::g_checked(n::G_WH_QUANTIFIERS, "WH_QUANTIFIERS")?)?);
    rt::gset(n::G_AFTER_AN_INVERTED_AUX, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 579))?], &[])?, &rt::g_checked(n::G_SUBJECT_WORDS, "SUBJECT_WORDS")?)?);
    rt::gset(n::G__a_word_between_the_ask_and_its_aux, rt::def(&SIG__a_word_between_the_ask_and_its_aux, vec![], self::_a_word_between_the_ask_and_its_aux));
    rt::gset(n::G__inverted_ask, rt::def(&SIG__inverted_ask, vec![], self::_inverted_ask));
    rt::gset(n::G__reported, rt::def(&SIG__reported, vec![], self::_reported));
    rt::gset(n::G__split_ask, rt::def(&SIG__split_ask, vec![], self::_split_ask));
    rt::gset(n::G_CLAUSE_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 580))?], &[])?);
    rt::gset(n::G__opens_clause, rt::def(&SIG__opens_clause, vec![], self::_opens_clause));
    rt::gset(n::G_HAS_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 581 /* got been had */))?], &[])?);
    rt::gset(n::G_HAS_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 582 /* she he who */))?], &[])?);
    rt::gset(n::G__says_has, rt::def(&SIG__says_has, vec![], self::_says_has));
    rt::gset(n::G__clauses, rt::def(&SIG__clauses, vec![], self::_clauses));
    rt::gset(n::G_LEADERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 583))?], &[])?);
    rt::gset(n::G_LIKE_STARTS_A_CLAUSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 584))?], &[])?);
    rt::gset(n::G__a_leading_like_is_a_filler, rt::def(&SIG__a_leading_like_is_a_filler, vec![], self::_a_leading_like_is_a_filler));
    rt::gset(n::G_EXCLAIMED_AFTER_A_QUESTION, rt::pattern(rt::k(K + 585), &V::Int(0))?);
    rt::gset(n::G_EXCLAMATION_OPENS, rt::b(B::frozenset, &[rt::split(rt::k(K + 586))?], &[])?);
    rt::gset(n::G_EXCLAMATION_PHRASE, rt::pattern(rt::k(K + 587), &V::Int(0))?);
    rt::gset(n::G__EXCLAMATION_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 588))?], &[])?);
    rt::gset(n::G_without_a_leading_exclamation, rt::def(&SIG_without_a_leading_exclamation, vec![], self::without_a_leading_exclamation));
    rt::gset(n::G__an_exclamation_in_front, rt::def(&SIG__an_exclamation_in_front, vec![], self::_an_exclamation_in_front));
    rt::gset(n::G__an_exclamation_is_not_a_thing, rt::def(&SIG__an_exclamation_is_not_a_thing, vec![], self::_an_exclamation_is_not_a_thing));
    rt::gset(n::G_strip_leaders, rt::def(&SIG_strip_leaders, vec![], self::strip_leaders));
    rt::gset(n::G__LEADER_WORD, rt::pattern(rt::k(K + 589 /* ^\\s*([A-Za-z']+)\\s*[,.;:!\\-\\u2014]*\\s* */), &V::Int(0))?);
    rt::gset(n::G_without_leaders, rt::def(&SIG_without_leaders, vec![], self::without_leaders));
    rt::gset(n::G__PLACE_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 590))?], &[])?);
    rt::gset(n::G__PLACE_LEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 591))?], &[])?);
    rt::gset(n::G__WH_QUESTIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 592 /* what why how when where who whose which */))?], &[])?);
    rt::gset(n::G__clause_stop, rt::def(&SIG__clause_stop, vec![], self::_clause_stop));
    rt::gset(n::G_background_clause, rt::def(&SIG_background_clause, vec![], self::background_clause));
    rt::gset(n::G_REASON_STARTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 593 /* because cause cos cus coz since */))?], &[])?);
    rt::gset(n::G_reason_positions, rt::def(&SIG_reason_positions, vec![], self::reason_positions));
    rt::gset(n::G_background_positions, rt::def(&SIG_background_positions, vec![], self::background_positions));
    rt::gset(n::G__the_measure_clause, rt::def(&SIG__the_measure_clause, vec![], self::_the_measure_clause));
    rt::gset(n::G__asking, rt::def(&SIG__asking, vec![], self::_asking));
    rt::gset(n::G__focus, rt::def(&SIG__focus, vec![], self::_focus));
    rt::gset(n::G_LETTERS, rt::b(B::str_maketrans, &[rt::k(K + 594).clone()], &[])?);
    rt::gset(n::G__unaccent, rt::def(&SIG__unaccent, vec![], self::_unaccent));
    rt::gset(n::G__INTENSIFIER, rt::k(K + 595).clone());
    rt::gset(n::G_WH_INTENSIFIER, rt::pattern(&rt::add(&rt::add(rt::k(K + 596 /* ^\\s*(?: */), &rt::g_checked(n::G__INTENSIFIER, "_INTENSIFIER")?)?, rt::k(K + 597 /* )\\s*$ */))?, &V::Int(0))?);
    rt::gset(n::G_WH_INTENSIFIER_LINE, rt::pattern(&rt::add(&rt::add(rt::k(K + 598 /* (?<![a-z'])\\b(what|why|when|where|who|which|whose|how)\\s+(?: */), &rt::g_checked(n::G__INTENSIFIER, "_INTENSIFIER")?)?, rt::k(K + 599 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_WH_ANY, rt::b(B::frozenset, &[rt::split(rt::k(K + 328 /* what why when where who which whose how */))?], &[])?);
    rt::gset(n::G_intensifier_positions, rt::def(&SIG_intensifier_positions, vec![], self::intensifier_positions));
    rt::gset(n::G__TYPED_SURPRISE, rt::pattern(&rt::add(&rt::add(rt::k(K + 600), &rt::g_checked(n::G__INTENSIFIER, "_INTENSIFIER")?)?, rt::k(K + 601 /* ) */))?, &V::Int(2))?);
    rt::gset(n::G__the_surprise_typed, rt::def(&SIG__the_surprise_typed, vec![], self::_the_surprise_typed));
    rt::gset(n::G__without_the_intensifier, rt::def(&SIG__without_the_intensifier, vec![], self::_without_the_intensifier));
    rt::gset(n::G__A_CLIP, { let mut d730 = rt::Dict::default();
rt::dict_put(&mut d730, rt::k(K + 602 /* mon */).clone(), V::tuple(vec![rt::k(K + 603 /* moon */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 604))?], &[])?]))?;
V::dict(d730) });
    rt::gset(n::G__a_clip_kept_only_with_its_cue, rt::def(&SIG__a_clip_kept_only_with_its_cue, vec![], self::_a_clip_kept_only_with_its_cue));
    rt::gset(n::G__fix_auxiliaries, rt::def(&SIG__fix_auxiliaries, vec![], self::_fix_auxiliaries));
    rt::gset(n::G_TAG_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 605 /* x xx xxx xo xxo xoxo mwah kisses */))?], &[])?);
    rt::gset(n::G_TAG_PLEASE, rt::b(B::frozenset, &[rt::split(rt::k(K + 606 /* please pls plz pls. */))?], &[])?);
    rt::gset(n::G_TAG_THANKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 607 /* thanks thank cheers thx ty ta */))?], &[])?);
    rt::gset(n::G_TAG_QUESTION_LEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 608))?], &[])?);
    rt::gset(n::G_TAG_GUARD_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 609))?], &[])?);
    rt::gset(n::G_CHANGE_OF_SUBJECT, rt::pattern(rt::k(K + 610), &V::Int(0))?);
    rt::gset(n::G__change_of_subject_off, rt::def(&SIG__change_of_subject_off, vec![], self::_change_of_subject_off));
    rt::gset(n::G__without_a_tag_at_the_end, rt::def(&SIG__without_a_tag_at_the_end, vec![], self::_without_a_tag_at_the_end));
    rt::gset(n::G_SPELLING_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 611))?], &[])?);
    rt::gset(n::G_SPELLING_ENDINGS, rt::k(K + 612).clone());
    rt::gset(n::G__spellings_of_one_word, rt::def(&SIG__spellings_of_one_word, vec![], self::_spellings_of_one_word));
    rt::gset(n::G_NAMED_LETTER, rt::pattern(rt::k(K + 613), &V::Int(0))?);
    rt::gset(n::G__names_a_letter_beside_a_slip, rt::def(&SIG__names_a_letter_beside_a_slip, vec![], self::_names_a_letter_beside_a_slip));
    rt::gset(n::G__A_SHORT_WORD_IS_NAMED_BEFORE, rt::b(B::frozenset, &[rt::k(K + 614).clone()], &[])?);
    rt::gset(n::G__A_SHORT_WORD_IS_NAMED_AFTER, rt::b(B::frozenset, &[rt::k(K + 615).clone()], &[])?);
    rt::gset(n::G__a_short_word_named, rt::def(&SIG__a_short_word_named, vec![], self::_a_short_word_named));
    rt::gset(n::G__asks_the_spelling, rt::def(&SIG__asks_the_spelling, vec![], self::_asks_the_spelling));
    rt::gset(n::G_DAY_NAMED, rt::pattern(rt::k(K + 616 /* \\b(birthday|anniversary|wedding)s?\\b */), &V::Int(2))?);
    rt::gset(n::G_OWNER_WITHOUT_THE_DAY, rt::pattern(rt::k(K + 617), &V::Int(2))?);
    rt::gset(n::G_TAIL_OF_A_DAY, rt::b(B::frozenset, &[rt::split(rt::k(K + 618))?], &[])?);
    rt::gset(n::G_CAN_NOT, rt::pattern(rt::k(K + 619 /* \\bcan\\s+not\\b */), &V::Int(0))?);
    rt::gset(n::G__can_not_as_one_word, rt::def(&SIG__can_not_as_one_word, vec![], self::_can_not_as_one_word));
    rt::gset(n::G__the_day_left_out, rt::def(&SIG__the_day_left_out, vec![], self::_the_day_left_out));
    rt::gset(n::G_A_NUMBER_OF_SOMEONES_DAY, rt::pattern(rt::k(K + 620 /* \\b(?:my|our)\\s+([a-z]+\\'?s?)\\s+(\\d+(?:st|nd|rd|th))\\b */), &V::Int(2))?);
    rt::gset(n::G_NOT_MY_OWN_DAY, rt::pattern(rt::k(K + 621), &V::Int(2))?);
    rt::gset(n::G__a_day_named_as_not_mine, rt::def(&SIG__a_day_named_as_not_mine, vec![], self::_a_day_named_as_not_mine));
    rt::gset(n::G__KEEPING_PLACES, rt::b(B::frozenset, &[rt::k(K + 622).clone()], &[])?);
    rt::gset(n::G__KEPT_THINGS, rt::b(B::frozenset, &[rt::k(K + 623).clone()], &[])?);
    rt::gset(n::G__DAY_WORDS, rt::b(B::frozenset, &[rt::k(K + 624).clone()], &[])?);
    rt::gset(n::G__KEPT_ALREADY, rt::b(B::frozenset, &[rt::k(K + 625).clone()], &[])?);
    rt::gset(n::G__SMALL_NUMBERS, rt::b(B::frozenset, &[rt::k(K + 626).clone()], &[])?);
    rt::gset(n::G__NUMBER_SHAPE, rt::pattern(rt::k(K + 627 /* ^\\d{1,3}(?:st|nd|rd|th)?$ */), &V::Int(0))?);
    rt::gset(n::G__a_number, rt::def(&SIG__a_number, vec![], self::_a_number));
    rt::gset(n::G__kept_for, rt::def(&SIG__kept_for, vec![], self::_kept_for));
    rt::gset(n::G__only_doubles_a_letter, rt::def(&SIG__only_doubles_a_letter, vec![], self::_only_doubles_a_letter));
    rt::gset(n::G_normalise, rt::def(&SIG_normalise, vec![], self::normalise));
    rt::gset(n::G_SICK_AS_FEELING, rt::pattern(rt::k(K + 628), &V::Int(2))?);
    rt::gset(n::G__FEELING_WORD, rt::k(K + 629).clone());
    rt::gset(n::G_FEELING_BEFORE_SICK, rt::pattern(rt::k(K + 630), &V::Int(2))?);
    rt::gset(n::G__the_feeling_word, rt::def(&SIG__the_feeling_word, vec![], self::_the_feeling_word));
    rt::gset(n::G_without_the_figure_of_speech, rt::def(&SIG_without_the_figure_of_speech, vec![], self::without_the_figure_of_speech));
    rt::gset(n::G_SUGAR_LEVEL, rt::b(B::frozenset, &[rt::split(rt::k(K + 631))?], &[])?);
    rt::gset(n::G_SUGAR_AFTER_ROSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 632))?], &[])?);
    rt::gset(n::G_SUGAR_PRICE, rt::b(B::frozenset, &[rt::split(rt::k(K + 633))?], &[])?);
    rt::gset(n::G_SUGAR_PRICE_SHAPE, rt::pattern(rt::k(K + 634 /* ^(?:[£$€]|\\d+(?:\\.\\d+)?p(?:ence)?$) */), &V::Int(2))?);
    rt::gset(n::G_SUGAR_FIRST_PERSON, rt::pattern(rt::k(K + 635), &V::Int(2))?);
    rt::gset(n::G_BAD_SAYING, rt::k(K + 636).clone());
    rt::gset(n::G_BAD_WORD, rt::k(K + 637).clone());
    rt::gset(n::G_PART_THAT_IS_BAD, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 638 /* \\b(my|his|her|their|our|your)\\s+( */), &rt::method(rt::k(K + 59 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::understanding::lexicon::n::G_BODY_PARTS, "BODY_PARTS")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 639))?, &rt::g_checked(n::G_BAD_SAYING, "BAD_SAYING")?)?, rt::k(K + 59 /* | */))?, &rt::g_checked(n::G_BAD_WORD, "BAD_WORD")?)?, rt::k(K + 599 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_THE_ODD_PLURALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 640 /* feet teeth calves */))?], &[])?);
    rt::gset(n::G__the_part_that_is_bad, rt::def(&SIG__the_part_that_is_bad, vec![], self::_the_part_that_is_bad));
    rt::gset(n::G__the_part_that_hurts, rt::def(&SIG__the_part_that_hurts, vec![], self::_the_part_that_hurts));
    rt::gset(n::G__the_sugar_that_is_blood, rt::def(&SIG__the_sugar_that_is_blood, vec![], self::_the_sugar_that_is_blood));
    rt::gset(n::G_glued_words, rt::def(&SIG_glued_words, vec![V::Undef, V::None], self::glued_words));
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
