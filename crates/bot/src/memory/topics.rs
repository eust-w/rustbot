//! Generated from `bot/memory/topics.py` by tools/py2rs.py.
//!
//! What the conversation is about: the current topic and the topics before it.
//!
//! The conversation lane owns this. bot/modules/memory_store.py writes it in observe(), so every
//! lane can read it:
//!
//! - memory["topic"]: {"turn", "text", "words"} for what the user is talking about now. "text" is
//!   the user's own line, so a follow-up can be understood in context; "words" are its content
//!   words, for matching.
//! - memory["topics"]: every topic so far, oldest first, so "back to the laptop" and "which city
//!   did I say first" can be answered.
//! - memory["return_to"]: set when the user clearly goes back to an earlier topic.
//!
//! Helpers for answer modules (import bot.memory as memory):
//! - memory.current(memory) -> the topic record or None
//! - memory.expand(text, memory) -> the line, plus the topic in brackets when it is a follow-up
//! - memory.is_follow_up(text, memory) -> True for "how long will it take?", "and if I stuff it?"

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 392;
const K: u32 = 64584;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 30956;
    pub const G_lexicon: u32 = 30957;
    pub const G_NEGATIVE: u32 = 30958;
    pub const G_POSITIVE: u32 = 30959;
    pub const G_without_the_shrug: u32 = 30960;
    pub const G_quoted: u32 = 30961;
    pub const G_WORD: u32 = 30962;
    pub const G_STOPWORDS: u32 = 30963;
    pub const G_ACKS: u32 = 30964;
    pub const G_GREET: u32 = 30965;
    pub const G_REFERRING: u32 = 30966;
    pub const G_ORDERING: u32 = 30967;
    pub const G_ABOUT_ANOTHER: u32 = 30968;
    pub const G_PART_OF_THE_ONE: u32 = 30969;
    pub const G_CONTINUATION_START: u32 = 30970;
    pub const G_MEASURE_WORDS: u32 = 30971;
    pub const G_PROPERTY: u32 = 30972;
    pub const G_KIND_ASK: u32 = 30973;
    pub const G_SWITCHERS: u32 = 30974;
    pub const G_RETURN_LEAD: u32 = 30975;
    pub const G_CASUAL_LEAD: u32 = 30976;
    pub const G_CASUAL_OPEN: u32 = 30977;
    pub const G_CASUAL_VERB: u32 = 30978;
    pub const G_RETURN_TIME: u32 = 30979;
    pub const G_RETURN_ASKS: u32 = 30980;
    pub const G_words: u32 = 30981;
    pub const G_stem: u32 = 30982;
    pub const G_keywords: u32 = 30983;
    pub const G_NOT_DOING: u32 = 30984;
    pub const G__what_they_are_not_doing: u32 = 30985;
    pub const G_ENDINGS: u32 = 30986;
    pub const G_forms: u32 = 30987;
    pub const G_content: u32 = 30988;
    pub const G_is_ack: u32 = 30989;
    pub const G_is_small_talk: u32 = 30990;
    pub const G__a_place_the_line_moves: u32 = 30991;
    pub const G__asks_about_the_bot: u32 = 30992;
    pub const G__note: u32 = 30993;
    pub const G__the_record_they_came_back_to: u32 = 30994;
    pub const G__back_to: u32 = 30995;
    pub const G_AIM_FRAME: u32 = 30996;
    pub const G_A_DEADLINE: u32 = 30997;
    pub const G__the_aim_without_its_deadline: u32 = 30998;
    pub const G__asks_which_kind: u32 = 30999;
    pub const G_ASPECT_OF_IT: u32 = 31000;
    pub const G_ASPECT_IS_A_PRONOUN: u32 = 31001;
    pub const G__asks_an_aspect_of_the_thing: u32 = 31002;
    pub const G__reaches_another_thing: u32 = 31003;
    pub const G_OWN_THING: u32 = 31004;
    pub const G__names_a_thing_of_its_own: u32 = 31005;
    pub const G__names_a_place_of_its_own: u32 = 31006;
    pub const G__only_adds_a_person_to_the_thing: u32 = 31007;
    pub const G_JOINS_THE_THING: u32 = 31008;
    pub const G_ABOUT_THE_PERSON: u32 = 31009;
    pub const G_PRONOUN_PERSON: u32 = 31010;
    pub const G_MEASURE: u32 = 31011;
    pub const G__another_area: u32 = 31012;
    pub const G__a_detail_of_what_we_are_on: u32 = 31013;
    pub const G__a_part_of_the_record: u32 = 31014;
    pub const G__names_another_subject: u32 = 31015;
    pub const G__leans_back: u32 = 31016;
    pub const G__points_at_the_record: u32 = 31017;
    pub const G__leads_a_question: u32 = 31018;
    pub const G__switches: u32 = 31019;
    pub const G__LEADS_IN: u32 = 31020;
    pub const G_opens_by_switching: u32 = 31021;
    pub const G_CORRECTION_NOISE: u32 = 31022;
    pub const G_DETAIL_WORDS: u32 = 31023;
    pub const G__without_switchers: u32 = 31024;
    pub const G__only_details: u32 = 31025;
    pub const G_A_THING_ON_ITS_WAY: u32 = 31026;
    pub const G_NAMES_THE_THING: u32 = 31027;
    pub const G_FRESH_NAMES: u32 = 31028;
    pub const G__the_plan_a_correction_renames: u32 = 31029;
    pub const G_MY_THING_IS: u32 = 31030;
    pub const G_SHORTHAND: u32 = 31031;
    pub const G_RECENT_TURNS: u32 = 31032;
    pub const G_FRESH_WORDS: u32 = 31033;
    pub const G__is_a_quantity: u32 = 31034;
    pub const G_WHEN_OR_AMOUNT: u32 = 31035;
    pub const G_NAMED_THING: u32 = 31036;
    pub const G__is_a_when_or_how_often: u32 = 31037;
    pub const G_CONSTRAINT_IS: u32 = 31038;
    pub const G_ON_A_BUDGET: u32 = 31039;
    pub const G__only_names_the_constraint: u32 = 31040;
    pub const G__adds_a_detail: u32 = 31041;
    pub const G_WHO: u32 = 31042;
    pub const G_WHO_SAID: u32 = 31043;
    pub const G_WHO_SAID_THIRD: u32 = 31044;
    pub const G_person: u32 = 31045;
    pub const G_A_BARE_PRONOUN_SUBJECT: u32 = 31046;
    pub const G_A_QUESTION_THEY_ASK: u32 = 31047;
    pub const G__named_inside_a_question: u32 = 31048;
    pub const G_person_named: u32 = 31049;
    pub const G_about: u32 = 31050;
    pub const G_PERSON_TROUBLE: u32 = 31051;
    pub const G_YOUNG_PERSON: u32 = 31052;
    pub const G_FELL_OUT: u32 = 31053;
    pub const G_FALLS_FINE: u32 = 31054;
    pub const G_A_JOB_AT: u32 = 31055;
    pub const G_SOMETHING_WRONG: u32 = 31056;
    pub const G_CHANGE: u32 = 31057;
    pub const G_A_WORRY_AFTER: u32 = 31058;
    pub const G_A_CHILDS_PERSON: u32 = 31059;
    pub const G_A_GROWN_AGE: u32 = 31060;
    pub const G_REPEATED_SAID: u32 = 31061;
    pub const G_trouble: u32 = 31062;
    pub const G__keep_person: u32 = 31063;
    pub const G__after_an_emergency: u32 = 31064;
    pub const G_CORRECTION_LINE: u32 = 31065;
    pub const G__after_a_correction: u32 = 31066;
    pub const G_INSIDE_A_SAFETY_THREAD: u32 = 31067;
    pub const G_in_a_safety_thread: u32 = 31068;
    pub const G_WH_WORD_WITHOUT_ITS_APOSTROPHE: u32 = 31069;
    pub const G__the_apostrophe_back: u32 = 31070;
    pub const G_return_target: u32 = 31071;
    pub const G_HELPER_ASKS: u32 = 31072;
    pub const G_ING_VERBS: u32 = 31073;
    pub const G_VERB_PHRASE_AFTER: u32 = 31074;
    pub const G_MODALS: u32 = 31075;
    pub const G__a_question_after_the_thing: u32 = 31076;
    pub const G__the_thing: u32 = 31077;
    pub const G__asks: u32 = 31078;
    pub const G_asks_after: u32 = 31079;
    pub const G_the_thing_asked_again: u32 = 31080;
    pub const G_the_thing_went_back_to: u32 = 31081;
    pub const G__resume: u32 = 31082;
    pub const G__the_answer_on_the_return: u32 = 31083;
    pub const G_resumed: u32 = 31084;
    pub const G_current: u32 = 31085;
    pub const G__forms: u32 = 31086;
    pub const G_alike: u32 = 31087;
    pub const G_find: u32 = 31088;
    pub const G_LEAD_ACKS: u32 = 31089;
    pub const G__this_line: u32 = 31090;
    pub const G_is_follow_up: u32 = 31091;
    pub const G_context: u32 = 31092;
    pub const G_expand: u32 = 31093;
    pub const G_MEASURED: u32 = 31094;
    pub const G_PROCEED: u32 = 31095;
    pub const G_ASK_ONLY: u32 = 31096;
    pub const G__LEAD_QUESTION: u32 = 31097;
    pub const G__RELATION: u32 = 31098;
    pub const G__FRAME_ASK: u32 = 31099;
    pub const G__WITHOUT_CLAUSE: u32 = 31100;
    pub const G__VERBS: u32 = 31101;
    pub const G__WISH: u32 = 31102;
    pub const G__ACTION: u32 = 31103;
    pub const G__PHRASAL: u32 = 31104;
    pub const G__PHRASAL_RE: u32 = 31105;
    pub const G__gerund: u32 = 31106;
    pub const G__VERB_WORDS: u32 = 31107;
    pub const G__WISH_RE: u32 = 31108;
    pub const G__LEAD: u32 = 31109;
    pub const G__CORRECTION_LEAD: u32 = 31110;
    pub const G__TIME_WORDS: u32 = 31111;
    pub const G__CONSIDERING: u32 = 31112;
    pub const G__BUYING_A_STATE: u32 = 31113;
    pub const G__MAX_SUBJECT: u32 = 31114;
    pub const G__strip_considering: u32 = 31115;
    pub const G__A_FIGURE: u32 = 31116;
    pub const G__HANDOFF_THROAT: u32 = 31117;
    pub const G__only_a_handoff: u32 = 31118;
    pub const G__DATE_OCCASIONS: u32 = 31119;
    pub const G__DATE_FILLER: u32 = 31120;
    pub const G__MAKING_A_THING: u32 = 31121;
    pub const G__PEOPLE: u32 = 31122;
    pub const G__the_people: u32 = 31123;
    pub const G__a_word_of_a_date: u32 = 31124;
    pub const G__only_a_date: u32 = 31125;
    pub const G__the_thing_after_a_date: u32 = 31126;
    pub const G_gist: u32 = 31127;
    pub const G__ROOM_LIMIT: u32 = 31128;
    pub const G__HOME_SPACES: u32 = 31129;
    pub const G__room_limit: u32 = 31130;
    pub const G__thing_of: u32 = 31131;
    pub const G__about_record: u32 = 31132;
    pub const G__names_nothing: u32 = 31133;
    pub const G_subject: u32 = 31134;
    pub const G_topic_text: u32 = 31135;
    pub const G_DURATION_ASK: u32 = 31136;
    pub const G_DURATION_WORDS: u32 = 31137;
    pub const G_ACTION: u32 = 31138;
    pub const G_MAX_ACTION: u32 = 31139;
    pub const G_PERSON_LEAD: u32 = 31140;
    pub const G_ACTION_AFTER: u32 = 31141;
    pub const G__the_action_word: u32 = 31142;
    pub const G_action: u32 = 31143;
    pub const G_written_out: u32 = 31144;
    pub const G_ONE_ATTRIBUTE: u32 = 31145;
    pub const G_ATTRIBUTE_WORDS: u32 = 31146;
    pub const G_NOT_A_THING: u32 = 31147;
    pub const G_A_STATE: u32 = 31148;
    pub const G__named_a_thing: u32 = 31149;
    pub const G__the_thing_on_the_table: u32 = 31150;
    pub const G_attribute_of_the_thing: u32 = 31151;
    pub const G_DETAIL: u32 = 31152;
    pub const G_key_subject: u32 = 31153;
    pub const G_ASK_PART: u32 = 31154;
    pub const G_PRICE_ASK: u32 = 31155;
    pub const G_ASKS_FOR_ADVICE: u32 = 31156;
    pub const G__the_part_a_complaint_is_about: u32 = 31157;
    pub const G_CAUSE_OF_THE_COMPLAINT: u32 = 31158;
    pub const G__the_cause_words: u32 = 31159;
    pub const G__subject_words_to_carry: u32 = 31160;
    pub const G__key_subject: u32 = 31161;
    pub const G__said: u32 = 31162;
    pub const G__where_the_topic_lands: u32 = 31163;
    pub const G_an_entry_for: u32 = 31164;
    pub const G__entry: u32 = 31165;
    pub const G_REFERRING_WORDS: u32 = 31166;
    pub const G_DUMMY_IT: u32 = 31167;
    pub const G_ASK_MORE: u32 = 31168;
    pub const G_STAND_IN: u32 = 31169;
    pub const G_ABOUT_THE_CHAT: u32 = 31170;
    pub const G_ASK_CUE: u32 = 31171;
    pub const G_ELIDED_ASK: u32 = 31172;
    pub const G_SAME_ASK: u32 = 31173;
    pub const G_COUNTING: u32 = 31174;
    pub const G_THE_TAIL: u32 = 31175;
    pub const G__the_last_question: u32 = 31176;
    pub const G_how_much_of_the_thing_in_hand: u32 = 31177;
    pub const G_elided_ask: u32 = 31178;
    pub const G_names_nothing: u32 = 31179;
    pub const G__content_words: u32 = 31180;
    pub const G_LONG_IT_TAKES: u32 = 31181;
    pub const G_TOPIC_OPENS_WITH: u32 = 31182;
    pub const G__the_topic_phrase: u32 = 31183;
    pub const G__a_length_of_the_job: u32 = 31184;
    pub const G_STAY_ASK: u32 = 31185;
    pub const G_STAY_ONLY: u32 = 31186;
    pub const G_TRIP_FRAME: u32 = 31187;
    pub const G_LIVES_THERE: u32 = 31188;
    pub const G_the_city_of: u32 = 31189;
    pub const G_the_country_of: u32 = 31190;
    pub const G_asks_how_long_to_stay: u32 = 31191;
    pub const G_going_there: u32 = 31192;
    pub const G_a_stay_with_the_place: u32 = 31193;
    pub const G_POINTING_WORD: u32 = 31194;
    pub const G__the_ways_of_saying_it: u32 = 31195;
    pub const G_A_VERDICT: u32 = 31196;
    pub const G_A_BARE_MEASURE: u32 = 31197;
    pub const G__the_last_answer: u32 = 31198;
    pub const G__the_topics_on_the_chat: u32 = 31199;
    pub const G__the_thing_a_measure_is_of: u32 = 31200;
    pub const G__with_the_word_before: u32 = 31201;
    pub const G__how_they_feel: u32 = 31202;
    pub const G__keyed_to: u32 = 31203;
    pub const G__a_measure_of_the_topic: u32 = 31204;
    pub const G_carry_the_ask: u32 = 31205;
    pub const G_ADVICE_ONLY: u32 = 31206;
    pub const G__the_ask_with_its_doing: u32 = 31207;
    pub const G_the_advice_ask_with_its_doing: u32 = 31208;
    pub const G__the_answer_covers_it: u32 = 31209;
    pub const G_ABOUT_A_BARE_THING: u32 = 31210;
    pub const G__with_the_article: u32 = 31211;
    pub const G_A_FREQUENCY: u32 = 31212;
    pub const G__only_said_as_a_frequency: u32 = 31213;
    pub const G_PROPERTY_ASK: u32 = 31214;
    pub const G__asks_a_property_and_nothing_else: u32 = 31215;
    pub const G__carry_the_words: u32 = 31216;
    pub const G__elided_situated_cache: u32 = 31217;
    pub const G__an_elided_ask_situated: u32 = 31218;
    pub const G_ABOUT_NAMED: u32 = 31219;
    pub const G__ABOUT_TAIL_PRONOUN: u32 = 31220;
    pub const G_ABOUT_MOST_WORDS: u32 = 31221;
    pub const G_DEFINITE_OPEN: u32 = 31222;
    pub const G_ANSWER_OPENING: u32 = 31223;
    pub const G__the_same_answer_again: u32 = 31224;
    pub const G_the_thing_the_subject_brings: u32 = 31225;
    pub const G_follows_on: u32 = 31226;
    pub const G_keeps_away: u32 = 31227;
    pub const G__kept_away_from: u32 = 31228;
    pub const G__names_it: u32 = 31229;
    pub const G__key_words_of: u32 = 31230;
    pub const G__names_it_as_written: u32 = 31231;
    pub const G__asked_only: u32 = 31232;
    pub const G__a_sky_ask: u32 = 31233;
    pub const G__the_step_they_report: u32 = 31234;
    pub const G_widen: u32 = 31235;
    pub const G_CONSTRAINT: u32 = 31236;
    pub const G_CONSTRAINT_FILLER: u32 = 31237;
    pub const G_adds_only_a_constraint: u32 = 31238;
    pub const G__constrains_the_ask: u32 = 31239;
    pub const G_SENTENCE: u32 = 31240;
    pub const G_JOINED_ON: u32 = 31241;
    pub const G_NUMBER: u32 = 31242;
    pub const G_TIME: u32 = 31243;
    pub const G_AMOUNT: u32 = 31244;
    pub const G_AMOUNT_ANSWER: u32 = 31245;
    pub const G_RATE: u32 = 31246;
    pub const G_RATE_BY_WEIGHT: u32 = 31247;
    pub const G_OWN_SIZE: u32 = 31248;
    pub const G_PLUS_MINUTES: u32 = 31249;
    pub const G_WEIGHT_IN_GRAMS: u32 = 31250;
    pub const G_TIME_SPAN: u32 = 31251;
    pub const G_DURATION: u32 = 31252;
    pub const G_SPAN_ADJECTIVE: u32 = 31253;
    pub const G_LENGTH_ASK: u32 = 31254;
    pub const G_THRESHOLD_SPAN: u32 = 31255;
    pub const G_CLAUSE: u32 = 31256;
    pub const G_ASIDE: u32 = 31257;
    pub const G_SHIELD: u32 = 31258;
    pub const G__clauses_of: u32 = 31259;
    pub const G_WARNING_SPAN: u32 = 31260;
    pub const G_FREQUENCY: u32 = 31261;
    pub const G_NOT_A_QUANTITY: u32 = 31262;
    pub const G_HYPOTHETICAL: u32 = 31263;
    pub const G_ANSWER_KEPT: u32 = 31264;
    pub const G_remember_answer: u32 = 31265;
    pub const G_entry_answer: u32 = 31266;
    pub const G_ACKED_IN_BETWEEN: u32 = 31267;
    pub const G_answer_in_hand: u32 = 31268;
    pub const G_newest_answer: u32 = 31269;
    pub const G_REPEAT: u32 = 31270;
    pub const G_REPEAT_LEADS: u32 = 31271;
    pub const G__carries: u32 = 31272;
    pub const G_ACK: u32 = 31273;
    pub const G_WARM_ACK: u32 = 31274;
    pub const G_ACK_COURTESY: u32 = 31275;
    pub const G_A_CLOSE: u32 = 31276;
    pub const G_CLOSE_FILLER: u32 = 31277;
    pub const G__only_a_close: u32 = 31278;
    pub const G_SHORT_TURN: u32 = 31279;
    pub const G_only_acknowledges: u32 = 31280;
    pub const G_LOOK_BACK: u32 = 31281;
    pub const G__hands_the_subject_back: u32 = 31282;
    pub const G_FIGURE: u32 = 31283;
    pub const G_POINTS_AT_THE_ANSWER: u32 = 31284;
    pub const G__the_opening_of: u32 = 31285;
    pub const G_said_again: u32 = 31286;
    pub const G__said_later_than: u32 = 31287;
    pub const G__the_turn_we_lean_on: u32 = 31288;
    pub const G__the_turn_that_answered: u32 = 31289;
    pub const G__ASKING_VERBS: u32 = 31290;
    pub const G__answer_about: u32 = 31291;
    pub const G_answer_about: u32 = 31292;
    pub const G__the_trip_of_theirs: u32 = 31293;
    pub const G_the_place_they_are_on: u32 = 31294;
    pub const G_about_a_place_they_left_behind: u32 = 31295;
    pub const G_ASKS_A_FREQUENCY: u32 = 31296;
    pub const G_same_as_before: u32 = 31297;
    pub const G_ADVICE_ASK: u32 = 31298;
    pub const G_ADVICE_NAMES_A_THING: u32 = 31299;
    pub const G_PAIRING: u32 = 31300;
    pub const G_PAIRING_OWN: u32 = 31301;
    pub const G_pairing: u32 = 31302;
    pub const G_IMPERATIVE: u32 = 31303;
    pub const G_SENDS_YOU_ON: u32 = 31304;
    pub const G_WHEN: u32 = 31305;
    pub const G__doing_word: u32 = 31306;
    pub const G__opening_instruction: u32 = 31307;
    pub const G_RED_FLAG: u32 = 31308;
    pub const G_ASKS_THEM_BACK: u32 = 31309;
    pub const G__doing_part: u32 = 31310;
    pub const G__says_it_again: u32 = 31311;
    pub const G_A_CEILING_ASK: u32 = 31312;
    pub const G_A_CEILING_WORD: u32 = 31313;
    pub const G__A_RATE: u32 = 31314;
    pub const G__the_rates_in: u32 = 31315;
    pub const G__a_rate_that_fits: u32 = 31316;
    pub const G__a_comma_that_ends_a_clause: u32 = 31317;
    pub const G__pick_amount: u32 = 31318;
    pub const G__pick_sentence: u32 = 31319;
    pub const G_said_on_its_own: u32 = 31320;
    pub const G__the_sentence_it_answers: u32 = 31321;
    pub const G_AFTERWARDS: u32 = 31322;
    pub const G_TOTAL: u32 = 31323;
    pub const G__time_of: u32 = 31324;
    pub const G_OPTION: u32 = 31325;
    pub const G__option_range: u32 = 31326;
    pub const G_QUOTE_MARK: u32 = 31327;
    pub const G__quoted: u32 = 31328;
    pub const G_OPTION_ANY: u32 = 31329;
    pub const G__the_option_for_the_topic: u32 = 31330;
    pub const G_TIME_ONLY: u32 = 31331;
    pub const G__only_a_marker: u32 = 31332;
    pub const G__duration_clauses: u32 = 31333;
    pub const G__only_a_cadence: u32 = 31334;
    pub const G_A_WEATHER_WINDOW: u32 = 31335;
    pub const G__a_window_in_the_weather: u32 = 31336;
    pub const G__not_a_length: u32 = 31337;
    pub const G__duration_clause: u32 = 31338;
    pub const G__shorten: u32 = 31339;
    pub const G_PERIODS: u32 = 31340;
    pub const G_PERIOD_ASK: u32 = 31341;
    pub const G_PERIOD_LEAD: u32 = 31342;
    pub const G__asked_period: u32 = 31343;
    pub const G_FIGURED: u32 = 31344;
    pub const G__in_period: u32 = 31345;
    pub const G__pick_duration: u32 = 31346;
    pub const G__step_they_asked_for: u32 = 31347;
    pub const G__time_in_words: u32 = 31348;
    pub const G_time_for_amount: u32 = 31349;
    pub const G__already_for_this_size: u32 = 31350;
    pub const G__in_grams: u32 = 31351;
    pub const G__names_another_thing: u32 = 31352;
    pub const G_sized_reply: u32 = 31353;
    pub const G__sized_reply: u32 = 31354;
    pub const G__times_asked: u32 = 31355;
    pub const G__rate_said: u32 = 31356;
    pub const G__phrase: u32 = 31357;
    pub const G_has_time: u32 = 31358;
    pub const G__worked_out_for_this_line: u32 = 31359;
    pub const G__ASKS_WHAT_I_AM: u32 = 31360;
    pub const G_asks_only: u32 = 31361;
    pub const G__earlier_subject_sentence: u32 = 31362;
    pub const G__repeats_the_question: u32 = 31363;
    pub const G_already_said: u32 = 31364;
    pub const G_STEP_ASK_WORDS: u32 = 31365;
    pub const G__names_something_new: u32 = 31366;
    pub const G_REQUEST_A_THING: u32 = 31367;
    pub const G_A_THING: u32 = 31368;
    pub const G__named_a_fresh_thing: u32 = 31369;
    pub const G_MOVED_KEEP: u32 = 31370;
    pub const G__the_thing_the_chat_moved_to: u32 = 31371;
    pub const G_left_for_a_blank: u32 = 31372;
    pub const G_POINTS_BACK: u32 = 31373;
    pub const G_A_QUESTION: u32 = 31374;
    pub const G__a_question: u32 = 31375;
    pub const G_BARE_ASK: u32 = 31376;
    pub const G_BARE_WORDS: u32 = 31377;
    pub const G_bare_question: u32 = 31378;
    pub const G_ASKS_ABOUT_THEMSELVES: u32 = 31379;
    pub const G__still_the_topic: u32 = 31380;
    pub const G_carried_topic: u32 = 31381;
    pub const G_leans_on_topic: u32 = 31382;
    pub const G__only_the_topics_own_words: u32 = 31383;
    pub const G_NEXT_SLOT: u32 = 31384;
    pub const G_ASK_SLOT: u32 = 31385;
    pub const G_ASK_WORDS: u32 = 31386;
    pub const G_next_slot_reading: u32 = 31387;
    pub const G_TWO_PETS_ASK: u32 = 31388;
    pub const G_PET_WORD: u32 = 31389;
    pub const G_PET_ONE: u32 = 31390;
    pub const G_PET_ARRIVING: u32 = 31391;
    pub const G_PET_EXISTING: u32 = 31392;
    pub const G__introduction_covered: u32 = 31393;
    pub const G_introduction_question: u32 = 31394;
    pub const G_WEATHER_WORDS: u32 = 31395;
    pub const G_MONTH_NAMES: u32 = 31396;
    pub const G_WEATHER_NOISE: u32 = 31397;
    pub const G_NOW_AND_HERE: u32 = 31398;
    pub const G_WEATHER_ASKS: u32 = 31399;
    pub const G_the_weather_ask: u32 = 31400;
    pub const G_the_place_and_month: u32 = 31401;
    pub const G_PERIOD_ONLY: u32 = 31402;
    pub const G_SEASONS: u32 = 31403;
    pub const G__the_period_in: u32 = 31404;
    pub const G__a_period_and_nothing_else: u32 = 31405;
    pub const G_the_period_they_ask_about: u32 = 31406;
    pub const G__the_answer_was_about_the_weather: u32 = 31407;
    pub const G__the_place_the_chat_is_on: u32 = 31408;
    pub const G__with_the_period: u32 = 31409;
    pub const G_MEAL_NAMES: u32 = 31410;
    pub const G_MEAL_ONLY: u32 = 31411;
    pub const G_OPENS_A_FOLLOW_UP: u32 = 31412;
    pub const G__the_meal_in: u32 = 31413;
    pub const G__a_meal_and_nothing_else: u32 = 31414;
    pub const G_the_meal_they_ask_about: u32 = 31415;
    pub const G_meal_follow_up: u32 = 31416;
    pub const G__with_the_meal: u32 = 31417;
    pub const G_the_weather_of_the_trip: u32 = 31418;
    pub const G_A_TRIP_TAKEN: u32 = 31419;
    pub const G__the_trip_said: u32 = 31420;
    pub const G__the_lines_said: u32 = 31421;
    pub const G_THING_ITSELF: u32 = 31422;
    pub const G_IT_IS_PART_OF_THE_PHRASE: u32 = 31423;
    pub const G_BABY_OF: u32 = 31424;
    pub const G_WHAT_IT_COSTS: u32 = 31425;
    pub const G_WORTH_DECIDING: u32 = 31426;
    pub const G_PLACEHOLDER_PRONOUN: u32 = 31427;
    pub const G_A_NEW_ONE: u32 = 31428;
    pub const G_a_placeholder_pronoun: u32 = 31429;
    pub const G_the_ask_about_the_thing_it_points_at: u32 = 31430;
    pub const G_POINTING_WORDS: u32 = 31431;
    pub const G_the_pronoun_written_as_what_it_stands_for: u32 = 31432;
    pub const G_WITHOUT_A_DETERMINER: u32 = 31433;
    pub const G__the_thing_with_a_determiner: u32 = 31434;
    pub const G_the_thing_it_is: u32 = 31435;
    pub const G_SOMETHING_IS_BROKEN: u32 = 31436;
    pub const G__the_things_the_pronoun_stands_for: u32 = 31437;
    pub const G_THEIR_OWN: u32 = 31438;
    pub const G_NOT_THEIR_OWN: u32 = 31439;
    pub const G__SMALL: u32 = 31440;
    pub const G__what_they_called_theirs: u32 = 31441;
    pub const G_NAMES_THE_RUNNING: u32 = 31442;
    pub const G__the_entry_answers_the_ask: u32 = 31443;
    pub const G__the_entry_is_about_the_thing: u32 = 31444;
    pub const G_WHAT_IT_IS_LIKE: u32 = 31445;
    pub const G_WHAT_STANDS_IN: u32 = 31446;
    pub const G_STANDS_IN: u32 = 31447;
    pub const G_MONEY: u32 = 31448;
    pub const G_YES_NO: u32 = 31449;
    pub const G_PROGNOSIS: u32 = 31450;
    pub const G_the_prognosis_the_line_asks: u32 = 31451;
    pub const G_HOW_LONG_KEY: u32 = 31452;
    pub const G__keyed_on_how_long: u32 = 31453;
    pub const G__the_thing_as_a_question_names_it: u32 = 31454;
    pub const G_the_property_of_the_thing: u32 = 31455;
    pub const G_LIKE_LOOKUPS: u32 = 31456;
    pub const G_LIMIT_ASK: u32 = 31457;
    pub const G_THE_LIMIT_ITSELF: u32 = 31458;
    pub const G_THE_LIMIT: u32 = 31459;
    pub const G_the_limit_of_the_thing: u32 = 31460;
    pub const G__the_limit_written_out: u32 = 31461;
    pub const G__a_doing_word: u32 = 31462;
    pub const G__fills_from_the_things: u32 = 31463;
    pub const G__fills: u32 = 31464;
    pub const G_HE_OR_SHE_OPENS: u32 = 31465;
    pub const G_ASKS_HOW_EARLY_THERE: u32 = 31466;
    pub const G_A_FLIGHT_IN_THE_TOPIC: u32 = 31467;
    pub const G_THE_AIRPORT: u32 = 31468;
    pub const G_the_airport_there_is: u32 = 31469;
    pub const G_the_animal_the_subject_is: u32 = 31470;
    pub const G_CHILD_CARE: u32 = 31471;
    pub const G__the_kind_of_animal: u32 = 31472;
    pub const G_answers_about_another_creature: u32 = 31473;
    pub const G__called: u32 = 31474;
    pub const G__the_pet_the_turns_before_named: u32 = 31475;
    pub const G_a_detail_of_the_thing_we_hold: u32 = 31476;
    pub const G__the_kind_the_line_leaves_out: u32 = 31477;
    pub const G_the_thing_a_detail_belongs_to: u32 = 31478;
    pub const G_the_pet_the_line_before_named: u32 = 31479;
    pub const G_KEEP_IT_UP: u32 = 31480;
    pub const G_STAYING_WITH_IT: u32 = 31481;
    pub const G_AN_ACTIVITY: u32 = 31482;
    pub const G__carrying_on: u32 = 31483;
    pub const G_LIMIT_LINE: u32 = 31484;
    pub const G__what_the_turn_took_away: u32 = 31485;
    pub const G__widened: u32 = 31486;
    pub const G__the_length_of_the_aim: u32 = 31487;
    pub const G_GATHERING_WORDS: u32 = 31488;
    pub const G_TOO_SOON_TO_COOK: u32 = 31489;
    pub const G_FOR_SOMEBODY: u32 = 31490;
    pub const G_PUTTING_ON: u32 = 31491;
    pub const G__a_gathering_read_as_the_food: u32 = 31492;
    pub const G__the_whole_topic: u32 = 31493;
    pub const G_ASK_SHAPE_WORDS: u32 = 31494;
    pub const G__the_answer_is_about_what_the_line_names: u32 = 31495;
    pub const G__already_answered_here: u32 = 31496;
    pub const G__how_much_of_the_thing_the_entry_uses: u32 = 31497;
    pub const G__the_things_the_chat_named: u32 = 31498;
    pub const G_followup_reading: u32 = 31499;
    pub const G_WORDS_THIS_TURN: u32 = 31500;
    pub const G_TURN_TOPIC: u32 = 31501;
    pub const G_note: u32 = 31502;
    pub const G__the_reply_to_the_turn_before: u32 = 31503;
    pub const G__the_step_back_is_undone: u32 = 31504;
    pub const G__the_words_before_the_turn: u32 = 31505;
    pub const G__the_records: u32 = 31506;
    pub const G__the_words_this_turn: u32 = 31507;
    pub const G__a_step_back: u32 = 31508;
    pub const G__the_detail_steps_back: u32 = 31509;
    pub const G_the_step_back_takes_its_words_back: u32 = 31510;
}


/// The words of a line, with the apostrophe forms folded: "what's" -> "what", "you'd" ->
/// "youd", so the grammar patterns see the plain word.
pub fn words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    v_out = V::list(vec![]);
    'l2: for x1 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[rt::method(&rt::lower(&rt::str(&v_text))?, "replace", &[rt::k(K + 0 /* ’ */).clone(), rt::k(K + 1 /* ' */).clone()], &[])?], &[])?)? {
        v_word = x1;
        if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 2 /* 's */).clone()], &[])?) {
            v_word = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
        }
        let _ = rt::method(&v_out, "append", &[rt::method(&v_word, "replace", &[rt::k(K + 1 /* ' */).clone(), rt::k(K + 3 /*  */).clone()], &[])?], &[])?;
    }
    return Ok(V::list({ let mut l3: Vec<V> = Vec::new();
    for x4 in rt::iter(&v_out)? {
    let v_word = x4;
    if !rt::truthy(&v_word) { continue; }
    l3.push(v_word.clone());
    }
l3 }));
}
static SIG_words: rt::Sig = rt::Sig { name: "words", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* ies */).clone()], &[])?)) {
        return Ok(rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 5 /* y */))?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 6 /* es */).clone()], &[])?) && rt::contains(rt::k(K + 7 /* sxzh */), &rt::index(&v_word, &V::Int(-3))?)?) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
    }
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 8 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 9 /* ss */).clone()], &[])?)) {
        return Ok(rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?);
    }
    return Ok(v_word.clone());
}
static SIG_stem: rt::Sig = rt::Sig { name: "stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The content words of a line: what it is about, without the grammar.
pub fn keywords(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_key = V::Undef;
    v_out = V::list(vec![]);
    'l6: for x5 in rt::iter(&self::words(&[v_text.clone()])?)? {
        v_word = x5;
        if (rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) {
            continue 'l6;
        }
        v_key = self::stem(&[v_word.clone()])?;
        if !rt::contains(&v_out, &v_key)? {
            let _ = rt::method(&v_out, "append", &[v_key.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG_keywords: rt::Sig = rt::Sig { name: "keywords", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words a line puts after a negation: "wont listen" gives {"listen"}.
pub fn _what_they_are_not_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l9: for x7 in rt::iter(&rt::method(&rt::g(n::G_NOT_DOING), "finditer", &[rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o8 = v_text.clone(); if rt::truthy(&o8) { o8 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?], &[])?)? {
        v_found = x7;
        v_word = rt::method(&v_found, "group", &[V::Int(1)], &[])?;
        if (rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? && rt::ge(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
            let _ = rt::method(&v_out, "add", &[self::stem(&[v_word.clone()])?], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__what_they_are_not_doing: rt::Sig = rt::Sig { name: "_what_they_are_not_doing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The word and the forms it takes with a verb ending on or off: {saving, save}.
///
/// "running" drops the doubled letter to find "run", and "saving" puts back the "e" that
/// "save" keeps, so both directions find each other. A root shorter than four letters is not
/// a form of the word: "caring" is not about a car, "seeing" not about the sea.
pub fn forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_ending = V::Undef;
    let mut v_root = V::Undef;
    v_word = rt::str(&{ let o10 = v_word.clone(); if rt::truthy(&o10) { o10 } else { rt::k(K + 3 /*  */).clone() } });
    v_out = rt::set(vec![v_word.clone()])?;
    'l12: for x11 in rt::iter(&rt::g(n::G_ENDINGS))? {
        v_ending = x11;
        if (rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&V::int(rt::len(&v_ending)?), &V::Int(2))?)? && rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?)) {
            v_root = rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?;
            if rt::ge(&V::int(rt::len(&v_root)?), &V::Int(4))? {
                let _ = rt::method(&v_out, "add", &[v_root.clone()], &[])?;
            }
            let _ = rt::method(&v_out, "add", &[rt::add(&v_root, rt::k(K + 11 /* e */))?], &[])?;
            if (rt::gt(&V::int(rt::len(&v_root)?), &V::Int(3))? && rt::eq(&rt::index(&v_root, &V::Int(-1))?, &rt::index(&v_root, &V::Int(-2))?) && !rt::contains(rt::k(K + 12 /* aeiou */), &rt::index(&v_root, &V::Int(-1))?)?) {
                let _ = rt::method(&v_out, "add", &[rt::slice(&v_root, &V::None, &V::Int(-1), &V::None)?], &[])?;
            }
        }
    }
    return Ok(v_out.clone());
}
static SIG_forms: rt::Sig = rt::Sig { name: "forms", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words a line is about, with the verb endings taken off and the grammar dropped.
///
/// A recall ask keeps words the statement did not: "what did I say I was *wanted* to..." asks
/// with "wanted", which is the grammar word "want" with an ending on it, and "saving" asks
/// about the "save" the person actually said. Both are found by looking at the forms of each
/// word rather than at the word as typed.
pub fn content(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_word = V::Undef;
    let mut v_key = V::Undef;
    v_out = V::list(vec![]);
    'l14: for x13 in rt::iter(&self::words(&[v_text.clone()])?)? {
        v_word = x13;
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) {
            continue 'l14;
        }
        if rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? {
            continue 'l14;
        }
        v_key = self::stem(&[v_word.clone()])?;
        if (rt::contains(&rt::g(n::G_STOPWORDS), &v_key)? || rt::meets(&self::forms(&[v_key.clone()])?, &rt::g(n::G_STOPWORDS))?) {
            continue 'l14;
        }
        if !rt::contains(&v_out, &v_key)? {
            let _ = rt::method(&v_out, "append", &[v_key.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG_content: rt::Sig = rt::Sig { name: "content", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A short reply that answers the bot's last turn rather than starting a topic.
pub fn is_ack(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_parts = V::Undef;
    v_clean = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&v_clean) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_ACKS), &v_clean)? || rt::contains(&rt::g(n::G_GREET), &v_clean)?) {
        return Ok(V::Bool(true));
    }
    v_parts = rt::split(&v_clean)?;
    if (rt::le(&V::int(rt::len(&v_parts)?), &V::Int(4))? && { let mut r15 = false;
    'g15: for x16 in rt::iter(&v_parts)? {
    let v_w = x16;
    if (rt::contains(&rt::g(n::G_ACKS), &v_w)? || rt::contains(&rt::g(n::G_GREET), &v_w)?) { r15 = true; break 'g15; }
    }
r15 }) {
        return Ok(V::Bool({ let mut r17 = true;
        'g17: for x18 in rt::iter(&v_parts)? {
        let v_w = x18;
        if !(rt::contains(&rt::g(n::G_ACKS), &v_w)? || rt::contains(&rt::g(n::G_GREET), &v_w)? || rt::contains(&rt::g(n::G_STOPWORDS), &v_w)? || rt::le(&V::int(rt::len(&v_w)?), &V::Int(3))?) { r17 = false; break 'g17; }
        }
r17 }));
    }
    return Ok(V::Bool(false));
}
static SIG_is_ack: rt::Sig = rt::Sig { name: "is_ack", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn is_small_talk(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_kind = a[1].clone();
    if rt::contains(rt::k(K + 13), &v_kind)? {
        return Ok(V::Bool(true));
    }
    return Ok(self::is_ack(&[v_text.clone()])?);
}
static SIG_is_small_talk: rt::Sig = rt::Sig { name: "is_small_talk", params: &["text", "kind"], positional: 2, vararg: false, kwarg: false };

/// The place a line moves a plan to, asked of the reader that reads the move.
///
/// Imported inside the call rather than at the top: `facts` reads places through this module, so
/// asking it at the top would close a circle.
pub fn _a_place_the_line_moves(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let _ = rt::import_from(crate::memory::ID, "facts")?;
    return Ok(crate::memory::facts::a_moved_place(&[v_text.clone()])?);
}
static SIG__a_place_the_line_moves: rt::Sig = rt::Sig { name: "_a_place_the_line_moves", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the understanding engine read the line as a question about the bot itself.
pub fn _asks_about_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    return Ok(V::Bool((rt::isa(&v_read, &[B::dict]) && rt::truthy(&rt::get(&v_read, rt::k(K + 14 /* about_bot */))?))));
}
static SIG__asks_about_the_bot: rt::Sig = rt::Sig { name: "_asks_about_the_bot", params: &["read"], positional: 1, vararg: false, kwarg: false };

/// Record the line as the current topic when it is about something.
pub fn _note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_kind = a[2].clone();
    let mut v_read = V::Undef;
    let mut v_aim_length = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_moved_to = V::Undef;
    let mut v_record = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_target = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_back = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_constraint = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_labels = V::Undef;
    let mut v_detail = V::Undef;
    let mut v_aim = V::Undef;
    v_read = rt::get(&v_memory, rt::k(K + 15 /* understood */))?;
    if rt::isa(&v_read, &[B::dict]) {
        v_aim_length = self::_the_length_of_the_aim(&[v_read.clone(), v_memory.clone()])?;
        if !rt::is_none(&v_aim_length) {
            let w19 = v_aim_length.clone();
            rt::set_index(&v_memory, rt::k(K + 15 /* understood */), w19)?;
            v_read = v_aim_length.clone();
        }
    }
    if (rt::isa(&v_read, &[B::dict]) && rt::truthy(&rt::get(&v_read, rt::k(K + 16 /* change_of_subject */))?)) {
        v_kept = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&{ let o20 = rt::get(&v_read, rt::k(K + 17 /* clean */))?; if rt::truthy(&o20) { o20 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
        if rt::truthy(&v_kept) {
            v_text = v_kept.clone();
        }
    }
    let _ = self::_keep_person(&[v_memory.clone(), v_text.clone()])?;
    if rt::truthy(&self::is_small_talk(&[v_text.clone(), v_kind.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_about_the_bot(&[v_read.clone()])?) {
        return Ok(V::None);
    }
    v_moved_to = self::_a_place_the_line_moves(&[v_text.clone()])?;
    if rt::truthy(&v_moved_to) {
        v_record = { let mut d21 = rt::Dict::default();
rt::dict_put(&mut d21, rt::k(K + 18 /* turn */).clone(), V::int(rt::len(&{ let o22 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o22) { o22 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d21, rt::k(K + 20 /* text */).clone(), rt::strip(&v_text)?)?;
rt::dict_put(&mut d21, rt::k(K + 21 /* words */).clone(), self::keywords(&[v_text.clone()])?)?;
V::dict(d21) };
        v_previous = rt::get(&v_memory, rt::k(K + 22 /* topic */))?;
        if (rt::isa(&v_previous, &[B::dict]) && rt::eq(&rt::get(&v_previous, rt::k(K + 20 /* text */))?, &rt::index(&v_record, rt::k(K + 20 /* text */))?)) {
            return Ok(v_previous.clone());
        }
        let w23 = v_record.clone();
        rt::set_index(&v_memory, rt::k(K + 22 /* topic */), w23)?;
        v_topics = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
        if !rt::isa(&v_topics, &[B::list]) {
            let q24 = V::list(vec![]);
            v_topics = q24.clone();
            let w25 = q24.clone();
            rt::set_index(&v_memory, rt::k(K + 23 /* topics */), w25)?;
        }
        if (!rt::truthy(&v_topics) || !rt::eq(&rt::get(&rt::index(&v_topics, &V::Int(-1))?, rt::k(K + 20 /* text */))?, &rt::index(&v_record, rt::k(K + 20 /* text */))?)) {
            let _ = rt::method(&v_topics, "append", &[v_record.clone()], &[])?;
        }
        return Ok(v_record.clone());
    }
    v_target = self::return_target(&[v_text.clone()])?;
    if rt::truthy(&v_target) {
        v_record = self::find(&[v_memory.clone(), v_target.clone()])?;
        if rt::truthy(&v_record) {
            let _ = self::_resume(&[v_memory.clone(), v_record.clone(), v_target.clone(), v_text.clone()])?;
            return Ok(rt::index(&v_memory, rt::k(K + 22 /* topic */))?);
        }
        if !rt::truthy(&self::_asks(&[v_target.clone()])?) {
            return Ok(self::current(&[v_memory.clone()])?);
        }
    }
    v_leans = V::Bool((rt::isa(&v_read, &[B::dict]) && rt::truthy(&rt::get(&v_read, rt::k(K + 24 /* followup */))?)));
    if (rt::truthy(&self::is_follow_up(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&v_leans)) {
        v_record = self::current(&[v_memory.clone()])?;
        if (rt::truthy(&v_record) && !rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?)) {
            v_back = self::_the_record_they_came_back_to(&[v_text.clone(), v_memory.clone(), v_record.clone()])?;
            if !rt::is_none(&v_back) {
                return Ok(self::_back_to(&[v_memory.clone(), v_back.clone(), v_text.clone()])?);
            }
        }
        if (rt::truthy(&v_record) && !rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?) && (!rt::truthy(&self::_names_another_subject(&[v_text.clone(), v_record.clone(), v_memory.clone()])?) || rt::truthy(&self::_a_part_of_the_record(&[v_read.clone(), v_record.clone()])?))) {
            if (!rt::truthy(&self::_switches(&[v_text.clone()])?) || rt::truthy(&self::_only_details(&[v_text.clone(), v_record.clone()])?)) {
                v_extra = V::list({ let mut l26: Vec<V> = Vec::new();
                for x27 in rt::iter(&self::keywords(&[self::_without_switchers(&[v_text.clone()])?])?)? {
                let v_w = x27;
                if !!rt::contains(&rt::method(&v_record, "get", &[rt::k(K + 21 /* words */).clone(), V::list(vec![])], &[])?, &v_w)? { continue; }
                l26.push(v_w.clone());
                }
l26 });
                let w29 = rt::slice(&rt::add(&rt::b(B::list, &[{ let o28 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o28) { o28 } else { V::list(vec![]) } }], &[])?, &rt::slice(&v_extra, &V::None, &V::Int(4), &V::None)?)?, &V::None, &V::Int(12), &V::None)?;
                rt::set_index(&v_record, rt::k(K + 21 /* words */), w29)?;
                return Ok(v_record.clone());
            }
        }
    }
    v_constraint = self::_only_names_the_constraint(&[v_text.clone(), v_memory.clone()])?;
    if (rt::truthy(&self::_adds_a_detail(&[v_text.clone(), v_memory.clone()])?) || rt::truthy(&self::_only_adds_a_person_to_the_thing(&[v_text.clone(), self::current(&[v_memory.clone()])?])?) || rt::truthy(&v_constraint)) {
        v_record = self::current(&[v_memory.clone()])?;
        if (!rt::is_none(&v_record) && !rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?)) {
            if rt::truthy(&v_constraint) {
                return Ok(v_record.clone());
            }
            v_extra = V::list({ let mut l30: Vec<V> = Vec::new();
            for x31 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
            let v_w = x31;
            if !!rt::contains(&rt::method(&v_record, "get", &[rt::k(K + 21 /* words */).clone(), V::list(vec![])], &[])?, &v_w)? { continue; }
            l30.push(v_w.clone());
            }
l30 });
            let w33 = rt::slice(&rt::add(&rt::b(B::list, &[{ let o32 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o32) { o32 } else { V::list(vec![]) } }], &[])?, &rt::slice(&v_extra, &V::None, &V::Int(4), &V::None)?)?, &V::None, &V::Int(12), &V::None)?;
            rt::set_index(&v_record, rt::k(K + 21 /* words */), w33)?;
            return Ok(v_record.clone());
        }
    }
    if rt::truthy(&self::_is_a_when_or_how_often(&[v_text.clone(), v_memory.clone()])?) {
        v_record = self::current(&[v_memory.clone()])?;
        if (!rt::is_none(&v_record) && !rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?)) {
            v_extra = V::list({ let mut l34: Vec<V> = Vec::new();
            for x35 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
            let v_w = x35;
            if !!rt::contains(&rt::method(&v_record, "get", &[rt::k(K + 21 /* words */).clone(), V::list(vec![])], &[])?, &v_w)? { continue; }
            l34.push(v_w.clone());
            }
l34 });
            let w37 = rt::slice(&rt::add(&rt::b(B::list, &[{ let o36 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o36) { o36 } else { V::list(vec![]) } }], &[])?, &rt::slice(&v_extra, &V::None, &V::Int(4), &V::None)?)?, &V::None, &V::Int(12), &V::None)?;
            rt::set_index(&v_record, rt::k(K + 21 /* words */), w37)?;
            return Ok(v_record.clone());
        }
    }
    if rt::truthy(&self::_asks_which_kind(&[v_text.clone(), v_memory.clone()])?) {
        v_record = self::_about_record(&[v_memory.clone()])?;
        if (rt::truthy(&v_record) && !rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?) && !rt::truthy(&self::_reaches_another_thing(&[v_text.clone(), v_memory.clone()])?)) {
            v_extra = V::list({ let mut l38: Vec<V> = Vec::new();
            for x39 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
            let v_w = x39;
            if !!rt::contains(&rt::method(&v_record, "get", &[rt::k(K + 21 /* words */).clone(), V::list(vec![])], &[])?, &v_w)? { continue; }
            l38.push(v_w.clone());
            }
l38 });
            let w41 = rt::slice(&rt::add(&rt::b(B::list, &[{ let o40 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o40) { o40 } else { V::list(vec![]) } }], &[])?, &rt::slice(&v_extra, &V::None, &V::Int(4), &V::None)?)?, &V::None, &V::Int(12), &V::None)?;
            rt::set_index(&v_record, rt::k(K + 21 /* words */), w41)?;
            return Ok(v_record.clone());
        }
    }
    if rt::truthy(&self::_asks_an_aspect_of_the_thing(&[v_text.clone(), v_memory.clone()])?) {
        v_record = self::current(&[v_memory.clone()])?;
        if (!rt::is_none(&v_record) && !rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?) && !rt::truthy(&self::_names_a_place_of_its_own(&[v_text.clone(), v_record.clone(), v_memory.clone()])?)) {
            v_extra = V::list({ let mut l42: Vec<V> = Vec::new();
            for x43 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
            let v_w = x43;
            if !!rt::contains(&rt::method(&v_record, "get", &[rt::k(K + 21 /* words */).clone(), V::list(vec![])], &[])?, &v_w)? { continue; }
            l42.push(v_w.clone());
            }
l42 });
            let w45 = rt::slice(&rt::add(&rt::b(B::list, &[{ let o44 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o44) { o44 } else { V::list(vec![]) } }], &[])?, &rt::slice(&v_extra, &V::None, &V::Int(4), &V::None)?)?, &V::None, &V::Int(12), &V::None)?;
            rt::set_index(&v_record, rt::k(K + 21 /* words */), w45)?;
            return Ok(v_record.clone());
        }
    }
    v_kept = self::_the_plan_a_correction_renames(&[v_memory.clone(), v_text.clone()])?;
    if !rt::is_none(&v_kept) {
        return Ok(v_kept.clone());
    }
    v_keys = self::keywords(&[v_text.clone()])?;
    if (rt::lt(&V::int(rt::len(&v_keys)?), &V::Int(2))? && rt::lt(&V::int(rt::len(&self::words(&[v_text.clone()])?)?), &V::Int(4))?) {
        v_read = rt::get(&v_memory, rt::k(K + 15 /* understood */))?;
        v_labels = if rt::isa(&v_read, &[B::dict]) { rt::get(&v_read, rt::k(K + 23 /* topics */))? } else { V::None };
        v_labels = V::list({ let mut l46: Vec<V> = Vec::new();
        for x47 in rt::iter(&{ let o48 = v_labels.clone(); if rt::truthy(&o48) { o48 } else { rt::k(K + 25).clone() } })? {
        let v_label = x47;
        if !rt::truthy(&v_label) { continue; }
        l46.push(rt::str(&v_label));
        }
l46 });
        if !rt::truthy(&v_labels) {
            return Ok(V::None);
        }
        v_record = { let mut d49 = rt::Dict::default();
rt::dict_put(&mut d49, rt::k(K + 18 /* turn */).clone(), V::int(rt::len(&{ let o50 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o50) { o50 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d49, rt::k(K + 20 /* text */).clone(), rt::strip(&v_text)?)?;
rt::dict_put(&mut d49, rt::k(K + 21 /* words */).clone(), v_keys.clone())?;
rt::dict_put(&mut d49, rt::k(K + 26 /* id */).clone(), rt::index(&v_labels, &V::Int(0))?)?;
rt::dict_put(&mut d49, rt::k(K + 27 /* label */).clone(), rt::index(&v_labels, &V::Int(0))?)?;
V::dict(d49) };
        v_previous = rt::get(&v_memory, rt::k(K + 22 /* topic */))?;
        if (rt::isa(&v_previous, &[B::dict]) && rt::eq(&rt::get(&v_previous, rt::k(K + 20 /* text */))?, &rt::index(&v_record, rt::k(K + 20 /* text */))?)) {
            return Ok(v_previous.clone());
        }
        let w51 = v_record.clone();
        rt::set_index(&v_memory, rt::k(K + 22 /* topic */), w51)?;
        v_topics = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
        if !rt::isa(&v_topics, &[B::list]) {
            let q52 = V::list(vec![]);
            v_topics = q52.clone();
            let w53 = q52.clone();
            rt::set_index(&v_memory, rt::k(K + 23 /* topics */), w53)?;
        }
        if (!rt::truthy(&v_topics) || !rt::eq(&rt::get(&rt::index(&v_topics, &V::Int(-1))?, rt::k(K + 20 /* text */))?, &rt::index(&v_record, rt::k(K + 20 /* text */))?)) {
            let _ = rt::method(&v_topics, "append", &[v_record.clone()], &[])?;
        }
        return Ok(v_record.clone());
    }
    v_detail = self::_a_detail_of_what_we_are_on(&[v_text.clone(), v_memory.clone()])?;
    v_record = { let mut d54 = rt::Dict::default();
rt::dict_put(&mut d54, rt::k(K + 18 /* turn */).clone(), V::int(rt::len(&{ let o55 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o55) { o55 } else { V::list(vec![]) } })?))?;
rt::dict_put(&mut d54, rt::k(K + 20 /* text */).clone(), rt::strip(&v_text)?)?;
rt::dict_put(&mut d54, rt::k(K + 21 /* words */).clone(), v_keys.clone())?;
V::dict(d54) };
    v_aim = self::_the_aim_without_its_deadline(&[v_text.clone()])?;
    if rt::truthy(&v_aim) {
        let w56 = v_aim.clone();
        rt::set_index(&v_record, rt::k(K + 20 /* text */), w56)?;
        let w57 = self::keywords(&[v_aim.clone()])?;
        rt::set_index(&v_record, rt::k(K + 21 /* words */), w57)?;
    }
    if !rt::is_none(&v_detail) {
        let w59 = rt::str(&{ let o58 = rt::get(&v_detail, rt::k(K + 20 /* text */))?; if rt::truthy(&o58) { o58 } else { rt::k(K + 3 /*  */).clone() } });
        rt::set_index(&v_record, rt::k(K + 28 /* of */), w59)?;
    }
    v_previous = rt::get(&v_memory, rt::k(K + 22 /* topic */))?;
    if (rt::isa(&v_previous, &[B::dict]) && rt::eq(&rt::get(&v_previous, rt::k(K + 20 /* text */))?, &rt::index(&v_record, rt::k(K + 20 /* text */))?)) {
        return Ok(v_previous.clone());
    }
    let w60 = v_record.clone();
    rt::set_index(&v_memory, rt::k(K + 22 /* topic */), w60)?;
    v_topics = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if !rt::isa(&v_topics, &[B::list]) {
        let q61 = V::list(vec![]);
        v_topics = q61.clone();
        let w62 = q61.clone();
        rt::set_index(&v_memory, rt::k(K + 23 /* topics */), w62)?;
    }
    if (!rt::truthy(&v_topics) || !rt::eq(&rt::get(&rt::index(&v_topics, &V::Int(-1))?, rt::k(K + 20 /* text */))?, &rt::index(&v_record, rt::k(K + 20 /* text */))?)) {
        let _ = rt::method(&v_topics, "append", &[v_record.clone()], &[])?;
    }
    return Ok(v_record.clone());
}
static SIG__note: rt::Sig = rt::Sig { name: "_note", params: &["memory", "text", "kind"], positional: 3, vararg: false, kwarg: false };

/// An earlier record of this chat that the line names, when the one in hand says nothing.
///
/// "my knee hurts when i run" / "how long does chicken keep in the fridge" / "it hurts more in
/// the morning": the chat moved to the chicken, and the line that comes back says "it" and
/// "hurts". Read against the chicken it is a detail of the chicken, so the bot answered the
/// symptom with sympathy and the knee it was about was gone. A record the chat already had, whose
/// own words the line carries, is what the line is about.
///
/// Only a word the record already has counts, and only when the record in hand shares none of the
/// line's words - a follow-up that fits the thing in hand stays with it.
pub fn _the_record_they_came_back_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_older = V::Undef;
    v_found = rt::b(B::set, &[self::keywords(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_found) || rt::meets(&v_found, &rt::b(B::set, &[{ let o63 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o63) { o63 } else { rt::k(K + 25).clone() } }], &[])?)?) {
        return Ok(V::None);
    }
    if rt::le(&v_found, &rt::g(n::G_ORDERING))? {
        return Ok(V::None);
    }
    v_topics = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if !rt::isa(&v_topics, &[B::list]) {
        return Ok(V::None);
    }
    'l65: for x64 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_topics, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
        v_older = x64;
        if (rt::is(&v_older, &v_record) || rt::eq(&{ let o67 = rt::get(&v_older, rt::k(K + 20 /* text */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 3 /*  */).clone() } }, &{ let o66 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o66) { o66 } else { rt::k(K + 3 /*  */).clone() } })) {
            continue 'l65;
        }
        if rt::meets(&v_found, &rt::sub(&rt::b(B::set, &[{ let o68 = rt::get(&v_older, rt::k(K + 21 /* words */))?; if rt::truthy(&o68) { o68 } else { rt::k(K + 25).clone() } }], &[])?, &rt::b(B::set, &[rt::g(n::G_REFERRING)], &[])?)?)? {
            return Ok(v_older.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_record_they_came_back_to: rt::Sig = rt::Sig { name: "_the_record_they_came_back_to", params: &["text", "memory", "record"], positional: 3, vararg: false, kwarg: false };

/// Make an earlier record the current one again, with the line's words added to it.
///
/// Not `_resume`: nobody said "back to the knee", so there is no return to greet - the record is
/// only what the rest of the bot reads this line against.
pub fn _back_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_topics = V::Undef;
    v_said = rt::b(B::dict, &[v_record.clone()], &[])?;
    v_kept = rt::b(B::list, &[{ let o69 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o69) { o69 } else { rt::k(K + 25).clone() } }], &[])?;
    let w72 = rt::slice(&rt::add(&v_kept, &V::list({ let mut l70: Vec<V> = Vec::new();
    for x71 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
    let v_w = x71;
    if !!rt::contains(&v_kept, &v_w)? { continue; }
    l70.push(v_w.clone());
    }
l70 }))?, &V::None, &V::Int(12), &V::None)?;
    rt::set_index(&v_said, rt::k(K + 21 /* words */), w72)?;
    let w73 = v_said.clone();
    rt::set_index(&v_memory, rt::k(K + 22 /* topic */), w73)?;
    v_topics = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if rt::isa(&v_topics, &[B::list]) {
        let w78 = V::list({ let mut l74: Vec<V> = Vec::new();
        for x75 in rt::iter(&v_topics)? {
        let v_other = x75;
        if !(!rt::is(&v_other, &v_record) && !rt::eq(&{ let o77 = rt::get(&v_other, rt::k(K + 20 /* text */))?; if rt::truthy(&o77) { o77 } else { rt::k(K + 3 /*  */).clone() } }, &{ let o76 = rt::get(&v_said, rt::k(K + 20 /* text */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 3 /*  */).clone() } })) { continue; }
        l74.push(v_other.clone());
        }
l74 });
        rt::set_slice(&v_topics, &V::None, &V::None, &w78)?;
        let _ = rt::method(&v_topics, "append", &[v_said.clone()], &[])?;
    }
    return Ok(v_said.clone());
}
static SIG__back_to: rt::Sig = rt::Sig { name: "_back_to", params: &["memory", "record", "text"], positional: 3, vararg: false, kwarg: false };

/// The aim a line states, without the deadline clause it is said against, or "".
///
/// Empty for every line that is not an aim, and for an aim that names no deadline: the words of a
/// line that has no later thing in it are already the thing it is about.
pub fn _the_aim_without_its_deadline(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_cut = V::Undef;
    let mut v_aim = V::Undef;
    let mut v_words = V::Undef;
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::strip(&rt::str(&{ let o79 = v_text.clone(); if rt::truthy(&o79) { o79 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    v_match = rt::method(&rt::g(n::G_AIM_FRAME), "match", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_rest = rt::slice(&v_line, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
    v_cut = rt::method(&rt::g(n::G_A_DEADLINE), "search", &[v_rest.clone()], &[])?;
    if !rt::truthy(&v_cut) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_aim = rt::method(&rt::b(B::re_sub, &[rt::k(K + 29 /* ^\\s*to\\s+ */).clone(), rt::k(K + 3 /*  */).clone(), rt::slice(&v_rest, &V::None, &rt::method(&v_cut, "start", &[], &[])?, &V::None)?], &[("flags", V::Int(2))])?, "strip", &[rt::k(K + 30 /*  .,;:- */).clone()], &[])?;
    v_words = rt::split(&v_aim)?;
    if (!{ let c80_0 = V::Int(1); let c80_1 = V::int(rt::len(&v_words)?); rt::le(&c80_0, &c80_1)? && { let c80_2 = V::Int(8); rt::le(&c80_1, &c80_2)? } } || !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 31 /* [a-z]{3} */).clone(), v_aim.clone(), V::Int(2)], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(if rt::truthy(&rt::method(&rt::slice(&v_aim, &V::None, &V::Int(1), &V::None)?, "islower", &[], &[])?) { rt::add(&rt::method(&rt::index(&v_aim, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_aim, &V::Int(1), &V::None, &V::None)?)? } else { v_aim.clone() });
}
static SIG__the_aim_without_its_deadline: rt::Sig = rt::Sig { name: "_the_aim_without_its_deadline", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks which kind of the thing in hand, naming no thing of its own.
///
/// "what breed is good with young children" after "im thinking of getting a dog for the kids"
/// is a dog question: "what breed" is the word for the choice between dogs, not a thing of its
/// own. Read as a subject of its own, the topic became "breed good young children", and the
/// next line - "how much exercise does it need" - was answered from that instead of from the
/// dog. Only a conversation that already has a subject folds the line into it: with nothing on
/// the table the line is all there is, so it keeps its own record.
pub fn _asks_which_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_KIND_ASK), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o81 = v_text.clone(); if rt::truthy(&o81) { o81 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::subject(&[v_memory.clone()])?)));
}
static SIG__asks_which_kind: rt::Sig = rt::Sig { name: "_asks_which_kind", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about a side of the thing the chat is on, naming nothing of its own.
///
/// Only read inside a conversation that already has a subject, and never when the line brings a
/// thing or a person of its own: "what is the food like in naples" moves the chat to Naples, and
/// "how are the kids" is not an aspect of anything. The words of the aspect join the record's
/// words, which is what the pronoun asks ("what spices go in it") already do, so the next ask is
/// looked up with the thing still in it.
pub fn _asks_an_aspect_of_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    if !rt::truthy(&rt::method(&rt::g(n::G_ASPECT_OF_IT), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o82 = v_text.clone(); if rt::truthy(&o82) { o82 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::person(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    if { let mut r83 = false;
    'g83: for x84 in rt::iter(&self::words(&[v_text.clone()])?)? {
    let v_word = x84;
    if rt::contains(&rt::g(n::G_ASPECT_IS_A_PRONOUN), &v_word)? { r83 = true; break 'g83; }
    }
r83 } {
        return Ok(V::Bool(false));
    }
    if { let mut r85 = false;
    'g85: for x86 in rt::iter(&self::words(&[v_text.clone()])?)? {
    let v_word = x86;
    if rt::contains(&rt::g(n::G_WHO), &self::stem(&[v_word.clone()])?)? { r85 = true; break 'g85; }
    }
r85 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&self::subject(&[v_memory.clone()])?)));
}
static SIG__asks_an_aspect_of_the_thing: rt::Sig = rt::Sig { name: "_asks_an_aspect_of_the_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line reaches a knowledge entry that is not about the conversation's thing.
///
/// The record's own line is a poor stand-in for the thing: "im thinking of getting a dog for
/// the kids" reaches the entry about deciding a choice, not the one about dogs, so a question
/// about dogs looked like a new subject next to it. The subject the store already worked out
/// ("dog") is what decides: an entry that names a word of it is still that thing, and one that
/// does not - the cats - is a thing of its own.
pub fn _reaches_another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_thing = V::Undef;
    v_mine = self::_entry(&[v_text.clone()])?;
    if rt::is_none(&v_mine) {
        return Ok(V::Bool(false));
    }
    v_thing = self::subject(&[v_memory.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_names_it(&[self::words(&[v_thing.clone()])?, v_mine.clone()])?)));
}
static SIG__reaches_another_thing: rt::Sig = rt::Sig { name: "_reaches_another_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line turns the chat to a thing of its own ("my budget", "the kitchen").
pub fn _names_a_thing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_known = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_known = rt::b(B::set, &[{ let o87 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o87) { o87 } else { V::list(vec![]) } }], &[])?;
    'l89: for x88 in rt::iter(&rt::method(&rt::g(n::G_OWN_THING), "finditer", &[rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?)?, rt::k(K + 10 /*   */))?], &[])?)? {
        v_found = x88;
        v_word = self::stem(&[rt::method(&v_found, "group", &[V::Int(1)], &[])?])?;
        if (rt::contains(&rt::g(n::G_WHO), &v_word)? || rt::contains(&v_known, &v_word)?) {
            continue 'l89;
        }
        return Ok(V::Bool(true));
    }
    return Ok(self::_names_a_place_of_its_own(&[v_text.clone(), v_record.clone(), v_memory.clone()])?);
}
static SIG__names_a_thing_of_its_own: rt::Sig = rt::Sig { name: "_names_a_thing_of_its_own", params: &["text", "record", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line says where they are, about a place the chat is not already on.
///
/// "how do i get rid of ants" / "i live in bristol" was kept as a detail of the ants question,
/// so the knowledge base put the ants back into the line ("i live in bristol ant"), reached the
/// ant entry and answered an ant's lifespan instead of the news about Bristol - and the eight
/// lines people write after an answer (a place, a job, a swim on Tuesdays) were answered about
/// the subject before them. The reading knows the line named a place of its own, and a place the
/// chat is not on is a thing the next line can lean on ("what's it like there?", "is it
/// expensive?"), which is what a topic is for. Only a place the reading itself found counts,
/// never a word of the line at large, and never the question the chat is on: "which airport do
/// i fly to in rome" is about the trip, not about a new place.
pub fn _names_a_place_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_read = V::Undef;
    let mut v_known = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_name = V::Undef;
    v_read = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 15 /* understood */))? } else { V::None };
    if (!rt::isa(&v_read, &[B::dict]) || rt::eq_str(&rt::get(&v_read, rt::k(K + 33 /* kind */))?, "question")) {
        return Ok(V::Bool(false));
    }
    v_known = rt::b(B::set, &[{ let o90 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o90) { o90 } else { V::list(vec![]) } }], &[])?;
    v_said = rt::b(B::set, &[self::words(&[{ let o91 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o91) { o91 } else { rt::k(K + 3 /*  */).clone() } }])?], &[])?;
    'l94: for x92 in rt::iter(&{ let o93 = rt::get(&v_read, rt::k(K + 34 /* entities */))?; if rt::truthy(&o93) { o93 } else { rt::k(K + 25).clone() } })? {
        v_found = x92;
        if (!rt::isa(&v_found, &[B::dict]) || !rt::eq_str(&rt::get(&v_found, rt::k(K + 36 /* type */))?, "place")) {
            continue 'l94;
        }
        v_name = rt::lower(&rt::strip(&rt::str(&{ let o95 = rt::get(&v_found, rt::k(K + 20 /* text */))?; if rt::truthy(&o95) { o95 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
        if !rt::truthy(&v_name) {
            continue 'l94;
        }
        if { let mut r96 = false;
        'g96: for x97 in rt::iter(&rt::split(&v_name)?)? {
        let v_part = x97;
        if rt::contains(&v_known, &self::stem(&[v_part.clone()])?)? { r96 = true; break 'g96; }
        }
r96 } {
            continue 'l94;
        }
        if { let mut r98 = false;
        'g98: for x99 in rt::iter(&rt::split(&v_name)?)? {
        let v_part = x99;
        if rt::contains(&v_said, &v_part)? { r98 = true; break 'g98; }
        }
r98 } {
            continue 'l94;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_a_place_of_its_own: rt::Sig = rt::Sig { name: "_names_a_place_of_its_own", params: &["text", "record", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line adds a person to the thing the chat is on, rather than a subject.
///
/// "my sister is coming too" after "im going to rome in june", and "he loves dinosaurs" after
/// "my son is 7": the line names no thing a knowledge entry can answer, so it cannot be what the
/// next one leans on. Kept as a topic of its own it became exactly that, and the ask after it -
/// "what should i see?", "how long will it take?" - was read against a sister or a dinosaur,
/// reached nothing, and the answer that was on the screen one turn earlier (the trip's
/// sightseeing, the sponge's timings) turned into a search hedge. The person is part of the
/// thing: their words join the thing's, and the chat stays on it.
///
/// Two shapes count, both narrow: a person who joins the thing ("too", "as well", "coming",
/// "with me"), and something said of the person the thing already names ("he loves ...", "she
/// is into ...", a pronoun, with the record naming the person). A line that names a thing of
/// its own is left to be a subject of its own, so "my budget is 600 pounds" after a laptop and
/// "my car won't start" after a cake still move the chat.
pub fn _only_adds_a_person_to_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v_theirs = V::Undef;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::truthy(&rt::get(&v_record, rt::k(K + 20 /* text */))?)) {
        return Ok(V::Bool(false));
    }
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &V::Int(14))?) {
        return Ok(V::Bool(false));
    }
    if !rt::is_none(&self::_entry(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_named = self::person(&[v_text.clone()])?;
    v_theirs = self::person(&[{ let o100 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o100) { o100 } else { rt::k(K + 3 /*  */).clone() } }])?;
    if (rt::is_none(&v_named) && rt::is_none(&v_theirs)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_JOINS_THE_THING), "search", &[v_line.clone()], &[])?) && !rt::is_none(&v_named)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((!rt::is_none(&rt::method(&rt::g(n::G_ABOUT_THE_PERSON), "search", &[v_line.clone()], &[])?) && !rt::is_none(&v_theirs) && !rt::is_none(&rt::method(&rt::g(n::G_PRONOUN_PERSON), "search", &[v_line.clone()], &[])?))));
}
static SIG__only_adds_a_person_to_the_thing: rt::Sig = rt::Sig { name: "_only_adds_a_person_to_the_thing", params: &["text", "record"], positional: 2, vararg: false, kwarg: false };

/// True when the two lines are read as different kinds of thing (bedwetting, Lisbon).
///
/// A detail can well be in another area from the thing it is a detail of - "he is allergic to
/// nuts" after a birthday cake is food about a cake - so this never refuses a detail on its
/// own; it is the third check beside the line's own answer and the words that answer speaks.
pub fn _another_area(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_there = V::Undef;
    let mut v_mine = V::Undef;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    v_there = rt::get(&{ let o102 = crate::understanding::understand(&[v_said.clone(), V::dict(rt::Dict::default())])?; if rt::truthy(&o102) { o102 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 37 /* topic_own */))?;
    v_mine = rt::get(&{ let o105 = crate::understanding::understand(&[v_text.clone(), V::dict(rt::Dict::default())])?; if rt::truthy(&o105) { o105 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 37 /* topic_own */))?;
    if rt::contains(&rt::g(n::G_MEASURE), &v_mine)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&v_there) && rt::truthy(&v_mine) && !rt::eq(&v_there, &v_mine))));
}
static SIG__another_area: rt::Sig = rt::Sig { name: "_another_area", params: &["text", "said"], positional: 2, vararg: false, kwarg: false };

/// The record this line only says a detail about, or None when it names a thing of its own.
///
/// "he loves chocolate but he is allergic to nuts" after a birthday cake reaches an answer of
/// its own (the cake's allergy variant), so on its words alone it looks like a new subject. It
/// is not: the answer it reaches is the cake's, which is why the reply was about the cake. If
/// the chat moves its subject to the nuts, the next line - one that names nothing of its own,
/// like "how long will it take, start to finish?" - is read against the nuts, reaches nothing,
/// and gets the answer already given again: "Same as before: <the allergy answer>". The thing
/// the chat is on is the cake, so a line that answers about it is a detail of it.
///
/// "my budget is 600 pounds" after a laptop is not one: it is about the budget, and the next
/// ask ("which one would you pick?") has to be read against the budget, not the laptop.
pub fn _a_detail_of_what_we_are_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_widened = V::Undef;
    let mut v_keyed = V::Undef;
    let mut v_thing_words = V::Undef;
    let mut v_own = V::Undef;
    v_record = self::current(&[v_memory.clone()])?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::truthy(&rt::get(&v_record, rt::k(K + 20 /* text */))?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_this_line(&[v_record.clone(), v_memory.clone()])?) || rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_names_a_thing_of_its_own(&[v_text.clone(), v_record.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_turn = rt::get(&v_record, rt::k(K + 18 /* turn */))?;
    if (rt::isa(&v_turn, &[B::int]) && rt::gt(&rt::sub(&V::int(rt::len(&{ let o107 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o107) { o107 } else { V::list(vec![]) } })?), &v_turn)?, &rt::g(n::G_RECENT_TURNS))?) {
        return Ok(V::None);
    }
    v_thing = self::gist(&[{ let o108 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o108) { o108 } else { rt::k(K + 3 /*  */).clone() } }])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_widened = self::_entry(&[rt::add(&rt::add(&rt::str(&v_text), rt::k(K + 10 /*   */))?, &v_thing)?])?;
    if rt::is_none(&v_widened) {
        return Ok(V::None);
    }
    v_keyed = self::_key_words_of(&[v_widened.clone()])?;
    v_thing_words = V::list({ let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(&self::keywords(&[v_thing.clone()])?)? {
    let v_word = x110;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? { continue; }
    l109.push(v_word.clone());
    }
l109 });
    if (!rt::truthy(&v_thing_words) || !{ let mut r111 = false;
    'g111: for x112 in rt::iter(&v_thing_words)? {
    let v_word = x112;
    for x113 in rt::iter(&v_keyed)? {
    let v_key = x113;
    if rt::truthy(&self::alike(&[v_word.clone(), v_key.clone()])?) { r111 = true; break 'g111; }
    }
    }
r111 }) {
        return Ok(V::None);
    }
    v_own = self::_entry(&[v_text.clone()])?;
    if (!rt::is_none(&v_own) && !{ let mut r114 = false;
    'g114: for x115 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
    let v_word = x115;
    for x116 in rt::iter(&v_keyed)? {
    let v_key = x116;
    if rt::truthy(&self::alike(&[v_word.clone(), v_key.clone()])?) { r114 = true; break 'g114; }
    }
    }
r114 } && rt::truthy(&self::_another_area(&[v_text.clone(), { let o117 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o117) { o117 } else { rt::k(K + 3 /*  */).clone() } }])?)) {
        return Ok(V::None);
    }
    if rt::is(&v_own, &v_widened) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_own) && !{ let mut r118 = false;
    'g118: for x119 in rt::iter(&self::_key_words_of(&[v_own.clone()])?)? {
    let v_word = x119;
    for x120 in rt::iter(&v_keyed)? {
    let v_key = x120;
    if rt::truthy(&self::alike(&[v_word.clone(), v_key.clone()])?) { r118 = true; break 'g118; }
    }
    }
r118 }) {
        return Ok(V::None);
    }
    if rt::truthy(&self::keeps_away(&[rt::add(&rt::add(&rt::str(&v_text), rt::k(K + 10 /*   */))?, &v_thing)?, { let o121 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 3 /*  */).clone() } }, v_widened.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_record.clone());
}
static SIG__a_detail_of_what_we_are_on: rt::Sig = rt::Sig { name: "_a_detail_of_what_we_are_on", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the reading says this line hangs off the record the chat is already on.
///
/// "and the food" after a trip names a subject of its own - it reaches the food entry, so
/// `_names_another_subject` reads it as a new thing and the trip stops being the chat's subject.
/// But it is a part of the trip: the understanding engine walks back over a part line and reads
/// the line after it against the trip, so the trip is what the next ask is answered from. Kept
/// as the food's record instead, "and how do i get around" was widened with the food's words,
/// the city was gone, and the entry that fit was the food card the person had just read.
pub fn _a_part_of_the_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_leaned = V::Undef;
    if (!rt::isa(&v_read, &[B::dict]) || !rt::isa(&v_record, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_leaned = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[{ let o122 = rt::get(&{ let o124 = rt::get(&v_read, rt::k(K + 38 /* leans_on */))?; if rt::truthy(&o124) { o124 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o122) { o122 } else { rt::k(K + 3 /*  */).clone() } }])?], &[])?;
    return Ok(V::Bool((rt::truthy(&v_leaned) && rt::eq(&v_leaned, &rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[{ let o126 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o126) { o126 } else { rt::k(K + 3 /*  */).clone() } }])?], &[])?))));
}
static SIG__a_part_of_the_record: rt::Sig = rt::Sig { name: "_a_part_of_the_record", params: &["read", "record"], positional: 2, vararg: false, kwarg: false };

/// True when a line that leans back is really about a different thing of its own.
///
/// "how long do i boil an egg" then "my kitchen tap is dripping and its driving me mad" reads as
/// a follow-up - the "its" is enough to make it lean - and carries no switching word, so the tap
/// line was merged into the egg's record: the record kept the egg's text, gained the tap's
/// words, and the next question ("how do i fix it?") was answered from the egg. A line that
/// reaches a knowledge entry of its own, while the record reaches a different one, is about that
/// other thing, however it leans. The check is on the entries, not on the words, because
/// "my oven is fan assisted" reaches nothing and is the detail about the oven it is.
pub fn _names_another_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    if (rt::truthy(&self::_leads_a_question(&[v_text.clone()])?) && rt::truthy(&self::_leans_back(&[v_text.clone(), v_record.clone()])?) && rt::truthy(&self::_points_at_the_record(&[v_text.clone(), v_record.clone(), v_memory.clone()])?)) {
        return Ok(V::Bool(false));
    }
    v_mine = self::_entry(&[v_text.clone()])?;
    if rt::is_none(&v_mine) {
        return Ok(V::Bool(false));
    }
    v_theirs = self::_entry(&[rt::str(&{ let o127 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o127) { o127 } else { rt::k(K + 3 /*  */).clone() } })])?;
    return Ok(V::Bool((!rt::is_none(&v_theirs) && !rt::eq(&rt::getattr(&v_theirs, "id")?, &rt::getattr(&v_mine, "id")?))));
}
static SIG__names_another_subject: rt::Sig = rt::Sig { name: "_names_another_subject", params: &["text", "record", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line points at the thing the chat is on: "with it", a measure of it, or a
/// word the subject already has.
///
/// A how-long or what-temperature question names no subject of its own ("how long for a 2kg
/// chicken" after a roast), so the measure is what says it is still the same thing.
pub fn _leans_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_found = V::Undef;
    v_found = self::words(&[v_text.clone()])?;
    if { let mut r128 = false;
    'g128: for x129 in rt::iter(&v_found)? {
    let v_word = x129;
    if rt::contains(&rt::g(n::G_REFERRING), &v_word)? { r128 = true; break 'g128; }
    }
r128 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PROPERTY), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[v_found.clone()], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PART_OF_THE_ONE), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[v_found.clone()], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_ANOTHER), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[v_found.clone()], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[self::keywords(&[v_text.clone()])?], &[])?, &rt::b(B::set, &[{ let o130 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o130) { o130 } else { rt::k(K + 25).clone() } }], &[])?)?));
}
static SIG__leans_back: rt::Sig = rt::Sig { name: "_leans_back", params: &["text", "record"], positional: 2, vararg: false, kwarg: false };

/// True when the line points at the thing the chat is on, not merely reads as a property ask.
///
/// A "how long" question is shaped like a property ask, and that shape alone was enough to say
/// the line was about the thing in hand: "my washing machine smells" then "is it worth getting a
/// smart meter" then "how long do i boil an egg" kept the washing machine as the subject, so the
/// egg line was answered with the washing-machine card, two turns after the machine. A measure of
/// the thing ("how long for a 2kg chicken"), a pronoun ("how long should i leave it in"), a part
/// of it ("the rest", "the leftovers"), a word the record already holds, or a word from the answer
/// on the screen ("how much water" after the rice, whose answer gives the ratio) is the line
/// pointing at it. A property ask with none of those is a question about something else.
pub fn _points_at_the_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_found = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_said = V::Undef;
    let mut v_turns = V::Undef;
    v_found = self::words(&[v_text.clone()])?;
    if rt::truthy(&self::a_placeholder_pronoun(&[v_text.clone()])?) {
        v_found = V::list({ let mut l131: Vec<V> = Vec::new();
        for x132 in rt::iter(&v_found)? {
        let v_word = x132;
        if !!rt::eq_str(&v_word, "it") { continue; }
        l131.push(v_word.clone());
        }
l131 });
    }
    if { let mut r133 = false;
    'g133: for x134 in rt::iter(&v_found)? {
    let v_word = x134;
    if rt::contains(&rt::g(n::G_REFERRING), &v_word)? { r133 = true; break 'g133; }
    }
r133 } {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_PART_OF_THE_ONE), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[v_found.clone()], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_ANOTHER), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[v_found.clone()], &[])?], &[])?) {
        return Ok(V::Bool(true));
    }
    v_mine = rt::b(B::set, &[self::keywords(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&rt::sub(&v_mine, &rt::g(n::G_MEASURE_WORDS))?) {
        return Ok(V::Bool(true));
    }
    if rt::meets(&v_mine, &rt::b(B::set, &[{ let o135 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o135) { o135 } else { rt::k(K + 25).clone() } }], &[])?)? {
        return Ok(V::Bool(true));
    }
    v_said = rt::k(K + 3 /*  */).clone();
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::None };
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        v_said = rt::str(&{ let o136 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 40 /* bot */))?; if rt::truthy(&o136) { o136 } else { rt::k(K + 3 /*  */).clone() } });
    }
    return Ok(V::Bool((rt::truthy(&v_mine) && rt::truthy(&v_said) && rt::meets(&v_mine, &rt::b(B::set, &[self::words(&[v_said.clone()])?], &[])?)?)));
}
static SIG__points_at_the_record: rt::Sig = rt::Sig { name: "_points_at_the_record", params: &["text", "record", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the line opens a question: "how long for a 2kg chicken", "should i ...?".
pub fn _leads_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = self::words(&[v_text.clone()])?;
    return Ok({ let o137 = V::Bool(rt::contains(&v_text, rt::k(K + 41 /* ? */))?); if rt::truthy(&o137) { o137 } else { V::Bool((rt::truthy(&v_found) && rt::contains(&rt::g(n::G_RETURN_ASKS), &rt::index(&v_found, &V::Int(0))?)?)) } });
}
static SIG__leads_a_question: rt::Sig = rt::Sig { name: "_leads_a_question", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line turns to a different subject ("actually it's a funeral").
///
/// "I'm going to a wedding and need a suit" then "actually it's a funeral" then "what should I
/// wear to that?" is not a follow-up on the wedding: the correction replaced the subject, so the
/// record has to be started again from the corrected line. A word like "actually" or "instead"
/// is the person saying the subject changed, and is_follow_up() already refuses these lines; the
/// reading in memory["understood"] does not see it, which is what this guards.
pub fn _switches(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    return Ok(V::Bool({ let mut r138 = false;
    'g138: for x139 in rt::iter(&rt::g(n::G_SWITCHERS))? {
    let v_s = x139;
    if (rt::truthy(&rt::method(&v_low, "startswith", &[v_s.clone()], &[])?) || rt::contains(&rt::add(&rt::add(rt::k(K + 10 /*   */), &v_low)?, rt::k(K + 10 /*   */))?, &rt::add(&rt::add(rt::k(K + 10 /*   */), &v_s)?, rt::k(K + 10 /*   */))?)?) { r138 = true; break 'g138; }
    }
r138 }));
}
static SIG__switches: rt::Sig = rt::Sig { name: "_switches", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line opens by turning to another subject ("actually it's a funeral").
///
/// A switch word in the middle of a line is not a switch: "what can i actually do to help her" is
/// a follow-up about the thing on the table, "can i use oil instead of butter" asks about the
/// butter, and "i might be sad, actually" is a feeling said again. Read as a turn away, that
/// follow-up was left with no reading at all - "actually" is a word the person talks with, not a
/// subject - and the answer about the arthritis sat one word away while the turn went to a search
/// hedge. Only a line that says the turning first is turning.
pub fn opens_by_switching(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(&rt::g(n::G__LEADS_IN), "sub", &[rt::k(K + 3 /*  */).clone(), rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?], &[])?;
    return Ok(V::Bool({ let mut r140 = false;
    'g140: for x141 in rt::iter(&rt::g(n::G_SWITCHERS))? {
    let v_switcher = x141;
    if rt::truthy(&rt::method(&v_low, "startswith", &[v_switcher.clone()], &[])?) { r140 = true; break 'g140; }
    }
r140 }));
}
static SIG_opens_by_switching: rt::Sig = rt::Sig { name: "opens_by_switching", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line with the words that announce or excuse a correction taken out, so they are not
/// content: "actually" and "sorry" say a correction is coming, not what it is.
pub fn _without_switchers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = V::list({ let mut l142: Vec<V> = Vec::new();
    for x143 in rt::iter(&rt::g(n::G_SWITCHERS))? {
    let v_switcher = x143;
    for x144 in rt::iter(&rt::split(&v_switcher)?)? {
    let v_part = x144;
    l142.push(v_part.clone());
    }
    }
l142 });
    return Ok(rt::join(rt::k(K + 10 /*   */), { let mut l145: Vec<V> = Vec::new();
    for x146 in rt::iter(&self::words(&[v_text.clone()])?)? {
    let v_word = x146;
    if !(!rt::contains(&v_parts, &v_word)? && !rt::contains(&rt::g(n::G_CORRECTION_NOISE), &v_word)? && !rt::contains(&rt::g(n::G_ACKS), &v_word)?) { continue; }
    l145.push(v_word.clone());
    }
l145 })?);
}
static SIG__without_switchers: rt::Sig = rt::Sig { name: "_without_switchers", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when everything a correction brings is a detail of the subject, not a new subject.
///
/// "I'm going to a wedding in july" then "actually it's in august" is still the wedding, and
/// the next line that names nothing ("what should I wear to that?") has to keep leaning on it.
/// "Actually it's a funeral" replaces the occasion, so that line starts a new record instead.
pub fn _only_details(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_have = V::Undef;
    let mut v_fresh = V::Undef;
    v_have = rt::b(B::set, &[{ let o147 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o147) { o147 } else { V::list(vec![]) } }], &[])?;
    v_fresh = V::list({ let mut l148: Vec<V> = Vec::new();
    for x149 in rt::iter(&self::keywords(&[self::_without_switchers(&[v_text.clone()])?])?)? {
    let v_key = x149;
    if !!rt::contains(&v_have, &v_key)? { continue; }
    l148.push(v_key.clone());
    }
l148 });
    return Ok(V::Bool({ let mut r150 = true;
    'g150: for x151 in rt::iter(&v_fresh)? {
    let v_key = x151;
    if !rt::contains(&rt::g(n::G_DETAIL_WORDS), &v_key)? { r150 = false; break 'g150; }
    }
r150 }));
}
static SIG__only_details: rt::Sig = rt::Sig { name: "_only_details", params: &["text", "record"], positional: 2, vararg: false, kwarg: false };

/// The record the line corrects, when it names a different thing inside a plan of theirs.
///
/// Returns None when the line is not a bare naming after a plan to get something, so every other
/// correction is left to the rules that read it as a subject of its own.
pub fn _the_plan_a_correction_renames(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_extra = V::Undef;
    v_record = self::current(&[v_memory.clone()])?;
    if (!rt::isa(&v_record, &[B::dict]) || rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_NAMES_THE_THING), "match", &[rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o152 = v_text.clone(); if rt::truthy(&o152) { o152 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_A_THING_ON_ITS_WAY), "search", &[rt::str(&{ let o153 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o153) { o153 } else { rt::k(K + 3 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    v_extra = V::list({ let mut l154: Vec<V> = Vec::new();
    for x155 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
    let v_key = x155;
    if !!rt::contains(&{ let o156 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o156) { o156 } else { rt::k(K + 25).clone() } }, &v_key)? { continue; }
    l154.push(v_key.clone());
    }
l154 });
    if !rt::truthy(&v_extra) {
        return Ok(V::None);
    }
    let w158 = rt::slice(&rt::add(&rt::b(B::list, &[{ let o157 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o157) { o157 } else { V::list(vec![]) } }], &[])?, &rt::slice(&v_extra, &V::None, &rt::g(n::G_FRESH_NAMES), &V::None)?)?, &V::None, &V::Int(12), &V::None)?;
    rt::set_index(&v_record, rt::k(K + 21 /* words */), w158)?;
    return Ok(v_record.clone());
}
static SIG__the_plan_a_correction_renames: rt::Sig = rt::Sig { name: "_the_plan_a_correction_renames", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the numbers in the line carry a measure: "6000 pounds", "6 hours", "3k".
///
/// A count of things is not one - "i have two cats" names the cats, it does not put a number
/// on the last subject - so a bare count is left to name its own topic.
pub fn _is_a_quantity(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_number = V::Undef;
    'l161: for x159 in rt::iter(&{ let o160 = rt::get(&v_reading, rt::k(K + 42 /* numbers */))?; if rt::truthy(&o160) { o160 } else { V::list(vec![]) } })? {
        v_number = x159;
        if !rt::isa(&v_number, &[B::dict]) {
            continue 'l161;
        }
        if rt::truthy(&rt::get(&v_number, rt::k(K + 43 /* unit */))?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&rt::method(&rt::g(n::G_SHORTHAND), "match", &[rt::strip(&rt::str(&{ let o162 = rt::get(&v_number, rt::k(K + 20 /* text */))?; if rt::truthy(&o162) { o162 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__is_a_quantity: rt::Sig = rt::Sig { name: "_is_a_quantity", params: &["reading"], positional: 1, vararg: false, kwarg: false };

/// True when the line only adds a when or a how-often to what the chat is already on.
pub fn _is_a_when_or_how_often(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_found = V::Undef;
    let mut v_record = V::Undef;
    let mut v_turn = V::Undef;
    v_read = rt::get(&v_memory, rt::k(K + 15 /* understood */))?;
    if (!rt::isa(&v_read, &[B::dict]) || !rt::eq_str(&rt::get(&v_read, rt::k(K + 33 /* kind */))?, "statement")) {
        return Ok(V::Bool(false));
    }
    v_found = self::words(&[v_text.clone()])?;
    if (!rt::truthy(&v_found) || rt::gt(&V::int(rt::len(&v_found)?), &V::Int(8))?) {
        return Ok(V::Bool(false));
    }
    if rt::is_none(&rt::method(&rt::g(n::G_WHEN_OR_AMOUNT), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[v_found.clone()], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NAMED_THING), "search", &[rt::add(&rt::add(rt::k(K + 10 /*   */), &rt::method(rt::k(K + 10 /*   */), "join", &[v_found.clone()], &[])?)?, rt::k(K + 10 /*   */))?], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&self::keywords(&[v_text.clone()])?)?), &V::Int(4))? {
        return Ok(V::Bool(false));
    }
    if !rt::is_none(&self::_entry(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_record = self::current(&[v_memory.clone()])?;
    if rt::is_none(&v_record) {
        return Ok(V::Bool(false));
    }
    v_turn = rt::get(&v_record, rt::k(K + 18 /* turn */))?;
    if (rt::isa(&v_turn, &[B::int]) && rt::gt(&rt::sub(&V::int(rt::len(&{ let o163 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o163) { o163 } else { V::list(vec![]) } })?), &v_turn)?, &rt::g(n::G_RECENT_TURNS))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__is_a_when_or_how_often: rt::Sig = rt::Sig { name: "_is_a_when_or_how_often", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line puts a number on a constraint of the thing in hand, and nothing else.
///
/// It has to carry a measure ("my budget is 5k", "my budget is 5000 pounds"), because a budget
/// with no figure in it ("my budget is tight") is a feeling about the money and not a quantity
/// for the thing - and the line has to have something in hand to be about.
pub fn _only_names_the_constraint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_said = V::Undef;
    let mut v_on_a_budget = V::Undef;
    let mut v_record = V::Undef;
    let mut v_turn = V::Undef;
    v_read = rt::get(&v_memory, rt::k(K + 15 /* understood */))?;
    if (!rt::isa(&v_read, &[B::dict]) || !rt::eq_str(&rt::get(&v_read, rt::k(K + 33 /* kind */))?, "statement")) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    v_on_a_budget = V::Bool(!rt::is_none(&rt::method(&rt::g(n::G_ON_A_BUDGET), "match", &[v_said.clone()], &[])?));
    if (rt::is_none(&rt::method(&rt::g(n::G_CONSTRAINT_IS), "match", &[v_said.clone()], &[])?) && !rt::truthy(&v_on_a_budget)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&v_on_a_budget) {
        if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 45 /* \\d */).clone(), v_said.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
    } else {
        if !rt::truthy(&self::_is_a_quantity(&[v_read.clone()])?) {
            return Ok(V::Bool(false));
        }
    }
    v_record = self::current(&[v_memory.clone()])?;
    if rt::is_none(&v_record) {
        return Ok(V::Bool(false));
    }
    v_turn = rt::get(&v_record, rt::k(K + 18 /* turn */))?;
    if (rt::isa(&v_turn, &[B::int]) && rt::gt(&rt::sub(&V::int(rt::len(&{ let o164 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o164) { o164 } else { V::list(vec![]) } })?), &v_turn)?, &rt::g(n::G_RECENT_TURNS))?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__only_names_the_constraint: rt::Sig = rt::Sig { name: "_only_names_the_constraint", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line only says a how-much about what the conversation is already on.
///
/// It has to be a plain statement (a question is its own ask), it has to carry a measure (a
/// price, a time, a distance), and it may bring at most a couple of words the subject does
/// not already have: "we've got about 6000 pounds" after the wedding, "i can do about 3k at
/// the moment" after the 10k. A line that names its own thing is not a detail of the last
/// subject, so "my car is a 2015 fiesta" and "i have two cats" still start their own.
pub fn _adds_a_detail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_read = V::Undef;
    let mut v_record = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_named = V::Undef;
    let mut v_numeric = V::Undef;
    let mut v_number = V::Undef;
    let mut v_known = V::Undef;
    let mut v_fresh = V::Undef;
    v_read = rt::get(&v_memory, rt::k(K + 15 /* understood */))?;
    if (!rt::isa(&v_read, &[B::dict]) || !rt::eq_str(&rt::get(&v_read, rt::k(K + 33 /* kind */))?, "statement")) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_is_a_quantity(&[v_read.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_record = self::current(&[v_memory.clone()])?;
    if rt::is_none(&v_record) {
        return Ok(V::Bool(false));
    }
    v_turn = rt::get(&v_record, rt::k(K + 18 /* turn */))?;
    if (rt::isa(&v_turn, &[B::int]) && rt::gt(&rt::sub(&V::int(rt::len(&{ let o165 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o165) { o165 } else { V::list(vec![]) } })?), &v_turn)?, &rt::g(n::G_RECENT_TURNS))?) {
        return Ok(V::Bool(false));
    }
    v_named = rt::method(&rt::g(n::G_MY_THING_IS), "match", &[rt::add(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?, rt::k(K + 10 /*   */))?], &[])?;
    if (rt::truthy(&v_named) && !rt::contains(&{ let o166 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o166) { o166 } else { V::list(vec![]) } }, &self::stem(&[rt::method(&v_named, "group", &[V::Int(1)], &[])?])?)?) {
        return Ok(V::Bool(false));
    }
    v_numeric = rt::b(B::set, &[], &[])?;
    'l169: for x167 in rt::iter(&{ let o168 = rt::get(&v_read, rt::k(K + 42 /* numbers */))?; if rt::truthy(&o168) { o168 } else { V::list(vec![]) } })? {
        v_number = x167;
        if rt::isa(&v_number, &[B::dict]) {
            let _ = rt::method(&v_numeric, "update", &[rt::generator({ let mut l170: Vec<V> = Vec::new();
            for x171 in rt::iter(&self::words(&[{ let o172 = rt::get(&v_number, rt::k(K + 20 /* text */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 3 /*  */).clone() } }])?)? {
            let v_word = x171;
            l170.push(self::stem(&[v_word.clone()])?);
            }
l170 })], &[])?;
        }
    }
    v_known = rt::b(B::set, &[{ let o173 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o173) { o173 } else { V::list(vec![]) } }], &[])?;
    v_fresh = V::list({ let mut l174: Vec<V> = Vec::new();
    for x175 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
    let v_w = x175;
    if !(!rt::contains(&v_known, &v_w)? && !rt::contains(&v_numeric, &v_w)?) { continue; }
    l174.push(v_w.clone());
    }
l174 });
    return Ok(V::Bool(rt::le(&V::int(rt::len(&v_fresh)?), &rt::g(n::G_FRESH_WORDS))?));
}
static SIG__adds_a_detail: rt::Sig = rt::Sig { name: "_adds_a_detail", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person this speaker names ("my mum" -> "mum"), or None when it names nobody.
pub fn person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_WHO_SAID), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::method(&v_found, "group", &[V::Int(1)], &[])? } else { V::None });
}
static SIG_person: rt::Sig = rt::Sig { name: "person", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether this line's pronoun subject is asking a question that names somebody else.
pub fn _named_inside_a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[rt::method(&rt::lower(&rt::str(&{ let o176 = v_text.clone(); if rt::truthy(&o176) { o176 } else { rt::k(K + 3 /*  */).clone() } }))?, "replace", &[rt::k(K + 0 /* ’ */).clone(), rt::k(K + 1 /* ' */).clone()], &[])?])?], &[])?;
    if !rt::truthy(&rt::method(&rt::g(n::G_A_BARE_PRONOUN_SUBJECT), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION_THEY_ASK), "search", &[v_line.clone()], &[])?)));
}
static SIG__named_inside_a_question: rt::Sig = rt::Sig { name: "_named_inside_a_question", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The person the line is about: the speaker's own, or a third one when nobody is tracked.
///
/// "my wife has dementia" then "she keeps asking for her mum" is still about the wife, so
/// `her mum` names nobody new while someone is tracked. With nothing tracked, the same line
/// still names the person being asked for.
pub fn person_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_who = V::Undef;
    let mut v_found = V::Undef;
    v_who = self::person(&[v_text.clone()])?;
    if rt::truthy(&v_who) {
        if (!rt::is_none(&self::about(&[v_memory.clone()])?) && rt::truthy(&self::_named_inside_a_question(&[v_text.clone()])?)) {
            return Ok(V::None);
        }
        return Ok(v_who.clone());
    }
    if !rt::is_none(&self::about(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_found = rt::method(&rt::g(n::G_WHO_SAID_THIRD), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?], &[])?;
    return Ok(if rt::truthy(&v_found) { rt::method(&v_found, "group", &[V::Int(1)], &[])? } else { V::None });
}
static SIG_person_named: rt::Sig = rt::Sig { name: "person_named", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The person the chat is about, as a record, or None.
pub fn about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    v_record = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 46 /* person */))? } else { V::None };
    return Ok(if (rt::isa(&v_record, &[B::dict]) && rt::truthy(&rt::get(&v_record, rt::k(K + 47 /* who */))?)) { v_record.clone() } else { V::None });
}
static SIG_about: rt::Sig = rt::Sig { name: "about", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Which kind of trouble this line reports about the person it is about, or None.
pub fn trouble(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_pattern = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&v_text))?, "replace", &[rt::k(K + 0 /* ’ */).clone(), rt::k(K + 1 /* ' */).clone()], &[])?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_A_JOB_AT), "search", &[v_low.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_SOMETHING_WRONG), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l178: for x177 in rt::iter(&rt::g(n::G_PERSON_TROUBLE))? {
        let w179 = x177;
        let u179 = rt::unpack(&w179, 2)?;
        v_kind = u179[0].clone();
        v_pattern = u179[1].clone();
        if !rt::truthy(&rt::method(&v_pattern, "search", &[v_low.clone()], &[])?) {
            continue 'l178;
        }
        if (rt::eq_str(&v_kind, "known") && !rt::truthy(&rt::method(&rt::g(n::G_CHANGE), "search", &[v_low.clone()], &[])?)) {
            continue 'l178;
        }
        if (rt::eq_str(&v_kind, "memory") && rt::truthy(&rt::method(&rt::g(n::G_REPEATED_SAID), "search", &[v_low.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_CHILDS_PERSON), "search", &[v_low.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_GROWN_AGE), "search", &[v_low.clone()], &[])?)) {
            continue 'l178;
        }
        if (rt::eq_str(&v_kind, "homeward") && rt::truthy(&rt::method(&rt::g(n::G_A_WORRY_AFTER), "search", &[v_low.clone()], &[])?)) {
            continue 'l178;
        }
        if (rt::eq_str(&v_kind, "falls") && (rt::truthy(&rt::method(&rt::g(n::G_YOUNG_PERSON), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FALLS_FINE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_FELL_OUT), "search", &[v_low.clone()], &[])?))) {
            continue 'l178;
        }
        return Ok(v_kind.clone());
    }
    return Ok(V::None);
}
static SIG_trouble: rt::Sig = rt::Sig { name: "trouble", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Record the person this line is about, and keep the last one when the line says "she".
///
/// The kind of trouble the line reports is kept with them, so the short ask two turns later ("is
/// that normal", "what should i look out for") has something to lean on whatever answered the
/// turn it arrived in.
pub fn _keep_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_turn = V::Undef;
    let mut v_who = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_record = V::Undef;
    v_turn = V::int(rt::len(&{ let o180 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o180) { o180 } else { V::list(vec![]) } })?);
    v_who = self::person_named(&[v_text.clone(), v_memory.clone()])?;
    v_kind = self::trouble(&[v_text.clone()])?;
    if rt::truthy(&v_who) {
        v_kept = { let o182 = self::about(&[v_memory.clone()])?; if rt::truthy(&o182) { o182 } else { V::dict(rt::Dict::default()) } };
        if (!rt::eq(&rt::get(&v_kept, rt::k(K + 47 /* who */))?, &v_who) || !rt::eq(&rt::get(&v_kept, rt::k(K + 52 /* said */))?, &rt::strip(&v_text)?)) {
            let w184 = { let mut d183 = rt::Dict::default();
rt::dict_put(&mut d183, rt::k(K + 47 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d183, rt::k(K + 52 /* said */).clone(), rt::strip(&v_text)?)?;
rt::dict_put(&mut d183, rt::k(K + 18 /* turn */).clone(), v_turn.clone())?;
V::dict(d183) };
            rt::set_index(&v_memory, rt::k(K + 46 /* person */), w184)?;
        }
        v_record = rt::index(&v_memory, rt::k(K + 46 /* person */))?;
    } else {
        v_record = self::about(&[v_memory.clone()])?;
        if !rt::is_none(&v_record) {
            let w185 = v_turn.clone();
            rt::set_index(&v_record, rt::k(K + 18 /* turn */), w185)?;
        }
    }
    if (!rt::is_none(&v_record) && rt::truthy(&v_kind)) {
        if !rt::eq(&rt::get(&v_record, rt::k(K + 53 /* trouble */))?, &v_kind) {
            let w186 = v_turn.clone();
            rt::set_index(&v_record, rt::k(K + 54 /* trouble_turn */), w186)?;
        }
        let w187 = v_kind.clone();
        rt::set_index(&v_record, rt::k(K + 53 /* trouble */), w187)?;
    }
    return Ok(v_record.clone());
}
static SIG__keep_person: rt::Sig = rt::Sig { name: "_keep_person", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the bot's last answer was an emergency, so nothing here is a topic to lean on.
///
/// "my neighbour's flat is on fire" then "is it safe to go down the stairs?" is a follow-up,
/// but the fire is not a subject to keep answering from: the kept words ("fire", "smoke")
/// reach a knowledge entry about clearing cooking smells, and that entry then takes the turn
/// from the careful continuation. Mid-emergency the topic starts again from the line itself,
/// and bot/compose/fallback.EMERGENCY_AFTER holds the thread.
pub fn _after_an_emergency(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 19 /* turns */))?;
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(rt::eq_str(&rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 56 /* module */))?, "safety")));
    }
    return Ok(V::Bool(false));
}
static SIG__after_an_emergency: rt::Sig = rt::Sig { name: "_after_an_emergency", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the line before this one corrected something, so nothing here is carried.
///
/// "I need tips for my first half marathon" / "sorry, it's a 10k, not a half" / "how many weeks
/// do I need to train?" is a question about the 10k. The topic record still reads "half
/// marathon" - a correction replaces the subject rather than starting a new one - so carrying
/// its words answers the half-marathon question to someone who has just said 10k. A correction
/// ends the carry for one turn: the next line that names nothing is read on its own, which is
/// where it would have been without the topic to lean on.
pub fn _after_a_correction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_said = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_said = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 57 /* user */))?;
    if (!rt::isa(&v_said, &[B::str]) || !rt::truthy(&rt::strip(&v_said)?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_CORRECTION_LINE), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?], &[])?)));
}
static SIG__after_a_correction: rt::Sig = rt::Sig { name: "_after_a_correction", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True while the bot's last real answer was an emergency and nothing has answered since.
///
/// A number said out loud mid-emergency is not a savings plan: someone who has just been told
/// to ring 999 and then says "i can put away 250 a month" has not changed the subject, and an
/// arithmetic answer would take the turn from the careful continuation that thread needs. Any
/// module that answers from memory rather than the line itself asks this first.
pub fn in_a_safety_thread(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_module = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::Bool(false));
    }
    'l191: for x188 in rt::iter(&rt::b(B::reversed, &[rt::slice(&V::list({ let mut l189: Vec<V> = Vec::new();
    for x190 in rt::iter(&v_turns)? {
    let v_t = x190;
    if !rt::isa(&v_t, &[B::dict]) { continue; }
    l189.push(v_t.clone());
    }
l189 }), &V::Int(-3), &V::None, &V::None)?], &[])?)? {
        v_turn = x188;
        v_module = rt::get(&v_turn, rt::k(K + 56 /* module */))?;
        if rt::eq_str(&v_module, "safety") {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&rt::g(n::G_INSIDE_A_SAFETY_THREAD), &v_module)? || rt::contains(rt::k(K + 58), &v_module)?) {
            continue 'l191;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(false));
}
static SIG_in_a_safety_thread: rt::Sig = rt::Sig { name: "in_a_safety_thread", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// `whats good to see` read as `what is good to see`, so the ask word is a word again.
pub fn _the_apostrophe_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_low = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_WH_WORD_WITHOUT_ITS_APOSTROPHE), "sub", &[rt::k(K + 59 /* \\1 is */).clone(), v_low.clone()], &[])?);
}
static SIG__the_apostrophe_back: rt::Sig = rt::Sig { name: "_the_apostrophe_back", params: &["low"], positional: 1, vararg: false, kwarg: false };

/// What a line like "ok back to the boiler" or "anyway, the laptop" names, or "".
pub fn return_target(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_casual = V::Undef;
    let mut v_target = V::Undef;
    let mut v_parts = V::Undef;
    v_low = self::_the_apostrophe_back(&[rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?])?;
    v_found = rt::method(&rt::g(n::G_RETURN_LEAD), "match", &[v_low.clone()], &[])?;
    if rt::truthy(&v_found) {
        v_rest = rt::method(&rt::slice(&v_low, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 60 /*  ,.?! */).clone()], &[])?;
        return Ok(self::_the_thing(&[v_rest.clone()])?);
    }
    v_casual = rt::method(&rt::g(n::G_CASUAL_LEAD), "match", &[v_low.clone()], &[])?;
    if !rt::truthy(&v_casual) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_target = rt::method(&rt::slice(&v_low, &rt::method(&v_casual, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 60 /*  ,.?! */).clone()], &[])?;
    v_parts = rt::split(&v_target)?;
    if (!rt::truthy(&v_parts) || !rt::contains(&rt::g(n::G_CASUAL_OPEN), &rt::index(&v_parts, &V::Int(0))?)?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(self::_the_thing(&[v_target.clone()])?);
}
static SIG_return_target: rt::Sig = rt::Sig { name: "return_target", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether the words from `split` on are a question about the thing rather than its verb.
pub fn _a_question_after_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_split = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_after = V::Undef;
    v_parts = rt::split(&v_rest)?;
    if (rt::ge(&v_split, &V::int(rt::len(&v_parts)?))? || !rt::contains(&rt::g(n::G_HELPER_ASKS), &rt::index(&v_parts, &v_split)?)?) {
        return Ok(V::Bool(true));
    }
    v_after = if rt::lt(&rt::add(&v_split, &V::Int(1))?, &V::int(rt::len(&v_parts)?))? { rt::method(&rt::index(&v_parts, &rt::add(&v_split, &V::Int(1))?)?, "strip", &[rt::k(K + 61 /* .,!?;: */).clone()], &[])? } else { rt::k(K + 3 /*  */).clone() };
    if !rt::truthy(&v_after) {
        return Ok(V::Bool(true));
    }
    if (rt::contains(&rt::g(n::G_MODALS), &rt::index(&v_parts, &v_split)?)? && (rt::contains(&rt::g(n::G_ING_VERBS), &v_after)? || rt::truthy(&rt::method(&v_after, "endswith", &[rt::k(K + 62 /* ed */).clone()], &[])?))) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::contains(&rt::g(n::G_VERB_PHRASE_AFTER), &v_after)? || rt::contains(&rt::g(n::G_ING_VERBS), &v_after)? || rt::truthy(&rt::method(&v_after, "endswith", &[rt::k(K + 62 /* ed */).clone()], &[])?))));
}
static SIG__a_question_after_the_thing: rt::Sig = rt::Sig { name: "_a_question_after_the_thing", params: &["rest", "split"], positional: 2, vararg: false, kwarg: false };

/// "the laptop, which would you get?" names the laptop; "work tomorrow" names nothing.
pub fn _the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_asked = V::Undef;
    let mut v_head = V::Undef;
    let mut v_parts = V::Undef;
    v_asked = rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 63 /* [,?!;]|\\b(?: */), &rt::method(rt::k(K + 64 /* | */), "join", &[rt::b(B::sorted, &[rt::g(n::G_RETURN_ASKS)], &[])?], &[])?)?, rt::k(K + 65 /* )\\b */))?, v_rest.clone()], &[])?;
    v_head = if rt::truthy(&v_asked) { rt::slice(&v_rest, &V::None, &rt::method(&v_asked, "start", &[], &[])?, &V::None)? } else { v_rest.clone() };
    if (rt::truthy(&v_asked) && !rt::truthy(&self::_a_question_after_the_thing(&[v_rest.clone(), V::int(rt::len(&rt::split(&v_head)?)?)])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_parts = rt::split(&v_head)?;
    'l192: loop {
        if !(rt::truthy(&v_parts) && (rt::contains(&rt::g(n::G_CASUAL_OPEN), &rt::index(&v_parts, &V::Int(-1))?)? || rt::contains(&rt::g(n::G_STOPWORDS), &rt::index(&v_parts, &V::Int(-1))?)?)) { break 'l192; }
        let _ = rt::method(&v_parts, "pop", &[], &[])?;
    }
    if (!rt::truthy(&v_parts) || rt::gt(&V::int(rt::len(&v_parts)?), &V::Int(3))?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if { let mut r193 = false;
    'g193: for x194 in rt::iter(&v_parts)? {
    let v_part = x194;
    if (rt::contains(&rt::g(n::G_CASUAL_VERB), &v_part)? || rt::contains(&rt::g(n::G_RETURN_TIME), &v_part)?) { r193 = true; break 'g193; }
    }
r193 } {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[v_parts.clone()], &[])?);
}
static SIG__the_thing: rt::Sig = rt::Sig { name: "_the_thing", params: &["rest"], positional: 1, vararg: false, kwarg: false };

pub fn _asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::contains(&v_text, rt::k(K + 41 /* ? */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r195 = false;
    'g195: for x196 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x196;
    if rt::contains(&rt::g(n::G_RETURN_ASKS), &v_word)? { r195 = true; break 'g195; }
    }
r195 }));
}
static SIG__asks: rt::Sig = rt::Sig { name: "_asks", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Does the line ask something *after* the thing it went back to?
///
/// The sentence people use to go back can carry a question word before the thing: "as I was
/// saying, Rome" has "was" in it, and read as a whole line that looked like a question, so the
/// return reply stepped aside and the greeting said "As you was saying, Rome - noted." What
/// matters is what comes after the thing: "as I was saying, Rome" asks nothing, while "back to
/// the laptop, which would you get?" and "coming back to the boiler, is it worth servicing?"
/// do, and the answer modules take those lines.
pub fn asks_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_named = V::Undef;
    let mut v_at = V::Undef;
    v_low = self::_the_apostrophe_back(&[rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_line.clone()])?], &[])?])?;
    v_named = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_thing.clone()])?], &[])?;
    v_at = if rt::truthy(&v_named) { rt::method(&v_low, "find", &[v_named.clone()], &[])? } else { V::Int(-1) };
    if rt::ge(&v_at, &V::Int(0))? {
        v_low = rt::slice(&v_low, &rt::add(&v_at, &V::int(rt::len(&v_named)?))?, &V::None, &V::None)?;
    }
    return Ok(self::_asks(&[v_low.clone()])?);
}
static SIG_asks_after: rt::Sig = rt::Sig { name: "asks_after", params: &["line", "thing"], positional: 2, vararg: false, kwarg: false };

/// The line a person went back to, with the ask they made on it, or "".
///
/// "back to lisbon, what should i see" is one breath: the return and the question about the
/// thing returned to. The line as typed is read for its own words, and "back" is a body part,
/// so the back-pain card answered a question about Lisbon. The store has already put the thing
/// back on the table (`_resume`), so the ask is read with that thing in front of it - "lisbon
/// what should i see" - which is the line the card for it is keyed on. Only a return the store
/// marked as carrying an ask, and only when the thing is named in the line, so a return that
/// asks nothing ("back to the boiler") is still the store's greeting.
pub fn the_thing_asked_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_line = V::Undef;
    let mut v_at = V::Undef;
    let mut v_tail = V::Undef;
    v_record = self::resumed(&[v_memory.clone()])?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::truthy(&rt::get(&v_record, rt::k(K + 66 /* asks */))?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_thing = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o197 = rt::get(&v_record, rt::k(K + 67 /* asked */))?; if rt::truthy(&o197) { o197 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o198 = v_text.clone(); if rt::truthy(&o198) { o198 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_thing) || !rt::truthy(&v_line)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_at = rt::method(&v_line, "find", &[v_thing.clone()], &[])?;
    if rt::lt(&v_at, &V::Int(0))? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_tail = rt::method(&rt::slice(&v_line, &rt::add(&v_at, &V::int(rt::len(&v_thing)?))?, &V::None, &V::None)?, "strip", &[rt::k(K + 68 /*  ,;:.- */).clone()], &[])?;
    if !rt::truthy(&v_tail) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::add(&rt::add(&v_thing, rt::k(K + 10 /*   */))?, &v_tail)?);
}
static SIG_the_thing_asked_again: rt::Sig = rt::Sig { name: "the_thing_asked_again", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// The thing named after a return opener ("the boiler" out of "coming back to the boiler").
pub fn the_thing_went_back_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    v_record = self::resumed(&[v_memory.clone()])?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::truthy(&rt::get(&v_record, rt::k(K + 66 /* asks */))?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o199 = rt::get(&v_record, rt::k(K + 67 /* asked */))?; if rt::truthy(&o199) { o199 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?);
}
static SIG_the_thing_went_back_to: rt::Sig = rt::Sig { name: "the_thing_went_back_to", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Make the earlier topic current again, and note the turn so a reply can greet the return.
pub fn _resume(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_target = a[2].clone();
    let mut v_line = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_topics = V::Undef;
    v_said = rt::b(B::dict, &[v_record.clone()], &[])?;
    let w201 = if rt::truthy(&v_target) { rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_target.clone()])?], &[])? } else { { let o200 = rt::get(&v_said, rt::k(K + 69 /* subject */))?; if rt::truthy(&o200) { o200 } else { rt::k(K + 3 /*  */).clone() } } };
    rt::set_index(&v_said, rt::k(K + 69 /* subject */), w201)?;
    let w202 = v_said.clone();
    rt::set_index(&v_memory, rt::k(K + 22 /* topic */), w202)?;
    v_topics = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if !rt::isa(&v_topics, &[B::list]) {
        let q203 = V::list(vec![]);
        v_topics = q203.clone();
        let w204 = q203.clone();
        rt::set_index(&v_memory, rt::k(K + 23 /* topics */), w204)?;
    }
    let w209 = V::list({ let mut l205: Vec<V> = Vec::new();
    for x206 in rt::iter(&v_topics)? {
    let v_other = x206;
    if !(!rt::is(&v_other, &v_record) && !rt::eq(&{ let o208 = rt::get(&v_other, rt::k(K + 20 /* text */))?; if rt::truthy(&o208) { o208 } else { rt::k(K + 3 /*  */).clone() } }, &{ let o207 = rt::get(&v_said, rt::k(K + 20 /* text */))?; if rt::truthy(&o207) { o207 } else { rt::k(K + 3 /*  */).clone() } })) { continue; }
    l205.push(v_other.clone());
    }
l205 });
    rt::set_slice(&v_topics, &V::None, &V::None, &w209)?;
    let _ = rt::method(&v_topics, "append", &[v_said.clone()], &[])?;
    let w211 = { let o210 = rt::get(&v_said, rt::k(K + 20 /* text */))?; if rt::truthy(&o210) { o210 } else { v_target.clone() } };
    rt::set_index(&v_memory, rt::k(K + 70 /* return_to */), w211)?;
    let w215 = { let mut d212 = rt::Dict::default();
rt::dict_put(&mut d212, rt::k(K + 20 /* text */).clone(), { let o213 = rt::get(&v_said, rt::k(K + 20 /* text */))?; if rt::truthy(&o213) { o213 } else { v_target.clone() } })?;
rt::dict_put(&mut d212, rt::k(K + 67 /* asked */).clone(), v_target.clone())?;
rt::dict_put(&mut d212, rt::k(K + 66 /* asks */).clone(), self::asks_after(&[v_line.clone(), v_target.clone()])?)?;
rt::dict_put(&mut d212, rt::k(K + 18 /* turn */).clone(), V::int(rt::len(&{ let o214 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o214) { o214 } else { V::list(vec![]) } })?))?;
V::dict(d212) };
    rt::set_index(&v_memory, rt::k(K + 71 /* returned */), w215)?;
    let _ = self::_the_answer_on_the_return(&[v_memory.clone(), v_said.clone()])?;
    return Ok(v_said.clone());
}
static SIG__resume: rt::Sig = rt::Sig { name: "_resume", params: &["memory", "record", "target", "line"], positional: 4, vararg: false, kwarg: false };

/// Put the answer that belongs to the topic gone back to on top of the kept answers.
///
/// The kept answers are what a follow-up that names nothing of its own is answered from ("what
/// should i do first", "how long does that take"), and the newest of them is normally the right
/// one because the newest answer is about what the chat is on. Going back to an earlier topic is
/// the one case where that is false, and the store already knows it: it makes the returned topic
/// current. Without this, the answer to the topic they went back to sat behind the answer to the
/// subject in between:
///
///     my boiler keeps losing pressure
///     my daughter is 6 and starts school in september
///     anyway back to the boiler   -> "Back to the boiler, then. What did you want to know about
///                                     it?"
///     what should i do first      -> "Apply through your council by 15 January ..."  (school)
///
/// So the answer whose key words are the returned topic's is moved to the end of the list, which
/// is all the follow-up readers need to draw on it. It stays in the same list, so a reader that
/// checks the answer was really given (`newest_answer`) still checks it, and an answer about
/// nothing the topic names leaves the list alone.
pub fn _the_answer_on_the_return(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_kept = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_record = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_score = V::Undef;
    v_kept = rt::get(&v_memory, rt::k(K + 72 /* entry_answers */))?;
    if (!rt::isa(&v_kept, &[B::list]) || rt::lt(&V::int(rt::len(&v_kept)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    v_wanted = V::set({ let mut t216 = rt::Set::default();
    for x217 in rt::iter(&self::keywords(&[{ let o218 = rt::get(&v_said, rt::k(K + 20 /* text */))?; if rt::truthy(&o218) { o218 } else { rt::k(K + 3 /*  */).clone() } }])?)? {
    let v_word = x217;
    for x219 in rt::iter(&V::tuple(vec![v_word.clone(), self::stem(&[v_word.clone()])?]))? {
    let v_form = x219;
    let y216 = v_form.clone();
    rt::set_put(&mut t216, y216)?;
    }
    }
t216 });
    let z220 = rt::g(n::G_STOPWORDS);
    rt::isub(&mut v_wanted, &z220)?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    let p221_0 = V::None;
    let p221_1 = V::Int(0);
    v_best = p221_0;
    v_best_score = p221_1;
    'l223: for x222 in rt::iter(&v_kept)? {
        v_record = x222;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l223;
        }
        v_forms = V::set({ let mut t224 = rt::Set::default();
        for x225 in rt::iter(&rt::b(B::set, &[{ let o226 = rt::get(&v_record, rt::k(K + 73 /* keys */))?; if rt::truthy(&o226) { o226 } else { rt::k(K + 25).clone() } }], &[])?)? {
        let v_key = x225;
        for x227 in rt::iter(&V::tuple(vec![v_key.clone(), self::stem(&[v_key.clone()])?]))? {
        let v_form = x227;
        let y224 = v_form.clone();
        rt::set_put(&mut t224, y224)?;
        }
        }
t224 });
        v_score = V::int(rt::len(&rt::bit_and(&v_wanted, &rt::sub(&v_forms, &rt::g(n::G_STOPWORDS))?)?)?);
        if rt::gt(&v_score, &v_best_score)? {
            let p228_0 = v_record.clone();
            let p228_1 = v_score.clone();
            v_best = p228_0;
            v_best_score = p228_1;
        }
    }
    if (!rt::truthy(&v_best) || rt::is(&v_best, &rt::index(&v_kept, &V::Int(-1))?)) {
        return Ok(V::None);
    }
    let _ = rt::method(&v_kept, "remove", &[v_best.clone()], &[])?;
    let _ = rt::method(&v_kept, "append", &[v_best.clone()], &[])?;
    let w229 = v_best.clone();
    rt::set_index(&v_memory, rt::k(K + 74 /* entry_answer */), w229)?;
    Ok(V::None)
}
static SIG__the_answer_on_the_return: rt::Sig = rt::Sig { name: "_the_answer_on_the_return", params: &["memory", "said"], positional: 2, vararg: false, kwarg: false };

/// The earlier topic the user went back to on this turn, or None.
///
/// Set by note(); the turn is the number of turns when the line was read, so an answer module
/// knows the return happened just now and not three turns ago.
pub fn resumed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    v_record = rt::get(&v_memory, rt::k(K + 71 /* returned */))?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::truthy(&rt::get(&v_record, rt::k(K + 20 /* text */))?)) {
        return Ok(V::None);
    }
    if !rt::eq(&rt::get(&v_record, rt::k(K + 18 /* turn */))?, &V::int(rt::len(&{ let o230 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o230) { o230 } else { V::list(vec![]) } })?)) {
        return Ok(V::None);
    }
    return Ok(v_record.clone());
}
static SIG_resumed: rt::Sig = rt::Sig { name: "resumed", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The current topic record, or None.
pub fn current(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    v_record = rt::get(&v_memory, rt::k(K + 22 /* topic */))?;
    if (rt::isa(&v_record, &[B::dict]) && rt::truthy(&rt::get(&v_record, rt::k(K + 20 /* text */))?)) {
        return Ok(v_record.clone());
    }
    return Ok(V::None);
}
static SIG_current: rt::Sig = rt::Sig { name: "current", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The word and the verb it may be built from: "saving" -> "saving", "sav", "save".
pub fn _forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms = V::Undef;
    let mut v_base = V::Undef;
    v_forms = V::list(vec![v_word.clone()]);
    if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 75 /* ing */).clone()], &[])?)) {
        v_base = rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?;
        let z231 = V::list(vec![v_base.clone(), rt::add(&v_base, rt::k(K + 11 /* e */))?]);
        rt::iadd(&mut v_forms, &z231)?;
    } else {
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 62 /* ed */).clone()], &[])?)) {
            v_base = rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?;
            let z232 = V::list(vec![v_base.clone(), rt::add(&v_base, rt::k(K + 11 /* e */))?]);
            rt::iadd(&mut v_forms, &z232)?;
        }
    }
    return Ok(v_forms.clone());
}
static SIG__forms: rt::Sig = rt::Sig { name: "_forms", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Two content words name the same thing: "saving" finds "save 5000", "cakes" finds "cake".
pub fn alike(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_one = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_left = V::Undef;
    let mut v_right = V::Undef;
    'l234: for x233 in rt::iter(&self::_forms(&[v_one.clone()])?)? {
        v_left = x233;
        'l236: for x235 in rt::iter(&self::_forms(&[v_other.clone()])?)? {
            v_right = x235;
            if rt::eq(&v_left, &v_right) {
                return Ok(V::Bool(true));
            }
            if (rt::ge(&V::int(rt::len(&v_left)?), &V::Int(4))? && rt::ge(&V::int(rt::len(&v_right)?), &V::Int(4))? && (rt::truthy(&rt::method(&v_left, "startswith", &[v_right.clone()], &[])?) || rt::truthy(&rt::method(&v_right, "startswith", &[v_left.clone()], &[])?))) {
                return Ok(V::Bool(true));
            }
            if (rt::ge(&V::int(rt::len(&v_left)?), &V::Int(5))? && rt::ge(&V::int(rt::len(&v_right)?), &V::Int(5))? && rt::eq(&rt::slice(&v_left, &V::None, &V::Int(5), &V::None)?, &rt::slice(&v_right, &V::None, &V::Int(5), &V::None)?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_alike: rt::Sig = rt::Sig { name: "alike", params: &["one", "other"], positional: 2, vararg: false, kwarg: false };

/// An earlier topic matching what the user named ('back to the laptop', 'back to saving').
pub fn find(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_record = V::Undef;
    let mut v_have = V::Undef;
    v_wanted = self::keywords(&[v_text.clone()])?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    'l239: for x237 in rt::iter(&rt::b(B::reversed, &[{ let o238 = rt::get(&v_memory, rt::k(K + 23 /* topics */))?; if rt::truthy(&o238) { o238 } else { V::list(vec![]) } }], &[])?)? {
        v_record = x237;
        v_have = { let o240 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o240) { o240 } else { V::list(vec![]) } };
        if { let mut r241 = false;
        'g241: for x242 in rt::iter(&v_wanted)? {
        let v_word = x242;
        for x243 in rt::iter(&v_have)? {
        let v_other = x243;
        if rt::truthy(&self::alike(&[v_word.clone(), v_other.clone()])?) { r241 = true; break 'g241; }
        }
        }
r241 } {
            return Ok(v_record.clone());
        }
    }
    return Ok(V::None);
}
static SIG_find: rt::Sig = rt::Sig { name: "find", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the topic record was written for the line being answered right now.
pub fn _this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_turn = V::Undef;
    v_turn = if rt::isa(&v_memory, &[B::dict]) { V::int(rt::len(&{ let o244 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o244) { o244 } else { V::list(vec![]) } })?) } else { V::Int(0) };
    return Ok(V::Bool(rt::eq(&rt::get(&v_record, rt::k(K + 18 /* turn */))?, &v_turn)));
}
static SIG__this_line: rt::Sig = rt::Sig { name: "_this_line", params: &["record", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when a line leans on the current topic: 'how long will it take?', 'and if I...'.
pub fn is_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    let mut v_topic_words = V::Undef;
    let mut v_fresh = V::Undef;
    v_record = self::current(&[v_memory.clone()])?;
    if !rt::truthy(&v_record) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_this_line(&[v_record.clone(), v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_clean = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_clean) || rt::truthy(&self::is_ack(&[v_text.clone()])?) || rt::contains(&rt::g(n::G_GREET), &v_clean)?) {
        return Ok(V::Bool(false));
    }
    v_rest = V::list({ let mut l245: Vec<V> = Vec::new();
    for x246 in rt::iter(&self::words(&[v_text.clone()])?)? {
    let v_word = x246;
    l245.push(v_word.clone());
    }
l245 });
    'l247: loop {
        if !(rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_LEAD_ACKS), &rt::index(&v_rest, &V::Int(0))?)?) { break 'l247; }
        v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
    }
    if rt::truthy(&v_rest) {
        v_clean = rt::method(rt::k(K + 10 /*   */), "join", &[v_rest.clone()], &[])?;
    }
    v_low = v_clean.clone();
    if rt::truthy(&self::_switches(&[v_clean.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_found = self::words(&[v_text.clone()])?;
    if rt::gt(&V::int(rt::len(&v_found)?), &V::Int(16))? {
        return Ok(V::Bool(false));
    }
    v_topic_words = rt::b(B::set, &[{ let o248 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o248) { o248 } else { V::list(vec![]) } }], &[])?;
    v_fresh = V::list({ let mut l249: Vec<V> = Vec::new();
    for x250 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
    let v_k = x250;
    if !!rt::contains(&v_topic_words, &v_k)? { continue; }
    l249.push(v_k.clone());
    }
l249 });
    if (rt::truthy(&rt::method(&rt::g(n::G_KIND_ASK), "search", &[v_low.clone()], &[])?) && rt::le(&V::int(rt::len(&v_found)?), &V::Int(10))?) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_CONTINUATION_START), &rt::index(&v_found, &V::Int(0))?)? {
        if (rt::le(&V::int(rt::len(&v_fresh)?), &V::Int(2))? && rt::le(&V::int(rt::len(&v_found)?), &V::Int(8))?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_PROPERTY), "search", &[v_low.clone()], &[])?) && rt::le(&V::int(rt::len(&v_fresh)?), &V::Int(3))? && rt::le(&V::int(rt::len(&v_found)?), &V::Int(10))?) {
            return Ok(V::Bool(true));
        }
    }
    if ({ let mut r251 = false;
    'g251: for x252 in rt::iter(&v_found)? {
    let v_word = x252;
    if rt::contains(&rt::g(n::G_REFERRING), &v_word)? { r251 = true; break 'g251; }
    }
r251 } && rt::le(&V::int(rt::len(&v_fresh)?), &V::Int(3))?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::le(&V::int(rt::len(&v_fresh)?), &V::Int(1))? && rt::le(&V::int(rt::len(&v_found)?), &V::Int(8))?)));
}
static SIG_is_follow_up: rt::Sig = rt::Sig { name: "is_follow_up", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The last n topic texts, oldest first, for understanding a follow-up in context.
pub fn context(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_n = a[1].clone();
    let mut v_records = V::Undef;
    v_records = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if !rt::isa(&v_records, &[B::list]) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l253: Vec<V> = Vec::new();
    for x254 in rt::iter(&rt::slice(&v_records, &rt::neg(&v_n)?, &V::None, &V::None)?)? {
    let v_r = x254;
    if !rt::truthy(&rt::get(&v_r, rt::k(K + 20 /* text */))?) { continue; }
    l253.push(rt::method(&v_r, "get", &[rt::k(K + 20 /* text */).clone(), rt::k(K + 3 /*  */).clone()], &[])?);
    }
l253 }));
}
static SIG_context: rt::Sig = rt::Sig { name: "context", params: &["memory", "n"], positional: 2, vararg: false, kwarg: false };

/// The line plus the topic it follows, e.g. 'how long will it take? (earlier: ...)'.
pub fn expand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_earlier = V::Undef;
    v_record = self::current(&[v_memory.clone()])?;
    if (rt::truthy(&v_record) && rt::truthy(&self::is_follow_up(&[v_text.clone(), v_memory.clone()])?)) {
        v_earlier = { let o255 = self::context(&[v_memory.clone(), V::Int(2)])?; if rt::truthy(&o255) { o255 } else { V::list(vec![rt::index(&v_record, rt::k(K + 20 /* text */))?]) } };
        return Ok(rt::add(&rt::add(&rt::add(&v_text, rt::k(K + 76 /*  (earlier:  */))?, &rt::method(rt::k(K + 77 /*  /  */), "join", &[v_earlier.clone()], &[])?)?, rt::k(K + 78 /* ) */))?);
    }
    return Ok(v_text.clone());
}
static SIG_expand: rt::Sig = rt::Sig { name: "expand", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The -ing form of a verb, spelled the way people spell it: get -> getting, make -> making.
pub fn _gerund(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_verb = a[0].clone();
    if rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 79 /* ie */).clone()], &[])?) {
        return Ok(rt::add(&rt::slice(&v_verb, &V::None, &V::Int(-2), &V::None)?, rt::k(K + 80 /* ying */))?);
    }
    if (rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 11 /* e */).clone()], &[])?) && !rt::truthy(&rt::method(&v_verb, "endswith", &[rt::k(K + 81).clone()], &[])?)) {
        return Ok(rt::add(&rt::slice(&v_verb, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 75 /* ing */))?);
    }
    if (rt::gt(&V::int(rt::len(&v_verb)?), &V::Int(2))? && !rt::contains(rt::k(K + 82 /* aeiouwxy */), &rt::index(&v_verb, &V::Int(-1))?)? && rt::contains(rt::k(K + 12 /* aeiou */), &rt::index(&v_verb, &V::Int(-2))?)? && !rt::contains(rt::k(K + 12 /* aeiou */), &rt::index(&v_verb, &V::Int(-3))?)?) {
        return Ok(rt::add(&rt::add(&v_verb, &rt::index(&v_verb, &V::Int(-1))?)?, rt::k(K + 75 /* ing */))?);
    }
    return Ok(rt::add(&v_verb, rt::k(K + 75 /* ing */))?);
}
static SIG__gerund: rt::Sig = rt::Sig { name: "_gerund", params: &["verb"], positional: 1, vararg: false, kwarg: false };

/// The line without the words that only say they are thinking of getting the thing.
pub fn _strip_considering(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_source = a[0].clone();
    let mut v_stripped = V::Undef;
    'l256: loop {
        v_stripped = rt::method(&rt::g(n::G__CONSIDERING), "sub", &[rt::k(K + 3 /*  */).clone(), v_source.clone()], &[])?;
        if rt::eq(&v_stripped, &v_source) {
            return Ok(v_source.clone());
        }
        v_source = v_stripped.clone();
    }
}
static SIG__strip_considering: rt::Sig = rt::Sig { name: "_strip_considering", params: &["source"], positional: 1, vararg: false, kwarg: false };

/// Whether a clause only announces that something is coming: "one more thing", "quick one".
///
/// The hand-off phrases are the reading engine's own list, so a phrase added there is read here
/// too (bot/understanding/lexicon.py, `HANDOFF_LEADS`). A clause that goes on to name something
/// of its own is not an announcement: "the last thing i need is another bill" is about the bill.
pub fn _only_a_handoff(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_head = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_lead = V::Undef;
    v_text = rt::method(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o257 = v_head.clone(); if rt::truthy(&o257) { o257 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 83 /*  ,.;:!?- */).clone()], &[])?;
    v_text = rt::method(&rt::method(&rt::g(n::G__HANDOFF_THROAT), "sub", &[rt::k(K + 3 /*  */).clone(), v_text.clone()], &[])?, "strip", &[rt::k(K + 83 /*  ,.;:!?- */).clone()], &[])?;
    'l259: for x258 in rt::iter(&rt::b(B::sorted, &[rt::g(crate::understanding::lexicon::n::G_HANDOFF_LEADS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_lead = x258;
        if (rt::eq(&v_text, &v_lead) || (rt::truthy(&rt::method(&v_text, "startswith", &[v_lead.clone()], &[])?) && !rt::truthy(&self::keywords(&[rt::slice(&v_text, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?])?))) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__only_a_handoff: rt::Sig = rt::Sig { name: "_only_a_handoff", params: &["head"], positional: 1, vararg: false, kwarg: false };

/// The words that name a person in the user's life ("my son"), in the forms keywords keeps.
///
/// facts.py's own list, imported late: facts.py reads this module through named.py, so an import
/// at the top of the file would come back with a half-built module. Read once and kept, because
/// gist runs on every line.
pub fn _the_people(a: &[V]) -> R {
    let _depth = rt::enter()?;
    if !rt::truthy(&rt::g(n::G__PEOPLE)) {
        let _ = rt::import_from(crate::memory::facts::ID, "RELATIONS")?;
        rt::gset(n::G__PEOPLE, rt::freeze({ let mut t260 = rt::Set::default();
        for x261 in rt::iter(&rt::g(crate::memory::facts::n::G_RELATIONS))? {
        let v_word = x261;
        for x262 in rt::iter(&V::tuple(vec![v_word.clone(), self::stem(&[v_word.clone()])?]))? {
        let v_form = x262;
        let y260 = v_form.clone();
        rt::set_put(&mut t260, y260)?;
        }
        }
t260 }));
    }
    return Ok(rt::g(n::G__PEOPLE));
}
static SIG__the_people: rt::Sig = rt::Sig { name: "_the_people", params: &[], positional: 0, vararg: false, kwarg: false };

/// Whether a content word can be part of a date and nothing else: "saturday", "next",
/// "christmas", "son".
///
/// The forms are compared as well as the words, because `keywords` stems what it keeps:
/// "christmas" comes back as "christma".
pub fn _a_word_of_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms_ = V::Undef;
    v_forms_ = V::tuple(vec![v_word.clone(), self::stem(&[v_word.clone()])?]);
    return Ok(V::Bool(({ let mut r265 = false;
    'g265: for x266 in rt::iter(&v_forms_)? {
    let v_form = x266;
    if rt::contains(&rt::g(n::G__DATE_OCCASIONS), &v_form)? { r265 = true; break 'g265; }
    }
r265 } || { let mut r267 = false;
    'g267: for x268 in rt::iter(&v_forms_)? {
    let v_form = x268;
    if rt::contains(&rt::g(n::G__TIME_WORDS), &v_form)? { r267 = true; break 'g267; }
    }
r267 } || rt::contains(&rt::g(n::G__DATE_FILLER), &v_word)? || { let mut r269 = false;
    'g269: for x270 in rt::iter(&v_forms_)? {
    let v_form = x270;
    if rt::contains(&rt::g(n::G__A_FIGURE), &v_form)? { r269 = true; break 'g269; }
    }
r269 } || { let mut r271 = false;
    'g271: for x272 in rt::iter(&v_forms_)? {
    let v_form = x272;
    if rt::contains(&self::_the_people(&[])?, &v_form)? { r271 = true; break 'g271; }
    }
r271 })));
}
static SIG__a_word_of_a_date: rt::Sig = rt::Sig { name: "_a_word_of_a_date", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a clause only says when a day is: "my son's birthday is next saturday".
///
/// Every content word has to be one of the day, a word of the date, a figure or a person: a
/// clause that says anything else ("my knee hurts", "my mum is 78 and keeps falling") is about
/// that thing, and the person in it is what the line is about.
pub fn _only_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_kept = V::Undef;
    v_kept = self::keywords(&[v_clause.clone()])?;
    if (!rt::truthy(&v_kept) || !{ let mut r273 = false;
    'g273: for x274 in rt::iter(&v_kept)? {
    let v_word = x274;
    if rt::contains(&rt::g(n::G__DATE_OCCASIONS), &self::stem(&[v_word.clone()])?)? { r273 = true; break 'g273; }
    }
r273 }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r275 = true;
    'g275: for x276 in rt::iter(&v_kept)? {
    let v_word = x276;
    if !rt::truthy(&self::_a_word_of_a_date(&[v_word.clone()])?) { r275 = false; break 'g275; }
    }
r275 }));
}
static SIG__only_a_date: rt::Sig = rt::Sig { name: "_only_a_date", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The clause that names the thing a dated line is about, or "".
///
/// "my son's birthday is next saturday and i want to bake him a cake" led with the date, so the
/// subject came back as "son birthday": the chat was on nothing to bake, the allergy line after
/// it attached to no thing, and "how long will that take?" was carried as "how long will son
/// birthday take", which no entry answers. The thing they are making is the subject.
///
/// A comma is the same break as an "and" here: "my sons birthday is next saturday, im doing a
/// cake" is one dated line with one thing being made.
pub fn _the_thing_after_a_date(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_head = V::Undef;
    let mut v_tail = V::Undef;
    v_parts = rt::b(B::re_split, &[rt::k(K + 84 /* \\b(?:and|but)\\b|[,;] */).clone(), v_text.clone()], &[("maxsplit", V::Int(1))])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    let w277 = v_parts.clone();
    let u277 = rt::unpack(&w277, 2)?;
    v_head = u277[0].clone();
    v_tail = u277[1].clone();
    if (!rt::truthy(&self::_only_a_date(&[v_head.clone()])?) || !rt::truthy(&self::keywords(&[v_tail.clone()])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(if rt::truthy(&rt::method(&rt::g(n::G__MAKING_A_THING), "search", &[v_tail.clone()], &[])?) { v_tail.clone() } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__the_thing_after_a_date: rt::Sig = rt::Sig { name: "_the_thing_after_a_date", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The short noun phrase a line is really about: "birthday cake", "kitchen tap", "turkey".
///
/// "A birthday cake for my son, 8, this weekend." is about the birthday cake; "Cook a turkey
/// for Christmas." is about the turkey; "the tap in the kitchen keeps dripping" is about the
/// tap in the kitchen. It keeps the words that carry the meaning and drops the rest.
pub fn gist(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_source = V::Undef;
    let mut v_switcher = V::Undef;
    let mut v_dated = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_trimmed = V::Undef;
    let mut v_buying = V::Undef;
    let mut v_wished = V::Undef;
    let mut v__ = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_before_split = V::Undef;
    let mut v_segments = V::Undef;
    let mut v_head = V::Undef;
    let mut v_after_handoff = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_part = V::Undef;
    let mut v_later = V::Undef;
    v_source = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o278 = v_text.clone(); if rt::truthy(&o278) { o278 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    v_source = rt::method(&rt::g(n::G__CORRECTION_LEAD), "sub", &[rt::k(K + 3 /*  */).clone(), v_source.clone()], &[])?;
    'l280: for x279 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_SWITCHERS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_switcher = x279;
        if rt::truthy(&rt::method(&v_source, "startswith", &[v_switcher.clone()], &[])?) {
            v_source = rt::method(&rt::slice(&v_source, &V::int(rt::len(&v_switcher)?), &V::None, &V::None)?, "lstrip", &[rt::k(K + 85 /*  ,.!- */).clone()], &[])?;
            break 'l280;
        }
    }
    v_dated = self::_the_thing_after_a_date(&[v_source.clone()])?;
    if rt::truthy(&v_dated) {
        v_source = v_dated.clone();
    }
    v_source = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G__PHRASAL_RE), "sub", &[rt::k(K + 10 /*   */).clone(), v_source.clone()], &[])?)?], &[])?;
    v_source = rt::index(&rt::method(&rt::g(n::G__RELATION), "split", &[v_source.clone()], &[])?, &V::Int(0))?;
    v_whole = v_source.clone();
    if rt::truthy(&rt::method(&rt::g(n::G__FRAME_ASK), "search", &[v_source.clone()], &[])?) {
        v_trimmed = rt::method(&rt::method(&rt::g(n::G__WITHOUT_CLAUSE), "sub", &[rt::k(K + 3 /*  */).clone(), v_source.clone()], &[])?, "strip", &[rt::k(K + 86 /*  ,.;:!? */).clone()], &[])?;
        if (rt::truthy(&v_trimmed) && rt::truthy(&self::keywords(&[v_trimmed.clone()])?)) {
            v_source = v_trimmed.clone();
        }
    }
    v_source = self::_strip_considering(&[v_source.clone()])?;
    v_buying = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__BUYING_A_STATE), "match", &[v_source.clone()], &[])?));
    v_wished = V::Bool(false);
    'l282: for x281 in rt::iter(&rt::b(B::range, &[if !rt::truthy(&v_buying) { V::Int(3) } else { V::Int(0) }], &[])?)? {
        v__ = x281;
        v_stripped = rt::method(&rt::g(n::G__WISH_RE), "sub", &[rt::k(K + 3 /*  */).clone(), v_source.clone()], &[])?;
        if (rt::eq(&v_stripped, &v_source) || !rt::truthy(&rt::method(&v_stripped, "strip", &[rt::k(K + 86 /*  ,.;:!? */).clone()], &[])?)) {
            break 'l282;
        }
        v_source = v_stripped.clone();
        v_wished = V::Bool(true);
    }
    v_before_split = v_source.clone();
    v_segments = rt::b(B::re_split, &[rt::k(K + 87 /* \\b(?:for|tonight|today|tomorrow|yesterday|this|next)\\b */).clone(), v_source.clone()], &[])?;
    v_source = rt::index(&v_segments, &V::Int(0))?;
    if (!rt::truthy(&v_wished) && !rt::truthy(&v_buying)) {
        v_source = rt::method(&rt::g(n::G__LEAD), "sub", &[rt::k(K + 3 /*  */).clone(), rt::method(&v_source, "strip", &[rt::k(K + 86 /*  ,.;:!? */).clone()], &[])?], &[])?;
        'l283: loop {
            v_trimmed = rt::method(&rt::g(n::G__LEAD_QUESTION), "sub", &[rt::k(K + 3 /*  */).clone(), v_source.clone()], &[])?;
            if (rt::eq(&v_trimmed, &v_source) || !rt::truthy(&rt::strip(&v_trimmed)?)) {
                break 'l283;
            }
            v_source = v_trimmed.clone();
        }
    }
    v_source = self::_strip_considering(&[v_source.clone()])?;
    let w284 = rt::method(&v_source, "partition", &[rt::k(K + 88 /* , */).clone()], &[])?;
    let u284 = rt::unpack(&w284, 3)?;
    v_head = u284[0].clone();
    v__ = u284[1].clone();
    v_after_handoff = u284[2].clone();
    v_source = if (rt::truthy(&rt::strip(&v_after_handoff)?) && rt::truthy(&self::_only_a_handoff(&[v_head.clone()])?)) { v_after_handoff.clone() } else { rt::index(&rt::b(B::re_split, &[rt::k(K + 89 /* [,;] */).clone(), v_source.clone()], &[])?, &V::Int(0))? };
    v_kept = V::list({ let mut l285: Vec<V> = Vec::new();
    for x286 in rt::iter(&self::keywords(&[v_source.clone()])?)? {
    let v_word = x286;
    if !!rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? { continue; }
    l285.push(v_word.clone());
    }
l285 });
    'l287: loop {
        if !(rt::truthy(&v_kept) && rt::contains(&rt::g(n::G__TIME_WORDS), &rt::index(&v_kept, &V::Int(-1))?)?) { break 'l287; }
        let _ = rt::method(&v_kept, "pop", &[], &[])?;
    }
    if (rt::truthy(&v_kept) && { let mut r288 = true;
    'g288: for x289 in rt::iter(&v_kept)? {
    let v_word = x289;
    if !rt::contains(&rt::g(n::G__A_FIGURE), &v_word)? { r288 = false; break 'g288; }
    }
r288 }) {
        'l291: for x290 in rt::iter(&rt::slice(&v_segments, &V::Int(1), &V::None, &V::None)?)? {
            v_part = x290;
            v_later = V::list({ let mut l292: Vec<V> = Vec::new();
            for x293 in rt::iter(&self::keywords(&[v_part.clone()])?)? {
            let v_word = x293;
            if !(!rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? && !rt::contains(&rt::g(n::G__TIME_WORDS), &v_word)?) { continue; }
            l292.push(v_word.clone());
            }
l292 });
            if (rt::truthy(&v_later) && !{ let mut r294 = true;
            'g294: for x295 in rt::iter(&v_later)? {
            let v_word = x295;
            if !rt::contains(&rt::g(n::G__A_FIGURE), &v_word)? { r294 = false; break 'g294; }
            }
r294 }) {
                v_kept = v_later.clone();
                break 'l291;
            }
        }
    }
    if (!rt::truthy(&v_kept) && rt::truthy(&v_wished)) {
        'l297: for x296 in rt::iter(&V::tuple(vec![v_before_split.clone(), v_whole.clone()]))? {
            v_source = x296;
            v_kept = V::list({ let mut l298: Vec<V> = Vec::new();
            for x299 in rt::iter(&self::keywords(&[v_source.clone()])?)? {
            let v_word = x299;
            if !(!rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? && !rt::contains(&rt::g(n::G__TIME_WORDS), &v_word)?) { continue; }
            l298.push(v_word.clone());
            }
l298 });
            if rt::truthy(&v_kept) {
                break 'l297;
            }
        }
    }
    if !rt::truthy(&v_kept) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_kept, &V::None, &rt::g(n::G__MAX_SUBJECT), &V::None)?], &[])?);
}
static SIG_gist: rt::Sig = rt::Sig { name: "gist", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The home space a line only says the size of, or "" when it says more than that.
///
/// "my flat is small" -> "my flat", "the kitchen is really tiny" -> "the kitchen",
/// "my kitchen is tiny and the oven is broken" -> "" (the line names something else too),
/// "the garden is small" -> "" (a place with room in it, but not a space inside the home).
pub fn _room_limit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words_ = V::Undef;
    let mut v_found = V::Undef;
    let mut v_head = V::Undef;
    v_words_ = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o300 = v_text.clone(); if rt::truthy(&o300) { o300 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G__ROOM_LIMIT), "match", &[v_words_.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_head = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 90 /* head */).clone()], &[])?, "strip", &[rt::k(K + 83 /*  ,.;:!?- */).clone()], &[])?;
    if !rt::truthy(&v_head) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(if rt::contains(&rt::g(n::G__HOME_SPACES), &rt::index(&rt::split(&v_head)?, &V::Int(-1))?)? { v_head.clone() } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__room_limit: rt::Sig = rt::Sig { name: "_room_limit", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The record a detail line points back at, or None.
///
/// A line that only says a detail of the thing the chat is on ("he is allergic to nuts" after
/// a birthday cake) is still a topic: the answer it reached is about the cake, and the line
/// itself is in the turns. But ask a follow-up of it - "how long will it take, start to
/// finish?" - and the words it lends are the nuts, which reach nothing, so the answer already
/// given comes back with "Same as before" in front of it. The record carries the thing it was
/// a detail of, and that is the subject a follow-up leans on.
pub fn _thing_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_back = V::Undef;
    let mut v_other = V::Undef;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::None);
    }
    v_back = rt::str(&{ let o301 = rt::get(&v_record, rt::k(K + 28 /* of */))?; if rt::truthy(&o301) { o301 } else { rt::k(K + 3 /*  */).clone() } });
    if !rt::truthy(&v_back) {
        return Ok(V::None);
    }
    'l304: for x302 in rt::iter(&rt::b(B::reversed, &[{ let o303 = rt::get(&v_memory, rt::k(K + 23 /* topics */))?; if rt::truthy(&o303) { o303 } else { V::list(vec![]) } }], &[])?)? {
        v_other = x302;
        if (rt::isa(&v_other, &[B::dict]) && rt::eq(&rt::str(&{ let o305 = rt::get(&v_other, rt::k(K + 20 /* text */))?; if rt::truthy(&o305) { o305 } else { rt::k(K + 3 /*  */).clone() } }), &v_back)) {
            return Ok(v_other.clone());
        }
    }
    return Ok(V::None);
}
static SIG__thing_of: rt::Sig = rt::Sig { name: "_thing_of", params: &["memory", "record"], positional: 2, vararg: false, kwarg: false };

/// The last topic that names something, rather than only saying how much room there is.
///
/// When every topic so far is a size line there is nothing to fold back into, so the record is
/// read as it always was: "my kitchen is tiny" is about the kitchen tiny, and a follow-up after
/// it is answered the way it was before this rule.
pub fn _about_record(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_records = V::Undef;
    let mut v_record = V::Undef;
    v_records = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if !rt::isa(&v_records, &[B::list]) {
        return Ok({ let o307 = self::current(&[v_memory.clone()])?; if rt::truthy(&o307) { o307 } else { V::dict(rt::Dict::default()) } });
    }
    'l309: for x308 in rt::iter(&rt::b(B::reversed, &[v_records.clone()], &[])?)? {
        v_record = x308;
        if (!rt::isa(&v_record, &[B::dict]) || rt::truthy(&self::_room_limit(&[rt::get(&v_record, rt::k(K + 20 /* text */))?])?)) {
            continue 'l309;
        }
        if rt::truthy(&self::_names_nothing(&[v_record.clone()])?) {
            continue 'l309;
        }
        return Ok(v_record.clone());
    }
    return Ok({ let o311 = self::current(&[v_memory.clone()])?; if rt::truthy(&o311) { o311 } else { V::dict(rt::Dict::default()) } });
}
static SIG__about_record: rt::Sig = rt::Sig { name: "_about_record", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a topic record says nothing of its own about what is being talked about.
pub fn _names_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    if rt::truthy(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&{ let o312 = rt::get(&v_record, rt::k(K + 69 /* subject */))?; if rt::truthy(&o312) { o312 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::gist(&[{ let o313 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o313) { o313 } else { rt::k(K + 3 /*  */).clone() } }])?)));
}
static SIG__names_nothing: rt::Sig = rt::Sig { name: "_names_nothing", params: &["record"], positional: 1, vararg: false, kwarg: false };

/// What the conversation is about now, as a noun phrase other modules can use.
///
/// The plan the person gave if there is one ("birthday cake"), otherwise the gist of the
/// current topic ("xmas dinner"). Empty when the conversation has no subject yet.
pub fn subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_known = V::Undef;
    let mut v_record = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_now = V::Undef;
    let mut v_planned = V::Undef;
    v_known = if rt::isa(&rt::get(&v_memory, rt::k(K + 57 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 57 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_record = self::_about_record(&[v_memory.clone()])?;
    v_thing = self::_thing_of(&[v_memory.clone(), v_record.clone()])?;
    if !rt::is_none(&v_thing) {
        v_record = v_thing.clone();
    }
    v_now = { let o316 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&{ let o317 = rt::get(&v_record, rt::k(K + 69 /* subject */))?; if rt::truthy(&o317) { o317 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?; if rt::truthy(&o316) { o316 } else { self::gist(&[{ let o315 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o315) { o315 } else { self::topic_text(&[v_memory.clone()])? } }])? } };
    v_planned = self::gist(&[{ let o318 = rt::get(&v_known, rt::k(K + 91 /* plan */))?; if rt::truthy(&o318) { o318 } else { rt::k(K + 3 /*  */).clone() } }])?;
    if (rt::truthy(&v_planned) && rt::truthy(&v_now) && rt::contains(&v_now, &v_planned)?) {
        return Ok(v_planned.clone());
    }
    return Ok({ let o319 = v_now.clone(); if rt::truthy(&o319) { o319 } else { v_planned.clone() } });
}
static SIG_subject: rt::Sig = rt::Sig { name: "subject", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn topic_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    v_record = self::current(&[v_memory.clone()])?;
    return Ok(if rt::truthy(&v_record) { rt::index(&v_record, rt::k(K + 20 /* text */))? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG_topic_text: rt::Sig = rt::Sig { name: "topic_text", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The first word of the line that is the person's own action, and its base form.
///
/// "im thinking of getting a rescue dog" opens on "getting": the ask about time is about the
/// dog, and "get a rescue dog" is the phrase the answer is indexed by. Looking at every word,
/// not only the ones after "to", is what finds it - "i want to lose a stone" puts the action
/// after "to", "im learning to drive" puts it first.
pub fn _the_action_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    'l321: for x320 in rt::iter(&rt::b(B::enumerate, &[v_line.clone()], &[])?)? {
        let w322 = x320;
        let u322 = rt::unpack(&w322, 2)?;
        v_index = u322[0].clone();
        v_word = u322[1].clone();
        v_found = rt::bit_and(&self::forms(&[v_word.clone()])?, &rt::g(n::G_ACTION))?;
        if !rt::truthy(&v_found) {
            continue 'l321;
        }
        v_before = rt::slice(&v_line, &V::None, &v_index, &V::None)?;
        if (rt::truthy(&v_before) && rt::contains(&rt::g(n::G_ACTION_AFTER), &rt::index(&v_before, &V::Int(-1))?)?) {
        } else {
            if { let mut r323 = false;
            'g323: for x324 in rt::iter(&v_before)? {
            let v_word = x324;
            if !rt::contains(&rt::g(n::G_PERSON_LEAD), &v_word)? { r323 = true; break 'g323; }
            }
r323 } {
                continue 'l321;
            }
        }
        return Ok(V::tuple(vec![v_index.clone(), rt::index(&rt::b(B::sorted, &[v_found.clone()], &[("key", V::Builtin(B::len))])?, &V::Int(0))?]));
    }
    return Ok(rt::k(K + 92).clone());
}
static SIG__the_action_word: rt::Sig = rt::Sig { name: "_the_action_word", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The action the conversation is on ("lose a stone", "learn spanish"), or "".
///
/// A topic that is a thing rather than an action ("my boiler is making a noise") has none, so
/// the caller names the thing its own way.
pub fn action(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_index = V::Undef;
    let mut v_base = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_words_of_the_action = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[self::topic_text(&[v_memory.clone()])?])?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_line = rt::split(&v_said)?;
    let w325 = self::_the_action_word(&[v_line.clone()])?;
    let u325 = rt::unpack(&w325, 2)?;
    v_index = u325[0].clone();
    v_base = u325[1].clone();
    if rt::is_none(&v_index) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_tail = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_line, &v_index, &V::None, &V::None)?], &[])?;
    v_tail = rt::index(&rt::b(B::re_split, &[rt::k(K + 93 /* \\b(?:and|but|because|so|then|when|if|before|after)\\b */).clone(), v_tail.clone()], &[])?, &V::Int(0))?;
    v_words_of_the_action = rt::slice(&rt::split(&v_tail)?, &V::None, &rt::g(n::G_MAX_ACTION), &V::None)?;
    let w326 = v_base.clone();
    rt::set_index(&v_words_of_the_action, &V::Int(0), w326)?;
    return Ok(rt::strip(&rt::method(rt::k(K + 10 /*   */), "join", &[v_words_of_the_action.clone()], &[])?)?);
}
static SIG_action: rt::Sig = rt::Sig { name: "action", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A bare duration ask written out with the action in it.
///
/// "how long will it take?" after "i want to lose a stone" -> "how long will it take to lose a
/// stone?", the question the knowledge base has an entry for. None when the line is not a bare
/// duration ask, or the conversation is on a thing rather than an action, so the caller keeps
/// its own way of naming what the answer is about.
pub fn written_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_done = V::Undef;
    let mut v_said = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_low) || !rt::truthy(&rt::method(&rt::g(n::G_DURATION_ASK), "search", &[v_low.clone()], &[])?)) {
        return Ok(V::None);
    }
    if { let mut r327 = false;
    'g327: for x328 in rt::iter(&rt::split(&v_low)?)? {
    let v_word = x328;
    if !rt::contains(&rt::g(n::G_DURATION_WORDS), &v_word)? { r327 = true; break 'g327; }
    }
r327 } {
        return Ok(V::None);
    }
    v_done = self::action(&[v_memory.clone()])?;
    if !rt::truthy(&v_done) {
        return Ok(V::None);
    }
    v_said = rt::method(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&v_text))?], &[])?, "rstrip", &[rt::k(K + 94 /* ?.!  */).clone()], &[])?;
    return Ok(rt::add(&rt::add(&rt::add(&v_said, rt::k(K + 95 /*  to  */))?, &v_done)?, rt::k(K + 41 /* ? */))?);
}
static SIG_written_out: rt::Sig = rt::Sig { name: "written_out", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether a line named a thing at all, rather than an attribute of one or a state of one.
pub fn _named_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing = V::Undef;
    v_thing = self::gist(&[v_line.clone()])?;
    if (!rt::truthy(&v_thing) || rt::contains(&rt::g(n::G_NOT_A_THING), &v_thing)?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if { let mut r329 = true;
    'g329: for x330 in rt::iter(&rt::split(&v_thing)?)? {
    let v_word = x330;
    if !rt::contains(&rt::g(n::G_ATTRIBUTE_WORDS), &v_word)? { r329 = false; break 'g329; }
    }
r329 } {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    if rt::contains(&rt::g(n::G_A_STATE), &rt::index(&rt::split(&v_thing)?, &V::Int(-1))?)? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(v_thing.clone());
}
static SIG__named_a_thing: rt::Sig = rt::Sig { name: "_named_a_thing", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The thing the last few lines named, as few words ("bread", "bike"), or "".
pub fn _the_thing_on_the_table(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::None };
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l332: for x331 in rt::iter(&rt::slice(&rt::b(B::list, &[rt::b(B::reversed, &[v_turns.clone()], &[])?], &[])?, &V::None, &V::Int(4), &V::None)?)? {
        v_turn = x331;
        v_line = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o333 = rt::get(&{ let o335 = v_turn.clone(); if rt::truthy(&o335) { o335 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 57 /* user */))?; if rt::truthy(&o333) { o333 } else { rt::k(K + 3 /*  */).clone() } }) } else { rt::k(K + 3 /*  */).clone() };
        v_thing = self::_named_a_thing(&[v_line.clone()])?;
        if rt::truthy(&v_thing) {
            return Ok(v_thing.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_thing_on_the_table: rt::Sig = rt::Sig { name: "_the_thing_on_the_table", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// A line that asks one attribute of the thing on the table, written out with the thing.
///
/// None when the line is not only an attribute, or the chat has no thing to put in it, so the
/// caller keeps the answer it would have given.
pub fn attribute_of_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_low = V::Undef;
    let mut v_frame = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    if (!rt::truthy(&v_low) || rt::gt(&V::int(rt::len(&rt::split(&v_low)?)?), &V::Int(5))?) {
        return Ok(V::None);
    }
    if { let mut r336 = false;
    'g336: for x337 in rt::iter(&rt::split(&v_low)?)? {
    let v_word = x337;
    if !rt::contains(&rt::g(n::G_ATTRIBUTE_WORDS), &v_word)? { r336 = true; break 'g336; }
    }
r336 } {
        return Ok(V::None);
    }
    v_frame = V::None;
    'l339: for x338 in rt::iter(&rt::g(n::G_ONE_ATTRIBUTE))? {
        let w340 = x338;
        let u340 = rt::unpack(&w340, 2)?;
        v_pattern = u340[0].clone();
        v_said = u340[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_low.clone()], &[])?) {
            v_frame = v_said.clone();
            break 'l339;
        }
    }
    if rt::is_none(&v_frame) {
        return Ok(V::None);
    }
    v_thing = self::_the_thing_on_the_table(&[v_memory.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    return Ok(rt::method(&v_frame, "format", &[], &[("thing", v_thing.clone())])?);
}
static SIG_attribute_of_the_thing: rt::Sig = rt::Sig { name: "attribute_of_the_thing", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The key words of the entry a line is about, in the fewest words.
///
/// It is the part of a knowledge entry's key that the line actually used, so a long question
/// comes back as its subject: 'how long do I cook a 2kg chicken?' -> ['chicken'], 'any tips for
/// Rome in July?' -> ['rome']. Knowing just the subject is what lets a follow-up ('and if I
/// stuff it?') be read as being about the chicken and not about its cooking time. When the
/// line on its own reaches no entry, the earlier topics in memory are tried, so a follow-up of
/// a follow-up still finds the thing they were talking about.
pub fn key_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_record = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_found = V::Undef;
    let mut v_text_ = V::Undef;
    if !rt::is_none(&v_memory) {
        'l343: for x341 in rt::iter(&rt::b(B::reversed, &[{ let o342 = rt::get(&v_memory, rt::k(K + 23 /* topics */))?; if rt::truthy(&o342) { o342 } else { V::list(vec![]) } }], &[])?)? {
            v_record = x341;
            if (!rt::isa(&v_record, &[B::dict]) || !rt::eq(&rt::str(&{ let o344 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o344) { o344 } else { rt::k(K + 3 /*  */).clone() } }), &rt::str(&v_text))) {
                continue 'l343;
            }
            if rt::truthy(&self::_this_line(&[v_record.clone(), v_memory.clone()])?) {
                break 'l343;
            }
            v_thing = self::_thing_of(&[v_memory.clone(), v_record.clone()])?;
            if !rt::is_none(&v_thing) {
                v_found = self::_key_subject(&[rt::str(&{ let o345 = rt::get(&v_thing, rt::k(K + 20 /* text */))?; if rt::truthy(&o345) { o345 } else { rt::k(K + 3 /*  */).clone() } })])?;
                if rt::truthy(&v_found) {
                    return Ok(v_found.clone());
                }
            }
            break 'l343;
        }
    }
    v_found = self::_key_subject(&[v_text.clone()])?;
    if rt::truthy(&v_found) {
        return Ok(v_found.clone());
    }
    if !rt::is_none(&v_memory) {
        'l348: for x346 in rt::iter(&rt::b(B::reversed, &[{ let o347 = rt::get(&v_memory, rt::k(K + 23 /* topics */))?; if rt::truthy(&o347) { o347 } else { V::list(vec![]) } }], &[])?)? {
            v_record = x346;
            v_text_ = if rt::isa(&v_record, &[B::dict]) { rt::get(&v_record, rt::k(K + 20 /* text */))? } else { V::None };
            v_found = self::_key_subject(&[rt::str(&{ let o349 = v_text_.clone(); if rt::truthy(&o349) { o349 } else { rt::k(K + 3 /*  */).clone() } })])?;
            if rt::truthy(&v_found) {
                return Ok(v_found.clone());
            }
        }
    }
    return Ok(rt::slice(&self::keywords(&[v_text.clone()])?, &V::None, &V::Int(3), &V::None)?);
}
static SIG_key_subject: rt::Sig = rt::Sig { name: "key_subject", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// The body part a line complains about, or None.
///
/// Lazy, because the store keeps no facts of its own: the part table is the knowledge base's.
pub fn _the_part_a_complaint_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let _ = rt::import_from(crate::knowledge::body::ID, "the_part_that_hurts")?;
    return Ok(crate::knowledge::body::the_part_that_hurts(&[v_text.clone()])?);
}
static SIG__the_part_a_complaint_is_about: rt::Sig = rt::Sig { name: "_the_part_a_complaint_is_about", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words after the cause in a complaint, or an empty set when it names none.
pub fn _the_cause_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::method(&rt::g(n::G_CAUSE_OF_THE_COMPLAINT), "search", &[rt::lower(&rt::str(&{ let o350 = v_text.clone(); if rt::truthy(&o350) { o350 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(rt::b(B::set, &[self::words(&[rt::slice(&rt::lower(&rt::str(&{ let o351 = v_text.clone(); if rt::truthy(&o351) { o351 } else { rt::k(K + 3 /*  */).clone() } }))?, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?])?], &[])?);
}
static SIG__the_cause_words: rt::Sig = rt::Sig { name: "_the_cause_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The topic's words a follow-up carries, with a complaint's cause left behind.
///
/// "my back has been killing me since i moved the sofa" is a line about the back, and the
/// follow-up "its sort of a dull ache on the left side" is about the back too. Its key words in
/// key order are ['sofa', 'back'], so the follow-up was read as an ache of the sofa and got the
/// furniture-repair card. A complaint carries the part it complains about, not the thing it
/// blames for it. A line with no cause ("i pulled a muscle in my groin") carries what it always
/// did, because the groin answer needs the muscle with it.
pub fn _subject_words_to_carry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_topic_text = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_part = V::Undef;
    let mut v_cause = V::Undef;
    let mut v_kept = V::Undef;
    v_topic_text = if rt::isa(&v_record, &[B::dict]) { rt::str(&{ let o352 = rt::get(&{ let o354 = v_record.clone(); if rt::truthy(&o354) { o354 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o352) { o352 } else { rt::k(K + 3 /*  */).clone() } }) } else { rt::k(K + 3 /*  */).clone() };
    v_subject = self::key_subject(&[v_topic_text.clone(), v_memory.clone()])?;
    v_part = self::_the_part_a_complaint_is_about(&[v_topic_text.clone()])?;
    v_cause = self::_the_cause_words(&[v_topic_text.clone()])?;
    if (rt::truthy(&v_part) && rt::truthy(&v_cause) && !rt::contains(&self::words(&[v_text.clone()])?, &v_part)? && !rt::truthy(&self::_the_part_a_complaint_is_about(&[v_text.clone()])?)) {
        v_kept = V::list({ let mut l355: Vec<V> = Vec::new();
        for x356 in rt::iter(&v_subject)? {
        let v_word = x356;
        if !(!rt::contains(&v_cause, &v_word)? || rt::eq(&v_word, &v_part)) { continue; }
        l355.push(v_word.clone());
        }
l355 });
        if !rt::contains(&v_kept, &v_part)? {
            let _ = rt::method(&v_kept, "insert", &[V::Int(0), v_part.clone()], &[])?;
        }
        return Ok(v_kept.clone());
    }
    return Ok(v_subject.clone());
}
static SIG__subject_words_to_carry: rt::Sig = rt::Sig { name: "_subject_words_to_carry", params: &["record", "text", "memory"], positional: 3, vararg: false, kwarg: false };

/// The key words of the entry a line reaches, in key order, or None when it reaches none.
///
/// Every part of the key the line used comes back, not just the first, so a dripping tap gives
/// 'tap' and 'dripping': a follow-up needs both to reach the same entry again. A part made of
/// asking words ("how long", "time") is left out: it is the ask, not the subject.
pub fn _key_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_item = V::Undef;
    let mut v_out = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_part_words = V::Undef;
    v_found = self::words(&[v_text.clone()])?;
    v_item = self::_entry(&[v_text.clone()])?;
    if rt::is_none(&v_item) {
        return Ok(V::None);
    }
    v_out = V::list(vec![]);
    'l358: for x357 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x357;
        'l360: for x359 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x359;
            if (!rt::isa(&v_alternative, &[B::str]) || !rt::truthy(&self::_said(&[v_alternative.clone(), v_found.clone()])?)) {
                continue 'l360;
            }
            v_part_words = self::words(&[v_alternative.clone()])?;
            if !rt::truthy(&rt::method(&rt::g(n::G_ASK_PART), "intersection", &[v_part_words.clone()], &[])?) {
                let _ = rt::method(&v_out, "extend", &[v_part_words.clone()], &[])?;
            }
            break 'l360;
        }
    }
    return Ok({ let o361 = v_out.clone(); if rt::truthy(&o361) { o361 } else { V::None } });
}
static SIG__key_subject: rt::Sig = rt::Sig { name: "_key_subject", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the words of a phrase are in the line, folded so eggs/egg still match.
///
/// The words are taken in the order the line said them, because a key phrase is two words said
/// in that order ("urine infection", "blood in the urine", "litter tray"). A caller that hands
/// over a set has already thrown the order away, and a set is read in whatever order the hash
/// seed happened to give it: the same line was answered from the cat's urine-infection entry
/// under one seed and from the human one under another, because the two words of the phrase
/// landed beside each other in one run and not the other. So an unordered bag is read as what it
/// is - every word of the phrase said somewhere in the line - and the answer is the same under
/// every seed. Callers that have the line in hand pass its words in order and get the tighter
/// reading.
pub fn _said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_have = V::Undef;
    let mut v_n = V::Undef;
    v_wanted = V::list({ let mut l362: Vec<V> = Vec::new();
    for x363 in rt::iter(&self::words(&[v_phrase.clone()])?)? {
    let v_word = x363;
    if !!rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? { continue; }
    l362.push(self::stem(&[v_word.clone()])?);
    }
l362 });
    if !rt::truthy(&v_wanted) {
        return Ok(V::Bool(false));
    }
    if rt::isa(&v_found, &[B::set, B::frozenset]) {
        return Ok(V::Bool({ let mut r364 = true;
        'g364: for x365 in rt::iter(&v_wanted)? {
        let v_word = x365;
        if !rt::contains(&V::set({ let mut t366 = rt::Set::default();
        for x367 in rt::iter(&v_found)? {
        let v_one = x367;
        let y366 = self::stem(&[v_one.clone()])?;
        rt::set_put(&mut t366, y366)?;
        }
t366 }), &v_word)? { r364 = false; break 'g364; }
        }
r364 }));
    }
    v_have = V::list({ let mut l368: Vec<V> = Vec::new();
    for x369 in rt::iter(&v_found)? {
    let v_word = x369;
    l368.push(self::stem(&[v_word.clone()])?);
    }
l368 });
    v_n = V::int(rt::len(&v_wanted)?);
    return Ok(V::Bool({ let mut r370 = false;
    'g370: for x371 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_have)?), &v_n)?, &V::Int(1))?], &[])?)? {
    let v_i = x371;
    if rt::eq(&rt::slice(&v_have, &v_i, &rt::add(&v_i, &v_n)?, &V::None)?, &v_wanted) { r370 = true; break 'g370; }
    }
r370 }));
}
static SIG__said: rt::Sig = rt::Sig { name: "_said", params: &["phrase", "found"], positional: 2, vararg: false, kwarg: false };

/// The entry the topic is about, read past the verb it happens to share with an entry's ask.
///
/// "My sourdough keeps coming out flat" reaches the shelf-life entry, because that entry asks for
/// "keep" and names a sourdough: the line has said the thing and the ask's own verb, and nothing
/// more is needed for it to score. Read without that verb the line is about the loaf that comes
/// out flat, and that is the entry the trouble belongs to - "keeps coming out" is how the
/// trouble goes on, not a question about how long the loaf lasts. Only a word the entry itself
/// asks with is dropped, and only when dropping it lands somewhere else: every other topic is
/// read exactly as it was.
pub fn _where_the_topic_lands(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_part = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_other = V::Undef;
    v_found = self::_entry(&[v_topic.clone()])?;
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    v_asked = rt::b(B::set, &[], &[])?;
    'l373: for x372 in rt::iter(&rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 96 /* ask */).clone(), rt::k(K + 25).clone()], &[])?)? {
        v_part = x372;
        'l375: for x374 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_phrase = x374;
            if rt::isa(&v_phrase, &[B::str]) {
                let _ = rt::method(&v_asked, "update", &[self::words(&[v_phrase.clone()])?], &[])?;
            }
        }
    }
    if !rt::truthy(&v_asked) {
        return Ok(v_found.clone());
    }
    v_kept = V::list({ let mut l376: Vec<V> = Vec::new();
    for x377 in rt::iter(&self::words(&[v_topic.clone()])?)? {
    let v_word = x377;
    if !(!rt::contains(&v_asked, &self::stem(&[v_word.clone()])?)? && !rt::contains(&v_asked, &v_word)?) { continue; }
    l376.push(v_word.clone());
    }
l376 });
    if rt::eq(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&self::words(&[v_topic.clone()])?)?)) {
        return Ok(v_found.clone());
    }
    v_other = self::_entry(&[rt::method(rt::k(K + 10 /*   */), "join", &[v_kept.clone()], &[])?])?;
    if (rt::is_none(&v_other) || rt::is(&v_other, &v_found)) {
        return Ok(v_found.clone());
    }
    if rt::lt(&V::int(rt::len(&rt::bit_and(&self::_key_words_of(&[v_other.clone()])?, &rt::b(B::set, &[self::keywords(&[v_topic.clone()])?], &[])?)?)?), &V::Int(2))? {
        return Ok(v_found.clone());
    }
    return Ok(v_other.clone());
}
static SIG__where_the_topic_lands: rt::Sig = rt::Sig { name: "_where_the_topic_lands", params: &["topic"], positional: 1, vararg: false, kwarg: false };

/// The knowledge entry a line reaches on its own, or None.
///
/// Read by the store for the reply on screen: a line the knowledge base answered is a fact, and a
/// line it did not is a nod or a reading, which is not something to confirm.
pub fn an_entry_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(self::_entry(&[v_text.clone()])?);
}
static SIG_an_entry_for: rt::Sig = rt::Sig { name: "an_entry_for", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The knowledge entry a line reaches, or None (the knowledge base is read, not changed).
pub fn _entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let _ = rt::import_from(crate::knowledge::lookup::ID, "find")?;
    return Ok(crate::knowledge::lookup::find(&[{ let mut d378 = rt::Dict::default();
rt::dict_put(&mut d378, rt::k(K + 17 /* clean */).clone(), rt::str(&v_text))?;
rt::dict_put(&mut d378, rt::k(K + 21 /* words */).clone(), self::words(&[v_text.clone()])?)?;
V::dict(d378) }, V::None, V::None, V::Bool(false)])?);
}
static SIG__entry: rt::Sig = rt::Sig { name: "_entry", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _the_last_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    'l383: for x379 in rt::iter(&rt::b(B::reversed, &[V::list({ let mut l380: Vec<V> = Vec::new();
    for x381 in rt::iter(&{ let o382 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o382) { o382 } else { V::list(vec![]) } })? {
    let v_one = x381;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l380.push(v_one.clone());
    }
l380 })], &[])?)? {
        v_turn = x379;
        v_said = rt::strip(&rt::str(&{ let o384 = rt::get(&v_turn, rt::k(K + 57 /* user */))?; if rt::truthy(&o384) { o384 } else { rt::k(K + 3 /*  */).clone() } }))?;
        if (rt::contains(&v_said, rt::k(K + 41 /* ? */))? || rt::truthy(&rt::get(&crate::understanding::understand(&[v_said.clone(), v_memory.clone()])?, rt::k(K + 66 /* asks */))?)) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_last_question: rt::Sig = rt::Sig { name: "_the_last_question", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The last question in the chat, with this line's count of the thing in hand in it.
///
/// "how much protein in porridge oats" / "and in a slice of bread" / "what about two slices": the
/// last line only counts, so on its own it is a statement with no thing in it ("two slices" of
/// what?), and the bot punted or answered a bread entry. Read as the question the chat asked,
/// with the count and the thing the turn before named, it is "how much protein in two slices
/// bread" - the figure the person asked for. Only a line that *only* counts takes this reading:
/// a line that names its own thing is a new thing to look up, and the answers' own paths read
/// those. Returns "" when the line is not that shape, or when the question thus read reaches
/// nothing.
pub fn how_much_of_the_thing_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_body = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_head = V::Undef;
    let mut v_match = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_before = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_read = V::Undef;
    v_said = rt::strip(&rt::str(&{ let o385 = v_line.clone(); if rt::truthy(&o385) { o385 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_SAME_ASK), "match", &[v_said.clone()], &[])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_body = rt::method(&rt::g(n::G_SAME_ASK), "sub", &[rt::k(K + 3 /*  */).clone(), v_said.clone()], &[])?;
    v_counted = self::words(&[self::gist(&[v_body.clone()])?])?;
    if (!rt::truthy(&v_counted) || !{ let mut r386 = true;
    'g386: for x387 in rt::iter(&v_counted)? {
    let v_word = x387;
    if !(rt::contains(&rt::g(n::G_COUNTING), &v_word)? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { r386 = false; break 'g386; }
    }
r386 }) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_asked = self::_the_last_question(&[v_memory.clone()])?;
    if !rt::truthy(&v_asked) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_head = rt::k(K + 3 /*  */).clone();
    'l389: for x388 in rt::iter(&rt::method(&rt::g(n::G_THE_TAIL), "finditer", &[v_asked.clone()], &[])?)? {
        v_match = x388;
        v_head = rt::slice(&v_asked, &V::None, &rt::method(&v_match, "end", &[], &[])?, &V::None)?;
    }
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    if (!rt::truthy(&v_head) || !rt::truthy(&rt::get(&crate::understanding::understand(&[rt::add(&rt::add(&v_head, rt::k(K + 10 /*   */))?, &v_body)?, v_memory.clone()])?, rt::k(K + 66 /* asks */))?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_turns = V::list({ let mut l390: Vec<V> = Vec::new();
    for x391 in rt::iter(&{ let o392 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o392) { o392 } else { V::list(vec![]) } })? {
    let v_one = x391;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l390.push(v_one.clone());
    }
l390 });
    v_before = rt::str(&{ let o393 = rt::get(&if rt::truthy(&v_turns) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) }, rt::k(K + 57 /* user */))?; if rt::truthy(&o393) { o393 } else { rt::k(K + 3 /*  */).clone() } });
    v_thing = V::list({ let mut l395: Vec<V> = Vec::new();
    for x396 in rt::iter(&self::words(&[self::gist(&[v_before.clone()])?])?)? {
    let v_word = x396;
    if !(!rt::contains(&self::words(&[v_head.clone()])?, &v_word)? && !rt::contains(&self::words(&[v_said.clone()])?, &v_word)?) { continue; }
    l395.push(v_word.clone());
    }
l395 });
    if !rt::truthy(&v_thing) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_read = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&rt::add(&self::words(&[v_head.clone()])?, &v_counted)?, &v_thing)?], &[])?;
    if (!rt::truthy(&v_read) || rt::is_none(&self::_entry(&[v_read.clone()])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(v_read.clone());
}
static SIG_how_much_of_the_thing_in_hand: rt::Sig = rt::Sig { name: "how_much_of_the_thing_in_hand", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about a thing it names with the asking left off.
///
/// "any games" and "what about drinks" are questions, but they carry no question word of their
/// own and no verb, so the understanding engine reads them as statements. Only short lines
/// count: "any games for a party of ten" already asks its own question and is left alone, and
/// so is a line that names a measure ("any idea how long"), which is a different ask.
pub fn elided_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_asked = V::Undef;
    v_said = rt::strip(&rt::lower(&rt::str(&{ let o397 = v_text.clone(); if rt::truthy(&o397) { o397 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
    if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&self::words(&[v_said.clone()])?)?), &V::Int(5))?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_ELIDED_ASK), "match", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_asked = rt::b(B::re_sub, &[rt::k(K + 97).clone(), rt::k(K + 3 /*  */).clone(), v_said.clone()], &[])?;
    return Ok(V::Bool(!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 98 /* \\b(?:how|when|where|why|which|who)\\b */).clone(), v_asked.clone()], &[])?)));
}
static SIG_elided_ask: rt::Sig = rt::Sig { name: "elided_ask", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line asks something and names nothing it could be about.
///
/// 'how often should I go?' and 'why is that happening?' are answered from what the last line
/// was about; 'how do I cook a chicken?' names a chicken and is left alone, and a question
/// about what the bot knows is not about the topic at all.
pub fn names_nothing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::_content_words(&[v_text.clone()])?)));
}
static SIG_names_nothing: rt::Sig = rt::Sig { name: "names_nothing", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The words of a line that could name a thing of its own, the ask words taken out.
///
/// "how many weeks should I train" keeps only "train": a figure the line asks for is not a thing,
/// and the thing here is the training.
pub fn _content_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_CHAT), "search", &[rt::lower(&rt::str(&{ let o398 = v_text.clone(); if rt::truthy(&o398) { o398 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?) {
        return Ok(V::list(vec![]));
    }
    return Ok(V::list({ let mut l399: Vec<V> = Vec::new();
    for x400 in rt::iter(&self::words(&[v_text.clone()])?)? {
    let v_word = x400;
    if !(!rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? && !rt::contains(&rt::g(n::G_ASK_MORE), &v_word)? && !rt::contains(&rt::g(n::G_STAND_IN), &v_word)?) { continue; }
    l399.push(v_word.clone());
    }
l399 }));
}
static SIG__content_words: rt::Sig = rt::Sig { name: "_content_words", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The topic as the phrase a frame can take: "im buying a house" -> "buying a house".
pub fn _the_topic_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_said = V::Undef;
    v_said = rt::method(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o401 = v_topic.clone(); if rt::truthy(&o401) { o401 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?, "strip", &[rt::k(K + 99 /*  .,;:!? */).clone()], &[])?;
    v_said = rt::strip(&rt::method(&rt::g(n::G_TOPIC_OPENS_WITH), "sub", &[rt::k(K + 3 /*  */).clone(), v_said.clone()], &[])?)?;
    return Ok(if rt::ge(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(2))? { v_said.clone() } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__the_topic_phrase: rt::Sig = rt::Sig { name: "_the_topic_phrase", params: &["topic"], positional: 1, vararg: false, kwarg: false };

/// Whether the entry is keyed to "how long ... take": the length of doing the thing.
///
/// "how long does it take" after "im painting the kitchen" reaches the entry keyed to how long
/// the paint itself lasts, and the answer it gives ("five to ten years") is a wrong fact about
/// a job. A carry is only right when the entry answers the length of doing it, which its own key
/// says with the asking words and "take" in the same group.
pub fn _a_length_of_the_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_said = V::Undef;
    let mut v_phrase = V::Undef;
    'l404: for x402 in rt::iter(&{ let o403 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 100 /* key */).clone(), rt::k(K + 25).clone()], &[])?; if rt::truthy(&o403) { o403 } else { rt::k(K + 25).clone() } })? {
        v_part = x402;
        v_said = rt::b(B::set, &[], &[])?;
        'l406: for x405 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_phrase = x405;
            if rt::isa(&v_phrase, &[B::str]) {
                let _ = rt::method(&v_said, "update", &[self::words(&[v_phrase.clone()])?], &[])?;
            }
        }
        if (rt::meets(&v_said, &rt::const_set(rt::k(K + 101), true))? && rt::meets(&v_said, &rt::const_set(rt::k(K + 102), true))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_length_of_the_job: rt::Sig = rt::Sig { name: "_a_length_of_the_job", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The city of the days-per-city table the topic names, or None.
pub fn the_city_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let _ = rt::import_from(crate::knowledge::travel::ID, "CITY_DAYS")?;
    let _ = rt::import_from(crate::knowledge::travel::ID, "_find_in")?;
    return Ok(crate::knowledge::travel::_find_in(&[rt::lower(&rt::str(&{ let o407 = v_topic.clone(); if rt::truthy(&o407) { o407 } else { rt::k(K + 3 /*  */).clone() } }))?, rt::g(crate::knowledge::travel::n::G_CITY_DAYS)])?);
}
static SIG_the_city_of: rt::Sig = rt::Sig { name: "the_city_of", params: &["topic"], positional: 1, vararg: false, kwarg: false };

/// The country of the where-to-go table the topic names, or None.
///
/// A country is a trip the same way a city is, and the length of it is answered from the cities
/// its card names: "we are going to portugal in june" and then "how long should we go for" was a
/// search hedge, because only the cities-per-day table was carried.
pub fn the_country_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let _ = rt::import_from(crate::knowledge::travel::ID, "WHERE_TO_GO")?;
    let _ = rt::import_from(crate::knowledge::travel::ID, "_find_in")?;
    return Ok(crate::knowledge::travel::_find_in(&[rt::lower(&rt::str(&{ let o408 = v_topic.clone(); if rt::truthy(&o408) { o408 } else { rt::k(K + 3 /*  */).clone() } }))?, rt::g(crate::knowledge::travel::n::G_WHERE_TO_GO)])?);
}
static SIG_the_country_of: rt::Sig = rt::Sig { name: "the_country_of", params: &["topic"], positional: 1, vararg: false, kwarg: false };

/// Whether the line is shaped like an ask for how long, as a stay ask is.
pub fn asks_how_long_to_stay(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_STAY_ASK), "search", &[rt::lower(&rt::str(&{ let o409 = v_line.clone(); if rt::truthy(&o409) { o409 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?)));
}
static SIG_asks_how_long_to_stay: rt::Sig = rt::Sig { name: "asks_how_long_to_stay", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the topic says the person is going to the place, not living in it.
///
/// "im planning a trip to edinburgh" is a trip; "i live in edinburgh", "my sister lives in
/// lisbon" and "i went to edinburgh last year" are not, and the stay length answers none of
/// them - a confident "Two full days in Edinburgh" to a person who lives there is worse than
/// the punt main gives.
pub fn going_there(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o410 = v_topic.clone(); if rt::truthy(&o410) { o410 } else { rt::k(K + 3 /*  */).clone() } }))?;
    'l412: for x411 in rt::iter(&rt::method(&rt::g(n::G_LIVES_THERE), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x411;
        if rt::contains(&rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &rt::add(&rt::method(&v_match, "end", &[], &[])?, &V::Int(40))?, &V::None)?, &rt::str(&v_place))? {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_TRIP_FRAME), "search", &[v_said.clone()], &[])?)));
}
static SIG_going_there: rt::Sig = rt::Sig { name: "going_there", params: &["place", "topic"], positional: 2, vararg: false, kwarg: false };

/// The stay-length ask with the place the topic names in it, or None.
///
/// The table is reached with the city in the line and not by the topic's words put on the end:
/// "how many days planning trip" is the trip plan's own key, and its "keep one day free in the
/// middle" is then read back as the answer to how long to stay ("One day.").
pub fn a_stay_with_the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_lowered = V::Undef;
    let mut v_place = V::Undef;
    v_lowered = rt::lower(&rt::str(&{ let o413 = v_line.clone(); if rt::truthy(&o413) { o413 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&rt::method(&rt::g(n::G_STAY_ASK), "search", &[v_lowered.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&V::list({ let mut l414: Vec<V> = Vec::new();
    for x415 in rt::iter(&self::words(&[v_lowered.clone()])?)? {
    let v_word = x415;
    if !!rt::contains(&rt::g(n::G_STAY_ONLY), &v_word)? { continue; }
    l414.push(v_word.clone());
    }
l414 })) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::travel::ID, "CITY_DAYS")?;
    let _ = rt::import_from(crate::knowledge::travel::ID, "_find_in")?;
    if rt::truthy(&crate::knowledge::travel::_find_in(&[v_lowered.clone(), rt::g(crate::knowledge::travel::n::G_CITY_DAYS)])?) {
        return Ok(V::None);
    }
    v_place = { let o416 = self::the_city_of(&[v_topic.clone()])?; if rt::truthy(&o416) { o416 } else { self::the_country_of(&[v_topic.clone()])? } };
    if (!rt::truthy(&v_place) || !rt::truthy(&self::going_there(&[v_place.clone(), v_topic.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(rt::add(&rt::add(&rt::strip(&rt::method(&rt::strip(&v_lowered)?, "rstrip", &[rt::k(K + 103 /* ?.! */).clone()], &[])?)?, rt::k(K + 104 /*  in  */))?, &v_place)?);
}
static SIG_a_stay_with_the_place: rt::Sig = rt::Sig { name: "a_stay_with_the_place", params: &["line", "topic"], positional: 2, vararg: false, kwarg: false };

/// The follow-up with the subject carried, said the two ways it can be said.
///
/// A follow-up that names nothing takes the topic's words with it: "how often should I go?"
/// after "I want to start running" is "how often should I go running". When the line points
/// back with a word of its own ("when do those go in"), the subject is what that word stands
/// for, so it is put in its place rather than added after it - "when do those go in tomatoes"
/// reaches no entry, and "when do tomatoes go in" is the planting one.
pub fn _the_ways_of_saying_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stem_of = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_cands = a[2].clone();
    let mut v_cand = V::Undef;
    let mut v_carried = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    'l418: for x417 in rt::iter(&v_cands)? {
        v_cand = x417;
        v_carried = rt::method(rt::k(K + 10 /*   */), "join", &[v_cand.clone()], &[])?;
        yielded.push(V::tuple(vec![rt::add(&rt::add(&v_stem_of, rt::k(K + 10 /*   */))?, &v_carried)?, v_carried.clone()]));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_POINTING_WORD), "search", &[rt::str(&{ let o419 = v_line.clone(); if rt::truthy(&o419) { o419 } else { rt::k(K + 3 /*  */).clone() } })], &[])?) {
        'l421: for x420 in rt::iter(&v_cands)? {
            v_cand = x420;
            v_carried = rt::method(rt::k(K + 10 /*   */), "join", &[v_cand.clone()], &[])?;
            yielded.push(V::tuple(vec![rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::method(&rt::g(n::G_POINTING_WORD), "sub", &[v_carried.clone(), rt::str(&v_line)], &[("count", V::Int(1))])?)?)?], &[])?, v_carried.clone()]));
        }
    }
    Ok(rt::generator(yielded))
}
static SIG__the_ways_of_saying_it: rt::Sig = rt::Sig { name: "_the_ways_of_saying_it", params: &["stem_of", "line", "cands"], positional: 3, vararg: false, kwarg: false };

/// The bot's last reply, or ''.
pub fn _the_last_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_one = V::Undef;
    let mut v_said = V::Undef;
    v_turns = { let o422 = rt::get(&{ let o424 = v_memory.clone(); if rt::truthy(&o424) { o424 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 19 /* turns */))?; if rt::truthy(&o422) { o422 } else { rt::k(K + 25).clone() } };
    'l426: for x425 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_one = x425;
        v_said = rt::str(&{ let o427 = rt::get(&{ let o429 = v_one.clone(); if rt::truthy(&o429) { o429 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 40 /* bot */))?; if rt::truthy(&o427) { o427 } else { rt::k(K + 3 /*  */).clone() } });
        if rt::truthy(&v_said) {
            return Ok(v_said.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_last_answer: rt::Sig = rt::Sig { name: "_the_last_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The topic in hand first, then the ones the chat has been on, newest first.
pub fn _the_topics_on_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_one = V::Undef;
    let mut v_said = V::Undef;
    v_out = V::list(vec![]);
    'l434: for x430 in rt::iter(&rt::b(B::reversed, &[{ let o431 = rt::get(&{ let o433 = v_memory.clone(); if rt::truthy(&o433) { o433 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* topics */))?; if rt::truthy(&o431) { o431 } else { rt::k(K + 25).clone() } }], &[])?)? {
        v_one = x430;
        v_said = rt::str(&{ let o435 = rt::get(&{ let o437 = v_one.clone(); if rt::truthy(&o437) { o437 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o435) { o435 } else { rt::k(K + 3 /*  */).clone() } });
        if (rt::truthy(&v_said) && !rt::contains(&v_out, &v_said)?) {
            let _ = rt::method(&v_out, "append", &[v_said.clone()], &[])?;
        }
    }
    v_said = rt::str(&{ let o438 = v_topic.clone(); if rt::truthy(&o438) { o438 } else { rt::k(K + 3 /*  */).clone() } });
    if rt::contains(&v_out, &v_said)? {
        let _ = rt::method(&v_out, "remove", &[v_said.clone()], &[])?;
    }
    if rt::truthy(&v_said) {
        let _ = rt::method(&v_out, "insert", &[V::Int(0), v_said.clone()], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG__the_topics_on_the_chat: rt::Sig = rt::Sig { name: "_the_topics_on_the_chat", params: &["topic", "memory"], positional: 2, vararg: false, kwarg: false };

/// The bare thing a measure ask names, when the chat has an answer to be a follow-up on.
pub fn _the_thing_a_measure_is_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_on_the_chat = V::Undef;
    let mut v_one = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&self::_the_last_answer(&[v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o439 = v_line.clone(); if rt::truthy(&o439) { o439 } else { rt::k(K + 3 /*  */).clone() } });
    if !rt::truthy(&rt::method(&rt::g(n::G_A_BARE_MEASURE), "search", &[rt::lower(&v_said)?], &[])?) {
        return Ok(V::None);
    }
    v_on_the_chat = rt::b(B::set, &[], &[])?;
    'l441: for x440 in rt::iter(&self::_the_topics_on_the_chat(&[v_topic.clone(), v_memory.clone()])?)? {
        v_one = x440;
        let _ = rt::method(&v_on_the_chat, "update", &[self::keywords(&[{ let o442 = self::_the_topic_phrase(&[v_one.clone()])?; if rt::truthy(&o442) { o442 } else { v_one.clone() } }])?], &[])?;
    }
    'l444: for x443 in rt::iter(&self::keywords(&[v_said.clone()])?)? {
        v_word = x443;
        if (rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? || rt::contains(&v_on_the_chat, &v_word)?) {
            continue 'l444;
        }
        return Ok(v_word.clone());
    }
    return Ok(V::None);
}
static SIG__the_thing_a_measure_is_of: rt::Sig = rt::Sig { name: "_the_thing_a_measure_is_of", params: &["line", "topic", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line with `word` put in front of the thing it asks about, or None.
pub fn _with_the_word_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    v_said = rt::str(&{ let o445 = v_line.clone(); if rt::truthy(&o445) { o445 } else { rt::k(K + 3 /*  */).clone() } });
    'l447: for x446 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 105 /* [A-Za-z']+ */).clone(), v_said.clone()], &[])?)? {
        v_found = x446;
        if rt::eq(&self::stem(&[rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?])?, &v_thing) {
            return Ok(rt::strip(&rt::add(&rt::add(&rt::add(&rt::slice(&v_said, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &v_word)?, rt::k(K + 10 /*   */))?, &rt::slice(&v_said, &rt::method(&v_found, "start", &[], &[])?, &V::None, &V::None)?)?)?);
        }
    }
    return Ok(V::None);
}
static SIG__with_the_word_before: rt::Sig = rt::Sig { name: "_with_the_word_before", params: &["line", "word", "thing"], positional: 3, vararg: false, kwarg: false };

/// True when the word says how the person feels about the thing rather than what it is.
///
/// A topic's entry is keyed on the whole of what they said - "hate my job" - so the words it
/// lends a follow-up include the verdict. "what should i do" widened with "hate" and "job"
/// reached the entry for a strict teacher, because "hate" is a word on that key too, and the
/// person who said they hated their job was told what to do about a teacher. The verdict words
/// are the reading engine's own two sets, so a word it learns to hear as a verdict is not a
/// subject here either.
pub fn _how_they_feel(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::str(&{ let o448 = v_word.clone(); if rt::truthy(&o448) { o448 } else { rt::k(K + 3 /*  */).clone() } });
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_A_VERDICT), &v_word)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r449 = false;
    'g449: for x450 in rt::iter(&self::forms(&[v_word.clone()])?)? {
    let v_form = x450;
    if rt::contains(&rt::g(n::G_A_VERDICT), &v_form)? { r449 = true; break 'g449; }
    }
r449 }));
}
static SIG__how_they_feel: rt::Sig = rt::Sig { name: "_how_they_feel", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether a key holds the word, in any of the forms it takes ("driving" for "drive").
pub fn _keyed_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_keyed = a[0].clone();
    let mut v_word = a[1].clone();
    v_word = rt::str(&{ let o451 = v_word.clone(); if rt::truthy(&o451) { o451 } else { rt::k(K + 3 /*  */).clone() } });
    if (rt::contains(&v_keyed, &v_word)? || rt::contains(&v_keyed, &self::stem(&[v_word.clone()])?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r452 = false;
    'g452: for x453 in rt::iter(&v_keyed)? {
    let v_key = x453;
    if rt::contains(&self::forms(&[v_key.clone()])?, &v_word)? { r452 = true; break 'g452; }
    }
r452 }));
}
static SIG__keyed_to: rt::Sig = rt::Sig { name: "_keyed_to", params: &["keyed", "word"], positional: 2, vararg: false, kwarg: false };

/// The measure ask widened with a topic word, or None.
///
/// The chat may have moved on since the thing was on the table - "im learning to drive", then
/// "my test is in march", then "how much do lessons cost" - so the topics the chat has been on
/// are tried newest first. Only an entry keyed to both the topic's word and the thing counts, so
/// a topic the knowledge base knows nothing about widens nothing.
pub fn _a_measure_of_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_thing = V::Undef;
    let mut v_said = V::Undef;
    let mut v_one = V::Undef;
    let mut v_word = V::Undef;
    let mut v_widened = V::Undef;
    let mut v_found = V::Undef;
    let mut v_keyed = V::Undef;
    v_thing = self::_the_thing_a_measure_is_of(&[v_line.clone(), v_topic.clone(), v_memory.clone()])?;
    if rt::is_none(&v_thing) {
        return Ok(V::None);
    }
    v_said = rt::b(B::set, &[self::words(&[v_line.clone()])?], &[])?;
    'l455: for x454 in rt::iter(&self::_the_topics_on_the_chat(&[v_topic.clone(), v_memory.clone()])?)? {
        v_one = x454;
        'l458: for x456 in rt::iter(&self::keywords(&[{ let o457 = self::_the_topic_phrase(&[v_one.clone()])?; if rt::truthy(&o457) { o457 } else { v_one.clone() } }])?)? {
            v_word = x456;
            if (rt::contains(&v_said, &v_word)? || rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)?) {
                continue 'l458;
            }
            v_widened = self::_with_the_word_before(&[v_line.clone(), v_word.clone(), v_thing.clone()])?;
            if !rt::truthy(&v_widened) {
                continue 'l458;
            }
            v_found = self::_entry(&[v_widened.clone()])?;
            if rt::is_none(&v_found) {
                continue 'l458;
            }
            v_keyed = self::_key_words_of(&[v_found.clone()])?;
            if (rt::contains(&v_keyed, &v_thing)? && rt::truthy(&self::_keyed_to(&[v_keyed.clone(), v_word.clone()])?)) {
                return Ok(v_widened.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG__a_measure_of_the_topic: rt::Sig = rt::Sig { name: "_a_measure_of_the_topic", params: &["line", "topic", "memory"], positional: 3, vararg: false, kwarg: false };

/// A follow-up that names nothing takes the topic's own words with it, or None.
///
/// 'how often should I go?' after 'I want to start running' is read as 'how often should I go
/// running', which the knowledge base answers. Only the words of the topic the knowledge base
/// knows on their own are added, so a topic that mixes a subject with its trouble keeps both
/// ('why is that happening?' after a flat sourdough is read as 'why is that happening sourdough
/// flat'), and a line that names its own subject is only carried when the whole of it reaches
/// an entry that the line itself named.
pub fn carry_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_lowered = V::Undef;
    let mut v_elided = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_measured = V::Undef;
    v_lowered = rt::lower(&rt::str(&{ let o459 = v_line.clone(); if rt::truthy(&o459) { o459 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if rt::truthy(&rt::method(&rt::g(n::G_ABOUT_THE_CHAT), "search", &[v_lowered.clone()], &[])?) {
        return Ok(V::None);
    }
    if { let mut r460 = false;
    'g460: for x461 in rt::iter(&rt::g(n::G_PROCEED))? {
    let v_phrase = x461;
    if rt::contains(&v_lowered, &v_phrase)? { r460 = true; break 'g460; }
    }
r460 } {
        return Ok(V::None);
    }
    v_elided = self::elided_ask(&[v_line.clone()])?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_ASK_CUE), "search", &[rt::lower(&rt::str(&{ let o462 = v_line.clone(); if rt::truthy(&o462) { o462 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?) && !rt::truthy(&v_elided)) {
        return Ok(V::None);
    }
    v_carried = self::_carry_the_words(&[v_line.clone(), v_topic.clone()])?;
    if !rt::is_none(&v_carried) {
        return Ok(v_carried.clone());
    }
    v_doing = self::_the_ask_with_its_doing(&[v_line.clone(), v_topic.clone(), V::None])?;
    if !rt::is_none(&v_doing) {
        return Ok(v_doing.clone());
    }
    v_measured = self::_a_measure_of_the_topic(&[v_line.clone(), v_topic.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_measured) {
        return Ok(v_measured.clone());
    }
    if (rt::truthy(&v_elided) && !rt::truthy(&self::_the_answer_covers_it(&[v_line.clone(), v_memory.clone(), v_understood.clone()])?)) {
        return Ok(self::_an_elided_ask_situated(&[v_line.clone(), v_topic.clone(), v_understood.clone()])?);
    }
    return Ok(V::None);
}
static SIG_carry_the_ask: rt::Sig = rt::Sig { name: "carry_the_ask", params: &["line", "topic", "understood", "memory"], positional: 4, vararg: false, kwarg: false };

/// The bare advice ask read with the chat's own word, or None.
///
/// The word that carries it is the one that takes the ask somewhere new: the topic's own card
/// is what the chat has just been given, so a word that only reaches that card again ("should i
/// stop knee" after the sore-knee card) says nothing the person does not have. "should i stop
/// running" reaches the entry about stopping, which is what they asked.
pub fn _the_ask_with_its_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_last_id = a[2].clone();
    let mut v_whole = V::Undef;
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    let mut v_tried = V::Undef;
    let mut v_found = V::Undef;
    if !rt::truthy(&rt::method(&rt::g(n::G_ADVICE_ONLY), "match", &[rt::str(&{ let o463 = v_line.clone(); if rt::truthy(&o463) { o463 } else { rt::k(K + 3 /*  */).clone() } })], &[])?) {
        return Ok(V::None);
    }
    v_whole = self::_entry(&[rt::str(&{ let o464 = v_topic.clone(); if rt::truthy(&o464) { o464 } else { rt::k(K + 3 /*  */).clone() } })])?;
    v_said = self::words(&[v_line.clone()])?;
    'l467: for x465 in rt::iter(&self::keywords(&[rt::str(&{ let o466 = v_topic.clone(); if rt::truthy(&o466) { o466 } else { rt::k(K + 3 /*  */).clone() } })])?)? {
        v_word = x465;
        if rt::contains(&v_said, &v_word)? {
            continue 'l467;
        }
        v_tried = rt::add(&rt::add(&rt::strip(&rt::str(&{ let o468 = v_line.clone(); if rt::truthy(&o468) { o468 } else { rt::k(K + 3 /*  */).clone() } }))?, rt::k(K + 10 /*   */))?, &v_word)?;
        v_found = self::_entry(&[v_tried.clone()])?;
        if (rt::is_none(&v_found) || rt::is(&v_found, &v_whole)) {
            continue 'l467;
        }
        if (rt::truthy(&v_last_id) && rt::eq(&rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 26 /* id */).clone(), V::None], &[])?, &v_last_id)) {
            continue 'l467;
        }
        return Ok(v_tried.clone());
    }
    return Ok(V::None);
}
static SIG__the_ask_with_its_doing: rt::Sig = rt::Sig { name: "_the_ask_with_its_doing", params: &["line", "topic", "last_id"], positional: 3, vararg: false, kwarg: false };

/// A bare "should i stop" read as the ask about the chat's own doing, or None.
///
/// "my knees hurt when i run" then "should i stop" is whether to stop the running, and read on
/// its own the line is a question about the conversation, which is why the bot answered it
/// "You're not boring me. Take as long as it needs." The chat is what says which stop it is, so
/// the reading takes the chat's own word - the one that reaches an answer the person does not
/// already have - and the line as typed stays what every quote is kept from.
///
/// Only where the carried ask reaches an entry. A stop that the chat's words cannot turn into a
/// question ("should i stop" after "i hate my job") is left for the reply that can answer it
/// honestly, which is the one about the person.
pub fn the_advice_ask_with_its_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_record = V::Undef;
    let mut v_last = V::Undef;
    let mut v_last_id = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o470 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o470) { o470 } else { { let o469 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o469) { o469 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_record = rt::get(&v_memory, rt::k(K + 22 /* topic */))?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::truthy(&rt::get(&v_record, rt::k(K + 20 /* text */))?)) {
        return Ok(V::None);
    }
    v_last = rt::get(&v_memory, rt::k(K + 106 /* last_answer */))?;
    v_last_id = if rt::isa(&v_last, &[B::dict]) { rt::get(&v_last, rt::k(K + 26 /* id */))? } else { V::None };
    v_doing = self::_the_ask_with_its_doing(&[v_line.clone(), rt::str(&{ let o471 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o471) { o471 } else { rt::k(K + 3 /*  */).clone() } }), v_last_id.clone()])?;
    if rt::is_none(&v_doing) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w472 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_doing)?)?], &[])?;
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w472)?;
    let w473 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w473)?;
    return Ok(v_reading.clone());
}
static SIG_the_advice_ask_with_its_doing: rt::Sig = rt::Sig { name: "the_advice_ask_with_its_doing", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the answer just given already has the step this line narrows.
///
/// "we are painting the kitchen this weekend" / "what about the ceiling": the ceiling is part of
/// the room that answer was about, and its reply is the same sentence said for the ceiling
/// ("Same for the ceiling: use a mid-sheen, eggshell or bathroom paint"). A fresh search for the
/// words reaches the general how-to-paint card instead, which says less than the answer they are
/// quoting back. A part of the plan the answer never touched - "any games" after the food for a
/// picnic - is what the situation is for, and is left to it.
///
/// The reading is `detail`'s own, so the two cannot disagree about which lines belong to the
/// answer: this is the line `detail.answer_for` will answer, and it answers it better.
pub fn _the_answer_covers_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_asked = V::Undef;
    let mut v_typed = V::Undef;
    if (!rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_memory)) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::memory::ID, "detail")?;
    v_asked = V::list(vec![rt::str(&{ let o474 = v_line.clone(); if rt::truthy(&o474) { o474 } else { rt::k(K + 3 /*  */).clone() } })]);
    v_typed = if rt::isa(&v_understood, &[B::dict]) { rt::str(&{ let o475 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o475) { o475 } else { rt::k(K + 3 /*  */).clone() } }) } else { rt::k(K + 3 /*  */).clone() };
    if (rt::truthy(&v_typed) && !rt::contains(&v_asked, &v_typed)?) {
        let _ = rt::method(&v_asked, "append", &[v_typed.clone()], &[])?;
    }
    let z476 = V::list({ let mut l477: Vec<V> = Vec::new();
    for x478 in { let mut l479: Vec<V> = Vec::new();
    for x480 in rt::iter(&v_asked)? {
    let v_one = x480;
    l479.push(self::_with_the_article(&[v_one.clone()])?);
    }
l479 }.into_iter() {
    let v_put_back = x478;
    if !rt::truthy(&v_put_back) { continue; }
    l477.push(v_put_back.clone());
    }
l477 });
    rt::iadd(&mut v_asked, &z476)?;
    return Ok(V::Bool({ let mut r481 = false;
    'g481: for x482 in rt::iter(&v_asked)? {
    let v_one = x482;
    if rt::truthy(&crate::memory::detail::answers_the_line(&[v_one.clone(), v_memory.clone()])?) { r481 = true; break 'g481; }
    }
r481 }));
}
static SIG__the_answer_covers_it: rt::Sig = rt::Sig { name: "_the_answer_covers_it", params: &["line", "memory", "understood"], positional: 3, vararg: false, kwarg: false };

/// The line with "the" put back before a bare thing ("what about ceiling"), or None.
pub fn _with_the_article(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    v_found = rt::method(&rt::g(n::G_ABOUT_A_BARE_THING), "match", &[rt::str(&{ let o483 = v_line.clone(); if rt::truthy(&o483) { o483 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    v_said = rt::str(&v_line);
    return Ok(rt::add(&rt::add(&rt::method(&v_found, "group", &[rt::k(K + 107 /* open */).clone()], &[])?, rt::k(K + 108 /*  the  */))?, &rt::slice(&v_said, &rt::method(&v_found, "start", &[rt::k(K + 109 /* thing */).clone()], &[])?, &V::None, &V::None)?)?);
}
static SIG__with_the_article: rt::Sig = rt::Sig { name: "_with_the_article", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The words of the topic it says only inside a frequency phrase, which name no thing.
pub fn _only_said_as_a_frequency(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_topic = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_left = V::Undef;
    v_text = rt::str(&{ let o484 = v_topic.clone(); if rt::truthy(&o484) { o484 } else { rt::k(K + 3 /*  */).clone() } });
    v_left = rt::b(B::set, &[self::words(&[rt::method(&rt::g(n::G_A_FREQUENCY), "sub", &[rt::k(K + 10 /*   */).clone(), v_text.clone()], &[])?])?], &[])?;
    return Ok(V::set({ let mut t485 = rt::Set::default();
    for x486 in rt::iter(&self::words(&[v_text.clone()])?)? {
    let v_word = x486;
    if !!rt::contains(&v_left, &v_word)? { continue; }
    let y485 = v_word.clone();
    rt::set_put(&mut t485, y485)?;
    }
t485 }));
}
static SIG__only_said_as_a_frequency: rt::Sig = rt::Sig { name: "_only_said_as_a_frequency", params: &["topic"], positional: 1, vararg: false, kwarg: false };

/// "what temperature", "and how hot": a line that asks a property of the thing in hand.
///
/// A line that states one ("he has a temperature") is not this: it is a thing about him, and the
/// line after it is still about that. The understanding engine asks the same question of the line
/// an answer leans on, with its own word list, so that neither package imports the other.
pub fn _asks_a_property_and_nothing_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_found = V::Undef;
    v_low = rt::lower(&rt::strip(&rt::str(&{ let o487 = v_text.clone(); if rt::truthy(&o487) { o487 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_PROPERTY_ASK), "match", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = self::keywords(&[v_low.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_found) && { let mut r490 = true;
    'g490: for x491 in rt::iter(&v_found)? {
    let v_word = x491;
    if !rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)? { r490 = false; break 'g490; }
    }
r490 })));
}
static SIG__asks_a_property_and_nothing_else: rt::Sig = rt::Sig { name: "_asks_a_property_and_nothing_else", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line widened with the topic's own words, or None when they reach no entry.
///
/// The whole of the ordinary carry, and the place the topic's own words get their first say:
/// only a line that reaches nothing here is read with the situation the chat is on.
pub fn _carry_the_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_lowered = V::Undef;
    let mut v_long_take = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_tried = V::Undef;
    let mut v_found = V::Undef;
    let mut v_keyed = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_stay = V::Undef;
    let mut v_said = V::Undef;
    let mut v_have = V::Undef;
    let mut v_elsewhere = V::Undef;
    let mut v_lends_no_property = V::Undef;
    let mut v_known = V::Undef;
    let mut v_anchor = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_frequency = V::Undef;
    let mut v_stem_of = V::Undef;
    let mut v_cands = V::Undef;
    let mut v_text = V::Undef;
    let mut v_item = V::Undef;
    let mut v_borrowed = V::Undef;
    let mut v_lean = V::Undef;
    v_lowered = rt::lower(&rt::str(&{ let o492 = v_line.clone(); if rt::truthy(&o492) { o492 } else { rt::k(K + 3 /*  */).clone() } }))?;
    v_long_take = rt::method(&rt::g(n::G_LONG_IT_TAKES), "match", &[rt::str(&{ let o493 = v_line.clone(); if rt::truthy(&o493) { o493 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    if rt::truthy(&v_long_take) {
        v_phrase = self::_the_topic_phrase(&[v_topic.clone()])?;
        v_tried = if rt::truthy(&v_phrase) { rt::add(&rt::add(&rt::add(&rt::method(&v_long_take, "group", &[rt::k(K + 90 /* head */).clone()], &[])?, rt::k(K + 10 /*   */))?, &v_phrase)?, rt::k(K + 110 /*  take */))? } else { rt::k(K + 3 /*  */).clone() };
        v_found = if rt::truthy(&v_tried) { self::_entry(&[v_tried.clone()])? } else { V::None };
        if (!rt::is_none(&v_found) && rt::truthy(&self::_a_length_of_the_job(&[v_found.clone()])?) && !rt::truthy(&self::keeps_away(&[v_tried.clone(), v_phrase.clone(), v_found.clone()])?)) {
            v_keyed = self::_key_words_of(&[v_found.clone()])?;
            v_carried = rt::b(B::set, &[self::keywords(&[v_phrase.clone()])?], &[])?;
            if (rt::ge(&V::int(rt::len(&v_carried)?), &V::Int(2))? && { let mut r494 = true;
            'g494: for x495 in rt::iter(&v_carried)? {
            let v_word = x495;
            if !(rt::contains(&v_keyed, &v_word)? || rt::contains(&v_keyed, &self::stem(&[v_word.clone()])?)? || rt::meets(&self::forms(&[v_word.clone()])?, &v_keyed)?) { r494 = false; break 'g494; }
            }
r494 }) {
                return Ok(v_tried.clone());
            }
        }
    }
    v_lowered = rt::lower(&rt::str(&{ let o496 = v_line.clone(); if rt::truthy(&o496) { o496 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if ((!rt::is_none(&self::the_city_of(&[v_topic.clone()])?) || !rt::is_none(&self::the_country_of(&[v_topic.clone()])?)) && rt::truthy(&rt::method(&rt::g(n::G_STAY_ASK), "search", &[v_lowered.clone()], &[])?)) {
        v_stay = self::a_stay_with_the_place(&[v_line.clone(), v_topic.clone()])?;
        if !rt::is_none(&v_stay) {
            return Ok(v_stay.clone());
        }
        return Ok(V::None);
    }
    v_said = self::words(&[v_line.clone()])?;
    v_have = rt::b(B::set, &[v_said.clone()], &[])?;
    v_elsewhere = { let o497 = self::_the_trip_of_theirs(&[rt::str(&{ let o498 = v_topic.clone(); if rt::truthy(&o498) { o498 } else { rt::k(K + 3 /*  */).clone() } })])?; if !rt::truthy(&o497) { o497 } else { V::Bool(!rt::truthy(&self::_a_sky_ask(&[v_line.clone()])?)) } };
    v_lends_no_property = self::_asks_a_property_and_nothing_else(&[rt::str(&{ let o499 = v_topic.clone(); if rt::truthy(&o499) { o499 } else { rt::k(K + 3 /*  */).clone() } })])?;
    v_known = V::list({ let mut l500: Vec<V> = Vec::new();
    for x501 in rt::iter(&self::keywords(&[rt::str(&{ let o502 = v_topic.clone(); if rt::truthy(&o502) { o502 } else { rt::k(K + 3 /*  */).clone() } })])?)? {
    let v_word = x501;
    if !(!rt::contains(&v_have, &v_word)? && !(rt::truthy(&v_lends_no_property) && rt::contains(&rt::g(n::G_MEASURE_WORDS), &v_word)?) && !(rt::truthy(&v_elsewhere) && (rt::contains(&rt::g(n::G_MONTH_NAMES), &v_word)? || rt::contains(&rt::g(n::G_SEASONS), &v_word)?))) { continue; }
    l500.push(v_word.clone());
    }
l500 });
    if !rt::truthy(&v_known) {
        return Ok(V::None);
    }
    v_anchor = if rt::truthy(&self::names_nothing(&[v_line.clone()])?) { self::_where_the_topic_lands(&[rt::str(&{ let o503 = v_topic.clone(); if rt::truthy(&o503) { o503 } else { rt::k(K + 3 /*  */).clone() } })])? } else { self::_entry(&[rt::str(&{ let o504 = v_topic.clone(); if rt::truthy(&o504) { o504 } else { rt::k(K + 3 /*  */).clone() } })])? };
    if !rt::is_none(&v_anchor) {
        v_keyed = self::_key_words_of(&[v_anchor.clone()])?;
        v_extra = V::list({ let mut l505: Vec<V> = Vec::new();
        for x506 in rt::iter(&v_known)? {
        let v_word = x506;
        if !(rt::contains(&v_keyed, &v_word)? || rt::contains(&v_keyed, &self::stem(&[v_word.clone()])?)? || rt::truthy(&self::_said(&[v_word.clone(), v_keyed.clone()])?)) { continue; }
        l505.push(v_word.clone());
        }
l505 });
        v_frequency = self::_only_said_as_a_frequency(&[v_topic.clone()])?;
        if (rt::truthy(&v_extra) && rt::truthy(&v_frequency) && { let mut r507 = true;
        'g507: for x508 in rt::iter(&v_extra)? {
        let v_word = x508;
        if !rt::contains(&v_frequency, &v_word)? { r507 = false; break 'g507; }
        }
r507 }) {
            v_extra = V::list(vec![]);
        }
        if !rt::truthy(&v_extra) {
            v_anchor = V::None;
            v_extra = v_known.clone();
        }
    } else {
        v_extra = v_known.clone();
    }
    if !rt::truthy(&v_extra) {
        return Ok(V::None);
    }
    v_stem_of = rt::strip(&rt::method(&rt::strip(&v_line)?, "rstrip", &[rt::k(K + 103 /* ?.! */).clone()], &[])?)?;
    v_cands = rt::add(&rt::add(&V::list(vec![v_extra.clone()]), &V::list({ let mut l509: Vec<V> = Vec::new();
    for x510 in rt::iter(&v_extra)? {
    let v_one = x510;
    for x511 in rt::iter(&v_extra)? {
    let v_two = x511;
    if !!rt::eq(&v_one, &v_two) { continue; }
    l509.push(V::list(vec![v_one.clone(), v_two.clone()]));
    }
    }
l509 }))?, &V::list({ let mut l512: Vec<V> = Vec::new();
    for x513 in rt::iter(&v_extra)? {
    let v_one = x513;
    l512.push(V::list(vec![v_one.clone()]));
    }
l512 }))?;
    let q514 = V::None;
    v_text = q514.clone();
    v_item = q514.clone();
    v_borrowed = q514.clone();
    'l517: for x515 in rt::iter(&self::_the_ways_of_saying_it(&[v_stem_of.clone(), rt::str(&{ let o516 = v_line.clone(); if rt::truthy(&o516) { o516 } else { rt::k(K + 3 /*  */).clone() } }), v_cands.clone()])?)? {
        let w518 = x515;
        let u518 = rt::unpack(&w518, 2)?;
        v_tried = u518[0].clone();
        v_carried = u518[1].clone();
        v_borrowed = v_carried.clone();
        v_found = self::_entry(&[v_tried.clone()])?;
        if rt::is_none(&v_found) {
            continue 'l517;
        }
        v_keyed = self::_key_words_of(&[v_found.clone()])?;
        if !{ let mut r519 = true;
        'g519: for x520 in rt::iter(&rt::split(&v_carried)?)? {
        let v_word = x520;
        if !(rt::contains(&v_keyed, &v_word)? || rt::contains(&v_keyed, &self::stem(&[v_word.clone()])?)? || rt::truthy(&self::_said(&[v_word.clone(), v_keyed.clone()])?)) { r519 = false; break 'g519; }
        }
r519 } {
            continue 'l517;
        }
        let p521_0 = v_tried.clone();
        let p521_1 = v_found.clone();
        v_text = p521_0;
        v_item = p521_1;
        break 'l517;
    }
    if rt::is_none(&v_item) {
        return Ok(V::None);
    }
    v_keyed = self::_key_words_of(&[v_item.clone()])?;
    v_lean = V::list({ let mut l522: Vec<V> = Vec::new();
    for x523 in rt::iter(&rt::split(&v_borrowed)?)? {
    let v_word = x523;
    if !(rt::contains(&v_keyed, &v_word)? || rt::contains(&v_keyed, &self::stem(&[v_word.clone()])?)? || rt::truthy(&self::_said(&[v_word.clone(), v_keyed.clone()])?)) { continue; }
    l522.push(v_word.clone());
    }
l522 });
    if { let c524_0 = V::Int(0); let c524_1 = V::int(rt::len(&v_lean)?); rt::lt(&c524_0, &c524_1)? && { let c524_2 = V::int(rt::len(&rt::split(&v_borrowed)?)?); rt::lt(&c524_1, &c524_2)? } } {
        v_tried = rt::add(&rt::add(&v_stem_of, rt::k(K + 10 /*   */))?, &rt::method(rt::k(K + 10 /*   */), "join", &[v_lean.clone()], &[])?)?;
        v_found = self::_entry(&[v_tried.clone()])?;
        if !rt::is_none(&v_found) {
            let p525_0 = v_tried.clone();
            let p525_1 = v_found.clone();
            let p525_2 = rt::method(rt::k(K + 10 /*   */), "join", &[v_lean.clone()], &[])?;
            v_text = p525_0;
            v_item = p525_1;
            v_borrowed = p525_2;
        }
    }
    if (!rt::truthy(&self::_names_it(&[v_said.clone(), v_item.clone()])?) && !rt::truthy(&self::names_nothing(&[v_line.clone()])?) && !rt::is(&v_item, &v_anchor)) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_anchor) && !rt::is(&v_item, &v_anchor)) {
        if rt::lt(&V::int(rt::len(&rt::bit_and(&self::_key_words_of(&[v_item.clone()])?, &self::_key_words_of(&[v_anchor.clone()])?)?)?), &V::Int(2))? {
            return Ok(V::None);
        }
    } else {
        if (rt::is_none(&v_anchor) && rt::lt(&V::int(rt::len(&rt::bit_and(&self::_key_words_of(&[v_item.clone()])?, &rt::b(B::set, &[self::keywords(&[rt::str(&{ let o526 = v_topic.clone(); if rt::truthy(&o526) { o526 } else { rt::k(K + 3 /*  */).clone() } })])?], &[])?)?)?), &V::Int(2))?) {
            if rt::gt(&V::int(rt::len(&rt::b(B::set, &[self::keywords(&[rt::str(&{ let o527 = v_topic.clone(); if rt::truthy(&o527) { o527 } else { rt::k(K + 3 /*  */).clone() } })])?], &[])?)?), &V::Int(1))? {
                return Ok(V::None);
            }
        }
    }
    if rt::truthy(&self::keeps_away(&[v_text.clone(), v_borrowed.clone(), v_item.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_text.clone());
}
static SIG__carry_the_words: rt::Sig = rt::Sig { name: "_carry_the_words", params: &["line", "topic"], positional: 2, vararg: false, kwarg: false };

/// The line read with the situation the chat is on ("any games kid"), or None.
///
/// The line names the part it asks about and nothing else, so the entry is chosen by the part's
/// own word and the situation only says which entry of that kind is meant: a birthday picnic
/// with ten children is the games answer for children, not the one for a group of adults. The
/// situation is put on one word at a time, because the whole of a topic's words reach a
/// neighbour as often as not ("any games ten kid coming food bring" is a hotel's details), and
/// the entry found has to be named by the line itself, so the added word picks the answer and
/// never becomes the subject.
///
/// The entry also has to answer a topic the chat is about. Without that, one word of the topic
/// is enough to hand over a neighbour: "any tips" about a children's picnic reached the answer
/// about tipping in a restaurant.
pub fn _an_elided_ask_situated(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_understood = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_have = V::Undef;
    let mut v_known = V::Undef;
    let mut v_stem_of = V::Undef;
    let mut v_situation = V::Undef;
    let mut v_memo = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_text = V::Undef;
    let mut v_item = V::Undef;
    v_said = self::words(&[v_line.clone()])?;
    v_have = rt::b(B::set, &[v_said.clone()], &[])?;
    v_known = V::list({ let mut l528: Vec<V> = Vec::new();
    for x529 in rt::iter(&self::keywords(&[rt::str(&{ let o530 = v_topic.clone(); if rt::truthy(&o530) { o530 } else { rt::k(K + 3 /*  */).clone() } })])?)? {
    let v_word = x529;
    if !!rt::contains(&v_have, &v_word)? { continue; }
    l528.push(v_word.clone());
    }
l528 });
    if !rt::truthy(&v_known) {
        return Ok(V::None);
    }
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&v_understood)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::lookup::ID, "about_the_topic")?;
    v_stem_of = rt::strip(&rt::method(&rt::strip(&v_line)?, "rstrip", &[rt::k(K + 103 /* ?.! */).clone()], &[])?)?;
    v_situation = V::tuple(vec![v_stem_of.clone(), rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&v_known, &V::None, &V::Int(8), &V::None)?], &[])?, rt::get(&v_understood, rt::k(K + 22 /* topic */))?]);
    v_memo = rt::get(&rt::g(n::G__elided_situated_cache), &v_situation)?;
    if !rt::is_none(&v_memo) {
        return Ok({ let o531 = v_memo.clone(); if rt::truthy(&o531) { o531 } else { V::None } });
    }
    v_found = V::None;
    'l533: for x532 in rt::iter(&rt::slice(&v_known, &V::None, &V::Int(8), &V::None)?)? {
        v_word = x532;
        v_text = rt::add(&rt::add(&v_stem_of, rt::k(K + 10 /*   */))?, &v_word)?;
        v_item = self::_entry(&[v_text.clone()])?;
        if (rt::is_none(&v_item) || !rt::truthy(&self::_names_it(&[v_said.clone(), v_item.clone()])?)) {
            continue 'l533;
        }
        if !rt::truthy(&crate::knowledge::lookup::about_the_topic(&[v_item.clone(), v_understood.clone()])?) {
            continue 'l533;
        }
        if rt::truthy(&self::keeps_away(&[v_text.clone(), v_word.clone(), v_item.clone()])?) {
            continue 'l533;
        }
        v_found = v_text.clone();
        break 'l533;
    }
    if rt::gt(&V::int(rt::len(&rt::g(n::G__elided_situated_cache))?), &V::Int(32))? {
        let _ = rt::method(&rt::g(n::G__elided_situated_cache), "clear", &[], &[])?;
    }
    let w535 = { let o534 = v_found.clone(); if rt::truthy(&o534) { o534 } else { rt::k(K + 3 /*  */).clone() } };
    rt::set_index(&rt::g(n::G__elided_situated_cache), &v_situation, w535)?;
    return Ok(v_found.clone());
}
static SIG__an_elided_ask_situated: rt::Sig = rt::Sig { name: "_an_elided_ask_situated", params: &["line", "topic", "understood"], positional: 3, vararg: false, kwarg: false };

/// True when the entry's answer is the answer the person already has, or opens as it does.
pub fn _the_same_answer_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_reply = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o536 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 111 /* reply */).clone(), rt::k(K + 3 /*  */).clone()], &[])?; if rt::truthy(&o536) { o536 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    v_opening = rt::slice(&v_reply, &V::None, &rt::g(n::G_ANSWER_OPENING), &V::None)?;
    'l541: for x537 in rt::iter(&rt::slice(&V::list({ let mut l538: Vec<V> = Vec::new();
    for x539 in rt::iter(&{ let o540 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o540) { o540 } else { V::list(vec![]) } })? {
    let v_one = x539;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l538.push(v_one.clone());
    }
l538 }), &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x537;
        v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o542 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o542) { o542 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_said) && (rt::contains(&v_said, &v_opening)? || rt::contains(&v_reply, &rt::slice(&v_said, &V::None, &rt::g(n::G_ANSWER_OPENING), &V::None)?)?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_same_answer_again: rt::Sig = rt::Sig { name: "_the_same_answer_again", params: &["item", "memory"], positional: 2, vararg: false, kwarg: false };

/// The widened reading for a line that asks about a thing of the subject, or None.
///
/// "and what about shoes" after "i want to start running" is a question about shoes for running,
/// and the knowledge base answers "shoes for running" while the line on its own reaches nothing.
/// The entry has to be keyed to the thing the line named *and* to the subject, so the subject's
/// own answer is never handed back as though it answered a thing it never mentioned, and a thing
/// with no answer of its own ("what about socks", "what about a case") is left as it is rather
/// than answered with something that is not about it.
pub fn the_thing_the_subject_brings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_said_as = V::Undef;
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_last = V::Undef;
    let mut v_thing_words = V::Undef;
    let mut v_record = V::Undef;
    let mut v_spoke_of = V::Undef;
    let mut v_subject_words = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_item = V::Undef;
    let mut v_keyed = V::Undef;
    let mut v_named = V::Undef;
    let mut v_about_the_subject = V::Undef;
    let mut v_anchor = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o544 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o544) { o544 } else { { let o543 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o543) { o543 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?], &[])?;
    v_raw = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o546 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o546) { o546 } else { { let o545 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o545) { o545 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?], &[])?;
    v_lines = V::list(vec![v_text.clone(), v_raw.clone()]);
    'l551: for x547 in rt::iter(&rt::slice(&V::list({ let mut l548: Vec<V> = Vec::new();
    for x549 in rt::iter(&{ let o550 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o550) { o550 } else { V::list(vec![]) } })? {
    let v_one = x549;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l548.push(v_one.clone());
    }
l548 }), &V::Int(-1), &V::None, &V::None)?)? {
        v_turn = x547;
        v_typed = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o552 = rt::get(&v_turn, rt::k(K + 57 /* user */))?; if rt::truthy(&o552) { o552 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
        if rt::truthy(&v_typed) {
            let _ = rt::method(&v_lines, "insert", &[V::Int(0), v_typed.clone()], &[])?;
        }
    }
    let mut else554 = true;
    'l554: for x553 in rt::iter(&v_lines)? {
        v_said_as = x553;
        v_found = rt::method(&rt::g(n::G_ABOUT_NAMED), "match", &[v_said_as.clone()], &[])?;
        if rt::truthy(&v_found) {
            else554 = false;
            break 'l554;
        }
    }
    if else554 {
        return Ok(V::None);
    }
    v_thing = rt::strip(&rt::method(&rt::g(n::G__ABOUT_TAIL_PRONOUN), "sub", &[rt::k(K + 3 /*  */).clone(), rt::strip(&rt::method(&rt::bound(&v_found, "found")?, "group", &[rt::k(K + 109 /* thing */).clone()], &[])?)?], &[])?)?;
    if (!rt::truthy(&v_thing) || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &rt::g(n::G_ABOUT_MOST_WORDS))?) {
        return Ok(V::None);
    }
    v_typed = rt::method(&rt::g(n::G__ABOUT_TAIL_PRONOUN), "sub", &[rt::k(K + 3 /*  */).clone(), rt::strip(&rt::slice(&rt::bound(&v_said_as, "said_as")?, &rt::method(&rt::bound(&v_found, "found")?, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?;
    if (rt::truthy(&rt::method(&rt::g(n::G_DEFINITE_OPEN), "match", &[v_thing.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_DEFINITE_OPEN), "match", &[v_typed.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_kind = { let o555 = v_typed.clone(); if rt::truthy(&o555) { o555 } else { v_thing.clone() } };
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 112 /* ^(?:a|an|some)\\b */).clone(), v_kind.clone(), V::Int(2)], &[])?) {
        v_last = rt::index(&{ let o556 = rt::split(&v_kind)?; if rt::truthy(&o556) { o556 } else { V::list(vec![rt::k(K + 3 /*  */).clone()]) } }, &V::Int(-1))?;
        if !(rt::truthy(&rt::method(&v_last, "endswith", &[rt::k(K + 8 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_last, "endswith", &[rt::k(K + 9 /* ss */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_last)?), &V::Int(3))?) {
            return Ok(V::None);
        }
    }
    v_thing_words = V::list({ let mut l557: Vec<V> = Vec::new();
    for x558 in rt::iter(&self::words(&[v_thing.clone()])?)? {
    let v_word = x558;
    if !(!rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))?) { continue; }
    l557.push(v_word.clone());
    }
l557 });
    if !rt::truthy(&v_thing_words) {
        return Ok(V::None);
    }
    v_record = self::carried_topic(&[v_memory.clone(), v_text.clone()])?;
    if rt::is_none(&v_record) {
        return Ok(V::None);
    }
    v_spoke_of = rt::b(B::set, &[], &[])?;
    'l563: for x559 in rt::iter(&rt::slice(&V::list({ let mut l560: Vec<V> = Vec::new();
    for x561 in rt::iter(&{ let o562 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o562) { o562 } else { V::list(vec![]) } })? {
    let v_one = x561;
    if !rt::isa(&v_one, &[B::dict]) { continue; }
    l560.push(v_one.clone());
    }
l560 }), &V::Int(-2), &V::None, &V::None)?)? {
        v_turn = x559;
        let _ = rt::method(&v_spoke_of, "update", &[rt::generator({ let mut l564: Vec<V> = Vec::new();
        for x565 in rt::iter(&self::words(&[rt::str(&{ let o566 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o566) { o566 } else { rt::k(K + 3 /*  */).clone() } })])?)? {
        let v_word = x565;
        l564.push(self::stem(&[v_word.clone()])?);
        }
l564 })], &[])?;
    }
    if { let mut r567 = false;
    'g567: for x568 in rt::iter(&v_thing_words)? {
    let v_word = x568;
    if rt::contains(&v_spoke_of, &self::stem(&[v_word.clone()])?)? { r567 = true; break 'g567; }
    }
r567 } {
        return Ok(V::None);
    }
    v_subject_words = V::list({ let mut l569: Vec<V> = Vec::new();
    for x570 in rt::iter(&self::key_subject(&[rt::str(&{ let o571 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o571) { o571 } else { rt::k(K + 3 /*  */).clone() } }), v_memory.clone()])?)? {
    let v_word = x570;
    if !!rt::contains(&v_thing_words, &v_word)? { continue; }
    l569.push(v_word.clone());
    }
l569 });
    if !rt::truthy(&v_subject_words) {
        return Ok(V::None);
    }
    'l573: for x572 in rt::iter(&v_subject_words)? {
        v_subject = x572;
        'l575: for x574 in rt::iter(&V::tuple(vec![rt::add(&rt::add(&v_thing, rt::k(K + 113 /*  for  */))?, &v_subject)?, rt::add(&rt::add(&v_thing, rt::k(K + 10 /*   */))?, &v_subject)?]))? {
            v_candidate = x574;
            v_item = self::_entry(&[v_candidate.clone()])?;
            if rt::is_none(&v_item) {
                continue 'l575;
            }
            v_keyed = self::_key_words_of(&[v_item.clone()])?;
            v_named = V::Bool({ let mut r576 = false;
            'g576: for x577 in rt::iter(&v_thing_words)? {
            let v_word = x577;
            if (rt::contains(&v_keyed, &v_word)? || rt::contains(&v_keyed, &self::stem(&[v_word.clone()])?)? || rt::truthy(&self::_said(&[v_word.clone(), v_keyed.clone()])?)) { r576 = true; break 'g576; }
            }
r576 });
            v_about_the_subject = V::Bool({ let mut r578 = false;
            'g578: for x579 in rt::iter(&v_subject_words)? {
            let v_word = x579;
            if (rt::contains(&v_keyed, &v_word)? || rt::contains(&v_keyed, &self::stem(&[v_word.clone()])?)? || rt::truthy(&self::_said(&[v_word.clone(), v_keyed.clone()])?)) { r578 = true; break 'g578; }
            }
r578 });
            if !(rt::truthy(&v_named) && rt::truthy(&v_about_the_subject)) {
                continue 'l575;
            }
            v_anchor = self::_entry(&[rt::str(&{ let o580 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o580) { o580 } else { rt::k(K + 3 /*  */).clone() } })])?;
            if (!rt::is_none(&v_anchor) && !rt::is(&v_item, &v_anchor)) {
                if rt::truthy(&self::_the_same_answer_again(&[v_item.clone(), v_memory.clone()])?) {
                    continue 'l575;
                }
            }
            return Ok(v_candidate.clone());
        }
    }
    return Ok(V::None);
}
static SIG_the_thing_the_subject_brings: rt::Sig = rt::Sig { name: "the_thing_the_subject_brings", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the understanding engine read the line as carrying on, and the line itself
/// points back at something ("it", "that", "there", "he").
pub fn follows_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_points_back = V::Undef;
    let mut v_ref = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = rt::method(&rt::g(n::G_DUMMY_IT), "sub", &[rt::k(K + 10 /*   */).clone(), rt::str(&v_text)], &[])?;
    v_points_back = V::Bool({ let mut r581 = false;
    'g581: for x582 in rt::iter(&self::words(&[v_text.clone()])?)? {
    let v_word = x582;
    if rt::contains(&rt::g(n::G_REFERRING_WORDS), &v_word)? { r581 = true; break 'g581; }
    }
r581 });
    if !rt::truthy(&v_points_back) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::get(&v_understood, rt::k(K + 24 /* followup */))?) {
        return Ok(V::Bool(true));
    }
    v_ref = rt::get(&v_understood, rt::k(K + 114 /* ref */))?;
    return Ok(V::Bool((rt::isa(&v_ref, &[B::dict]) && rt::truthy(&rt::get(&v_ref, rt::k(K + 24 /* followup */))?))));
}
static SIG_follows_on: rt::Sig = rt::Sig { name: "follows_on", params: &["understood", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the entry the widened line reaches keeps itself away from a word of the topic.
///
/// The knowledge base says which lines an entry is not about ("roast a chicken" is keyed away
/// from thighs), so an entry that excludes the topic's own words is a different thing of the
/// same kind: 'how long do they go in for?' after chicken thighs must not get the timings for a
/// whole bird. A wrong fact is worse than none.
pub fn keeps_away(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic = a[1].clone();
    let mut v_item = a[2].clone();
    let mut v_avoid = V::Undef;
    let mut v_said = V::Undef;
    if rt::is_none(&v_item) {
        v_item = self::_entry(&[v_line.clone()])?;
    }
    v_avoid = if !rt::is_none(&v_item) { rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 115 /* avoid */).clone(), rt::k(K + 25).clone()], &[])? } else { rt::k(K + 25).clone() };
    v_said = self::words(&[v_topic.clone()])?;
    return Ok(V::Bool({ let mut r583 = false;
    'g583: for x584 in rt::iter(&v_avoid)? {
    let v_phrase = x584;
    if !rt::isa(&v_phrase, &[B::str]) { continue; }
    if rt::truthy(&self::_kept_away_from(&[v_phrase.clone(), v_said.clone()])?) { r583 = true; break 'g583; }
    }
r583 }));
}
static SIG_keeps_away: rt::Sig = rt::Sig { name: "keeps_away", params: &["line", "topic", "item"], positional: 3, vararg: false, kwarg: false };

/// True when the entry's avoidance phrase is one the topic says.
///
/// An avoidance phrase written as a whole question is only that question when all of it is
/// there: "how much should i save" says nothing about a topic whose only word is "save", and
/// read on its content word alone it refused the savings goal's own timing, so "how long will
/// it take?" after "im trying to save 500 pounds for a trip to spain" got a diet answer. A
/// phrase of plain words ("thighs", "cast iron") still matches on the words it names.
pub fn _kept_away_from(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_wanted = V::Undef;
    if !{ let mut r585 = false;
    'g585: for x586 in rt::iter(&self::words(&[v_phrase.clone()])?)? {
    let v_word = x586;
    if rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? { r585 = true; break 'g585; }
    }
r585 } {
        return Ok(self::_said(&[v_phrase.clone(), v_said.clone()])?);
    }
    v_wanted = V::list({ let mut l587: Vec<V> = Vec::new();
    for x588 in rt::iter(&self::words(&[v_phrase.clone()])?)? {
    let v_word = x588;
    l587.push(self::stem(&[v_word.clone()])?);
    }
l587 });
    if (!rt::truthy(&v_wanted) || !{ let mut r589 = true;
    'g589: for x590 in rt::iter(&v_wanted)? {
    let v_word = x590;
    if !rt::contains(&rt::generator({ let mut l591: Vec<V> = Vec::new();
    for x592 in rt::iter(&v_said)? {
    let v_one = x592;
    l591.push(self::stem(&[v_one.clone()])?);
    }
l591 }), &v_word)? { r589 = false; break 'g589; }
    }
r589 }) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_said(&[v_phrase.clone(), v_said.clone()])?);
}
static SIG__kept_away_from: rt::Sig = rt::Sig { name: "_kept_away_from", params: &["phrase", "said"], positional: 2, vararg: false, kwarg: false };

/// True when the line itself says a word of the entry key (not only the subject put back in).
///
/// Widening adds the topic's subject, so a line about a two-year-old pay review can land on an
/// entry keyed to offers and negotiation: it shares only the words that were added. Such an
/// entry has not been named by the person, so it is not the one to answer from.
///
/// A line that is *only* the ask - "any tips", "any advice?" - names nothing else, so the
/// card keyed to that phrase is the answer it points at and still counts. The skip is for a
/// line that puts the ask around a subject of its own: "any tips for a long shift" is about
/// the shift, and "tips" there says how the question is put.
pub fn _names_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_content = V::Undef;
    let mut v_asked_only = V::Undef;
    let mut v_part = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_named = V::Undef;
    v_content = rt::sub(&rt::b(B::set, &[v_found.clone()], &[])?, &rt::g(n::G_STOPWORDS))?;
    v_asked_only = V::Bool(!rt::truthy(&rt::sub(&v_content, &rt::bit_or(&rt::g(n::G_ASK_PART), &rt::g(n::G_ASKS_FOR_ADVICE))?)?));
    'l594: for x593 in rt::iter(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 100 /* key */).clone(), rt::k(K + 25).clone()], &[])?)? {
        v_part = x593;
        'l596: for x595 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_phrase = x595;
            if !rt::isa(&v_phrase, &[B::str]) {
                continue 'l596;
            }
            v_named = rt::sub(&rt::b(B::set, &[self::words(&[v_phrase.clone()])?], &[])?, &rt::g(n::G_STOPWORDS))?;
            if (rt::truthy(&v_named) && !rt::truthy(&rt::sub(&v_named, &rt::bit_or(&rt::g(n::G_ASK_PART), &rt::g(n::G_ASKS_FOR_ADVICE))?)?) && !rt::truthy(&v_asked_only)) {
                continue 'l596;
            }
            if rt::truthy(&self::_said(&[v_phrase.clone(), v_found.clone()])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_it: rt::Sig = rt::Sig { name: "_names_it", params: &["found", "item"], positional: 2, vararg: false, kwarg: false };

/// Every word an entry's key says it is about.
pub fn _key_words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_part = V::Undef;
    let mut v_phrase = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l598: for x597 in rt::iter(&if !rt::is_none(&v_item) { rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 100 /* key */).clone(), rt::k(K + 25).clone()], &[])? } else { rt::k(K + 25).clone() })? {
        v_part = x597;
        'l600: for x599 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_phrase = x599;
            if rt::isa(&v_phrase, &[B::str]) {
                let _ = rt::method(&v_found, "update", &[self::words(&[v_phrase.clone()])?], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG__key_words_of: rt::Sig = rt::Sig { name: "_key_words_of", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a word of the entry's key as it is written, not a form of it.
///
/// "i charge it every night" after a phone battery reaches the price of clearing a drain: the
/// subject put back in the line ("... battery draining") meets `drain` through the form
/// "draining", and the line's own "charge" names the price group of the same entry. A drain is
/// not a thing that drains, and a price asked with no job in it is not a question about a job,
/// so a price word on its own only counts when the subject is the key word itself.
pub fn _names_it_as_written(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_part = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_have = V::Undef;
    'l602: for x601 in rt::iter(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 100 /* key */).clone(), rt::k(K + 25).clone()], &[])?)? {
        v_part = x601;
        'l604: for x603 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_phrase = x603;
            if (!rt::isa(&v_phrase, &[B::str]) || !rt::truthy(&self::_said(&[v_phrase.clone(), v_found.clone()])?)) {
                continue 'l604;
            }
            v_have = V::set({ let mut t605 = rt::Set::default();
            for x606 in rt::iter(&v_found)? {
            let v_word = x606;
            let y605 = rt::lower(&rt::str(&v_word))?;
            rt::set_put(&mut t605, y605)?;
            }
t605 });
            if { let mut r607 = false;
            'g607: for x608 in rt::iter(&self::words(&[v_phrase.clone()])?)? {
            let v_word = x608;
            if rt::contains(&v_have, &rt::lower(&v_word)?)? { r607 = true; break 'g607; }
            }
r607 } {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_it_as_written: rt::Sig = rt::Sig { name: "_names_it_as_written", params: &["found", "item"], positional: 2, vararg: false, kwarg: false };

/// True when the only parts of the entry key the line matches are asking words.
///
/// "how much does a plumber charge" matches the plumber's key twice over, the job and the
/// price, so it is a price question that names a job. "i charge it every night" matches the
/// price group alone: the line asks for nothing and names no job, and what it is about has to
/// come from the job word of the conversation, said as the entry writes it.
pub fn _asked_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_named = V::Undef;
    let mut v_part = V::Undef;
    let mut v_phrase = V::Undef;
    v_named = V::Bool(false);
    'l610: for x609 in rt::iter(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 100 /* key */).clone(), rt::k(K + 25).clone()], &[])?)? {
        v_part = x609;
        'l612: for x611 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_phrase = x611;
            if (!rt::isa(&v_phrase, &[B::str]) || !rt::truthy(&self::_said(&[v_phrase.clone(), v_found.clone()])?)) {
                continue 'l612;
            }
            if rt::le(&rt::b(B::set, &[self::words(&[v_phrase.clone()])?], &[])?, &rt::bit_or(&rt::g(n::G_ASK_PART), &rt::g(n::G_PRICE_ASK))?)? {
                continue 'l612;
            }
            v_named = V::Bool(true);
        }
    }
    return Ok(V::Bool(!rt::truthy(&v_named)));
}
static SIG__asked_only: rt::Sig = rt::Sig { name: "_asked_only", params: &["found", "item"], positional: 2, vararg: false, kwarg: false };

/// True for a line asking about the weather, which needs the topic's month as much as its
/// place: "whats the weather like there" after a trip in May is the May figures for Rome, and
/// read without the month it is "no live weather here" instead of them. A month is dropped from
/// what the topic lends only for the asks that are about somewhere, not for this one.
pub fn _a_sky_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    return Ok(V::Bool({ let mut r613 = false;
    'g613: for x614 in rt::iter(&self::words(&[v_line.clone()])?)? {
    let v_word = x614;
    if rt::contains(&rt::g(n::G_WEATHER_WORDS), &v_word)? { r613 = true; break 'g613; }
    }
r613 }));
}
static SIG__a_sky_ask: rt::Sig = rt::Sig { name: "_a_sky_ask", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the line reports a step it has taken rather than asking about the topic.
///
/// A report is a turn of its own, not a follow-up question: "i did ring them though, twice"
/// after a benefits decision came back as "i did ring them though, twice theyve stopped
/// because", and that line reached the ceramic-hob card on its "ring" and the topic's
/// "stopped". What the report wants is the next turn of the thread, which is `already`'s to
/// answer, so widening stands aside for it.
pub fn _the_step_they_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let r615: Result<(), rt::Exc> = 't615: {
        let _ = rt::tr!('t615, rt::import_from(crate::memory::ID, "already"));
        let _ = rt::tr!('t615, rt::import_from(crate::memory::ID, "repeat"));
        return Ok(V::Bool((rt::truthy(&rt::tr!('t615, crate::memory::already::the_step_they_took(&[v_line.clone(), V::None]))) || rt::truthy(&rt::tr!('t615, crate::memory::repeat::_tried(&[v_line.clone()]))))));
        Ok(())
    };
    if let Err(e615) = r615 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__the_step_they_report: rt::Sig = rt::Sig { name: "_the_step_they_report", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The line with the whole of the topic's subject on the end, when that reaches an entry.
///
/// A follow-up names no subject of its own, so it is read together with everything the topic
/// was about: 'and if I stuff it?' after a chicken is the stuffing entry, 'he's allergic to
/// nuts' after a birthday cake is the nut-free cake. The subject is put back whole, never cut
/// down to the word that happens to find something: a beef stew shares 'beef' with the steak
/// entry, and a stew is not a steak. An entry keyed away from the topic's own words, or one
/// the line itself does not name, is refused too.
pub fn widen(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_subject_words = a[1].clone();
    let mut v_topic_text = a[2].clone();
    let mut v_topic_entry = V::Undef;
    let mut v_have = V::Undef;
    let mut v_elsewhere = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_text = V::Undef;
    let mut v_item = V::Undef;
    if rt::truthy(&self::a_placeholder_pronoun(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_the_step_they_report(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_topic_entry = self::_entry(&[v_topic_text.clone()])?;
    v_have = self::words(&[v_line.clone()])?;
    v_elsewhere = { let o616 = self::_the_trip_of_theirs(&[v_topic_text.clone()])?; if !rt::truthy(&o616) { o616 } else { V::Bool(!rt::truthy(&self::_a_sky_ask(&[v_line.clone()])?)) } };
    v_extra = V::list({ let mut l617: Vec<V> = Vec::new();
    for x618 in rt::iter(&v_subject_words)? {
    let v_word = x618;
    if !(!rt::contains(&v_have, &v_word)? && !(rt::truthy(&v_elsewhere) && (rt::contains(&rt::g(n::G_MONTH_NAMES), &v_word)? || rt::contains(&rt::g(n::G_SEASONS), &v_word)?))) { continue; }
    l617.push(v_word.clone());
    }
l617 });
    if !rt::truthy(&v_extra) {
        return Ok(V::None);
    }
    v_text = rt::add(&rt::add(&v_line, rt::k(K + 10 /*   */))?, &rt::method(rt::k(K + 10 /*   */), "join", &[v_extra.clone()], &[])?)?;
    v_item = self::_entry(&[v_text.clone()])?;
    if (rt::is_none(&v_item) || rt::is(&v_item, &v_topic_entry)) {
        return Ok(V::None);
    }
    if !rt::truthy(&self::_names_it(&[v_have.clone(), v_item.clone()])?) {
        return Ok(V::None);
    }
    if (rt::truthy(&self::_asked_only(&[v_have.clone(), v_item.clone()])?) && !rt::truthy(&self::_names_it_as_written(&[v_extra.clone(), v_item.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::keeps_away(&[v_text.clone(), v_topic_text.clone(), v_item.clone()])?) {
        return Ok(V::None);
    }
    return Ok(v_text.clone());
}
static SIG_widen: rt::Sig = rt::Sig { name: "widen", params: &["line", "subject_words", "topic_text"], positional: 3, vararg: false, kwarg: false };

/// The limit the line names, when the line is made of nothing but that limit.
pub fn adds_only_a_constraint(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_text = rt::str(&{ let o619 = v_line.clone(); if rt::truthy(&o619) { o619 } else { rt::k(K + 3 /*  */).clone() } });
    v_match = rt::method(&rt::g(n::G_CONSTRAINT), "search", &[v_text.clone()], &[])?;
    if rt::is_none(&v_match) {
        return Ok(V::None);
    }
    v_rest = self::words(&[rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, rt::k(K + 10 /*   */))?, &rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?])?;
    if rt::truthy(&V::list({ let mut l620: Vec<V> = Vec::new();
    for x621 in rt::iter(&v_rest)? {
    let v_word = x621;
    if !(!rt::contains(&rt::g(n::G_CONSTRAINT_FILLER), &v_word)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { continue; }
    l620.push(v_word.clone());
    }
l620 })) {
        return Ok(V::None);
    }
    return Ok(rt::method(&v_match, "group", &[V::Int(0)], &[])?);
}
static SIG_adds_only_a_constraint: rt::Sig = rt::Sig { name: "adds_only_a_constraint", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The question just answered, asked again with this line's limit on the end.
///
/// A follow-up that only says how much time or how big the thing is is a second question about
/// the same entry, so the entry is asked with the limit in it and the answer is the one for that
/// limit: after the roast chicken answer, "its a 2kg one" is the 1 hour 40 the answer already
/// works out, and after "whats a quick breakfast", "i only have ten minutes" keeps breakfast
/// instead of reaching the ten-minute dinner entry that "ten minutes" alone finds. An entry the
/// question just answered was not on is refused: a limit is not a new subject.
pub fn _constrains_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_topic_text = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_text = V::Undef;
    let mut v_item = V::Undef;
    if rt::is_none(&self::adds_only_a_constraint(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_asked = rt::strip(&rt::str(&{ let o622 = v_topic_text.clone(); if rt::truthy(&o622) { o622 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_mine = self::_entry(&[v_asked.clone()])?;
    v_text = rt::add(&rt::add(&v_asked, rt::k(K + 10 /*   */))?, &rt::strip(&rt::str(&v_line))?)?;
    v_item = self::_entry(&[v_text.clone()])?;
    if (rt::is_none(&v_item) || (!rt::is_none(&v_mine) && !rt::is(&v_item, &v_mine))) {
        return Ok(V::None);
    }
    return Ok(v_text.clone());
}
static SIG__constrains_the_ask: rt::Sig = rt::Sig { name: "_constrains_the_ask", params: &["line", "topic_text"], positional: 2, vararg: false, kwarg: false };

/// The clauses of a sentence, with a bracketed aside kept whole.
pub fn _clauses_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_shielded = V::Undef;
    v_shielded = rt::method(&rt::g(n::G_ASIDE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["found"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    Ok(rt::method(&rt::method(&v_found, "group", &[V::Int(0)], &[])?, "replace", &[rt::k(K + 88 /* , */).clone(), rt::g(n::G_SHIELD)], &[])?)
}) }, rt::str(&{ let o623 = v_sentence.clone(); if rt::truthy(&o623) { o623 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    return Ok(V::list({ let mut l624: Vec<V> = Vec::new();
    for x625 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE), "split", &[v_shielded.clone()], &[])?)? {
    let v_piece = x625;
    l624.push(rt::method(&v_piece, "replace", &[rt::g(n::G_SHIELD), rt::k(K + 88 /* , */).clone()], &[])?);
    }
l624 }));
}
static SIG__clauses_of: rt::Sig = rt::Sig { name: "_clauses_of", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// Keep the whole answer an entry gave, with the words it is keyed on.
///
/// A later follow-up can need a sentence the answer given at the time no longer carried, because
/// a follow-up is answered with one sentence of it ("how long will it take?" needs "It's a
/// 20-minute job", which the steps sentence does not have). Keeping the entry's own answer means
/// the words are still there for the next turn.
pub fn remember_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_keys = a[2].clone();
    let mut v_record = V::Undef;
    let mut v_kept = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::None);
    }
    v_record = { let mut d626 = rt::Dict::default();
rt::dict_put(&mut d626, rt::k(K + 20 /* text */).clone(), v_reply.clone())?;
rt::dict_put(&mut d626, rt::k(K + 73 /* keys */).clone(), rt::b(B::sorted, &[rt::generator({ let mut l627: Vec<V> = Vec::new();
    for x628 in rt::iter(&{ let o629 = v_keys.clone(); if rt::truthy(&o629) { o629 } else { rt::k(K + 25).clone() } })? {
    let v_key = x628;
    l627.push(rt::str(&v_key));
    }
l627 })], &[])?)?;
V::dict(d626) };
    let w630 = v_record.clone();
    rt::set_index(&v_memory, rt::k(K + 74 /* entry_answer */), w630)?;
    v_kept = rt::get(&v_memory, rt::k(K + 72 /* entry_answers */))?;
    if !rt::isa(&v_kept, &[B::list]) {
        v_kept = V::list(vec![]);
    }
    let _ = rt::method(&v_kept, "append", &[v_record.clone()], &[])?;
    let w631 = rt::slice(&v_kept, &rt::neg(&rt::g(n::G_ANSWER_KEPT))?, &V::None, &V::None)?;
    rt::set_index(&v_memory, rt::k(K + 72 /* entry_answers */), w631)?;
    Ok(V::None)
}
static SIG_remember_answer: rt::Sig = rt::Sig { name: "remember_answer", params: &["memory", "reply", "keys"], positional: 3, vararg: false, kwarg: false };

/// The whole answer the entry for this topic gave, while it is still what we are on.
///
/// The answer has to have been really given - one of the last few replies opens the way it does -
/// because the arbiter may have chosen another module's reply for that turn, and quoting an
/// answer the person never saw would be inventing one. It also has to be about this topic: the
/// line's words share a word with the entry's key words, so a tap answer is not quoted for a
/// question about a phone.
pub fn entry_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_topic_text = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_keys = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_score = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 19 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    v_kept = rt::get(&v_memory, rt::k(K + 72 /* entry_answers */))?;
    if (!rt::isa(&v_kept, &[B::list]) || !rt::truthy(&v_kept)) {
        v_kept = V::list(vec![rt::get(&v_memory, rt::k(K + 74 /* entry_answer */))?]);
    }
    v_mine = V::set({ let mut t632 = rt::Set::default();
    for x633 in rt::iter(&self::keywords(&[v_topic_text.clone()])?)? {
    let v_word = x633;
    for x634 in rt::iter(&V::tuple(vec![v_word.clone(), self::stem(&[v_word.clone()])?]))? {
    let v_form = x634;
    let y632 = v_form.clone();
    rt::set_put(&mut t632, y632)?;
    }
    }
t632 });
    let p635_0 = V::None;
    let p635_1 = V::Int(0);
    v_best = p635_0;
    v_best_score = p635_1;
    'l637: for x636 in rt::iter(&v_kept)? {
        v_record = x636;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l637;
        }
        v_text = rt::strip(&rt::str(&{ let o638 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o638) { o638 } else { rt::k(K + 3 /*  */).clone() } }))?;
        if !rt::truthy(&v_text) {
            continue 'l637;
        }
        v_opening = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_text)?)?, &V::None, &V::Int(8), &V::None)?], &[])?;
        if !{ let mut r639 = false;
        'g639: for x640 in rt::iter(&rt::slice(&v_turns, &rt::neg(&rt::g(n::G_ANSWER_KEPT))?, &V::None, &V::None)?)? {
        let v_turn = x640;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o641 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o641) { o641 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?, "startswith", &[v_opening.clone()], &[])?)) { r639 = true; break 'g639; }
        }
r639 } {
            continue 'l637;
        }
        v_keys = rt::b(B::set, &[{ let o642 = rt::get(&v_record, rt::k(K + 73 /* keys */))?; if rt::truthy(&o642) { o642 } else { rt::k(K + 25).clone() } }], &[])?;
        if !rt::truthy(&v_keys) {
            continue 'l637;
        }
        v_forms = V::set({ let mut t643 = rt::Set::default();
        for x644 in rt::iter(&v_keys)? {
        let v_key = x644;
        for x645 in rt::iter(&V::tuple(vec![v_key.clone(), self::stem(&[v_key.clone()])?]))? {
        let v_form = x645;
        let y643 = v_form.clone();
        rt::set_put(&mut t643, y643)?;
        }
        }
t643 });
        v_score = V::int(rt::len(&rt::bit_and(&v_mine, &rt::sub(&v_forms, &rt::g(n::G_STOPWORDS))?)?)?);
        if (rt::truthy(&v_score) && rt::ge(&v_score, &v_best_score)?) {
            let p646_0 = v_text.clone();
            let p646_1 = v_score.clone();
            v_best = p646_0;
            v_best_score = p646_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG_entry_answer: rt::Sig = rt::Sig { name: "entry_answer", params: &["memory", "topic_text"], positional: 2, vararg: false, kwarg: false };

/// The bot turn that answered the subject the chat is on, reading back over acknowledgements.
///
/// "thanks", "ok" and "cheers" say nothing about what is being talked about, so they do not end
/// it: after "what can i do with mince and a tin of tomatoes" and "ok thanks", "how long does
/// that take" is still the ragù's question, and the answer to draw on is the paragraph before
/// the thanks rather than the bot's "Glad that helped.". Only a short run of acknowledgements is
/// stepped over, so a chat that really moved on keeps its last turn as the answer it is on.
pub fn answer_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_index = V::Undef;
    let mut v_stepped = V::Undef;
    v_turns = V::list({ let mut l647: Vec<V> = Vec::new();
    for x648 in rt::iter(&{ let o649 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o649) { o649 } else { V::list(vec![]) } })? {
    let v_turn = x648;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l647.push(v_turn.clone());
    }
l647 });
    if !rt::truthy(&v_turns) {
        return Ok(V::None);
    }
    v_index = rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?;
    v_stepped = V::Int(0);
    'l650: loop {
        if !(rt::gt(&v_index, &V::Int(0))? && rt::lt(&v_stepped, &rt::g(n::G_ACKED_IN_BETWEEN))? && rt::truthy(&self::is_ack(&[rt::get(&rt::index(&v_turns, &v_index)?, rt::k(K + 57 /* user */))?])?)) { break 'l650; }
        let z651 = V::Int(1);
        rt::isub(&mut v_index, &z651)?;
        let z652 = V::Int(1);
        rt::iadd(&mut v_stepped, &z652)?;
    }
    return Ok(rt::index(&v_turns, &v_index)?);
}
static SIG_answer_in_hand: rt::Sig = rt::Sig { name: "answer_in_hand", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The answer we gave most recently, while it is still one we really gave.
///
/// A follow-up that names nothing of its own ("how long should i leave it") is about the thing
/// the last answer was about, so the newest answer is the one to draw on, even when an older
/// entry's key words fit the topic better.
pub fn newest_answer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_opening = V::Undef;
    v_kept = rt::get(&v_memory, rt::k(K + 72 /* entry_answers */))?;
    if (!rt::isa(&v_kept, &[B::list]) || !rt::truthy(&v_kept)) {
        v_kept = V::list(vec![rt::get(&v_memory, rt::k(K + 74 /* entry_answer */))?]);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 19 /* turns */))?;
    if !rt::isa(&v_turns, &[B::list]) {
        return Ok(V::None);
    }
    'l654: for x653 in rt::iter(&rt::b(B::reversed, &[v_kept.clone()], &[])?)? {
        v_record = x653;
        if !rt::isa(&v_record, &[B::dict]) {
            continue 'l654;
        }
        v_text = rt::strip(&rt::str(&{ let o655 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o655) { o655 } else { rt::k(K + 3 /*  */).clone() } }))?;
        if !rt::truthy(&v_text) {
            continue 'l654;
        }
        v_opening = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_text)?)?, &V::None, &V::Int(8), &V::None)?], &[])?;
        if { let mut r656 = false;
        'g656: for x657 in rt::iter(&rt::slice(&v_turns, &rt::neg(&rt::g(n::G_ANSWER_KEPT))?, &V::None, &V::None)?)? {
        let v_turn = x657;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::method(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o658 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o658) { o658 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?, "startswith", &[v_opening.clone()], &[])?)) { r656 = true; break 'g656; }
        }
r656 } {
            return Ok(v_text.clone());
        }
    }
    return Ok(V::None);
}
static SIG_newest_answer: rt::Sig = rt::Sig { name: "newest_answer", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Whether a bot turn is this answer word for word, with or without a repeat's lead-in.
pub fn _carries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_mine = a[1].clone();
    let mut v_lead = V::Undef;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::eq(&v_said, &v_mine) {
        return Ok(V::Bool(true));
    }
    'l660: for x659 in rt::iter(&rt::g(n::G_REPEAT_LEADS))? {
        v_lead = x659;
        if rt::eq(&v_said, &rt::add(&rt::add(&rt::method(rt::k(K + 10 /*   */), "join", &[v_lead.clone()], &[])?, rt::k(K + 10 /*   */))?, &v_mine)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__carries: rt::Sig = rt::Sig { name: "_carries", params: &["said", "mine"], positional: 2, vararg: false, kwarg: false };

/// True when a line does nothing but send the person off ("Alright then — good luck with it").
pub fn _only_a_close(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::method(&rt::g(n::G_A_CLOSE), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::split(&rt::add(&rt::add(&rt::slice(&v_text, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, rt::k(K + 10 /*   */))?, &rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    'l662: for x661 in rt::iter(&v_rest)? {
        v_word = x661;
        v_word = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 116 /* .,!?-—–\"'() */).clone()], &[])?)?;
        if (rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_CLOSE_FILLER), &v_word)?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__only_a_close: rt::Sig = rt::Sig { name: "_only_a_close", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a bot line only acknowledges the person's own line and adds nothing.
///
/// A reply that adds a fact of its own after a comma ("Glad that helped, and the parcel came.")
/// is the chat moving on, and the answer above it is then an old answer rather than the one on
/// the screen.
pub fn only_acknowledges(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::strip(&rt::str(&{ let o663 = v_said.clone(); if rt::truthy(&o663) { o663 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if (!rt::truthy(&v_text) || rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &rt::g(n::G_SHORT_TURN))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ACK), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_only_a_close(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_WARM_ACK), "search", &[v_text.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_ACK_COURTESY), "search", &[v_text.clone()], &[])?) || !rt::contains(&v_text, rt::k(K + 88 /* , */))?))));
}
static SIG_only_acknowledges: rt::Sig = rt::Sig { name: "only_acknowledges", params: &["said"], positional: 1, vararg: false, kwarg: false };

/// Whether a turn answered a remark on the turn before rather than moving the subject on.
///
/// "it cost a fortune" after the plan was given is a remark, not a new subject, and the answer
/// above it is still the answer on the screen. The greeting writes down the replies it gave to
/// remarks (`bot/memory/ack.py::_a_hand_back`), so a turn that said something else is never
/// read as one: the check is the reply's own words, not its shape.
pub fn _hands_the_subject_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_kept = V::Undef;
    v_kept = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 117 /* hand_backs */))? } else { V::None };
    return Ok(V::Bool((rt::isa(&v_kept, &[B::list]) && rt::contains(&v_kept, &v_said)?)));
}
static SIG__hands_the_subject_back: rt::Sig = rt::Sig { name: "_hands_the_subject_back", params: &["said", "memory"], positional: 2, vararg: false, kwarg: false };

/// The first sentence of an answer, which is the part a friend says when asked it again.
///
/// The paragraph said again behind a lead-in is the answer printed twice: "can i get it back"
/// after the bank answer came back as all 512 characters with "Same as before:" in front of
/// them, and the person has the whole thing on the screen already. A sentence or two off the
/// top is the same answer, said the way somebody says it a second time - and the long answer is
/// still there to be read, and still comes back whole when the ask is a part of it (the readers
/// below this floor answer that, before the frame is reached).
///
/// A cut never stops inside a quotation: the words an answer hands over to say have full stops
/// of their own, and half of them is a broken quote rather than a shorter answer
/// (`quotes.closed`).
pub fn _the_opening_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_body = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_kept = V::Undef;
    v_body = rt::strip(&rt::str(&{ let o664 = v_reply.clone(); if rt::truthy(&o664) { o664 } else { rt::k(K + 3 /*  */).clone() } }))?;
    v_parts = crate::memory::quotes::sentences(&[v_body.clone(), rt::g(n::G_SENTENCE)])?;
    if rt::lt(&V::int(rt::len(&v_parts)?), &V::Int(2))? {
        return Ok(v_body.clone());
    }
    if rt::ge(&V::int(rt::len(&rt::index(&v_parts, &V::Int(0))?)?), &V::Int(60))? {
        v_kept = rt::slice(&v_parts, &V::None, &V::Int(1), &V::None)?;
    } else {
        v_kept = rt::slice(&v_parts, &V::None, &V::Int(2), &V::None)?;
    }
    return Ok(crate::memory::quotes::closed(&[rt::join(rt::k(K + 10 /*   */), { let mut l665: Vec<V> = Vec::new();
    for x666 in rt::iter(&v_kept)? {
    let v_part = x666;
    l665.push(rt::strip(&v_part)?);
    }
l665 })?, rt::slice(&v_parts, &V::int(rt::len(&v_kept)?), &V::None, &V::None)?, v_body.clone()])?);
}
static SIG__the_opening_of: rt::Sig = rt::Sig { name: "_the_opening_of", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// The reply, framed as the repeat it is when it is already on the screen, or None.
///
/// A reply that is on the screen word for word is the right answer still, and saying it in the
/// same words twice reads as a machine (STYLE.md, "Never answer the same way twice in a row").
/// Framing it says what it is, and the lead-in moves on with each repeat so a person asking
/// twice does not get "as I said" twice. An acknowledgement between ("Got it - you stand all
/// day.") does not take the answer off the screen.
///
/// With a line, only that line says whether this is the same ask again: a line that names
/// something of its own ("am i allergic to nuts" after "my mums allergic to nuts") is a
/// question of its own, even when the answer to it is the paragraph just given, and framing it
/// would take the turn from a module that has something new to say about it (the store's "the
/// allergy is your mum's, not yours"). A line that names nothing ("what should I do about it")
/// is asking for the advice again, so the answer coming round again is framed.
pub fn said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_mine = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_times = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_short = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "again")?;
    if rt::truthy(&crate::memory::again::carries_a_lead_in(&[v_reply.clone()])?) {
        return Ok(V::None);
    }
    v_mine = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_reply.clone()])?], &[])?;
    if (!rt::is_none(&v_line) && rt::truthy(&self::pairing(&[v_line.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::is_none(&v_line) {
        let _ = rt::import_from(crate::memory::ID, "returned")?;
        if rt::truthy(&crate::memory::returned::says_it_happened_again(&[v_line.clone()])?) {
            return Ok(V::None);
        }
    }
    if (!rt::is_none(&v_line) && (rt::truthy(&V::list({ let mut l667: Vec<V> = Vec::new();
    for x668 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x668;
    if !(!rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? && !rt::contains(&rt::g(n::G_POINTS_AT_THE_ANSWER), &v_word)?) { continue; }
    l667.push(v_word.clone());
    }
l667 })) || rt::truthy(&rt::method(&rt::g(n::G_FIGURE), "search", &[rt::str(&v_line)], &[])?))) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 19 /* turns */))?;
    if (!rt::truthy(&v_mine) || !rt::isa(&v_turns, &[B::list])) {
        return Ok(V::None);
    }
    v_times = V::Int(0);
    v_seen = V::Int(0);
    'l670: for x669 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x669;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l670;
        }
        if rt::ge(&v_seen, &rt::g(n::G_LOOK_BACK))? {
            break 'l670;
        }
        let z671 = V::Int(1);
        rt::iadd(&mut v_seen, &z671)?;
        v_said = self::words(&[{ let o672 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o672) { o672 } else { rt::k(K + 3 /*  */).clone() } }])?;
        if (rt::truthy(&self::_carries(&[rt::method(rt::k(K + 10 /*   */), "join", &[v_said.clone()], &[])?, v_mine.clone()])?) || rt::contains(&rt::method(rt::k(K + 10 /*   */), "join", &[v_said.clone()], &[])?, &v_mine)?) {
            let z673 = V::Int(1);
            rt::iadd(&mut v_times, &z673)?;
            continue 'l670;
        }
        if (rt::truthy(&self::_hands_the_subject_back(&[rt::method(rt::k(K + 10 /*   */), "join", &[v_said.clone()], &[])?, v_memory.clone()])?) || rt::truthy(&self::only_acknowledges(&[rt::get(&v_turn, rt::k(K + 40 /* bot */))?])?)) {
            continue 'l670;
        }
        break 'l670;
    }
    if !rt::truthy(&v_times) {
        return Ok(V::None);
    }
    v_short = self::_the_opening_of(&[v_reply.clone()])?;
    if (rt::truthy(&v_short) && !rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_short.clone()])?], &[])?, &v_mine)) {
        v_reply = v_short.clone();
    }
    return Ok(rt::method(&rt::index(&rt::g(n::G_REPEAT), &rt::sub(&rt::b(B::min, &[v_times.clone(), V::int(rt::len(&rt::g(n::G_REPEAT))?)], &[])?, &V::Int(1))?)?, "format", &[], &[("reply", v_reply.clone())])?);
}
static SIG_said_again: rt::Sig = rt::Sig { name: "said_again", params: &["reply", "memory", "line"], positional: 3, vararg: false, kwarg: false };

/// True when `turn` was said after `record` (both are topic records).
pub fn _said_later_than(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_turn = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    v_mine = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 18 /* turn */))? } else { V::None };
    v_theirs = if rt::isa(&v_record, &[B::dict]) { rt::get(&v_record, rt::k(K + 18 /* turn */))? } else { V::None };
    if !rt::isa(&v_mine, &[B::int]) {
        return Ok(V::Bool(false));
    }
    if !rt::isa(&v_theirs, &[B::int]) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::gt(&v_mine, &v_theirs)?));
}
static SIG__said_later_than: rt::Sig = rt::Sig { name: "_said_later_than", params: &["turn", "record"], positional: 2, vararg: false, kwarg: false };

/// The turn the reading says this line leans on, or None.
///
/// The topic kept on memory is the first thing said about a subject and it keeps the words the
/// subject was first said in ("im planning a veg patch"), while the last thing said about it can
/// name the thing itself ("also i want tomatoes"). A follow-up leans on that last turn, and the
/// reading has already worked out which turn it is.
pub fn _the_turn_we_lean_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_lean = V::Undef;
    let mut v_text = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_back = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_lean = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 38 /* leans_on */))? } else { V::None };
    v_text = if rt::isa(&v_lean, &[B::dict]) { rt::str(&{ let o674 = rt::get(&v_lean, rt::k(K + 20 /* text */))?; if rt::truthy(&o674) { o674 } else { rt::k(K + 3 /*  */).clone() } }) } else { rt::k(K + 3 /*  */).clone() };
    v_wanted = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::None };
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns)) {
        return Ok(V::None);
    }
    'l676: for x675 in rt::iter(&rt::b(B::enumerate, &[rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-8), &V::None, &V::None)?], &[])?], &[])?)? {
        let w677 = x675;
        let u677 = rt::unpack(&w677, 2)?;
        v_back = u677[0].clone();
        v_turn = u677[1].clone();
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l676;
        }
        v_said = rt::str(&{ let o678 = rt::get(&v_turn, rt::k(K + 57 /* user */))?; if rt::truthy(&o678) { o678 } else { rt::k(K + 3 /*  */).clone() } });
        if rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_said.clone()])?], &[])?, &v_wanted) {
            return Ok({ let mut d679 = rt::Dict::default();
rt::dict_put(&mut d679, rt::k(K + 18 /* turn */).clone(), rt::sub(&rt::sub(&V::int(rt::len(&v_turns)?), &V::Int(1))?, &v_back)?)?;
rt::dict_put(&mut d679, rt::k(K + 20 /* text */).clone(), v_said.clone())?;
rt::dict_put(&mut d679, rt::k(K + 21 /* words */).clone(), self::words(&[v_said.clone()])?)?;
V::dict(d679) });
        }
    }
    return Ok(V::None);
}
static SIG__the_turn_we_lean_on: rt::Sig = rt::Sig { name: "_the_turn_we_lean_on", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The turn whose reply is `answer`, or None (the knowledge base's answers are its own words).
pub fn _the_turn_that_answered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_keep = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_turn = V::Undef;
    v_wanted = rt::slice(&self::words(&[v_answer.clone()])?, &V::None, &V::Int(12), &V::None)?;
    'l682: for x680 in rt::iter(&rt::b(B::reversed, &[rt::slice(&{ let o681 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o681) { o681 } else { V::list(vec![]) } }, &rt::neg(&v_keep)?, &V::None, &V::None)?], &[])?)? {
        v_turn = x680;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l682;
        }
        if rt::eq(&rt::slice(&self::words(&[rt::str(&{ let o683 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o683) { o683 } else { rt::k(K + 3 /*  */).clone() } })])?, &V::None, &V::Int(12), &V::None)?, &v_wanted) {
            return Ok(v_turn.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_turn_that_answered: rt::Sig = rt::Sig { name: "_the_turn_that_answered", params: &["answer", "memory", "keep"], positional: 3, vararg: false, kwarg: false };

/// The most recent earlier answer this line's own words belong to, or None.
///
/// A follow-up that names a thing ("how long for a hard boiled one") can come after a turn on
/// something else ("my tap is dripping"), and the last answer is then the wrong answer to draw
/// on. Measured on the words the line brings, not on what the topic says, so a line that names
/// nothing of its own is still read from the answer just given.
pub fn _answer_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_keep = a[2].clone();
    let mut v_asking = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_last_score = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_score = V::Undef;
    v_asking = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__FRAME_ASK), "search", &[rt::lower(&v_line)?], &[])?));
    v_wanted = rt::freeze({ let mut t684 = rt::Set::default();
    for x685 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x685;
    if !(!rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? && !(rt::truthy(&v_asking) && rt::contains(&rt::g(n::G__ASKING_VERBS), &self::stem(&[v_word.clone()])?)?)) { continue; }
    let y684 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t684, y684)?;
    }
t684 });
    if !rt::truthy(&v_wanted) {
        return Ok(V::None);
    }
    v_turns = V::list({ let mut l686: Vec<V> = Vec::new();
    for x687 in rt::iter(&rt::slice(&{ let o688 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o688) { o688 } else { V::list(vec![]) } }, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
    let v_turn = x687;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l686.push(v_turn.clone());
    }
l686 });
    if rt::lt(&V::int(rt::len(&v_turns)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_last = rt::str(&{ let o689 = rt::get(&rt::index(&v_turns, &V::Int(-1))?, rt::k(K + 40 /* bot */))?; if rt::truthy(&o689) { o689 } else { rt::k(K + 3 /*  */).clone() } });
    v_last_score = V::int(rt::len(&rt::bit_and(&v_wanted, &rt::freeze({ let mut t690 = rt::Set::default();
    for x691 in rt::iter(&self::keywords(&[v_last.clone()])?)? {
    let v_w = x691;
    let y690 = self::stem(&[v_w.clone()])?;
    rt::set_put(&mut t690, y690)?;
    }
t690 }))?)?);
    let p692_0 = V::None;
    let p692_1 = v_last_score.clone();
    v_best = p692_0;
    v_best_score = p692_1;
    'l694: for x693 in rt::iter(&rt::slice(&v_turns, &V::None, &V::Int(-1), &V::None)?)? {
        v_turn = x693;
        if !rt::eq_str(&rt::get(&v_turn, rt::k(K + 56 /* module */))?, "answers") {
            continue 'l694;
        }
        v_said = rt::str(&{ let o695 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o695) { o695 } else { rt::k(K + 3 /*  */).clone() } });
        v_score = V::int(rt::len(&rt::bit_and(&v_wanted, &rt::freeze({ let mut t696 = rt::Set::default();
        for x697 in rt::iter(&self::keywords(&[v_said.clone()])?)? {
        let v_w = x697;
        let y696 = self::stem(&[v_w.clone()])?;
        rt::set_put(&mut t696, y696)?;
        }
t696 }))?)?);
        if rt::gt(&v_score, &v_best_score)? {
            let p698_0 = v_said.clone();
            let p698_1 = v_score.clone();
            v_best = p698_0;
            v_best_score = p698_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__answer_about: rt::Sig = rt::Sig { name: "_answer_about", params: &["line", "memory", "keep"], positional: 3, vararg: false, kwarg: false };

/// The earlier answer this line's own words belong to, when it is not the one just given.
///
/// A public read of `_answer_about` for the knowledge base: the part-reader cuts a part out of
/// the answer just given, and a line naming words of an answer from two turns back ("and how long
/// in the oven" after the cake, with a turn about the frosting in between) is asking about that
/// one, not about this one.
pub fn answer_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(self::_answer_about(&[v_line.clone(), v_memory.clone(), V::Int(6)])?);
}
static SIG_answer_about: rt::Sig = rt::Sig { name: "answer_about", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The places a line of theirs says they are going to, or an empty set.
///
/// The store already reads a plan and the place in it ("im off to cornwall next week" is a
/// plan, Cornwall is its place), so this asks it rather than guessing at the words again. A
/// line with no plan of its own is not a trip: "my sister is going to rome" says where she is
/// going, and the answer about her trip is still the answer to the chat's own.
pub fn _the_trip_of_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let _ = rt::import_from(crate::memory::ID, "facts")?;
    v_found = { let o700 = crate::memory::facts::extract(&[v_text.clone(), V::Bool(false)])?; if rt::truthy(&o700) { o700 } else { V::dict(rt::Dict::default()) } };
    if !rt::truthy(&rt::get(&v_found, rt::k(K + 91 /* plan */))?) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(V::set({ let mut t701 = rt::Set::default();
    for x702 in rt::iter(&{ let o703 = rt::get(&v_found, rt::k(K + 119 /* places */))?; if rt::truthy(&o703) { o703 } else { V::list(vec![]) } })? {
    let v_place = x702;
    if !rt::truthy(&rt::strip(&rt::str(&v_place))?) { continue; }
    let y701 = rt::lower(&rt::strip(&rt::str(&v_place))?)?;
    rt::set_put(&mut t701, y701)?;
    }
t701 }));
}
static SIG__the_trip_of_theirs: rt::Sig = rt::Sig { name: "_the_trip_of_theirs", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The place of the newest trip they have started on, or an empty set.
///
/// The current line comes first when the store has already noted it, and the turn before it is
/// read when the current line names no trip: "what should i do there" carries the trip it points
/// at, and that is the trip the chat is on.
pub fn the_place_they_are_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_corrected = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_here = V::Undef;
    let mut v_plan = V::Undef;
    v_turns = V::list({ let mut l704: Vec<V> = Vec::new();
    for x705 in rt::iter(&{ let o706 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o706) { o706 } else { V::list(vec![]) } })? {
    let v_turn = x705;
    if !(rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 57 /* user */))?)) { continue; }
    l704.push(v_turn.clone());
    }
l704 });
    v_corrected = V::Bool((rt::isa(&v_memory, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 120 /* correction */))?)));
    if !rt::truthy(&v_corrected) {
        'l708: for x707 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &V::Int(-2), &V::None, &V::None)?], &[])?)? {
            v_turn = x707;
            v_here = self::_the_trip_of_theirs(&[rt::str(&{ let o709 = rt::get(&v_turn, rt::k(K + 57 /* user */))?; if rt::truthy(&o709) { o709 } else { rt::k(K + 3 /*  */).clone() } })])?;
            if rt::truthy(&v_here) {
                return Ok(v_here.clone());
            }
        }
    }
    v_plan = if rt::isa(&v_memory, &[B::dict]) { rt::get(&{ let o711 = rt::get(&v_memory, rt::k(K + 57 /* user */))?; if rt::truthy(&o711) { o711 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 91 /* plan */))? } else { V::None };
    if (rt::isa(&v_plan, &[B::str]) && rt::truthy(&rt::strip(&v_plan)?)) {
        v_here = self::_the_trip_of_theirs(&[rt::add(rt::k(K + 121 /* we are going to  */), &rt::strip(&v_plan)?)?])?;
        if rt::truthy(&v_here) {
            return Ok(v_here.clone());
        }
    }
    return Ok(rt::b(B::set, &[], &[])?);
}
static SIG_the_place_they_are_on: rt::Sig = rt::Sig { name: "the_place_they_are_on", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the answer on the table is about a place they are no longer going to.
///
/// "im going to rome in may", the weather in Rome, then "im off to cornwall next week": the
/// next line, "what should i do there", was handed the Rome weather sentence - "Take a layer
/// either way: evenings are cooler than the afternoon" - which is a fact about a city they are
/// not going to, said with no sign that the trip had changed. A wrong fact is worse than none,
/// so an answer that names a place they have moved off is not lent to the new trip.
pub fn about_a_place_they_left_behind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_here = V::Undef;
    let mut v_told = V::Undef;
    let mut v_left = V::Undef;
    v_here = self::the_place_they_are_on(&[v_memory.clone()])?;
    if !rt::truthy(&v_here) {
        return Ok(V::Bool(false));
    }
    v_told = V::set({ let mut t712 = rt::Set::default();
    for x713 in rt::iter(&{ let o714 = rt::get(&{ let o716 = rt::get(&v_memory, rt::k(K + 57 /* user */))?; if rt::truthy(&o716) { o716 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 119 /* places */))?; if rt::truthy(&o714) { o714 } else { V::list(vec![]) } })? {
    let v_place = x713;
    if !rt::truthy(&rt::strip(&rt::str(&v_place))?) { continue; }
    let y712 = rt::lower(&rt::strip(&rt::str(&v_place))?)?;
    rt::set_put(&mut t712, y712)?;
    }
t712 });
    v_left = rt::sub(&v_told, &v_here)?;
    if !rt::truthy(&v_left) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&v_left, &rt::b(B::set, &[self::words(&[rt::str(&{ let o717 = v_answer.clone(); if rt::truthy(&o717) { o717 } else { rt::k(K + 3 /*  */).clone() } })])?], &[])?)?));
}
static SIG_about_a_place_they_left_behind: rt::Sig = rt::Sig { name: "about_a_place_they_left_behind", params: &["answer", "memory"], positional: 2, vararg: false, kwarg: false };

/// The part of the last answer that this follow-up asks about, or None.
///
/// The knowledge base has one entry per thing, so a line that carries on about the thing we are
/// already on ("how do I fix it?" after a dripping tap, "what about the rice?" after a curry
/// answer) is answered from that same entry. What the person needs is the sentence of it that
/// answers this line, and the shortest honest way to give it is that sentence rather than a
/// search hedge. Only a follow-up gets this, only while the knowledge base is what we are on, and
/// never the whole of the last answer again (the arbiter drops an exact repeat, and so does the
/// bot: a reply twice in a row reads as broken). The answer to draw on is the entry's own answer
/// (see entry_answer), so a follow-up still reaches a sentence that an earlier trim left out, and
/// a turn in between that got no answer does not end the subject.
pub fn same_as_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_drawn = V::Undef;
    let mut v_proceed = V::Undef;
    let mut v_record = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_on_the_table = V::Undef;
    let mut v_answered_by = V::Undef;
    let mut v_its_subject = V::Undef;
    let mut v_measured = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_theirs = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_moved = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_part = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_sized = V::Undef;
    let mut v_worked = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_chosen = V::Undef;
    let mut v_opening = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_line = { let o719 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o719) { o719 } else { { let o718 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o718) { o718 } else { rt::k(K + 3 /*  */).clone() } } } };
    if rt::truthy(&self::pairing(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 19 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::None);
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    v_drawn = { let o720 = self::answer_in_hand(&[v_memory.clone()])?; if rt::truthy(&o720) { o720 } else { v_last.clone() } };
    if !rt::eq_str(&rt::get(&v_understood, rt::k(K + 33 /* kind */))?, "question") {
        return Ok(V::None);
    }
    v_proceed = V::Bool({ let mut r721 = false;
    'g721: for x722 in rt::iter(&rt::g(n::G_PROCEED))? {
    let v_phrase = x722;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r721 = true; break 'g721; }
    }
r721 });
    if !(rt::truthy(&self::leans_on_topic(&[v_understood.clone(), v_memory.clone()])?) || rt::truthy(&self::asks_only(&[v_understood.clone()])?)) {
        return Ok(V::None);
    }
    v_record = self::carried_topic(&[v_memory.clone(), v_line.clone()])?;
    if rt::truthy(&self::left_for_a_blank(&[v_memory.clone(), v_line.clone()])?) {
        return Ok(V::None);
    }
    v_asked = rt::str(&{ let o723 = rt::get(&{ let o725 = v_record.clone(); if rt::truthy(&o725) { o725 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o723) { o723 } else { rt::k(K + 3 /*  */).clone() } });
    v_earlier = self::_answer_about(&[v_line.clone(), v_memory.clone(), V::Int(6)])?;
    if (!rt::is_none(&v_earlier) && !rt::truthy(&V::list({ let mut l726: Vec<V> = Vec::new();
    for x727 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x727;
    if !!rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? { continue; }
    l726.push(v_word.clone());
    }
l726 }))) {
        v_on_the_table = self::_entry(&[v_asked.clone()])?;
        v_answered_by = self::_the_turn_that_answered(&[v_earlier.clone(), v_memory.clone(), V::Int(6)])?;
        v_its_subject = self::_entry(&[rt::str(&{ let o728 = rt::get(&{ let o730 = v_answered_by.clone(); if rt::truthy(&o730) { o730 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 57 /* user */))?; if rt::truthy(&o728) { o728 } else { rt::k(K + 3 /*  */).clone() } })])?;
        if (!rt::is_none(&v_on_the_table) && !rt::is(&v_its_subject, &v_on_the_table)) {
            v_earlier = V::None;
        }
    }
    v_measured = rt::bit_and(&rt::b(B::set, &[{ let o731 = rt::get(&v_understood, rt::k(K + 66 /* asks */))?; if rt::truthy(&o731) { o731 } else { rt::k(K + 25).clone() } }], &[])?, &rt::g(n::G_MEASURED))?;
    v_fresh = V::list({ let mut l732: Vec<V> = Vec::new();
    for x733 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x733;
    if !!rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? { continue; }
    l732.push(v_word.clone());
    }
l732 });
    if (rt::is_none(&v_earlier) && rt::truthy(&v_measured) && rt::truthy(&v_fresh) && !rt::meets(&rt::b(B::set, &[self::key_subject(&[v_line.clone(), V::None])?], &[])?, &rt::b(B::set, &[self::key_subject(&[v_asked.clone(), V::None])?], &[])?)?) {
        let p734_0 = self::_entry(&[v_line.clone()])?;
        let p734_1 = self::_entry(&[v_asked.clone()])?;
        v_mine = p734_0;
        v_theirs = p734_1;
        if (!rt::is_none(&v_mine) && !rt::is_none(&v_theirs) && !rt::is(&v_mine, &v_theirs)) {
            return Ok(V::None);
        }
    }
    if ((!rt::truthy(&self::asks_only(&[v_understood.clone()])?) && rt::truthy(&self::_repeats_the_question(&[v_line.clone(), v_asked.clone()])?)) || rt::truthy(&rt::method(&rt::g(n::G_HYPOTHETICAL), "search", &[rt::str(&v_line)], &[])?)) {
        return Ok(V::None);
    }
    v_whole = self::entry_answer(&[v_memory.clone(), v_asked.clone()])?;
    if !{ let mut r735 = false;
    'g735: for x736 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x736;
    if rt::contains(&self::keywords(&[v_asked.clone()])?, &v_word)? { r735 = true; break 'g735; }
    }
r735 } {
        v_whole = { let o737 = self::newest_answer(&[v_memory.clone()])?; if rt::truthy(&o737) { o737 } else { v_whole.clone() } };
    }
    if (rt::truthy(&v_whole) && rt::truthy(&self::asks_only(&[v_understood.clone()])?)) {
        v_moved = self::_the_thing_the_chat_moved_to(&[v_whole.clone(), v_line.clone(), v_memory.clone(), rt::default(n::G__the_thing_the_chat_moved_to, 3)])?;
        if !rt::is_none(&v_moved) {
            let _ = rt::import_from(crate::memory::narrow::ID, "narrow")?;
            v_answer = rt::str(&{ let o738 = rt::b(B::getattr_, &[v_moved.clone(), rt::k(K + 111 /* reply */).clone(), rt::k(K + 3 /*  */).clone()], &[])?; if rt::truthy(&o738) { o738 } else { rt::k(K + 3 /*  */).clone() } });
            v_part = crate::memory::narrow::narrow(&[v_answer.clone(), v_line.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?;
            if rt::truthy(&v_part) {
                v_bare = rt::lower(&rt::method(&v_part, "strip", &[rt::k(K + 122 /*  . */).clone()], &[])?)?;
                'l742: for x739 in { let mut l740: Vec<V> = Vec::new();
                for x741 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[v_answer.clone()], &[])?)? {
                let v_one = x741;
                l740.push(rt::strip(&v_one)?);
                }
l740 }.into_iter() {
                    v_sentence = x739;
                    if (rt::truthy(&v_sentence) && rt::truthy(&v_bare) && rt::contains(&rt::lower(&v_sentence)?, &v_bare)?) {
                        return Ok(v_sentence.clone());
                    }
                }
                return Ok(v_part.clone());
            }
            return Ok(V::None);
        }
    }
    if (!rt::eq_str(&rt::get(&v_drawn, rt::k(K + 56 /* module */))?, "answers") && rt::is_none(&v_whole)) {
        return Ok(V::None);
    }
    v_answer = { let o744 = v_whole.clone(); if rt::truthy(&o744) { o744 } else { rt::str(&{ let o743 = rt::get(&v_drawn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o743) { o743 } else { rt::k(K + 3 /*  */).clone() } }) } };
    if rt::truthy(&self::about_a_place_they_left_behind(&[v_answer.clone(), v_memory.clone()])?) {
        return Ok(V::None);
    }
    v_sized = self::_worked_out_for_this_line(&[v_understood.clone(), v_line.clone(), v_answer.clone()])?;
    if !(rt::truthy(&self::leans_on_topic(&[v_understood.clone(), v_memory.clone()])?) || rt::truthy(&self::asks_only(&[v_understood.clone()])?) || rt::truthy(&v_sized)) {
        return Ok(V::None);
    }
    v_worked = self::sized_reply(&[v_answer.clone(), v_line.clone(), v_memory.clone(), rt::default(n::G_sized_reply, 3)])?;
    if rt::truthy(&v_worked) {
        return Ok(v_worked.clone());
    }
    if (rt::truthy(&v_earlier) && !rt::eq(&v_earlier, &v_answer)) {
        let q745 = v_earlier.clone();
        v_answer = q745.clone();
        v_whole = q745.clone();
        let _ = rt::import_from(crate::memory::narrow::ID, "narrow")?;
        v_part = crate::memory::narrow::narrow(&[v_answer.clone(), v_line.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?;
        if rt::truthy(&v_part) {
            return Ok(v_part.clone());
        }
    }
    v_sentences = crate::memory::quotes::sentences(&[v_answer.clone(), rt::g(n::G_SENTENCE)])?;
    if rt::truthy(&v_proceed) {
        if rt::truthy(&self::_opening_instruction(&[rt::index(&v_sentences, &V::Int(0))?, V::Bool(true)])?) {
            return Ok(V::None);
        }
        v_doing = self::_doing_part(&[v_sentences.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_doing) && !rt::truthy(&self::_says_it_again(&[v_doing.clone(), rt::index(&v_sentences, &V::Int(0))?])?)) {
            return Ok(v_doing.clone());
        }
        return Ok(V::None);
    }
    if (rt::lt(&V::int(rt::len(&v_sentences)?), &V::Int(2))? && rt::is_none(&v_whole)) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::memory::narrow::ID, "part_in_the_unit")?;
    v_part = crate::memory::narrow::part_in_the_unit(&[v_answer.clone(), v_line.clone()])?;
    if (rt::truthy(&v_part) && !rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_part.clone()])?], &[])?, &rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[rt::str(&{ let o746 = rt::get(&v_last, rt::k(K + 40 /* bot */))?; if rt::truthy(&o746) { o746 } else { rt::k(K + 3 /*  */).clone() } })])?], &[])?)) {
        return Ok({ let o747 = self::said_again(&[v_part.clone(), v_memory.clone(), v_line.clone()])?; if rt::truthy(&o747) { o747 } else { v_part.clone() } });
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_A_FREQUENCY), "search", &[rt::lower(&v_line)?], &[])?) {
        let _ = rt::import_from(crate::memory::narrow::ID, "narrow")?;
        v_part = crate::memory::narrow::narrow(&[v_answer.clone(), v_line.clone(), rt::default(crate::memory::narrow::n::G_narrow, 2)])?;
        if (rt::truthy(&v_part) && !rt::eq(&self::words(&[v_part.clone()])?, &self::words(&[v_answer.clone()])?)) {
            return Ok(v_part.clone());
        }
    }
    v_chosen = self::_pick_sentence(&[v_line.clone(), v_understood.clone(), v_answer.clone(), v_memory.clone(), V::Bool(false)])?;
    if rt::truthy(&v_chosen) {
        v_opening = crate::memory::quotes::sentences(&[rt::str(&{ let o748 = v_answer.clone(); if rt::truthy(&o748) { o748 } else { rt::k(K + 3 /*  */).clone() } }), rt::g(n::G_SENTENCE)])?;
        if (rt::truthy(&v_opening) && rt::eq(&self::words(&[rt::index(&v_opening, &V::Int(0))?])?, &self::words(&[v_chosen.clone()])?)) {
            return Ok({ let o749 = self::said_again(&[v_chosen.clone(), v_memory.clone(), v_line.clone()])?; if rt::truthy(&o749) { o749 } else { v_chosen.clone() } });
        }
        return Ok(v_chosen.clone());
    }
    return Ok(self::_earlier_subject_sentence(&[v_line.clone(), v_understood.clone(), v_memory.clone(), v_record.clone(), V::Int(2)])?);
}
static SIG_same_as_before: rt::Sig = rt::Sig { name: "same_as_before", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the line leans on the pairing verb alone, with no noun of its own.
pub fn pairing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PAIRING), "search", &[{ let o751 = v_text.clone(); if rt::truthy(&o751) { o751 } else { rt::k(K + 3 /*  */).clone() } }], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_PAIRING_OWN), "search", &[{ let o752 = v_text.clone(); if rt::truthy(&o752) { o752 } else { rt::k(K + 3 /*  */).clone() } }], &[])?))));
}
static SIG_pairing: rt::Sig = rt::Sig { name: "pairing", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _doing_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_core = V::Undef;
    v_words = rt::split(&rt::str(&{ let o753 = v_text.clone(); if rt::truthy(&o753) { o753 } else { rt::k(K + 3 /*  */).clone() } }))?;
    'l755: for x754 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w756 = x754;
        let u756 = rt::unpack(&w756, 2)?;
        v_index = u756[0].clone();
        v_word = u756[1].clone();
        v_core = rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 123 /* ,;:-—– */).clone()], &[])?)?;
        if (rt::contains(&rt::g(n::G_WHEN), &v_core)? && rt::lt(&v_index, &V::Int(5))?) {
            continue 'l755;
        }
        return Ok(v_core.clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__doing_word: rt::Sig = rt::Sig { name: "_doing_word", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the sentence opens with an instruction ("Rinse it", "Three times a week, do").
pub fn _opening_instruction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_allow_pointer = a[1].clone();
    let mut v_first = V::Undef;
    v_first = self::_doing_word(&[v_sentence.clone()])?;
    if !rt::contains(&rt::g(n::G_IMPERATIVE), &v_first)? {
        return Ok(V::Bool(false));
    }
    return Ok({ let o757 = v_allow_pointer.clone(); if rt::truthy(&o757) { o757 } else { V::Bool(!rt::contains(&rt::g(n::G_SENDS_YOU_ON), &v_first)?) } });
}
static SIG__opening_instruction: rt::Sig = rt::Sig { name: "_opening_instruction", params: &["sentence", "allow_pointer"], positional: 2, vararg: false, kwarg: false };

/// The sentence of the last answer that says what to do, as it was written, or None.
///
/// A doing part opens with an instruction, either as the sentence is ("Rinse it until the water
/// runs clear") or after the colon of the sentence that explains the cause ("A sore knee is
/// usually a strain: ease off running"). A sentence that only sends them to someone else ("See a
/// physio if it swells") is the doing part of last resort, so it is tried after the others. The
/// bot asking them something is not a doing part at all (see `ASKS_THEM_BACK`), however
/// instructively it is worded.
pub fn _doing_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_allow_pointer = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_head = V::Undef;
    let mut v_sep = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_said = V::Undef;
    'l759: for x758 in rt::iter(rt::k(K + 124))? {
        v_allow_pointer = x758;
        'l761: for x760 in rt::iter(&v_sentences)? {
            v_sentence = x760;
            if rt::truthy(&rt::method(&rt::g(n::G_RED_FLAG), "match", &[v_sentence.clone()], &[])?) {
                continue 'l761;
            }
            let w762 = rt::method(&v_sentence, "partition", &[rt::k(K + 125 /* : */).clone()], &[])?;
            let u762 = rt::unpack(&w762, 3)?;
            v_head = u762[0].clone();
            v_sep = u762[1].clone();
            v_tail = u762[2].clone();
            if (rt::truthy(&v_sep) && rt::truthy(&rt::strip(&v_tail)?) && rt::truthy(&self::_opening_instruction(&[v_tail.clone(), v_allow_pointer.clone()])?)) {
                v_said = rt::strip(&v_tail)?;
                v_said = rt::add(&rt::method(&rt::index(&v_said, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
                if !rt::truthy(&rt::method(&v_said, "endswith", &[rt::k(K + 126).clone()], &[])?) {
                    let z763 = rt::k(K + 127 /* . */).clone();
                    rt::iadd(&mut v_said, &z763)?;
                }
                if (rt::truthy(&rt::method(&rt::g(n::G_RED_FLAG), "match", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ASKS_THEM_BACK), "search", &[v_said.clone()], &[])?)) {
                    continue 'l761;
                }
                if !rt::truthy(&self::already_said(&[v_memory.clone(), v_said.clone(), V::Int(3)])?) {
                    return Ok(v_said.clone());
                }
            }
            if (rt::truthy(&self::_opening_instruction(&[v_sentence.clone(), v_allow_pointer.clone()])?) && !rt::truthy(&rt::method(&rt::g(n::G_ASKS_THEM_BACK), "search", &[v_sentence.clone()], &[])?)) {
                if !rt::truthy(&self::already_said(&[v_memory.clone(), v_sentence.clone(), V::Int(3)])?) {
                    return Ok(v_sentence.clone());
                }
            }
        }
    }
    return Ok(V::None);
}
static SIG__doing_part: rt::Sig = rt::Sig { name: "_doing_part", params: &["sentences", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when this part of the answer is already in that sentence, nearly word for word.
pub fn _says_it_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_sentence = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_head = V::Undef;
    let mut v_index = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 128 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o764 = v_part.clone(); if rt::truthy(&o764) { o764 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    v_said = rt::b(B::re_findall, &[rt::k(K + 128 /* [a-z']+ */).clone(), rt::lower(&rt::str(&{ let o765 = v_sentence.clone(); if rt::truthy(&o765) { o765 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if (!rt::truthy(&v_words) || !rt::truthy(&v_said)) {
        return Ok(V::Bool(false));
    }
    v_head = rt::slice(&v_words, &V::None, &V::Int(6), &V::None)?;
    'l767: for x766 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_said)?), &V::int(rt::len(&v_head)?))?, &V::Int(1))?], &[])?)? {
        v_index = x766;
        if rt::eq(&rt::slice(&v_said, &v_index, &rt::add(&v_index, &V::int(rt::len(&v_head)?))?, &V::None)?, &v_head) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::ge(&rt::b(B::sum, &[rt::generator({ let mut l768: Vec<V> = Vec::new();
    for x769 in rt::iter(&v_words)? {
    let v_word = x769;
    if !rt::contains(&v_said, &v_word)? { continue; }
    l768.push(V::Int(1));
    }
l768 })], &[])?, &rt::mul(&V::Float(0.8), &V::int(rt::len(&v_words)?))?)?));
}
static SIG__says_it_again: rt::Sig = rt::Sig { name: "_says_it_again", params: &["part", "sentence"], positional: 2, vararg: false, kwarg: false };

/// The periods a line or sentence puts a figure over: {"day"}, {"week", "year"}.
pub fn _the_rates_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    let mut v_one = V::Undef;
    v_out = rt::b(B::set, &[], &[])?;
    'l772: for x770 in rt::iter(&rt::method(&rt::g(n::G__A_RATE), "finditer", &[rt::str(&{ let o771 = v_text.clone(); if rt::truthy(&o771) { o771 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_found = x770;
        'l774: for x773 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
            v_word = x773;
            if rt::truthy(&v_word) {
                let _ = rt::method(&v_out, "add", &[rt::method(&rt::lower(&v_word)?, "rstrip", &[rt::k(K + 8 /* s */).clone()], &[])?], &[])?;
            }
        }
    }
    'l776: for x775 in rt::iter(rt::k(K + 129))? {
        let w777 = x775;
        let u777 = rt::unpack(&w777, 2)?;
        v_word = u777[0].clone();
        v_one = u777[1].clone();
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 130 /* \\b */), &v_word)?, rt::k(K + 130 /* \\b */))?, rt::str(&{ let o778 = v_text.clone(); if rt::truthy(&o778) { o778 } else { rt::k(K + 3 /*  */).clone() } }), V::Int(2)], &[])?) {
            let _ = rt::method(&v_out, "add", &[v_one.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_rates_in: rt::Sig = rt::Sig { name: "_the_rates_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// False when the line asks for a daily amount and the sentence gives a single item's.
///
/// "how much sugar is in a can of cola" then "how much sugar should i have a day" was answered
/// with the can's 35g: the figure is real, but it is not the daily amount asked for. A sentence
/// with no period at all can still answer a period ask when the line is only "how much"; this
/// check is for a line that names its own period.
pub fn _a_rate_that_fits(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_sentence = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_given = V::Undef;
    v_asked = self::_the_rates_in(&[v_line.clone()])?;
    if !rt::truthy(&v_asked) {
        return Ok(V::Bool(true));
    }
    v_given = self::_the_rates_in(&[v_sentence.clone()])?;
    return Ok(V::Bool((rt::meets(&v_asked, &v_given)? || !rt::truthy(&v_given))));
}
static SIG__a_rate_that_fits: rt::Sig = rt::Sig { name: "_a_rate_that_fits", params: &["line", "sentence"], positional: 2, vararg: false, kwarg: false };

/// The first comma after `start` that is not inside a figure, or -1.
///
/// The clause cut out of a sentence ends at a comma, but "£20,000 on a £200,000 home" has a
/// thousands comma in the middle of each figure. A comma with a digit on both sides is part of
/// the number, not the end of the clause.
pub fn _a_comma_that_ends_a_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_at = rt::method(&v_sentence, "find", &[rt::k(K + 88 /* , */).clone(), v_start.clone()], &[])?;
    'l779: loop {
        if !rt::ge(&v_at, &V::Int(0))? { break 'l779; }
        v_before = if rt::truthy(&v_at) { rt::index(&v_sentence, &rt::sub(&v_at, &V::Int(1))?)? } else { rt::k(K + 3 /*  */).clone() };
        v_after = if rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_sentence)?))? { rt::index(&v_sentence, &rt::add(&v_at, &V::Int(1))?)? } else { rt::k(K + 3 /*  */).clone() };
        if !(rt::truthy(&rt::method(&v_before, "isdigit", &[], &[])?) && rt::truthy(&rt::method(&v_after, "isdigit", &[], &[])?)) {
            return Ok(v_at.clone());
        }
        v_at = rt::method(&v_sentence, "find", &[rt::k(K + 88 /* , */).clone(), rt::add(&v_at, &V::Int(1))?], &[])?;
    }
    return Ok(V::Int(-1));
}
static SIG__a_comma_that_ends_a_clause: rt::Sig = rt::Sig { name: "_a_comma_that_ends_a_clause", params: &["sentence", "start"], positional: 2, vararg: false, kwarg: false };

/// The sentence of an answer that gives a figure in a unit, or the clause with it.
///
/// "how much should i take" after a melatonin answer wants "1 to 2 mg", and the answer's
/// pharmacist warning shares the verb "take" with the line while carrying no amount. The first
/// sentence with a unit is the amount; when it is already on the screen word for word, the
/// clause around the figure is still news. A line that asks for the ceiling ("how much is too
/// much") keeps the whole sentence, because cutting at the first comma would drop the "4g a day".
pub fn _pick_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_screen = V::Undef;
    let mut v_wants_limit = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    let mut v_start = V::Undef;
    let mut v_end = V::Undef;
    let mut v_part = V::Undef;
    v_screen = if rt::isa(&v_memory, &[B::dict]) { rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[rt::str(&{ let o780 = rt::get(&rt::index(&{ let o782 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o782) { o782 } else { V::list(vec![V::dict(rt::Dict::default())]) } }, &V::Int(-1))?, rt::k(K + 40 /* bot */))?; if rt::truthy(&o780) { o780 } else { rt::k(K + 3 /*  */).clone() } })])?], &[])? } else { rt::k(K + 3 /*  */).clone() };
    v_wants_limit = V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_CEILING_ASK), "search", &[rt::str(&{ let o783 = v_line.clone(); if rt::truthy(&o783) { o783 } else { rt::k(K + 3 /*  */).clone() } })], &[])?));
    if rt::truthy(&v_wants_limit) {
        'l785: for x784 in rt::iter(&v_sentences)? {
            v_sentence = x784;
            if (rt::truthy(&rt::method(&rt::g(n::G_AMOUNT_ANSWER), "search", &[v_sentence.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_A_CEILING_WORD), "search", &[v_sentence.clone()], &[])?)) {
                return Ok(v_sentence.clone());
            }
        }
        'l787: for x786 in rt::iter(&v_sentences)? {
            v_sentence = x786;
            if rt::truthy(&rt::method(&rt::g(n::G_AMOUNT_ANSWER), "search", &[v_sentence.clone()], &[])?) {
                return Ok(v_sentence.clone());
            }
        }
    }
    v_named = V::list({ let mut l788: Vec<V> = Vec::new();
    for x789 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x789;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)?) { continue; }
    l788.push(v_word.clone());
    }
l788 });
    'l791: for x790 in rt::iter(&v_sentences)? {
        v_sentence = x790;
        if (rt::truthy(&rt::method(&rt::g(n::G_AMOUNT_ANSWER), "search", &[v_sentence.clone()], &[])?) && !rt::contains(&v_screen, &rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_sentence.clone()])?], &[])?)? && rt::truthy(&self::_a_rate_that_fits(&[v_line.clone(), v_sentence.clone()])?)) {
            if (rt::truthy(&v_named) && !{ let mut r792 = false;
            'g792: for x793 in rt::iter(&v_named)? {
            let v_word = x793;
            if rt::contains(&self::keywords(&[v_sentence.clone()])?, &v_word)? { r792 = true; break 'g792; }
            }
r792 }) {
                continue 'l791;
            }
            if (!rt::truthy(&self::_the_rates_in(&[v_line.clone()])?) && rt::truthy(&self::_the_rates_in(&[v_sentence.clone()])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 131 /* \\bone\\b */).clone(), rt::str(&{ let o794 = v_line.clone(); if rt::truthy(&o794) { o794 } else { rt::k(K + 3 /*  */).clone() } }), V::Int(2)], &[])?)) {
                continue 'l791;
            }
            return Ok(v_sentence.clone());
        }
    }
    'l796: for x795 in rt::iter(&v_sentences)? {
        v_sentence = x795;
        v_found = rt::method(&rt::g(n::G_AMOUNT_ANSWER), "search", &[v_sentence.clone()], &[])?;
        if (!rt::truthy(&v_found) || !rt::truthy(&self::_a_rate_that_fits(&[v_line.clone(), v_sentence.clone()])?)) {
            continue 'l796;
        }
        if (rt::truthy(&v_named) && !{ let mut r797 = false;
        'g797: for x798 in rt::iter(&v_named)? {
        let v_word = x798;
        if rt::contains(&self::keywords(&[v_sentence.clone()])?, &v_word)? { r797 = true; break 'g797; }
        }
r797 }) {
            continue 'l796;
        }
        if (!rt::truthy(&self::_the_rates_in(&[v_line.clone()])?) && rt::truthy(&self::_the_rates_in(&[v_sentence.clone()])?) && rt::truthy(&rt::b(B::re_search, &[rt::k(K + 131 /* \\bone\\b */).clone(), rt::str(&{ let o799 = v_line.clone(); if rt::truthy(&o799) { o799 } else { rt::k(K + 3 /*  */).clone() } }), V::Int(2)], &[])?)) {
            continue 'l796;
        }
        v_before = rt::b(B::max, &[rt::method(&v_sentence, "rfind", &[rt::k(K + 125 /* : */).clone(), V::Int(0), rt::method(&v_found, "start", &[], &[])?], &[])?, rt::method(&v_sentence, "rfind", &[rt::k(K + 132 /* ; */).clone(), V::Int(0), rt::method(&v_found, "start", &[], &[])?], &[])?], &[])?;
        v_after = self::_a_comma_that_ends_a_clause(&[v_sentence.clone(), rt::method(&v_found, "end", &[], &[])?])?;
        v_start = if rt::ge(&v_before, &V::Int(0))? { rt::add(&v_before, &V::Int(1))? } else { V::Int(0) };
        v_end = if rt::ge(&v_after, &V::Int(0))? { v_after.clone() } else { V::int(rt::len(&v_sentence)?) };
        v_part = rt::method(&rt::slice(&v_sentence, &v_start, &v_end, &V::None)?, "strip", &[rt::k(K + 133 /*  .,;: */).clone()], &[])?;
        if (rt::truthy(&v_part) && rt::ge(&V::int(rt::len(&rt::split(&v_part)?)?), &V::Int(2))?) {
            return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 127 /* . */))?);
        }
        return Ok(v_sentence.clone());
    }
    return Ok(V::None);
}
static SIG__pick_amount: rt::Sig = rt::Sig { name: "_pick_amount", params: &["sentences", "memory", "line"], positional: 3, vararg: false, kwarg: false };

/// The sentence of this answer that answers this line, said on its own, or None.
pub fn _pick_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_answer = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_strict = a[4].clone();
    return Ok(self::said_on_its_own(&[self::_the_sentence_it_answers(&[v_line.clone(), v_understood.clone(), v_answer.clone(), v_memory.clone(), v_strict.clone()])?])?);
}
static SIG__pick_sentence: rt::Sig = rt::Sig { name: "_pick_sentence", params: &["line", "understood", "answer", "memory", "strict"], positional: 5, vararg: false, kwarg: false };

/// `sentence` without the word that joined it to the sentence before, or None.
///
/// A sentence handed to the person alone is read alone, so "Then take one small step" and "So
/// keep the tin in the cupboard" open on a "then" and a "so" that have nothing in front of them.
pub fn said_on_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_joined = V::Undef;
    if !rt::isa(&v_sentence, &[B::str]) {
        return Ok(v_sentence.clone());
    }
    v_said = rt::strip(&v_sentence)?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_joined = rt::method(&rt::g(n::G_JOINED_ON), "match", &[v_said.clone()], &[])?;
    if rt::truthy(&v_joined) {
        v_said = rt::slice(&v_said, &rt::method(&v_joined, "end", &[], &[])?, &V::None, &V::None)?;
        if rt::truthy(&v_said) {
            v_said = rt::add(&rt::method(&rt::slice(&v_said, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_said, &V::Int(1), &V::None, &V::None)?)?;
        }
    }
    return Ok({ let o800 = v_said.clone(); if rt::truthy(&o800) { o800 } else { V::None } });
}
static SIG_said_on_its_own: rt::Sig = rt::Sig { name: "said_on_its_own", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// The sentence of this answer that answers this line, or None.
pub fn _the_sentence_it_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_answer = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_strict = a[4].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_sentences = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_part = V::Undef;
    let mut v_doing = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_index = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_said = V::Undef;
    let mut v_score = V::Undef;
    let mut v_first = V::Undef;
    let mut v_amount = V::Undef;
    let mut v_worked = V::Undef;
    let mut v_span = V::Undef;
    let mut v_found = V::Undef;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::None };
    v_last = if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns) && rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) { rt::index(&v_turns, &V::Int(-1))? } else { V::dict(rt::Dict::default()) };
    v_sentences = crate::memory::quotes::sentences(&[v_answer.clone(), rt::g(n::G_SENTENCE)])?;
    if !rt::truthy(&v_sentences) {
        return Ok(V::None);
    }
    v_wanted = V::list({ let mut l802: Vec<V> = Vec::new();
    for x803 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x803;
    l802.push(self::stem(&[v_word.clone()])?);
    }
l802 });
    v_asks = rt::b(B::set, &[{ let o805 = rt::get(&v_understood, rt::k(K + 66 /* asks */))?; if rt::truthy(&o805) { o805 } else { V::dict(rt::Dict::default()) } }], &[])?;
    if rt::contains(&v_asks, rt::k(K + 134 /* how_long */))? {
        v_part = self::_pick_duration(&[v_sentences.clone(), v_wanted.clone(), v_memory.clone(), v_line.clone()])?;
        if rt::truthy(&v_part) {
            return Ok(v_part.clone());
        }
    }
    if rt::truthy(&rt::b(B::re_search, &[rt::k(K + 135 /* \\bhow much\\b */).clone(), v_line.clone(), V::Int(2)], &[])?) {
        v_part = self::_pick_amount(&[v_sentences.clone(), v_memory.clone(), v_line.clone()])?;
        if rt::truthy(&v_part) {
            return Ok(v_part.clone());
        }
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ADVICE_ASK), "search", &[v_line.clone()], &[])?) && rt::is_none(&rt::method(&rt::g(n::G_ADVICE_NAMES_A_THING), "search", &[v_line.clone()], &[])?) && !rt::truthy(&self::_names_something_new(&[v_line.clone(), v_answer.clone()])?)) {
        v_doing = self::_doing_part(&[v_sentences.clone(), v_memory.clone()])?;
        if rt::truthy(&v_doing) {
            return Ok(v_doing.clone());
        }
    }
    let p806_0 = V::Int(0);
    let p806_1 = V::Int(0);
    v_best = p806_0;
    v_best_score = p806_1;
    'l808: for x807 in rt::iter(&rt::b(B::enumerate, &[v_sentences.clone()], &[])?)? {
        let w809 = x807;
        let u809 = rt::unpack(&w809, 2)?;
        v_index = u809[0].clone();
        v_sentence = u809[1].clone();
        v_said = V::list({ let mut l810: Vec<V> = Vec::new();
        for x811 in rt::iter(&self::keywords(&[v_sentence.clone()])?)? {
        let v_word = x811;
        l810.push(self::stem(&[v_word.clone()])?);
        }
l810 });
        v_score = rt::b(B::sum, &[rt::generator({ let mut l812: Vec<V> = Vec::new();
        for x813 in rt::iter(&v_wanted)? {
        let v_word = x813;
        if !rt::contains(&v_said, &v_word)? { continue; }
        l812.push(V::Int(1));
        }
l812 })], &[])?;
        if rt::gt(&v_score, &v_best_score)? {
            let p814_0 = v_index.clone();
            let p814_1 = v_score.clone();
            v_best = p814_0;
            v_best_score = p814_1;
        }
    }
    if rt::truthy(&v_best_score) {
        v_sentence = rt::index(&v_sentences, &v_best)?;
        if !rt::truthy(&self::already_said(&[v_memory.clone(), v_sentence.clone(), V::Int(3)])?) {
            return Ok(v_sentence.clone());
        }
    }
    if rt::truthy(&v_strict) {
        return Ok(V::None);
    }
    if rt::meets(&v_asks, &rt::const_set(rt::k(K + 136), false))? {
        v_first = rt::index(&v_sentences, &V::Int(0))?;
        if rt::truthy(&self::_names_something_new(&[v_line.clone(), v_answer.clone()])?) {
            return Ok(V::None);
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_ADVICE_ASK), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_ADVICE_NAMES_A_THING), "search", &[v_line.clone()], &[])?)) {
            v_doing = self::_doing_part(&[v_sentences.clone(), v_memory.clone()])?;
            if rt::truthy(&v_doing) {
                return Ok(v_doing.clone());
            }
        }
        return Ok(if rt::truthy(&self::already_said(&[v_memory.clone(), v_first.clone(), V::Int(3)])?) { V::None } else { v_first.clone() });
    }
    if rt::contains(&v_asks, rt::k(K + 134 /* how_long */))? {
        v_amount = rt::method(&rt::g(n::G_AMOUNT), "search", &[v_line.clone()], &[])?;
        v_worked = self::_sized_reply(&[v_answer.clone(), v_line.clone(), v_memory.clone()])?;
        if (rt::truthy(&v_amount) && rt::truthy(&v_worked)) {
            return Ok(v_worked.clone());
        }
        'l816: for x815 in rt::iter(&rt::slice(&v_sentences, &V::Int(1), &V::None, &V::None)?)? {
            v_sentence = x815;
            if !(rt::truthy(&rt::method(&rt::g(n::G_TIME), "search", &[v_sentence.clone()], &[])?) && !rt::truthy(&self::already_said(&[v_memory.clone(), v_sentence.clone(), V::Int(3)])?)) {
                continue 'l816;
            }
            if (rt::truthy(&v_amount) && !rt::contains(&rt::b(B::re_sub, &[rt::k(K + 137 /* \\s+ */).clone(), rt::k(K + 3 /*  */).clone(), v_sentence.clone()], &[])?, &rt::method(&rt::method(&v_amount, "group", &[V::Int(0)], &[])?, "replace", &[rt::k(K + 10 /*   */).clone(), rt::k(K + 3 /*  */).clone()], &[])?)?) {
                if (rt::truthy(&rt::method(&rt::g(n::G_RATE), "search", &[v_answer.clone()], &[])?) && !rt::truthy(&self::already_said(&[v_memory.clone(), v_answer.clone(), V::Int(1)])?)) {
                    return Ok(v_answer.clone());
                }
                continue 'l816;
            }
            return Ok(v_sentence.clone());
        }
        if (rt::truthy(&v_sentences) && rt::truthy(&rt::method(&rt::g(n::G_TIME), "search", &[rt::index(&v_sentences, &V::Int(0))?], &[])?) && !rt::truthy(&self::already_said(&[v_memory.clone(), rt::index(&v_sentences, &V::Int(0))?, V::Int(3)])?)) {
            v_span = self::_time_of(&[rt::index(&v_sentences, &V::Int(0))?])?;
            if rt::truthy(&v_span) {
                return Ok(rt::add(&rt::add(&rt::method(&rt::index(&v_span, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_span, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 127 /* . */))?);
            }
        }
        v_part = self::_pick_duration(&[v_sentences.clone(), v_wanted.clone(), v_memory.clone(), v_line.clone()])?;
        if rt::truthy(&v_part) {
            return Ok(v_part.clone());
        }
    }
    if rt::contains(&v_asks, rt::k(K + 138 /* how_often */))? {
        'l818: for x817 in rt::iter(&v_sentences)? {
            v_sentence = x817;
            v_found = rt::method(&rt::g(n::G_FREQUENCY), "match", &[v_sentence.clone()], &[])?;
            if (!rt::truthy(&v_found) || rt::truthy(&self::already_said(&[v_memory.clone(), v_sentence.clone(), V::Int(3)])?)) {
                continue 'l818;
            }
            return Ok(self::_phrase(&[rt::method(&v_found, "group", &[V::Int(0)], &[])?])?);
        }
    }
    return Ok(V::None);
}
static SIG__the_sentence_it_answers: rt::Sig = rt::Sig { name: "_the_sentence_it_answers", params: &["line", "understood", "answer", "memory", "strict"], positional: 5, vararg: false, kwarg: false };

/// The time in this sentence that answers "how long?": the total if it works one out, and
/// otherwise the first one that is not about afterwards.
pub fn _time_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_clauses = V::Undef;
    let mut v_first = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_span = V::Undef;
    v_clauses = V::list({ let mut l819: Vec<V> = Vec::new();
    for x820 in rt::iter(&{ let o822 = rt::method(&rt::g(n::G_CLAUSE), "split", &[rt::str(&{ let o823 = v_sentence.clone(); if rt::truthy(&o823) { o823 } else { rt::k(K + 3 /*  */).clone() } })], &[])?; if rt::truthy(&o822) { o822 } else { V::list(vec![rt::str(&{ let o821 = v_sentence.clone(); if rt::truthy(&o821) { o821 } else { rt::k(K + 3 /*  */).clone() } })]) } })? {
    let v_clause = x820;
    if !!rt::truthy(&self::_not_a_length(&[v_clause.clone()])?) { continue; }
    l819.push(v_clause.clone());
    }
l819 });
    v_first = rt::k(K + 3 /*  */).clone();
    'l825: for x824 in rt::iter(&v_clauses)? {
        v_clause = x824;
        v_spans = rt::b(B::list, &[rt::method(&rt::g(n::G_TIME_SPAN), "finditer", &[v_clause.clone()], &[])?], &[])?;
        if !rt::truthy(&v_spans) {
            continue 'l825;
        }
        v_span = rt::method(&rt::method(&rt::index(&v_spans, &V::Int(-1))?, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 139 /*  ,; */).clone()], &[])?;
        if rt::truthy(&rt::method(&rt::g(n::G_TOTAL), "search", &[v_clause.clone()], &[])?) {
            return Ok(v_span.clone());
        }
        if (!rt::truthy(&v_first) && !rt::truthy(&rt::method(&rt::g(n::G_AFTERWARDS), "search", &[v_clause.clone()], &[])?)) {
            v_first = v_span.clone();
        }
    }
    if rt::truthy(&v_first) {
        return Ok(v_first.clone());
    }
    v_spans = V::list({ let mut l826: Vec<V> = Vec::new();
    for x827 in rt::iter(&v_clauses)? {
    let v_clause = x827;
    for x828 in rt::iter(&rt::method(&rt::g(n::G_TIME_SPAN), "finditer", &[v_clause.clone()], &[])?)? {
    let v_match = x828;
    l826.push(v_match.clone());
    }
    }
l826 });
    return Ok(if rt::truthy(&v_spans) { rt::method(&rt::method(&rt::index(&v_spans, &V::Int(-1))?, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 139 /*  ,; */).clone()], &[])? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__time_of: rt::Sig = rt::Sig { name: "_time_of", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// "6 to 10 minutes" when the sentence offers times for several results, else "".
pub fn _option_range(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_part = V::Undef;
    let mut v_match = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_first = V::Undef;
    let mut v_last = V::Undef;
    v_found = V::list(vec![]);
    'l831: for x829 in rt::iter(&rt::method(&rt::g(n::G_CLAUSE), "split", &[rt::str(&{ let o830 = v_sentence.clone(); if rt::truthy(&o830) { o830 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_part = x829;
        v_match = rt::method(&rt::g(n::G_OPTION), "match", &[v_part.clone()], &[])?;
        if rt::truthy(&v_match) {
            let _ = rt::method(&v_found, "append", &[v_match.clone()], &[])?;
        }
    }
    if rt::lt(&V::int(rt::len(&v_found)?), &V::Int(2))? {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_unit = 'n832: {     for x833 in rt::iter(&v_found)? {
    let v_match = x833;
    if !rt::truthy(&rt::method(&v_match, "group", &[V::Int(2)], &[])?) { continue; }
    break 'n832 rt::method(&v_match, "group", &[V::Int(2)], &[])?;
    }
rt::k(K + 3 /*  */).clone() };
    if !rt::truthy(&v_unit) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_first = rt::index(&rt::split(&rt::method(&rt::index(&v_found, &V::Int(0))?, "group", &[V::Int(1)], &[])?)?, &V::Int(0))?;
    v_last = rt::index(&rt::split(&rt::method(&rt::index(&v_found, &V::Int(-1))?, "group", &[V::Int(1)], &[])?)?, &V::Int(-1))?;
    if rt::eq(&v_first, &v_last) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    let r834: Result<(), rt::Exc> = 't834: {
        if rt::tr!('t834, rt::le(&rt::tr!('t834, rt::b(B::float, &[rt::tr!('t834, rt::b(B::re_sub, &[rt::k(K + 140 /* [^0-9.] */).clone(), rt::k(K + 3 /*  */).clone(), v_last.clone()], &[]))], &[])), &rt::tr!('t834, rt::b(B::float, &[rt::tr!('t834, rt::b(B::re_sub, &[rt::k(K + 140 /* [^0-9.] */).clone(), rt::k(K + 3 /*  */).clone(), v_first.clone()], &[]))], &[])))) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        Ok(())
    };
    if let Err(e834) = r834 {
        if e834.is(&[rt::Kind::ValueError]) {
            return Ok(rt::k(K + 3 /*  */).clone());
        } else
        {
        return Err(e834);
        }
    }
    return Ok({ let mut s835 = String::new(); rt::push_str(&mut s835, &v_first); s835.push_str(" to "); rt::push_str(&mut s835, &v_last); s835.push_str(" "); rt::push_str(&mut s835, &rt::lower(&v_unit)?); V::from(s835) });
}
static SIG__option_range: rt::Sig = rt::Sig { name: "_option_range", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True when this clause is inside a quotation, so it is half of what someone says.
pub fn _quoted(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o836 = v_part.clone(); if rt::truthy(&o836) { o836 } else { rt::k(K + 3 /*  */).clone() } });
    return Ok(rt::rem(&V::int(rt::len(&rt::method(&rt::g(n::G_QUOTE_MARK), "findall", &[v_text.clone()], &[])?)?), &V::Int(2))?);
}
static SIG__quoted: rt::Sig = rt::Sig { name: "_quoted", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The option in this answer that names what the conversation is on, or None.
///
/// Only for an answer that offers a time for each of several things: the figure the follow-up
/// wants is the one for their thing, not the first option and not a range stitched out of two
/// of them. The unit is carried from the option that says it.
pub fn _the_option_for_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_topic = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_index = V::Undef;
    let mut v_found_one = V::Undef;
    let mut v_end = V::Undef;
    let mut v_piece = V::Undef;
    let mut v__ = V::Undef;
    let mut v_cut = V::Undef;
    v_text = rt::str(&{ let o837 = v_sentence.clone(); if rt::truthy(&o837) { o837 } else { rt::k(K + 3 /*  */).clone() } });
    v_found = rt::b(B::list, &[rt::method(&rt::g(n::G_OPTION_ANY), "finditer", &[v_text.clone()], &[])?], &[])?;
    if rt::lt(&V::int(rt::len(&v_found)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_topic = rt::str(&{ let o838 = rt::get(&{ let o840 = self::carried_topic(&[v_memory.clone(), v_line.clone()])?; if rt::truthy(&o840) { o840 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o838) { o838 } else { rt::k(K + 3 /*  */).clone() } });
    v_subject = rt::b(B::set, &[self::keywords(&[v_topic.clone()])?], &[])?;
    if !rt::truthy(&v_subject) {
        return Ok(V::None);
    }
    let p841_0 = V::list(vec![]);
    let p841_1 = rt::k(K + 3 /*  */).clone();
    v_hits = p841_0;
    v_unit = p841_1;
    'l843: for x842 in rt::iter(&rt::b(B::enumerate, &[v_found.clone()], &[])?)? {
        let w844 = x842;
        let u844 = rt::unpack(&w844, 2)?;
        v_index = u844[0].clone();
        v_found_one = u844[1].clone();
        v_end = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_found)?))? { rt::method(&rt::index(&v_found, &rt::add(&v_index, &V::Int(1))?)?, "start", &[], &[])? } else { V::int(rt::len(&v_text)?) };
        v_piece = rt::slice(&v_text, &rt::method(&v_found_one, "start", &[], &[])?, &v_end, &V::None)?;
        'l846: for x845 in rt::iter(&rt::b(B::range, &[V::Int(2)], &[])?)? {
            v__ = x845;
            v_piece = rt::b(B::re_sub, &[rt::k(K + 141 /* [\\s,;:]+$ */).clone(), rt::k(K + 3 /*  */).clone(), v_piece.clone()], &[])?;
            v_piece = rt::b(B::re_sub, &[rt::k(K + 142 /* \\s+(?:and|or|to)$ */).clone(), rt::k(K + 3 /*  */).clone(), v_piece.clone()], &[])?;
        }
        v_unit = { let o847 = rt::method(&v_found_one, "group", &[V::Int(2)], &[])?; if rt::truthy(&o847) { o847 } else { v_unit.clone() } };
        if rt::meets(&rt::b(B::set, &[self::keywords(&[v_piece.clone()])?], &[])?, &v_subject)? {
            let _ = rt::method(&v_hits, "append", &[V::tuple(vec![v_found_one.clone(), v_piece.clone(), v_unit.clone()])], &[])?;
        }
    }
    if !rt::eq(&V::int(rt::len(&v_hits)?), &V::Int(1)) {
        return Ok(V::None);
    }
    let w848 = rt::index(&v_hits, &V::Int(0))?;
    let u848 = rt::unpack(&w848, 3)?;
    v_found_one = u848[0].clone();
    v_piece = u848[1].clone();
    v_unit = u848[2].clone();
    if (rt::truthy(&v_unit) && !rt::truthy(&rt::method(&v_found_one, "group", &[V::Int(2)], &[])?)) {
        v_cut = rt::sub(&rt::method(&v_found_one, "end", &[V::Int(1)], &[])?, &rt::method(&v_found_one, "start", &[], &[])?)?;
        v_piece = rt::add(&rt::add(&rt::add(&rt::slice(&v_piece, &V::None, &v_cut, &V::None)?, rt::k(K + 10 /*   */))?, &rt::lower(&v_unit)?)?, &rt::slice(&v_piece, &v_cut, &V::None, &V::None)?)?;
    }
    return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_piece, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_piece, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 127 /* . */))?);
}
static SIG__the_option_for_the_topic: rt::Sig = rt::Sig { name: "_the_option_for_the_topic", params: &["sentence", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// True for a clause that is nothing but where a step sits in time ("A week out").
pub fn _only_a_marker(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::re_findall, &[rt::k(K + 143 /* [a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o849 = v_part.clone(); if rt::truthy(&o849) { o849 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r850 = true;
    'g850: for x851 in rt::iter(&v_words)? {
    let v_word = x851;
    if !(rt::contains(&rt::g(n::G_TIME_ONLY), &v_word)? || rt::truthy(&rt::method(&rt::g(n::G_DURATION), "match", &[v_word.clone()], &[])?)) { r850 = false; break 'g850; }
    }
r850 }));
}
static SIG__only_a_marker: rt::Sig = rt::Sig { name: "_only_a_marker", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// Every clause of this sentence that carries a time, as sentences of their own.
pub fn _duration_clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_part = V::Undef;
    v_parts = V::list(vec![]);
    'l853: for x852 in rt::iter(&self::_clauses_of(&[v_sentence.clone()])?)? {
        v_part = x852;
        v_part = rt::method(&v_part, "strip", &[rt::k(K + 122 /*  . */).clone()], &[])?;
        if rt::truthy(&self::_quoted(&[v_part.clone()])?) {
            continue 'l853;
        }
        if rt::truthy(&rt::method(&rt::lower(&v_part)?, "startswith", &[rt::k(K + 144 /* then  */).clone()], &[])?) {
            v_part = rt::slice(&v_part, &V::Int(5), &V::None, &V::None)?;
        }
        if rt::truthy(&rt::method(&rt::lower(&v_part)?, "startswith", &[rt::k(K + 145 /* and  */).clone()], &[])?) {
            v_part = rt::slice(&v_part, &V::Int(4), &V::None, &V::None)?;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_WARNING_SPAN), "search", &[v_part.clone()], &[])?) {
            continue 'l853;
        }
        if (!rt::truthy(&v_part) || rt::truthy(&self::_only_a_marker(&[v_part.clone()])?)) {
            continue 'l853;
        }
        if rt::truthy(&self::_not_a_length(&[v_part.clone()])?) {
            continue 'l853;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G_DURATION), "search", &[v_part.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SPAN_ADJECTIVE), "search", &[v_part.clone()], &[])?)) {
            let _ = rt::method(&v_parts, "append", &[rt::add(&rt::add(&rt::method(&rt::index(&v_part, &V::Int(0))?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 127 /* . */))?], &[])?;
        }
    }
    return Ok(v_parts.clone());
}
static SIG__duration_clauses: rt::Sig = rt::Sig { name: "_duration_clauses", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// True when the only time in this clause is how often to do it.
///
/// "a few times a day" is a cadence and not a length: the shoulder answer's "circle it slowly)
/// a few times a day" was handed back to "how long will it last" as if it were how long the
/// pain lasts, and a person plans around a length. A clause that also carries a length of its
/// own ("ice it for 20 minutes, three times a day") keeps it.
pub fn _only_a_cadence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_FREQUENCY), "search", &[v_part.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_DURATION), "search", &[rt::method(&rt::g(n::G_FREQUENCY), "sub", &[rt::k(K + 10 /*   */).clone(), v_part.clone()], &[])?], &[])?))));
}
static SIG__only_a_cadence: rt::Sig = rt::Sig { name: "_only_a_cadence", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// True when every time in this clause is how long the weather has to hold.
pub fn _a_window_in_the_weather(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    v_found = rt::b(B::sorted, &[rt::add(&rt::b(B::list, &[rt::method(&rt::g(n::G_DURATION), "finditer", &[v_part.clone()], &[])?], &[])?, &rt::b(B::list, &[rt::method(&rt::g(n::G_SPAN_ADJECTIVE), "finditer", &[v_part.clone()], &[])?], &[])?)?], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    Ok(rt::method(&v_match, "start", &[], &[])?)
}) })])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    'l855: for x854 in rt::iter(&v_found)? {
        v_match = x854;
        if !rt::truthy(&rt::method(&rt::g(n::G_A_WEATHER_WINDOW), "search", &[rt::slice(&v_part, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__a_window_in_the_weather: rt::Sig = rt::Sig { name: "_a_window_in_the_weather", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// True when the time in this clause is not how long the job takes.
///
/// Two shapes say a different thing with a time: how often to do it ("treat it every two or
/// three years") and how long the weather has to hold ("on a dry day with no rain forecast for
/// 24 hours"). Both were handed back as the length of the job, so "how long will it take" to
/// paint a shed was answered "Two or three years." and then "24 hours." A person plans around a
/// length, so a clause that says neither is passed over.
pub fn _not_a_length(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    return Ok({ let o856 = self::_only_a_cadence(&[v_part.clone()])?; if rt::truthy(&o856) { o856 } else { self::_a_window_in_the_weather(&[v_part.clone()])? } });
}
static SIG__not_a_length: rt::Sig = rt::Sig { name: "_not_a_length", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The first clause of this sentence that carries the time in it.
pub fn _duration_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_parts = V::Undef;
    v_parts = self::_duration_clauses(&[v_sentence.clone()])?;
    return Ok(if rt::truthy(&v_parts) { rt::index(&v_parts, &V::Int(0))? } else { V::None });
}
static SIG__duration_clause: rt::Sig = rt::Sig { name: "_duration_clause", params: &["sentence"], positional: 1, vararg: false, kwarg: false };

/// A long clause with a time in it comes back as the time itself.
///
/// The time is the answer only when it ends the clause, which is the shape of an answer about a
/// length of time: "roast it for 40 minutes" is 40 minutes. A time in the middle of a sentence
/// is saying something else - "one lesson a week is what makes the rest stick" is a cadence, and
/// cutting it to "a week." leaves a fragment that answers nothing.
pub fn _shorten(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_span = V::Undef;
    v_text = rt::str(&{ let o857 = v_part.clone(); if rt::truthy(&o857) { o857 } else { rt::k(K + 3 /*  */).clone() } });
    if rt::gt(&V::int(rt::len(&rt::split(&v_text)?)?), &V::Int(9))? {
        v_found = rt::method(&rt::g(n::G_DURATION), "search", &[v_text.clone()], &[])?;
        if (rt::truthy(&v_found) && !rt::truthy(&rt::method(&rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 99 /*  .,;:!? */).clone()], &[])?)) {
            v_span = rt::method(&rt::method(&v_found, "group", &[V::Int(0)], &[])?, "strip", &[rt::k(K + 122 /*  . */).clone()], &[])?;
            return Ok(rt::add(&rt::add(&rt::method(&rt::slice(&v_span, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_span, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 127 /* . */))?);
        }
    }
    return Ok(v_part.clone());
}
static SIG__shorten: rt::Sig = rt::Sig { name: "_shorten", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// The unit a line counts in ("how long each day" -> 2), or None when it names no period.
pub fn _asked_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_unit = V::Undef;
    v_found = rt::method(&rt::g(n::G_PERIOD_ASK), "search", &[rt::str(&{ let o858 = v_line.clone(); if rt::truthy(&o858) { o858 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    v_unit = rt::method(&rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, "rstrip", &[rt::k(K + 8 /* s */).clone()], &[])?;
    return Ok(rt::get(&rt::g(n::G_PERIODS), &v_unit)?);
}
static SIG__asked_period: rt::Sig = rt::Sig { name: "_asked_period", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when the time in this part is counted in the period the line asked for.
///
/// A smaller unit answers a bigger period ("half an hour a week" answers "how long each week"),
/// a bigger one does not: "a week" is not how long each day. A part with a unit and no figure is
/// not a length of time at all, so it is never the answer to a "how long".
pub fn _in_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_period = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_counted = V::Undef;
    let mut v_name = V::Undef;
    let mut v_rank = V::Undef;
    if rt::is_none(&v_period) {
        return Ok(V::Bool(true));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_FIGURED), "search", &[rt::str(&{ let o859 = v_part.clone(); if rt::truthy(&o859) { o859 } else { rt::k(K + 3 /*  */).clone() } })], &[])?) {
        return Ok(V::Bool(false));
    }
    v_found = rt::method(&rt::g(n::G_DURATION), "search", &[rt::str(&{ let o860 = v_part.clone(); if rt::truthy(&o860) { o860 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(false));
    }
    v_counted = rt::lower(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?;
    'l862: for x861 in rt::iter(&rt::method(&rt::g(n::G_PERIODS), "items", &[], &[])?)? {
        let w863 = x861;
        let u863 = rt::unpack(&w863, 2)?;
        v_name = u863[0].clone();
        v_rank = u863[1].clone();
        if rt::contains(&v_counted, &v_name)? {
            return Ok(V::Bool(rt::le(&v_rank, &v_period)?));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__in_period: rt::Sig = rt::Sig { name: "_in_period", params: &["part", "period"], positional: 2, vararg: false, kwarg: false };

/// The time in the answer this line is asking about.
///
/// "And how long for a hard boiled one?" names the part it wants, and the sentence that has
/// that part in it carries the unit with it ("6 minutes for a runny yolk, 7 for jammy, 9 to 10
/// for hard boiled"), so that sentence comes whole: cut it to a clause and "9 to 10" has lost
/// what it counts. When the line names nothing of its own ("how long do I need?"), the last
/// time in the answer is the one for the dish being made, which is the oven step.
pub fn _pick_duration(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentences = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_line = a[3].clone();
    let mut v_spans = V::Undef;
    let mut v_best_overlap = V::Undef;
    let mut v_best_index = V::Undef;
    let mut v_index = V::Undef;
    let mut v_sentence = V::Undef;
    let mut v_words = V::Undef;
    let mut v_overlap = V::Undef;
    let mut v_period = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_part = V::Undef;
    let mut v_choices = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_LENGTH_ASK), "search", &[{ let o864 = v_line.clone(); if rt::truthy(&o864) { o864 } else { rt::k(K + 3 /*  */).clone() } }], &[])?) {
        v_sentences = V::list({ let mut l865: Vec<V> = Vec::new();
        for x866 in rt::iter(&v_sentences)? {
        let v_sentence = x866;
        if !(rt::truthy(&rt::method(&rt::g(n::G_DURATION), "search", &[v_sentence.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_SPAN_ADJECTIVE), "search", &[v_sentence.clone()], &[])?)) { continue; }
        l865.push(v_sentence.clone());
        }
l865 });
        if !rt::truthy(&v_sentences) {
            return Ok(V::None);
        }
        v_spans = V::list({ let mut l867: Vec<V> = Vec::new();
        for x868 in rt::iter(&v_sentences)? {
        let v_sentence = x868;
        if !!rt::truthy(&rt::method(&rt::g(n::G_THRESHOLD_SPAN), "search", &[v_sentence.clone()], &[])?) { continue; }
        l867.push(v_sentence.clone());
        }
l867 });
        if rt::truthy(&v_spans) {
            v_sentences = v_spans.clone();
        }
    }
    v_wanted = rt::b(B::set, &[v_wanted.clone()], &[])?;
    let p869_0 = V::Int(0);
    let p869_1 = V::Int(0);
    v_best_overlap = p869_0;
    v_best_index = p869_1;
    'l871: for x870 in rt::iter(&rt::b(B::enumerate, &[v_sentences.clone()], &[])?)? {
        let w872 = x870;
        let u872 = rt::unpack(&w872, 2)?;
        v_index = u872[0].clone();
        v_sentence = u872[1].clone();
        v_words = V::set({ let mut t873 = rt::Set::default();
        for x874 in rt::iter(&self::keywords(&[v_sentence.clone()])?)? {
        let v_word = x874;
        let y873 = self::stem(&[v_word.clone()])?;
        rt::set_put(&mut t873, y873)?;
        }
t873 });
        v_overlap = V::int(rt::len(&rt::bit_and(&v_wanted, &v_words)?)?);
        if rt::gt(&v_overlap, &v_best_overlap)? {
            let p875_0 = v_overlap.clone();
            let p875_1 = v_index.clone();
            v_best_overlap = p875_0;
            v_best_index = p875_1;
        }
    }
    if rt::truthy(&v_best_overlap) {
        v_sentence = rt::index(&v_sentences, &v_best_index)?;
        v_period = self::_asked_period(&[v_line.clone()])?;
        if !rt::is_none(&v_period) {
            v_parts = V::list({ let mut l876: Vec<V> = Vec::new();
            for x877 in rt::iter(&self::_duration_clauses(&[v_sentence.clone()])?)? {
            let v_part = x877;
            if !rt::truthy(&self::_in_period(&[v_part.clone(), v_period.clone()])?) { continue; }
            l876.push(v_part.clone());
            }
l876 });
            v_part = self::_step_they_asked_for(&[v_parts.clone(), v_wanted.clone()])?;
            if rt::truthy(&v_part) {
                v_part = rt::method(&rt::g(n::G_PERIOD_LEAD), "sub", &[rt::k(K + 3 /*  */).clone(), v_part.clone()], &[])?;
                if !rt::truthy(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) {
                    v_part = rt::add(&rt::method(&rt::slice(&v_part, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_part, &V::Int(1), &V::None, &V::None)?)?;
                }
            }
            return Ok(if rt::truthy(&v_part) { self::_shorten(&[v_part.clone()])? } else { V::None });
        }
        if !rt::truthy(&self::already_said(&[v_memory.clone(), v_sentence.clone(), V::Int(3)])?) {
            return Ok(v_sentence.clone());
        }
        v_parts = V::list({ let mut l878: Vec<V> = Vec::new();
        for x879 in rt::iter(&self::_duration_clauses(&[v_sentence.clone()])?)? {
        let v_part = x879;
        if !!rt::truthy(&self::already_said(&[v_memory.clone(), v_part.clone(), V::Int(3)])?) { continue; }
        l878.push(v_part.clone());
        }
l878 });
        v_part = self::_step_they_asked_for(&[v_parts.clone(), v_wanted.clone()])?;
        return Ok(if rt::truthy(&v_part) { self::_shorten(&[v_part.clone()])? } else { V::None });
    }
    if !rt::truthy(&v_best_overlap) {
        v_choices = if rt::truthy(&v_sentences) { self::_option_range(&[rt::index(&v_sentences, &V::Int(0))?])? } else { rt::k(K + 3 /*  */).clone() };
        if rt::truthy(&v_choices) {
            return Ok(v_choices.clone());
        }
        v_part = if rt::truthy(&v_sentences) { self::_the_option_for_the_topic(&[rt::index(&v_sentences, &V::Int(0))?, v_line.clone(), v_memory.clone()])? } else { V::None };
        if rt::truthy(&v_part) {
            return Ok(v_part.clone());
        }
    }
    v_period = self::_asked_period(&[v_line.clone()])?;
    v_parts = V::list({ let mut l880: Vec<V> = Vec::new();
    for x881 in rt::iter(&v_sentences)? {
    let v_sentence = x881;
    for x882 in rt::iter(&self::_duration_clauses(&[v_sentence.clone()])?)? {
    let v_part = x882;
    if !(!rt::truthy(&self::already_said(&[v_memory.clone(), v_part.clone(), V::Int(3)])?) && rt::truthy(&self::_in_period(&[v_part.clone(), v_period.clone()])?)) { continue; }
    l880.push(v_part.clone());
    }
    }
l880 });
    v_part = self::_step_they_asked_for(&[v_parts.clone(), v_wanted.clone()])?;
    return Ok(if rt::truthy(&v_part) { self::_shorten(&[v_part.clone()])? } else { V::None });
}
static SIG__pick_duration: rt::Sig = rt::Sig { name: "_pick_duration", params: &["sentences", "wanted", "memory", "line"], positional: 4, vararg: false, kwarg: false };

/// The last time in the answer that is not a step afterwards, unless they asked for that.
///
/// "6 minutes for a runny yolk ... then a minute in cold water" ends on the cold water, and the
/// cold water is not how long an egg boils; the same answer said to "how long should I rest it"
/// is exactly the resting clause, so a clause they named is never dropped.
pub fn _step_they_asked_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_parts = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_kept = V::Undef;
    v_kept = V::list({ let mut l883: Vec<V> = Vec::new();
    for x884 in rt::iter(&v_parts)? {
    let v_part = x884;
    if !(!rt::truthy(&rt::method(&rt::g(n::G_AFTERWARDS), "search", &[v_part.clone()], &[])?) || rt::meets(&rt::b(B::set, &[self::keywords(&[v_part.clone()])?], &[])?, &rt::b(B::set, &[v_wanted.clone()], &[])?)?) { continue; }
    l883.push(v_part.clone());
    }
l883 });
    if rt::truthy(&v_kept) {
        return Ok(rt::index(&v_kept, &V::Int(-1))?);
    }
    return Ok(if rt::truthy(&v_parts) { rt::index(&v_parts, &V::Int(-1))? } else { V::None });
}
static SIG__step_they_asked_for: rt::Sig = rt::Sig { name: "_step_they_asked_for", params: &["parts", "wanted"], positional: 2, vararg: false, kwarg: false };

/// 80 -> "1 hour 20", 50 -> "50 minutes". Rounded to five, the way a recipe talks.
pub fn _time_in_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_minutes = a[0].clone();
    let mut v_hours = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_hours_text = V::Undef;
    v_minutes = rt::mul(&rt::b(B::int, &[rt::b(B::round, &[rt::div(&v_minutes, &V::Float(5.0))?], &[])?], &[])?, &V::Int(5))?;
    let w885 = rt::b(B::divmod, &[v_minutes.clone(), V::Int(60)], &[])?;
    let u885 = rt::unpack(&w885, 2)?;
    v_hours = u885[0].clone();
    v_rest = u885[1].clone();
    if !rt::truthy(&v_hours) {
        return Ok({ let mut s886 = String::new(); rt::push_str(&mut s886, &v_rest); s886.push_str(" minutes"); V::from(s886) });
    }
    v_hours_text = rt::add(&{ let mut s887 = String::new(); rt::push_str(&mut s887, &v_hours); s887.push_str(" hour"); V::from(s887) }, &if rt::eq(&v_hours, &V::Int(1)) { rt::k(K + 3 /*  */).clone() } else { rt::k(K + 8 /* s */).clone() })?;
    return Ok(if rt::truthy(&v_rest) { { let mut s888 = String::new(); rt::push_str(&mut s888, &v_hours_text); s888.push_str(" "); rt::push_str(&mut s888, &v_rest); V::from(s888) } } else { v_hours_text.clone() });
}
static SIG__time_in_words: rt::Sig = rt::Sig { name: "_time_in_words", params: &["minutes"], positional: 1, vararg: false, kwarg: false };

/// The time an answer's own rate gives for the amount a follow-up names, or None.
///
/// "20 minutes per 500g plus 20 minutes" is a rule that answers any weight, and someone who
/// asks "how long for a 1.5kg one" wants the time for their bird, not the rule to work out
/// themselves. Only a rate with a weight in it is worked out, only for an amount in the same
/// kind of unit, and only for a total that a roast could plausibly take, so a rate that is
/// not a cooking time is left alone.
pub fn time_for_amount(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_amount = V::Undef;
    let mut v_rate = V::Undef;
    let mut v_each = V::Undef;
    let mut v_per = V::Undef;
    let mut v_unit = V::Undef;
    let mut v_said_unit = V::Undef;
    let mut v_want = V::Undef;
    let mut v_base = V::Undef;
    let mut v_total = V::Undef;
    let mut v_extra = V::Undef;
    v_amount = rt::method(&rt::g(n::G_AMOUNT), "search", &[rt::str(&{ let o889 = v_line.clone(); if rt::truthy(&o889) { o889 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    v_rate = rt::method(&rt::g(n::G_RATE_BY_WEIGHT), "search", &[rt::str(&{ let o890 = v_answer.clone(); if rt::truthy(&o890) { o890 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    if (!rt::truthy(&v_amount) || !rt::truthy(&v_rate)) {
        return Ok(V::None);
    }
    let w891 = rt::method(&v_rate, "groups", &[], &[])?;
    let u891 = rt::unpack(&w891, 3)?;
    v_each = u891[0].clone();
    v_per = u891[1].clone();
    v_unit = u891[2].clone();
    v_said_unit = rt::lower(&rt::b(B::re_sub, &[rt::k(K + 146 /* [\\d.\\s] */).clone(), rt::k(K + 3 /*  */).clone(), rt::method(&v_amount, "group", &[V::Int(0)], &[])?], &[])?)?;
    if (!rt::contains(&rt::g(n::G_WEIGHT_IN_GRAMS), &v_said_unit)? || !rt::contains(&rt::g(n::G_WEIGHT_IN_GRAMS), &rt::lower(&v_unit)?)?) {
        return Ok(V::None);
    }
    v_want = rt::mul(&rt::b(B::float, &[rt::b(B::re_sub, &[rt::k(K + 147 /* [^\\d.] */).clone(), rt::k(K + 3 /*  */).clone(), rt::method(&v_amount, "group", &[V::Int(0)], &[])?], &[])?], &[])?, &rt::index(&rt::g(n::G_WEIGHT_IN_GRAMS), &v_said_unit)?)?;
    v_base = rt::mul(&rt::b(B::float, &[v_per.clone()], &[])?, &rt::index(&rt::g(n::G_WEIGHT_IN_GRAMS), &rt::lower(&v_unit)?)?)?;
    if (rt::le(&v_base, &V::Int(0))? || rt::le(&v_want, &V::Int(0))?) {
        return Ok(V::None);
    }
    v_total = rt::div(&rt::mul(&rt::b(B::float, &[v_each.clone()], &[])?, &v_want)?, &v_base)?;
    v_extra = rt::method(&rt::g(n::G_PLUS_MINUTES), "search", &[rt::str(&v_answer)], &[])?;
    if rt::truthy(&v_extra) {
        let z892 = rt::b(B::float, &[rt::method(&v_extra, "group", &[V::Int(1)], &[])?], &[])?;
        rt::iadd(&mut v_total, &z892)?;
    }
    if !{ let c893_0 = V::Int(5); let c893_1 = v_total.clone(); rt::le(&c893_0, &c893_1)? && { let c893_2 = rt::mul(&V::Int(12), &V::Int(60))?; rt::le(&c893_1, &c893_2)? } } {
        return Ok(V::None);
    }
    return Ok(self::_time_in_words(&[v_total.clone()])?);
}
static SIG_time_for_amount: rt::Sig = rt::Sig { name: "time_for_amount", params: &["answer", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the answer has already worked its rate out for the size this line names.
///
/// Then the figure is in the answer for that size ("1 hour 40"), and saying the rule again
/// would be longer than the answer they are owed.
pub fn _already_for_this_size(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_told = V::Undef;
    let mut v_grams = V::Undef;
    let mut v_said = V::Undef;
    let p894_0 = rt::method(&rt::g(n::G_AMOUNT), "search", &[rt::str(&{ let o895 = v_line.clone(); if rt::truthy(&o895) { o895 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    let p894_1 = rt::method(&rt::g(n::G_OWN_SIZE), "search", &[rt::str(&{ let o896 = v_answer.clone(); if rt::truthy(&o896) { o896 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    v_asked = p894_0;
    v_told = p894_1;
    if (!rt::truthy(&v_asked) || !rt::truthy(&v_told)) {
        return Ok(V::Bool(false));
    }
    v_grams = self::_in_grams(&[rt::method(&v_asked, "group", &[V::Int(0)], &[])?])?;
    v_said = self::_in_grams(&[rt::add(&rt::method(&v_told, "group", &[V::Int(1)], &[])?, &rt::method(&v_told, "group", &[V::Int(2)], &[])?)?])?;
    return Ok(V::Bool((!rt::is_none(&v_grams) && rt::eq(&v_grams, &v_said))));
}
static SIG__already_for_this_size: rt::Sig = rt::Sig { name: "_already_for_this_size", params: &["line", "answer"], positional: 2, vararg: false, kwarg: false };

/// An amount in grams, or None when it is not a weight.
pub fn _in_grams(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    v_found = rt::b(B::re_match, &[rt::k(K + 148).clone(), rt::str(&{ let o897 = v_text.clone(); if rt::truthy(&o897) { o897 } else { rt::k(K + 3 /*  */).clone() } }), V::Int(2)], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    return Ok(rt::b(B::round, &[rt::mul(&rt::b(B::float, &[rt::method(&v_found, "group", &[V::Int(1)], &[])?], &[])?, &rt::index(&rt::g(n::G_WEIGHT_IN_GRAMS), &rt::lower(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)?)?)?, V::Int(1)], &[])?);
}
static SIG__in_grams: rt::Sig = rt::Sig { name: "_in_grams", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line names a word the answer is not about.
///
/// "how long do i roast a 2kg leg of lamb" after the bird's answer carries a weight the rate
/// could work out, but the lamb is not the thing the rate is for, so the figure would be
/// somebody else's. A word that is only the ask ("long", "one") does not count.
pub fn _names_another_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_about = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    v_said = V::set({ let mut t898 = rt::Set::default();
    for x899 in rt::iter(&self::keywords(&[v_answer.clone()])?)? {
    let v_word = x899;
    let y898 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t898, y898)?;
    }
t898 });
    let z900 = V::set({ let mut t901 = rt::Set::default();
    for x902 in rt::iter(&{ let o903 = v_about.clone(); if rt::truthy(&o903) { o903 } else { rt::k(K + 25).clone() } })? {
    let v_word = x902;
    let y901 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t901, y901)?;
    }
t901 });
    rt::ior(&mut v_said, &z900)?;
    'l905: for x904 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
        v_word = x904;
        if (rt::truthy(&rt::method(&rt::g(n::G_AMOUNT), "search", &[v_word.clone()], &[])?) || rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)?) {
            continue 'l905;
        }
        if !rt::contains(&v_said, &self::stem(&[v_word.clone()])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_another_thing: rt::Sig = rt::Sig { name: "_names_another_thing", params: &["line", "answer", "about"], positional: 3, vararg: false, kwarg: false };

/// The time this answer's own rate gives for the size this line names, or None.
///
/// Public because the module that answers with the entry's own paragraph needs it too: the
/// question "how long for 250g" reaches the roast entry by name, so the whole paragraph comes
/// back before any follow-up is looked at, and the figure they asked for is inside it. `about`
/// is what the entry is about, so a line naming the dish ("a 250g chicken") is not read as a
/// line naming something else than the answer, which says "bird" and never "chicken".
pub fn sized_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_about = a[3].clone();
    if (rt::truthy(&self::_names_another_thing(&[v_line.clone(), v_answer.clone(), v_about.clone()])?) || rt::truthy(&self::_already_for_this_size(&[v_line.clone(), v_answer.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(self::_sized_reply(&[v_answer.clone(), v_line.clone(), v_memory.clone()])?);
}
static SIG_sized_reply: rt::Sig = rt::Sig { name: "sized_reply", params: &["answer", "line", "memory", "about"], positional: 4, vararg: false, kwarg: false };

/// The time the answer's own rate gives for the amount in the line, said with the rule, or None.
///
/// "how long for a 1.5kg one" after "20 minutes per 500g plus 20 minutes": the rule worked out
/// for their size, with the rule kept behind it so nothing is hidden. Asked again in the same
/// words, the same time is said another way rather than word for word.
pub fn _sized_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_amount = V::Undef;
    let mut v_sized = V::Undef;
    let mut v_rule = V::Undef;
    let mut v_said = V::Undef;
    let mut v_times = V::Undef;
    v_amount = rt::method(&rt::g(n::G_AMOUNT), "search", &[rt::str(&{ let o906 = v_line.clone(); if rt::truthy(&o906) { o906 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
    if !rt::truthy(&v_amount) {
        return Ok(V::None);
    }
    v_sized = self::time_for_amount(&[v_answer.clone(), v_line.clone()])?;
    if !rt::truthy(&v_sized) {
        return Ok(V::None);
    }
    v_rule = self::_rate_said(&[v_answer.clone()])?;
    if !rt::truthy(&v_rule) {
        return Ok(V::None);
    }
    v_said = rt::method(&v_amount, "group", &[V::Int(0)], &[])?;
    v_times = self::_times_asked(&[v_line.clone(), v_memory.clone()])?;
    if rt::ge(&v_times, &V::Int(2))? {
        return Ok({ let mut s907 = String::new(); rt::push_str(&mut s907, &rt::method(&v_sized, "capitalize", &[], &[])?); s907.push_str(" for "); rt::push_str(&mut s907, &v_said); s907.push_str(", the same rule: "); rt::push_str(&mut s907, &v_rule); s907.push_str("."); V::from(s907) });
    }
    if rt::eq(&v_times, &V::Int(1)) {
        return Ok({ let mut s908 = String::new(); s908.push_str("Still "); rt::push_str(&mut s908, &v_sized); s908.push_str(" for "); rt::push_str(&mut s908, &v_said); s908.push_str(": "); rt::push_str(&mut s908, &v_rule); s908.push_str("."); V::from(s908) });
    }
    return Ok({ let mut s909 = String::new(); s909.push_str("About "); rt::push_str(&mut s909, &v_sized); s909.push_str(" for "); rt::push_str(&mut s909, &v_said); s909.push_str(": "); rt::push_str(&mut s909, &v_rule); s909.push_str("."); V::from(s909) });
}
static SIG__sized_reply: rt::Sig = rt::Sig { name: "_sized_reply", params: &["answer", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// How many turns in a row just before this one asked this same line, word for word.
pub fn _times_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_count = V::Undef;
    let mut v_turn = V::Undef;
    v_wanted = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o910 = v_line.clone(); if rt::truthy(&o910) { o910 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    v_count = V::Int(0);
    'l913: for x911 in rt::iter(&rt::b(B::reversed, &[{ let o912 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o912) { o912 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x911;
        if !rt::isa(&v_turn, &[B::dict]) {
            break 'l913;
        }
        if !rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o914 = rt::get(&v_turn, rt::k(K + 57 /* user */))?; if rt::truthy(&o914) { o914 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?, &v_wanted) {
            break 'l913;
        }
        let z915 = V::Int(1);
        rt::iadd(&mut v_count, &z915)?;
    }
    return Ok(v_count.clone());
}
static SIG__times_asked: rt::Sig = rt::Sig { name: "_times_asked", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The sentence of an answer that states a cooking rate, without the size it worked out.
pub fn _rate_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_sentence = V::Undef;
    let mut v_head = V::Undef;
    'l918: for x916 in rt::iter(&rt::method(&rt::g(n::G_SENTENCE), "split", &[rt::str(&{ let o917 = v_answer.clone(); if rt::truthy(&o917) { o917 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_sentence = x916;
        if !rt::truthy(&rt::method(&rt::g(n::G_RATE_BY_WEIGHT), "search", &[v_sentence.clone()], &[])?) {
            continue 'l918;
        }
        v_head = rt::method(&rt::index(&rt::b(B::re_split, &[rt::k(K + 149 /* [,;]?\\s+so\\b */).clone(), v_sentence.clone()], &[("maxsplit", V::Int(1))])?, &V::Int(0))?, "strip", &[rt::k(K + 150 /*  .,; */).clone()], &[])?;
        v_head = rt::method(&rt::b(B::re_sub, &[rt::k(K + 151 /* ^about\\s+ */).clone(), rt::k(K + 3 /*  */).clone(), v_head.clone()], &[("flags", V::Int(2))])?, "strip", &[rt::k(K + 150 /*  .,; */).clone()], &[])?;
        return Ok(if rt::truthy(&rt::method(&rt::slice(&v_head, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) { rt::add(&rt::lower(&rt::slice(&v_head, &V::None, &V::Int(1), &V::None)?)?, &rt::slice(&v_head, &V::Int(1), &V::None, &V::None)?)? } else { v_head.clone() });
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__rate_said: rt::Sig = rt::Sig { name: "_rate_said", params: &["answer"], positional: 1, vararg: false, kwarg: false };

/// A phrase of an answer said as a sentence of its own: "three times a week" -> "Three...".
pub fn _phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = rt::method(&rt::str(&{ let o919 = v_text.clone(); if rt::truthy(&o919) { o919 } else { rt::k(K + 3 /*  */).clone() } }), "strip", &[rt::k(K + 152 /*  ,;: */).clone()], &[])?;
    return Ok(if rt::truthy(&v_text) { rt::add(&rt::add(&rt::method(&rt::slice(&v_text, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_text, &V::Int(1), &V::None, &V::None)?)?, rt::k(K + 127 /* . */))? } else { rt::k(K + 3 /*  */).clone() });
}
static SIG__phrase: rt::Sig = rt::Sig { name: "_phrase", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a line or an answer carries a length of time in it ("40 to 45 minutes").
pub fn has_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_TIME), "search", &[rt::str(&{ let o920 = v_text.clone(); if rt::truthy(&o920) { o920 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)));
}
static SIG_has_time: rt::Sig = rt::Sig { name: "has_time", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The time an answer's own rate gives for the amount this line names, or None.
///
/// "how long for 700g" after "20 minutes per 500g plus 20 minutes" is the same question about
/// another size of the same roast: the answer works it out (time_for_amount), so it is a
/// follow-up on what we are on even without an "it" or a "one" to point back with. When the
/// answer carries no rate in weight (boiling an egg, roasting potatoes) nothing is worked out
/// and the line is left to the subject it names.
pub fn _worked_out_for_this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_answer = a[2].clone();
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::contains(&{ let o921 = rt::get(&v_understood, rt::k(K + 66 /* asks */))?; if rt::truthy(&o921) { o921 } else { rt::k(K + 25).clone() } }, rt::k(K + 134 /* how_long */))?) {
        return Ok(V::None);
    }
    return Ok(self::time_for_amount(&[v_answer.clone(), v_line.clone()])?);
}
static SIG__worked_out_for_this_line: rt::Sig = rt::Sig { name: "_worked_out_for_this_line", params: &["understood", "line", "answer"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks for a property and names no thing of its own.
///
/// "how long do I need?", "what temperature?", "and how much?" carry nothing but the ask. The
/// thing they are about is the answer just given, so they are a question about that answer and
/// not about a neighbour entry the ask happens to fit: "how long do I need?" after a tray of
/// roast potatoes also reaches the boiled-potatoes entry, and boiling is not the answer to
/// roast ones.
///
/// A line made only of stopwords is this too ("what should I get for it?"), and what it wants
/// is the answer just given, not a neighbour. The one exception is a request to carry on
/// ("what should I do about it?"), which asks for the next step rather than a sentence of the
/// last answer; `same_as_before` and `leans_on_topic` stand down for those.
pub fn asks_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !(rt::truthy(&rt::get(&v_understood, rt::k(K + 66 /* asks */))?) || rt::truthy(rt::k(K + 25)))) {
        return Ok(V::Bool(false));
    }
    v_line = { let o923 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o923) { o923 } else { { let o922 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o922) { o922 } else { rt::k(K + 3 /*  */).clone() } } } };
    if rt::truthy(&rt::method(&rt::g(n::G__ASKS_WHAT_I_AM), "match", &[rt::lower(&rt::str(&v_line))?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l924: Vec<V> = Vec::new();
    for x925 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x925;
    if !!rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? { continue; }
    l924.push(v_word.clone());
    }
l924 }))));
}
static SIG_asks_only: rt::Sig = rt::Sig { name: "asks_only", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A sentence from the answer to an earlier subject this line still has a word in common with.
pub fn _earlier_subject_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_skip = a[3].clone();
    let mut v_turns_back = a[4].clone();
    let mut v_records = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_record = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_answer = V::Undef;
    let mut v_chosen = V::Undef;
    v_records = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if !rt::isa(&v_records, &[B::list]) {
        return Ok(V::None);
    }
    v_mine = V::set({ let mut t926 = rt::Set::default();
    for x927 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x927;
    let y926 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t926, y926)?;
    }
t926 });
    v_seen = V::Int(0);
    'l929: for x928 in rt::iter(&rt::b(B::reversed, &[v_records.clone()], &[])?)? {
        v_record = x928;
        if (!rt::isa(&v_record, &[B::dict]) || rt::is(&v_record, &v_skip)) {
            continue 'l929;
        }
        v_asked = rt::str(&{ let o930 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o930) { o930 } else { rt::k(K + 3 /*  */).clone() } });
        if (!rt::truthy(&v_asked) || rt::truthy(&self::already_said(&[v_memory.clone(), rt::get(&v_record, rt::k(K + 40 /* bot */))?, V::Int(3)])?)) {
            continue 'l929;
        }
        if !rt::meets(&v_mine, &V::set({ let mut t931 = rt::Set::default();
        for x932 in rt::iter(&self::keywords(&[v_asked.clone()])?)? {
        let v_word = x932;
        let y931 = self::stem(&[v_word.clone()])?;
        rt::set_put(&mut t931, y931)?;
        }
t931 }))? {
            continue 'l929;
        }
        let z933 = V::Int(1);
        rt::iadd(&mut v_seen, &z933)?;
        if rt::gt(&v_seen, &v_turns_back)? {
            return Ok(V::None);
        }
        v_answer = { let o935 = self::entry_answer(&[v_memory.clone(), v_asked.clone()])?; if rt::truthy(&o935) { o935 } else { rt::str(&{ let o934 = rt::get(&v_record, rt::k(K + 40 /* bot */))?; if rt::truthy(&o934) { o934 } else { rt::k(K + 3 /*  */).clone() } }) } };
        v_chosen = self::_pick_sentence(&[v_line.clone(), v_understood.clone(), v_answer.clone(), v_memory.clone(), V::Bool(true)])?;
        if rt::truthy(&v_chosen) {
            return Ok(v_chosen.clone());
        }
    }
    return Ok(V::None);
}
static SIG__earlier_subject_sentence: rt::Sig = rt::Sig { name: "_earlier_subject_sentence", params: &["line", "understood", "memory", "skip", "turns_back"], positional: 5, vararg: false, kwarg: false };

/// True when this line asks what the conversation is already about, word for word.
pub fn _repeats_the_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_asked = a[1].clone();
    let mut v_wanted = V::Undef;
    let mut v_said = V::Undef;
    v_wanted = V::list({ let mut l936: Vec<V> = Vec::new();
    for x937 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x937;
    l936.push(self::stem(&[v_word.clone()])?);
    }
l936 });
    if !rt::truthy(&v_wanted) {
        return Ok(V::Bool(true));
    }
    v_said = V::list({ let mut l938: Vec<V> = Vec::new();
    for x939 in rt::iter(&self::keywords(&[v_asked.clone()])?)? {
    let v_word = x939;
    l938.push(self::stem(&[v_word.clone()])?);
    }
l938 });
    return Ok(V::Bool(rt::ge(&rt::b(B::sum, &[rt::generator({ let mut l940: Vec<V> = Vec::new();
    for x941 in rt::iter(&v_wanted)? {
    let v_word = x941;
    if !rt::contains(&v_said, &v_word)? { continue; }
    l940.push(V::Int(1));
    }
l940 })], &[])?, &rt::mul(&V::Float(0.6), &V::int(rt::len(&v_wanted)?))?)?));
}
static SIG__repeats_the_question: rt::Sig = rt::Sig { name: "_repeats_the_question", params: &["line", "asked"], positional: 2, vararg: false, kwarg: false };

/// True when this exact wording was one of the bot's last few replies.
pub fn already_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_turns_back = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_turn = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o942 = v_text.clone(); if rt::truthy(&o942) { o942 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(true));
    }
    'l945: for x943 in rt::iter(&rt::slice(&{ let o944 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o944) { o944 } else { V::list(vec![]) } }, &rt::neg(&v_turns_back)?, &V::None, &V::None)?)? {
        v_turn = x943;
        if (rt::isa(&v_turn, &[B::dict]) && rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o946 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o946) { o946 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?, &v_said)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_already_said: rt::Sig = rt::Sig { name: "already_said", params: &["memory", "text", "turns_back"], positional: 3, vararg: false, kwarg: false };

/// True when the line names a thing the answer never mentions.
pub fn _names_something_new(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_answer = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_word = V::Undef;
    v_said = V::set({ let mut t947 = rt::Set::default();
    for x948 in rt::iter(&self::keywords(&[v_answer.clone()])?)? {
    let v_word = x948;
    let y947 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t947, y947)?;
    }
t947 });
    'l950: for x949 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
        v_word = x949;
        if (rt::contains(&rt::g(n::G_STEP_ASK_WORDS), &v_word)? || rt::contains(&v_said, &self::stem(&[v_word.clone()])?)?) {
            continue 'l950;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__names_something_new: rt::Sig = rt::Sig { name: "_names_something_new", params: &["line", "answer"], positional: 2, vararg: false, kwarg: false };

/// True when the line names a thing the topic does not have: "a leg of lamb" after a chicken.
///
/// A word that was already in the answer just given is a detail of the subject, not a new one:
/// "does the vinegar matter" and "what about the yolk" after the poached egg are about the egg.
pub fn _named_a_fresh_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_answer = a[2].clone();
    let mut v_known = V::Undef;
    let mut v_said = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_REQUEST_A_THING), "search", &[rt::str(&{ let o951 = v_text.clone(); if rt::truthy(&o951) { o951 } else { rt::k(K + 3 /*  */).clone() } })], &[])?) {
        return Ok(V::Bool(false));
    }
    v_known = V::set({ let mut t952 = rt::Set::default();
    for x953 in rt::iter(&{ let o954 = rt::get(&{ let o956 = v_record.clone(); if rt::truthy(&o956) { o956 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 21 /* words */))?; if rt::truthy(&o954) { o954 } else { V::list(vec![]) } })? {
    let v_word = x953;
    let y952 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t952, y952)?;
    }
t952 });
    let z957 = V::set({ let mut t958 = rt::Set::default();
    for x959 in rt::iter(&self::words(&[rt::str(&{ let o960 = v_answer.clone(); if rt::truthy(&o960) { o960 } else { rt::k(K + 3 /*  */).clone() } })])?)? {
    let v_word = x959;
    let y958 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t958, y958)?;
    }
t958 });
    rt::ior(&mut v_known, &z957)?;
    v_said = self::words(&[rt::str(&{ let o961 = v_text.clone(); if rt::truthy(&o961) { o961 } else { rt::k(K + 3 /*  */).clone() } })])?;
    'l963: for x962 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_said, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
        let w964 = x962;
        let u964 = rt::unpack(&w964, 2)?;
        v_at = u964[0].clone();
        v_word = u964[1].clone();
        if (rt::contains(&rt::g(n::G_A_THING), &rt::lower(&v_word)?)? && !rt::contains(&v_known, &self::stem(&[rt::index(&v_said, &rt::add(&v_at, &V::Int(1))?)?])?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__named_a_fresh_thing: rt::Sig = rt::Sig { name: "_named_a_fresh_thing", params: &["text", "record", "answer"], positional: 3, vararg: false, kwarg: false };

/// The entry of the thing named after the card was given, when the chat moved to it.
///
/// A follow-up that names nothing of its own ("how long does it last") leans on whatever the chat
/// is on, and the card a follow-up draws on is the entry's answer - which can be several turns
/// old. That card is the answer only while the chat is still on its subject. A statement in
/// between that names a thing of its own, reaches its own entry and was answered as its own
/// subject moves the chat to that thing, even though it was a statement: "we want to try for a
/// baby" ... "my baby has a fever" ... "how long does it last" was handed "Have sex every two or
/// three days rather than saving up.", a clause of the trying-for-a-baby card, as the answer to a
/// question about a child's fever. A wrong fact is the worst reply there is.
///
/// Only while the thing it moved to can answer the line itself: "how much should i pay a plumber"
/// with a fever remark in between is still a question about the plumber, and a subject with no
/// figure of the kind asked for is no better than the card the person was on.
pub fn _the_thing_the_chat_moved_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_whole = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_keep = a[3].clone();
    let mut v_turns = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_at = V::Undef;
    let mut v_index = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_was = V::Undef;
    let mut v_figure = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let _ = rt::import_from(crate::memory::narrow::ID, "SPANS")?;
    let _ = rt::import_from(crate::memory::narrow::ID, "kind_of")?;
    v_turns = V::list({ let mut l965: Vec<V> = Vec::new();
    for x966 in rt::iter(&rt::slice(&{ let o967 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o967) { o967 } else { V::list(vec![]) } }, &rt::neg(&v_keep)?, &V::None, &V::None)?)? {
    let v_turn = x966;
    if !rt::isa(&v_turn, &[B::dict]) { continue; }
    l965.push(v_turn.clone());
    }
l965 });
    v_wanted = rt::slice(&self::words(&[rt::str(&{ let o968 = v_whole.clone(); if rt::truthy(&o968) { o968 } else { rt::k(K + 3 /*  */).clone() } })])?, &V::None, &V::Int(8), &V::None)?;
    v_at = V::None;
    'l970: for x969 in rt::iter(&rt::b(B::enumerate, &[v_turns.clone()], &[])?)? {
        let w971 = x969;
        let u971 = rt::unpack(&w971, 2)?;
        v_index = u971[0].clone();
        v_turn = u971[1].clone();
        if rt::eq(&rt::slice(&self::words(&[rt::str(&{ let o972 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o972) { o972 } else { rt::k(K + 3 /*  */).clone() } })])?, &V::None, &V::Int(8), &V::None)?, &v_wanted) {
            v_at = v_index.clone();
        }
    }
    if rt::is_none(&v_at) {
        return Ok(V::None);
    }
    v_was = self::_entry(&[rt::str(&{ let o973 = rt::get(&rt::index(&v_turns, &v_at)?, rt::k(K + 57 /* user */))?; if rt::truthy(&o973) { o973 } else { rt::k(K + 3 /*  */).clone() } })])?;
    if rt::is_none(&v_was) {
        return Ok(V::None);
    }
    v_figure = rt::get(&rt::g(crate::memory::narrow::n::G_SPANS), &crate::memory::narrow::kind_of(&[v_line.clone()])?)?;
    if rt::is_none(&v_figure) {
        return Ok(V::None);
    }
    'l975: for x974 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_turns, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?], &[])?)? {
        v_turn = x974;
        v_said = rt::str(&{ let o976 = rt::get(&v_turn, rt::k(K + 57 /* user */))?; if rt::truthy(&o976) { o976 } else { rt::k(K + 3 /*  */).clone() } });
        if (!rt::truthy(&v_said) || rt::eq(&self::words(&[v_said.clone()])?, &self::words(&[rt::str(&{ let o977 = v_line.clone(); if rt::truthy(&o977) { o977 } else { rt::k(K + 3 /*  */).clone() } })])?)) {
            continue 'l975;
        }
        if rt::contains(rt::k(K + 153), &rt::get(&v_turn, rt::k(K + 56 /* module */))?)? {
            continue 'l975;
        }
        v_named = self::_entry(&[v_said.clone()])?;
        if (rt::is_none(&v_named) || rt::eq(&v_named, &v_was)) {
            continue 'l975;
        }
        if rt::truthy(&rt::method(&v_figure, "search", &[rt::str(&{ let o978 = rt::b(B::getattr_, &[v_named.clone(), rt::k(K + 111 /* reply */).clone(), rt::k(K + 3 /*  */).clone()], &[])?; if rt::truthy(&o978) { o978 } else { rt::k(K + 3 /*  */).clone() } })], &[])?) {
            return Ok(v_named.clone());
        }
    }
    return Ok(V::None);
}
static SIG__the_thing_the_chat_moved_to: rt::Sig = rt::Sig { name: "_the_thing_the_chat_moved_to", params: &["whole", "line", "memory", "keep"], positional: 4, vararg: false, kwarg: false };

/// True when the chat moved to a thing named in between and got no answer for it.
///
/// "how do I roast a chicken" / "what about a leg of lamb?" (no entry, so a hedge) / "and how
/// long should that take?" is a question about the lamb: the chicken times are a wrong answer
/// rather than a helpful one, so nothing is drawn from the older subject. A line that only says
/// what to do about the thing we are on ("can I fix it myself?") leaves the topic where it was.
pub fn left_for_a_blank(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_turns = V::Undef;
    let mut v_last = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_record = V::Undef;
    let mut v_answer = V::Undef;
    v_turns = rt::get(&v_memory, rt::k(K + 19 /* turns */))?;
    if (!rt::isa(&v_turns, &[B::list]) || !rt::truthy(&v_turns) || !rt::isa(&rt::index(&v_turns, &V::Int(-1))?, &[B::dict])) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_turns, &V::Int(-1))?;
    if rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[rt::str(&{ let o980 = rt::get(&v_last, rt::k(K + 57 /* user */))?; if rt::truthy(&o980) { o980 } else { rt::k(K + 3 /*  */).clone() } })])?], &[])?, &rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[rt::str(&{ let o979 = v_line.clone(); if rt::truthy(&o979) { o979 } else { rt::k(K + 3 /*  */).clone() } })])?], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::get(&v_last, rt::k(K + 56 /* module */))?, "answers") {
        return Ok(V::Bool(false));
    }
    v_asked = rt::str(&{ let o981 = rt::get(&v_last, rt::k(K + 57 /* user */))?; if rt::truthy(&o981) { o981 } else { rt::k(K + 3 /*  */).clone() } });
    if !rt::truthy(&self::_a_question(&[v_asked.clone()])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_POINTS_BACK), "search", &[rt::str(&{ let o982 = v_line.clone(); if rt::truthy(&o982) { o982 } else { rt::k(K + 3 /*  */).clone() } })], &[])?) {
        return Ok(V::Bool(false));
    }
    v_record = self::carried_topic(&[v_memory.clone(), v_line.clone()])?;
    v_answer = { let o984 = self::entry_answer(&[v_memory.clone(), rt::str(&{ let o985 = rt::get(&{ let o987 = v_record.clone(); if rt::truthy(&o987) { o987 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o985) { o985 } else { rt::k(K + 3 /*  */).clone() } })])?; if rt::truthy(&o984) { o984 } else { rt::str(&{ let o983 = rt::get(&v_last, rt::k(K + 40 /* bot */))?; if rt::truthy(&o983) { o983 } else { rt::k(K + 3 /*  */).clone() } }) } };
    return Ok(self::_named_a_fresh_thing(&[v_asked.clone(), v_record.clone(), v_answer.clone()])?);
}
static SIG_left_for_a_blank: rt::Sig = rt::Sig { name: "left_for_a_blank", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

pub fn _a_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_A_QUESTION), "search", &[rt::str(&{ let o988 = v_text.clone(); if rt::truthy(&o988) { o988 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)));
}
static SIG__a_question: rt::Sig = rt::Sig { name: "_a_question", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a short question with no subject of its own, after a topic it can lean on.
///
/// "What should I wear" after "I'm going to a wedding next week" is a question about the
/// wedding - the knowledge base has the wedding outfit entry and the line on its own reaches
/// nothing, so it was read as a request for a search. Only a line that reaches no entry by its
/// own words and only while there is a topic to lean on, so "what should I cook" said on its
/// own is still the general question it is.
pub fn bare_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::eq_str(&rt::get(&v_understood, rt::k(K + 33 /* kind */))?, "question")) {
        return Ok(V::Bool(false));
    }
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o990 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o990) { o990 } else { { let o989 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o989) { o989 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?], &[])?;
    if (!rt::truthy(&v_line) || rt::gt(&V::int(rt::len(&rt::split(&v_line)?)?), &rt::g(n::G_BARE_WORDS))? || rt::truthy(&self::is_ack(&[v_line.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_BARE_ASK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::is_none(&self::carried_topic(&[v_memory.clone(), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::follows_on(&[v_understood.clone(), v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_THEMSELVES), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::is_none(&self::_entry(&[v_line.clone()])?)));
}
static SIG_bare_question: rt::Sig = rt::Sig { name: "bare_question", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when no turn since this topic's has put the chat on the bot instead.
pub fn _still_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_index = rt::get(&v_record, rt::k(K + 18 /* turn */))?;
    v_turns = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::None };
    if (!rt::isa(&v_index, &[B::int]) || !rt::isa(&v_turns, &[B::list])) {
        return Ok(V::Bool(true));
    }
    let _ = rt::import_from(crate::understanding::ID, "understand")?;
    'l992: for x991 in rt::iter(&rt::slice(&v_turns, &rt::add(&v_index, &V::Int(1))?, &V::None, &V::None)?)? {
        v_turn = x991;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l992;
        }
        v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o993 = rt::get(&v_turn, rt::k(K + 57 /* user */))?; if rt::truthy(&o993) { o993 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
        if (!rt::truthy(&v_said) || rt::truthy(&self::is_ack(&[v_said.clone()])?) || rt::contains(&rt::g(n::G_GREET), &v_said)?) {
            continue 'l992;
        }
        if rt::eq_str(&rt::str(&{ let o994 = rt::get(&crate::understanding::understand(&[v_said.clone(), V::None])?, rt::k(K + 155 /* intent */))?; if rt::truthy(&o994) { o994 } else { rt::k(K + 3 /*  */).clone() } }), "smalltalk") {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG__still_the_topic: rt::Sig = rt::Sig { name: "_still_the_topic", params: &["record", "memory"], positional: 2, vararg: false, kwarg: false };

/// The topic this line carries on from: what we were on before it, not the line itself.
///
/// memory_store notes every line, so on a follow-up the current topic can already be this very
/// line (with its words merged in). Reading it back out of memory["topics"] keeps the subject
/// the follow-up left out.
pub fn carried_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_records = V::Undef;
    let mut v_record = V::Undef;
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?;
    v_records = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if rt::isa(&v_records, &[B::list]) {
        'l996: for x995 in rt::iter(&rt::b(B::reversed, &[v_records.clone()], &[])?)? {
            v_record = x995;
            if !rt::isa(&v_record, &[B::dict]) {
                continue 'l996;
            }
            if !rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[{ let o997 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o997) { o997 } else { rt::k(K + 3 /*  */).clone() } }])?], &[])?, &v_line) {
                return Ok({ let o998 = self::_thing_of(&[v_memory.clone(), v_record.clone()])?; if rt::truthy(&o998) { o998 } else { v_record.clone() } });
            }
        }
    }
    return Ok(self::current(&[v_memory.clone()])?);
}
static SIG_carried_topic: rt::Sig = rt::Sig { name: "carried_topic", params: &["memory", "text"], positional: 2, vararg: false, kwarg: false };

/// True when this line carries on the current topic instead of naming its own subject.
pub fn leans_on_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    let mut v_record = V::Undef;
    let mut v_known = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_carried = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_after_a_correction(&[v_memory.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_said = { let o1000 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1000) { o1000 } else { { let o999 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o999) { o999 } else { rt::k(K + 3 /*  */).clone() } } } };
    v_text = crate::memory::filler::without_the_shrug(&[v_said.clone()])?;
    if { let mut r1001 = false;
    'g1001: for x1002 in rt::iter(&rt::g(n::G_PROCEED))? {
    let v_phrase = x1002;
    if rt::contains(&rt::lower(&v_text)?, &v_phrase)? { r1001 = true; break 'g1001; }
    }
r1001 } {
        return Ok(V::Bool(false));
    }
    v_record = self::carried_topic(&[v_memory.clone(), v_text.clone()])?;
    if (rt::is_none(&v_record) || !rt::truthy(&rt::strip(&v_text)?) || rt::truthy(&self::is_ack(&[v_text.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::opens_by_switching(&[v_said.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_DETAIL), "search", &[v_text.clone()], &[])?) {
        v_known = rt::b(B::set, &[{ let o1003 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o1003) { o1003 } else { V::list(vec![]) } }], &[])?;
        v_fresh = V::list({ let mut l1004: Vec<V> = Vec::new();
        for x1005 in rt::iter(&self::keywords(&[v_text.clone()])?)? {
        let v_word = x1005;
        if !!rt::contains(&v_known, &self::stem(&[v_word.clone()])?)? { continue; }
        l1004.push(v_word.clone());
        }
l1004 });
        return Ok(V::Bool((rt::le(&V::int(rt::len(&v_fresh)?), &V::Int(4))? && rt::le(&V::int(rt::len(&self::words(&[v_text.clone()])?)?), &V::Int(14))?)));
    }
    if rt::truthy(&self::follows_on(&[v_understood.clone(), v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_carried = self::carry_the_ask(&[v_text.clone(), { let o1006 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1006) { o1006 } else { rt::k(K + 3 /*  */).clone() } }, v_understood.clone(), v_memory.clone()])?;
    if rt::is_none(&v_carried) {
        return Ok(self::bare_question(&[v_understood.clone(), v_memory.clone()])?);
    }
    return Ok({ let o1007 = self::names_nothing(&[v_text.clone()])?; if rt::truthy(&o1007) { o1007 } else { self::_only_the_topics_own_words(&[v_text.clone(), v_record.clone()])? } });
}
static SIG_leans_on_topic: rt::Sig = rt::Sig { name: "leans_on_topic", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when every content word of the line is a word the topic already carries.
pub fn _only_the_topics_own_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_record = a[1].clone();
    let mut v_known = V::Undef;
    v_known = V::list({ let mut l1008: Vec<V> = Vec::new();
    for x1009 in rt::iter(&{ let o1010 = rt::get(&{ let o1012 = v_record.clone(); if rt::truthy(&o1012) { o1012 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 21 /* words */))?; if rt::truthy(&o1010) { o1010 } else { V::list(vec![]) } })? {
    let v_word = x1009;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1008.push(v_word.clone());
    }
l1008 });
    if !rt::truthy(&v_known) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&V::list({ let mut l1013: Vec<V> = Vec::new();
    for x1014 in rt::iter(&self::_content_words(&[v_text.clone()])?)? {
    let v_word = x1014;
    if !!{ let mut r1015 = false;
    'g1015: for x1016 in rt::iter(&v_known)? {
    let v_said = x1016;
    if rt::truthy(&self::alike(&[v_word.clone(), v_said.clone()])?) { r1015 = true; break 'g1015; }
    }
r1015 } { continue; }
    l1013.push(v_word.clone());
    }
l1013 }))));
}
static SIG__only_the_topics_own_words: rt::Sig = rt::Sig { name: "_only_the_topics_own_words", params: &["text", "record"], positional: 2, vararg: false, kwarg: false };

/// 'and for lunch' read as the last question with lunch in it, or None.
///
/// Only a line that says nothing but the next thing, and only when the line before it asked
/// something with a "for" in it ("what should I have for breakfast"), so an "and for" line
/// after news stays the plain acknowledgement it is.
pub fn next_slot_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_slot = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1018 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1018) { o1018 } else { { let o1017 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1017) { o1017 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?], &[])?;
    v_slot = rt::method(&rt::g(n::G_NEXT_SLOT), "match", &[v_line.clone()], &[])?;
    if (rt::is_none(&v_slot) || rt::eq_str(&rt::get(&v_understood, rt::k(K + 33 /* kind */))?, "question")) {
        return Ok(V::None);
    }
    v_turns = rt::get(&v_memory, rt::k(K + 19 /* turns */))?;
    v_previous = rt::k(K + 3 /*  */).clone();
    if (rt::isa(&v_turns, &[B::list]) && rt::truthy(&v_turns)) {
        v_previous = rt::str(&{ let o1019 = rt::get(&{ let o1021 = rt::index(&v_turns, &V::Int(-1))?; if rt::truthy(&o1021) { o1021 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 57 /* user */))?; if rt::truthy(&o1019) { o1019 } else { rt::k(K + 3 /*  */).clone() } });
    }
    v_asked = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_previous)?)?], &[])?;
    if (!rt::truthy(&v_asked) || rt::is_none(&rt::method(&rt::g(n::G_ASK_WORDS), "search", &[v_asked.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_tail = rt::method(&rt::g(n::G_ASK_SLOT), "search", &[v_asked.clone()], &[])?;
    if rt::is_none(&v_tail) {
        return Ok(V::None);
    }
    v_thing = rt::strip(&rt::method(&v_slot, "group", &[V::Int(1)], &[])?)?;
    if (!rt::truthy(&v_thing) || rt::eq(&v_thing, &rt::strip(&rt::method(&v_tail, "group", &[V::Int(1)], &[])?)?)) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1022 = rt::strip(&rt::add(&rt::add(&rt::slice(&v_asked, &V::None, &rt::method(&v_tail, "start", &[], &[])?, &V::None)?, rt::k(K + 156 /* for  */))?, &v_thing)?)?;
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1022)?;
    let w1023 = rt::index(&v_reading, rt::k(K + 17 /* clean */))?;
    rt::set_index(&v_reading, rt::k(K + 20 /* text */), w1023)?;
    let w1024 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1024)?;
    let w1025 = rt::k(K + 32 /* question */).clone();
    rt::set_index(&v_reading, rt::k(K + 33 /* kind */), w1025)?;
    let w1026 = rt::k(K + 32 /* question */).clone();
    rt::set_index(&v_reading, rt::k(K + 155 /* intent */), w1026)?;
    return Ok(v_reading.clone());
}
static SIG_next_slot_reading: rt::Sig = rt::Sig { name: "next_slot_reading", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when an animal introduction card answers this pair.
///
/// `cat-second-cat` covers a new cat or kitten with an older cat; `cat-dog-intro`
/// covers a cat or kitten with a dog or puppy in either direction.  A rabbit,
/// hamster or bird has no introduction answer yet, and the people-introduction
/// card is not a substitute.
pub fn _introduction_covered(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_new = a[0].clone();
    let mut v_old = a[1].clone();
    let mut v_cats = V::Undef;
    let mut v_dogs = V::Undef;
    v_cats = rt::const_set(rt::k(K + 157), false);
    v_dogs = rt::const_set(rt::k(K + 158), false);
    return Ok({ let o1028 = V::Bool((rt::contains(&v_cats, &v_new)? && rt::eq_str(&v_old, "cat"))); if rt::truthy(&o1028) { o1028 } else { { let o1027 = V::Bool((rt::contains(&v_cats, &v_new)? && rt::contains(&v_dogs, &v_old)?)); if rt::truthy(&o1027) { o1027 } else { V::Bool((rt::contains(&v_dogs, &v_new)? && rt::contains(&v_cats, &v_old)?)) } } } });
}
static SIG__introduction_covered: rt::Sig = rt::Sig { name: "_introduction_covered", params: &["new", "old"], positional: 2, vararg: false, kwarg: false };

/// The full introduction question for "will they get on?" after a second pet.
///
/// A line that asks about the two animals names neither of them, so on its own it reaches
/// no knowledge entry. When the plan names a new pet - or the line that brought it in says
/// it is on its way - and the store has one other pet, the line is about introducing those
/// two: "how do i introduce a new kitten to my older cat". Empty when the line is not that
/// ask, when the store cannot tell which two animals it means, or when no animal card
/// answers that pair, so a line about a child, an unrelated "problem" or a kitten and a
/// rabbit is left alone.
pub fn introduction_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_known = V::Undef;
    let mut v_animals = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_plan = V::Undef;
    let mut v_named = V::Undef;
    let mut v_new = V::Undef;
    let mut v_arriving = V::Undef;
    let mut v_fact = V::Undef;
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_others = V::Undef;
    let mut v_old = V::Undef;
    if (!rt::isa(&v_text, &[B::str]) || !rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&rt::method(&rt::g(n::G_TWO_PETS_ASK), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_known = rt::get(&v_memory, rt::k(K + 57 /* user */))?;
    if !rt::isa(&v_known, &[B::dict]) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_animals = V::list(vec![]);
    'l1031: for x1029 in rt::iter(&{ let o1030 = rt::get(&v_known, rt::k(K + 160 /* pets */))?; if rt::truthy(&o1030) { o1030 } else { rt::k(K + 25).clone() } })? {
        v_pet = x1029;
        v_animal = if rt::isa(&v_pet, &[B::dict]) { rt::get(&v_pet, rt::k(K + 161 /* animal */))? } else { V::None };
        v_animal = rt::lower(&rt::strip(&rt::str(&{ let o1032 = v_animal.clone(); if rt::truthy(&o1032) { o1032 } else { rt::k(K + 3 /*  */).clone() } }))?)?;
        v_animal = rt::method(&rt::g(n::G_PET_ONE), "get", &[v_animal.clone(), v_animal.clone()], &[])?;
        if (rt::truthy(&v_animal) && !rt::contains(&v_animals, &v_animal)?) {
            let _ = rt::method(&v_animals, "append", &[v_animal.clone()], &[])?;
        }
    }
    if !rt::eq(&V::int(rt::len(&v_animals)?), &V::Int(2)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_plan = rt::get(&v_known, rt::k(K + 91 /* plan */))?;
    v_named = if rt::isa(&v_plan, &[B::str]) { rt::method(&rt::g(n::G_PET_WORD), "search", &[v_plan.clone()], &[])? } else { V::None };
    v_new = rt::k(K + 3 /*  */).clone();
    if !rt::is_none(&v_named) {
        v_new = rt::method(&rt::g(n::G_PET_ONE), "get", &[rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?, rt::lower(&rt::method(&v_named, "group", &[V::Int(1)], &[])?)?], &[])?;
    } else {
        v_arriving = V::list(vec![]);
        'l1035: for x1033 in rt::iter(&{ let o1034 = rt::get(&v_memory, rt::k(K + 162 /* facts_log */))?; if rt::truthy(&o1034) { o1034 } else { rt::k(K + 25).clone() } })? {
            v_fact = x1033;
            if (!rt::isa(&v_fact, &[B::dict]) || !rt::eq_str(&rt::get(&v_fact, rt::k(K + 100 /* key */))?, "pet")) {
                continue 'l1035;
            }
            v_said = rt::str(&{ let o1036 = rt::get(&v_fact, rt::k(K + 20 /* text */))?; if rt::truthy(&o1036) { o1036 } else { rt::k(K + 3 /*  */).clone() } });
            v_found = rt::method(&rt::g(n::G_PET_WORD), "search", &[v_said.clone()], &[])?;
            if (rt::is_none(&v_found) || !rt::truthy(&rt::method(&rt::g(n::G_PET_ARRIVING), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_PET_EXISTING), "search", &[v_said.clone()], &[])?)) {
                continue 'l1035;
            }
            v_animal = rt::method(&rt::g(n::G_PET_ONE), "get", &[rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?, rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?], &[])?;
            if !rt::contains(&v_arriving, &v_animal)? {
                let _ = rt::method(&v_arriving, "append", &[v_animal.clone()], &[])?;
            }
        }
        if rt::eq(&V::int(rt::len(&v_arriving)?), &V::Int(1)) {
            v_new = rt::index(&v_arriving, &V::Int(0))?;
        }
    }
    if !rt::truthy(&v_new) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_others = V::list({ let mut l1037: Vec<V> = Vec::new();
    for x1038 in rt::iter(&v_animals)? {
    let v_animal = x1038;
    if !!rt::eq(&v_animal, &v_new) { continue; }
    l1037.push(v_animal.clone());
    }
l1037 });
    if !rt::eq(&V::int(rt::len(&v_others)?), &V::Int(1)) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_old = rt::index(&v_others, &V::Int(0))?;
    if !rt::truthy(&self::_introduction_covered(&[v_new.clone(), v_old.clone()])?) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(rt::rem(rt::k(K + 164 /* how do i introduce a new %s to my older %s */), &V::tuple(vec![v_new.clone(), v_old.clone()]))?);
}
static SIG_introduction_question: rt::Sig = rt::Sig { name: "introduction_question", params: &["text", "memory"], positional: 2, vararg: false, kwarg: false };

/// True for a line that only asks about the weather, naming nothing else of its own.
///
/// "what's the weather like", "how hot will it be", "will it rain this week" are all of them
/// asks with no subject: on their own they are a question about the meaning of the words, and
/// the knowledge base has no numbers to give. A line that names something else is not this.
pub fn the_weather_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    v_line = rt::str(&{ let o1040 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1040) { o1040 } else { { let o1039 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1039) { o1039 } else { rt::k(K + 3 /*  */).clone() } } } });
    v_said = self::words(&[v_line.clone()])?;
    if !{ let mut r1041 = false;
    'g1041: for x1042 in rt::iter(&v_said)? {
    let v_word = x1042;
    if rt::contains(&rt::g(n::G_WEATHER_WORDS), &v_word)? { r1041 = true; break 'g1041; }
    }
r1041 } {
        return Ok(V::Bool(false));
    }
    if (rt::is_none(&rt::method(&rt::g(n::G_ASK_CUE), "search", &[rt::lower(&v_line)?], &[])?) && rt::is_none(&rt::method(&rt::g(n::G_WEATHER_ASKS), "search", &[rt::lower(&v_line)?], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r1043 = true;
    'g1043: for x1044 in rt::iter(&v_said)? {
    let v_word = x1044;
    if !(rt::contains(&rt::g(n::G_WEATHER_WORDS), &v_word)? || rt::contains(&rt::g(n::G_WEATHER_NOISE), &v_word)?) { r1043 = false; break 'g1043; }
    }
r1043 }));
}
static SIG_the_weather_ask: rt::Sig = rt::Sig { name: "the_weather_ask", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The place and the month a line names, as the knowledge base spells them, or (None, None).
///
/// Only the places it has climate figures for are read, so the answer that follows can always
/// be given: a place it knows nothing about is left to the hedge it gets today.
pub fn the_place_and_month(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    let mut v_month = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1045 = v_text.clone(); if rt::truthy(&o1045) { o1045 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if !rt::truthy(&v_low) {
        return Ok(rt::k(K + 92).clone());
    }
    let _ = rt::import_from(crate::knowledge::travel::ID, "CITY_CLIMATE")?;
    'l1047: for x1046 in rt::iter(&rt::b(B::sorted, &[rt::g(crate::knowledge::travel::n::G_CITY_CLIMATE)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x1046;
        if rt::is_none(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 165 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 166 /* (?![a-z]) */))?, v_low.clone()], &[])?) {
            continue 'l1047;
        }
        v_month = 'n1048: {         for x1049 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_MONTH_NAMES)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        let v_word = x1049;
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(rt::k(K + 165 /* (?<![a-z]) */), &v_word)?, v_low.clone()], &[])?) { continue; }
        break 'n1048 v_word.clone();
        }
V::None };
        return Ok(V::tuple(vec![v_name.clone(), v_month.clone()]));
    }
    return Ok(rt::k(K + 92).clone());
}
static SIG_the_place_and_month: rt::Sig = rt::Sig { name: "the_place_and_month", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The period a line names, as it is spelled there, or "".
///
/// "may" is a month and also the verb, so the word has to be standing where a period stands:
/// after a preposition ("in may"), after "next"/"this", or at the end of the line. A month
/// named anywhere else ("i may go to spain") is not a period.
pub fn _the_period_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    let mut v_found = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1050 = v_text.clone(); if rt::truthy(&o1050) { o1050 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    'l1052: for x1051 in rt::iter(&rt::b(B::sorted, &[rt::bit_or(&rt::g(n::G_MONTH_NAMES), &rt::g(n::G_SEASONS))?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x1051;
        'l1054: for x1053 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 165 /* (?<![a-z]) */), &v_name)?, rt::k(K + 166 /* (?![a-z]) */))?, v_low.clone()], &[])?)? {
            v_found = x1053;
            v_before = rt::split(&rt::slice(&v_low, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?;
            v_after = rt::method(&rt::slice(&v_low, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 167 /*  ?!., */).clone()], &[])?;
            if (!rt::truthy(&v_before) || rt::contains(rt::k(K + 168), &rt::index(&v_before, &V::Int(-1))?)?) {
                return Ok(rt::method(&v_found, "group", &[V::Int(0)], &[])?);
            }
            if (!rt::contains(rt::k(K + 169), &v_name)? || !rt::truthy(&v_after)) {
                return Ok(rt::method(&v_found, "group", &[V::Int(0)], &[])?);
            }
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_period_in: rt::Sig = rt::Sig { name: "_the_period_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a line that names a period and nothing else of its own.
pub fn _a_period_and_nothing_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::words(&[v_line.clone()])?;
    if !rt::truthy(&self::_the_period_in(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r1055 = true;
    'g1055: for x1056 in rt::iter(&v_said)? {
    let v_word = x1056;
    if !(rt::contains(&rt::g(n::G_PERIOD_ONLY), &v_word)? || rt::contains(&rt::g(n::G_MONTH_NAMES), &v_word)? || rt::contains(&rt::g(n::G_SEASONS), &v_word)?) { r1055 = false; break 'g1055; }
    }
r1055 }));
}
static SIG__a_period_and_nothing_else: rt::Sig = rt::Sig { name: "_a_period_and_nothing_else", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The question on the table asked again about a new month or season, or None.
///
/// "whats the weather like in rome in may" then "and in october" is the same question about
/// October, which the knowledge base has: asked as it came in, the month is the only subject
/// and the line gets the storing turn's nod. The old period is swapped for the new one in the
/// question the chat is on, so every phrasing of "and in <month>" reaches the same answer, and a
/// line that brings anything else ("whats the weather like in october in cornwall") is not this.
pub fn the_period_they_ask_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_period = V::Undef;
    let mut v_record = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_was = V::Undef;
    let mut v_place = V::Undef;
    v_line = rt::str(&{ let o1058 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1058) { o1058 } else { { let o1057 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1057) { o1057 } else { rt::k(K + 3 /*  */).clone() } } } });
    if !rt::truthy(&self::_a_period_and_nothing_else(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_period = self::_the_period_in(&[v_line.clone()])?;
    v_record = self::carried_topic(&[v_memory.clone(), v_line.clone()])?;
    v_asked = rt::str(&{ let o1059 = rt::get(&{ let o1061 = v_record.clone(); if rt::truthy(&o1061) { o1061 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o1059) { o1059 } else { rt::k(K + 3 /*  */).clone() } });
    v_was = self::_the_period_in(&[v_asked.clone()])?;
    if rt::eq(&v_was, &v_period) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_was) {
        if !rt::truthy(&self::_the_answer_was_about_the_weather(&[v_memory.clone()])?) {
            return Ok(V::None);
        }
        v_place = self::_the_place_the_chat_is_on(&[v_line.clone(), v_memory.clone()])?;
        if rt::is_none(&v_place) {
            return Ok(V::None);
        }
        return Ok({ let mut s1062 = String::new(); s1062.push_str("what is the weather like in "); rt::push_str(&mut s1062, &v_place); s1062.push_str(" in "); rt::push_str(&mut s1062, &v_period); V::from(s1062) });
    }
    if (rt::is_none(&rt::method(&rt::g(n::G_ASK_CUE), "search", &[rt::lower(&v_asked)?], &[])?) && rt::is_none(&rt::method(&rt::g(n::G_WEATHER_ASKS), "search", &[rt::lower(&v_asked)?], &[])?)) {
        return Ok(V::None);
    }
    return Ok(self::_with_the_period(&[v_asked.clone(), v_was.clone(), v_period.clone()])?);
}
static SIG_the_period_they_ask_about: rt::Sig = rt::Sig { name: "the_period_they_ask_about", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// True when the last thing the bot said was about the weather.
pub fn _the_answer_was_about_the_weather(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    'l1065: for x1063 in rt::iter(&rt::b(B::reversed, &[{ let o1064 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o1064) { o1064 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x1063;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l1065;
        }
        v_said = rt::str(&{ let o1066 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o1066) { o1066 } else { rt::k(K + 3 /*  */).clone() } });
        if !rt::truthy(&rt::strip(&v_said)?) {
            continue 'l1065;
        }
        return Ok(V::Bool(rt::meets(&rt::g(n::G_WEATHER_WORDS), &rt::b(B::set, &[self::words(&[v_said.clone()])?], &[])?)?));
    }
    return Ok(V::Bool(false));
}
static SIG__the_answer_was_about_the_weather: rt::Sig = rt::Sig { name: "_the_answer_was_about_the_weather", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The place the chat is still on, from the trip the person stated, or None.
///
/// The newest line that names a place is the one read, so a trip said later is the trip, and a
/// line with no place ends the search: the chat has moved to something the climate cannot
/// answer. A trip already taken is not one to give a forecast for.
pub fn _the_place_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_said = V::Undef;
    let mut v_place = V::Undef;
    let mut v__month = V::Undef;
    v_mine = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_line.clone()])?], &[])?;
    'l1068: for x1067 in rt::iter(&self::_the_lines_said(&[v_memory.clone()])?)? {
        v_said = x1067;
        if rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_said.clone()])?], &[])?, &v_mine) {
            continue 'l1068;
        }
        if rt::truthy(&self::the_weather_ask(&[{ let mut d1069 = rt::Dict::default();
rt::dict_put(&mut d1069, rt::k(K + 17 /* clean */).clone(), v_said.clone())?;
rt::dict_put(&mut d1069, rt::k(K + 20 /* text */).clone(), v_said.clone())?;
V::dict(d1069) }])?) {
            continue 'l1068;
        }
        if rt::truthy(&self::_a_period_and_nothing_else(&[v_said.clone()])?) {
            continue 'l1068;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_TRIP_TAKEN), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_said))?)?], &[])?], &[])?) {
            return Ok(V::None);
        }
        let w1070 = self::the_place_and_month(&[v_said.clone()])?;
        let u1070 = rt::unpack(&w1070, 2)?;
        v_place = u1070[0].clone();
        v__month = u1070[1].clone();
        if !rt::is_none(&v_place) {
            return Ok(v_place.clone());
        }
        return Ok(V::None);
    }
    return Ok(V::None);
}
static SIG__the_place_the_chat_is_on: rt::Sig = rt::Sig { name: "_the_place_the_chat_is_on", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The earlier question with its period swapped for the one this line names.
pub fn _with_the_period(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_was = a[1].clone();
    let mut v_now = a[2].clone();
    let mut v_out = V::Undef;
    v_out = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 165 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_was.clone()], &[])?)?, rt::k(K + 166 /* (?![a-z]) */))?, v_now.clone(), v_asked.clone()], &[("count", V::Int(1))])?;
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_out)?)?], &[])?);
}
static SIG__with_the_period: rt::Sig = rt::Sig { name: "_with_the_period", params: &["asked", "was", "now"], positional: 3, vararg: false, kwarg: false };

/// The meal a line names, or "".
pub fn _the_meal_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_name = V::Undef;
    v_low = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1071 = v_text.clone(); if rt::truthy(&o1071) { o1071 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    'l1073: for x1072 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_MEAL_NAMES)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_name = x1072;
        if rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 165 /* (?<![a-z]) */), &v_name)?, rt::k(K + 166 /* (?![a-z]) */))?, v_low.clone()], &[])?) {
            return Ok(v_name.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_meal_in: rt::Sig = rt::Sig { name: "_the_meal_in", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for a line that names a meal and nothing else of its own.
pub fn _a_meal_and_nothing_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::words(&[v_line.clone()])?;
    if !rt::truthy(&self::_the_meal_in(&[v_line.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r1074 = true;
    'g1074: for x1075 in rt::iter(&v_said)? {
    let v_word = x1075;
    if !(rt::contains(&rt::g(n::G_MEAL_ONLY), &v_word)? || rt::contains(&rt::g(n::G_MEAL_NAMES), &v_word)?) { r1074 = false; break 'g1074; }
    }
r1074 }));
}
static SIG__a_meal_and_nothing_else: rt::Sig = rt::Sig { name: "_a_meal_and_nothing_else", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The question on the table asked again about another meal, or None.
///
/// "what can i have for breakfast" then "and for lunch" is the same question about lunch, which
/// the knowledge base answers; asked as it came in, the line names no subject of its own and
/// comes back as the breakfast answer again. The meal is swapped in the question the chat is on,
/// so "and for lunch", "what about dinner" and "and tea instead" all reach their own answer.
pub fn the_meal_they_ask_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_meal = V::Undef;
    let mut v_record = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_was = V::Undef;
    v_line = rt::str(&{ let o1077 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1077) { o1077 } else { { let o1076 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1076) { o1076 } else { rt::k(K + 3 /*  */).clone() } } } });
    if !rt::truthy(&self::_a_meal_and_nothing_else(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_meal = self::_the_meal_in(&[v_line.clone()])?;
    v_record = self::carried_topic(&[v_memory.clone(), v_line.clone()])?;
    v_asked = rt::str(&{ let o1078 = rt::get(&{ let o1080 = v_record.clone(); if rt::truthy(&o1080) { o1080 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o1078) { o1078 } else { rt::k(K + 3 /*  */).clone() } });
    v_was = self::_the_meal_in(&[v_asked.clone()])?;
    if !rt::truthy(&v_was) {
        if !rt::truthy(&rt::method(&rt::g(n::G_OPENS_A_FOLLOW_UP), "match", &[v_line.clone()], &[])?) {
            return Ok(V::None);
        }
        return Ok(rt::add(rt::k(K + 170 /* what can i have for  */), &v_meal)?);
    }
    if rt::eq(&v_was, &v_meal) {
        return Ok(V::None);
    }
    if rt::is_none(&rt::method(&rt::g(n::G_ASK_CUE), "search", &[rt::lower(&v_asked)?], &[])?) {
        return Ok(V::None);
    }
    return Ok(self::_with_the_meal(&[v_asked.clone(), v_was.clone(), v_meal.clone()])?);
}
static SIG_the_meal_they_ask_about: rt::Sig = rt::Sig { name: "the_meal_they_ask_about", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The line read again with the meal it names in it, as a reading, or None.
///
/// The reading is built here rather than in the caller so the answer modules can use it before
/// they search the earlier line: searched as it stands, "and for lunch" reaches the answer about
/// the meal before it.
pub fn meal_follow_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_meal = V::Undef;
    let mut v_reading = V::Undef;
    v_meal = self::the_meal_they_ask_about(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_meal) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1081 = v_meal.clone();
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1081)?;
    let w1082 = self::words(&[v_meal.clone()])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1082)?;
    if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
        let w1083 = v_meal.clone();
        rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1083)?;
    }
    return Ok(v_reading.clone());
}
static SIG_meal_follow_up: rt::Sig = rt::Sig { name: "meal_follow_up", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The earlier question with its meal swapped for the one this line names.
pub fn _with_the_meal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_asked = a[0].clone();
    let mut v_was = a[1].clone();
    let mut v_now = a[2].clone();
    let mut v_out = V::Undef;
    v_out = rt::b(B::re_sub, &[rt::add(&rt::add(rt::k(K + 165 /* (?<![a-z]) */), &rt::b(B::re_escape, &[v_was.clone()], &[])?)?, rt::k(K + 166 /* (?![a-z]) */))?, v_now.clone(), v_asked.clone()], &[("count", V::Int(1))])?;
    return Ok(rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_out)?)?], &[])?);
}
static SIG__with_the_meal: rt::Sig = rt::Sig { name: "_with_the_meal", params: &["asked", "was", "now"], positional: 3, vararg: false, kwarg: false };

/// The trip's climate question, when a weather follow-up can be answered with it, or None.
///
/// "what's the weather like" and "how hot will it be" after "we are going to lisbon in june"
/// are the Lisbon-in-June averages, which the knowledge base has; asked on their own they get
/// the meaning of the word weather. The line is asked again with the trip's place and month in
/// it, so every phrasing of the same question gets the same answer, and a line that names its
/// own place is left alone (it already reaches the entry).
pub fn the_weather_of_the_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_place = V::Undef;
    let mut v_month = V::Undef;
    if !rt::truthy(&self::the_weather_ask(&[v_understood.clone()])?) {
        return Ok(V::None);
    }
    v_line = rt::str(&{ let o1085 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1085) { o1085 } else { { let o1084 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1084) { o1084 } else { rt::k(K + 3 /*  */).clone() } } } });
    let w1086 = self::the_place_and_month(&[v_line.clone()])?;
    let u1086 = rt::unpack(&w1086, 2)?;
    v_place = u1086[0].clone();
    v_month = u1086[1].clone();
    if !rt::is_none(&v_place) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_NOW_AND_HERE), "search", &[rt::lower(&v_line)?], &[])?) {
        return Ok(V::None);
    }
    let w1087 = self::the_place_and_month(&[self::_the_trip_said(&[v_line.clone(), v_memory.clone()])?])?;
    let u1087 = rt::unpack(&w1087, 2)?;
    v_place = u1087[0].clone();
    v_month = u1087[1].clone();
    if (rt::is_none(&v_place) || rt::is_none(&v_month)) {
        return Ok(V::None);
    }
    return Ok({ let mut s1088 = String::new(); s1088.push_str("what is the weather like in "); rt::push_str(&mut s1088, &v_place); s1088.push_str(" in "); rt::push_str(&mut s1088, &v_month); V::from(s1088) });
}
static SIG_the_weather_of_the_trip: rt::Sig = rt::Sig { name: "the_weather_of_the_trip", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The trip the chat is on, when it names a place and a month, or "".
///
/// Only the turn the chat is actually on is read back. A weather ask is the same question asked
/// again ("whats the weather like", then "will we need a coat"), so those are skipped; the first
/// turn that is about something else is what the chat is on, and the figures come from it or not
/// at all. A trip the chat has left - "we are going to lisbon in june", then "my boiler is
/// broken" - is not the trip, and its climate is not an answer to a question about the boiler.
pub fn _the_trip_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_mine = V::Undef;
    let mut v_said = V::Undef;
    let mut v_place = V::Undef;
    let mut v_month = V::Undef;
    v_mine = rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_line.clone()])?], &[])?;
    'l1090: for x1089 in rt::iter(&self::_the_lines_said(&[v_memory.clone()])?)? {
        v_said = x1089;
        if rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_said.clone()])?], &[])?, &v_mine) {
            continue 'l1090;
        }
        if rt::truthy(&self::the_weather_ask(&[{ let mut d1091 = rt::Dict::default();
rt::dict_put(&mut d1091, rt::k(K + 17 /* clean */).clone(), v_said.clone())?;
rt::dict_put(&mut d1091, rt::k(K + 20 /* text */).clone(), v_said.clone())?;
V::dict(d1091) }])?) {
            continue 'l1090;
        }
        let w1092 = self::the_place_and_month(&[v_said.clone()])?;
        let u1092 = rt::unpack(&w1092, 2)?;
        v_place = u1092[0].clone();
        v_month = u1092[1].clone();
        if (rt::is_none(&v_place) || rt::is_none(&v_month)) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        if rt::truthy(&rt::method(&rt::g(n::G_A_TRIP_TAKEN), "search", &[rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?], &[])?) {
            return Ok(rt::k(K + 3 /*  */).clone());
        }
        return Ok(v_said.clone());
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_trip_said: rt::Sig = rt::Sig { name: "_the_trip_said", params: &["line", "memory"], positional: 2, vararg: false, kwarg: false };

/// The lines the person has said, newest first.
pub fn _the_lines_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    if !rt::isa(&v_memory, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_out = V::list(vec![]);
    'l1095: for x1093 in rt::iter(&rt::b(B::reversed, &[{ let o1094 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o1094) { o1094 } else { V::list(vec![]) } }], &[])?)? {
        v_turn = x1093;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::str(&{ let o1096 = rt::get(&{ let o1098 = v_turn.clone(); if rt::truthy(&o1098) { o1098 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 57 /* user */))?; if rt::truthy(&o1096) { o1096 } else { rt::k(K + 3 /*  */).clone() } }) } else { rt::k(K + 3 /*  */).clone() };
        if rt::truthy(&rt::strip(&v_said)?) {
            let _ = rt::method(&v_out, "append", &[v_said.clone()], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_lines_said: rt::Sig = rt::Sig { name: "_the_lines_said", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// True when the pronoun in the line is a hole for a subject of its own, not a pointer.
pub fn a_placeholder_pronoun(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::str(&{ let o1099 = v_line.clone(); if rt::truthy(&o1099) { o1099 } else { rt::k(K + 3 /*  */).clone() } });
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_PLACEHOLDER_PRONOUN), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_NEW_ONE), "search", &[v_text.clone()], &[])?))));
}
static SIG_a_placeholder_pronoun: rt::Sig = rt::Sig { name: "a_placeholder_pronoun", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The reading with the thing a pronoun points at written in front of it, or None.
///
/// "where should i keep it" after "im trying to save money" names nothing the knowledge base
/// can answer, and the answer above it is about tracking spending rather than about where the
/// money goes, so the turn fell to "that was the whole of my answer on it" with the savings
/// entry one word away. The reading has already resolved the pronoun ("money"), so the ask is
/// written the way the knowledge base keys it: "where should i keep my money".
///
/// A last resort, asked only where every other reader has passed: a follow-up that a sentence
/// of the answer above can answer ("what should i get for it", "how long does it need") is
/// answered there and never reaches this, so the thing the store holds cannot take that
/// turn. Only a thing, never a person, and never a word of the asking itself.
pub fn the_ask_about_the_thing_it_points_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&{ let o1101 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1101) { o1101 } else { { let o1100 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1100) { o1100 } else { rt::k(K + 3 /*  */).clone() } } } }))?], &[])?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_THING_ITSELF), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if { let mut r1102 = false;
    'g1102: for x1103 in rt::iter(&rt::g(n::G_PROCEED))? {
    let v_phrase = x1103;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1102 = true; break 'g1102; }
    }
r1102 } {
        return Ok(V::None);
    }
    if { let mut r1104 = false;
    'g1104: for x1105 in rt::iter(&rt::g(n::G_IT_IS_PART_OF_THE_PHRASE))? {
    let v_phrase = x1105;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1104 = true; break 'g1104; }
    }
r1104 } {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_WHAT_IT_COSTS), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    v_ref = if rt::isa(&rt::get(&v_understood, rt::k(K + 114 /* ref */))?, &[B::dict]) { rt::get(&v_understood, rt::k(K + 114 /* ref */))? } else { V::None };
    if (!rt::isa(&v_ref, &[B::dict]) || !rt::eq_str(&rt::get(&v_ref, rt::k(K + 33 /* kind */))?, "thing")) {
        return Ok(V::None);
    }
    v_thing = { let o1106 = rt::get(&v_ref, rt::k(K + 39 /* it */))?; if rt::truthy(&o1106) { o1106 } else { rt::get(&v_ref, rt::k(K + 172 /* that */))? } };
    if !rt::isa(&v_thing, &[B::str]) {
        return Ok(V::None);
    }
    v_thing = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&v_thing)?], &[])?;
    if (!rt::truthy(&v_thing) || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(3))? || rt::contains(rt::k(K + 173), &v_thing)?) {
        return Ok(V::None);
    }
    if rt::contains(&rt::lower(&v_line)?, &v_thing)? {
        return Ok(V::None);
    }
    v_filled = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::method(&rt::g(n::G_THING_ITSELF), "sub", &[rt::add(rt::k(K + 174 /* my  */), &v_thing)?, v_line.clone()], &[("count", V::Int(1))])?)?], &[])?;
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1107 = v_filled.clone();
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1107)?;
    let w1108 = self::words(&[v_filled.clone()])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1108)?;
    return Ok(v_reading.clone());
}
static SIG_the_ask_about_the_thing_it_points_at: rt::Sig = rt::Sig { name: "the_ask_about_the_thing_it_points_at", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line with its pronoun replaced by the thing it stands for, or None.
///
/// "im thinking of getting a dog" / "what about a cat instead" / "how long can they be left
/// alone" is a question about the cat, and the understanding engine says so - the pronoun's
/// slot holds "cat" - but the line itself names no thing, so no entry answered it and the
/// person got a search hedge while the cat-alone row was one entry away. Carrying the topic's
/// words *after* the line ("how long can they be left alone cat instead") reaches nothing: a
/// subject belongs where the pronoun was, not a word on the end.
///
/// Every pointer the reading has filled is tried in the slot it stands in, and the entry that
/// comes back has to be keyed on the thing itself, so a fill that lands on an answer about
/// something else is left alone. A line that already reaches an entry keeps it: the fill is
/// only for a follow-up that names nothing the knowledge base knows.
pub fn the_pronoun_written_as_what_it_stands_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_last = V::Undef;
    let mut v_record = V::Undef;
    let mut v_topic_entry = V::Undef;
    let mut v_topic_domain = V::Undef;
    let mut v_word = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&{ let o1110 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1110) { o1110 } else { { let o1109 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1109) { o1109 } else { rt::k(K + 3 /*  */).clone() } } } }))?], &[])?;
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    v_ref = if rt::isa(&rt::get(&v_understood, rt::k(K + 114 /* ref */))?, &[B::dict]) { rt::get(&v_understood, rt::k(K + 114 /* ref */))? } else { V::None };
    if !rt::isa(&v_ref, &[B::dict]) {
        return Ok(V::None);
    }
    if !rt::eq_str(&rt::get(&v_understood, rt::k(K + 33 /* kind */))?, "question") {
        return Ok(V::None);
    }
    if { let mut r1111 = false;
    'g1111: for x1112 in rt::iter(&rt::g(n::G_PROCEED))? {
    let v_phrase = x1112;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1111 = true; break 'g1111; }
    }
r1111 } {
        return Ok(V::None);
    }
    if { let mut r1113 = false;
    'g1113: for x1114 in rt::iter(&rt::g(n::G_IT_IS_PART_OF_THE_PHRASE))? {
    let v_phrase = x1114;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1113 = true; break 'g1113; }
    }
r1113 } {
        return Ok(V::None);
    }
    if !rt::is_none(&self::_entry(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_last = if rt::isa(&rt::get(&v_memory, rt::k(K + 106 /* last_answer */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 106 /* last_answer */))? } else { V::dict(rt::Dict::default()) };
    v_record = self::carried_topic(&[v_memory.clone(), v_line.clone()])?;
    v_topic_entry = if rt::truthy(&v_record) { self::_entry(&[rt::str(&{ let o1116 = rt::get(&{ let o1118 = v_record.clone(); if rt::truthy(&o1118) { o1118 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o1116) { o1116 } else { rt::k(K + 3 /*  */).clone() } })])? } else { V::None };
    v_topic_domain = if !rt::is_none(&v_topic_entry) { rt::b(B::getattr_, &[v_topic_entry.clone(), rt::k(K + 175 /* domain */).clone(), V::None], &[])? } else { V::None };
    'l1120: for x1119 in rt::iter(&rt::g(n::G_POINTING_WORDS))? {
        v_word = x1119;
        v_thing = rt::get(&v_ref, &v_word)?;
        if !rt::isa(&v_thing, &[B::str]) {
            continue 'l1120;
        }
        v_thing = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&v_thing)?], &[])?;
        if (!rt::truthy(&v_thing) || rt::contains(rt::k(K + 176), &rt::lower(&v_thing)?)?) {
            continue 'l1120;
        }
        if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 177 /* \\b%s\\b */), &rt::b(B::re_escape, &[rt::lower(&v_thing)?], &[])?)?, rt::lower(&v_line)?], &[])?) {
            continue 'l1120;
        }
        if !rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 177 /* \\b%s\\b */), &v_word)?, v_line.clone(), V::Int(2)], &[])?) {
            continue 'l1120;
        }
        'l1122: for x1121 in rt::iter(&self::_the_thing_with_a_determiner(&[v_thing.clone()])?)? {
            v_phrase = x1121;
            v_filled = rt::b(B::re_sub, &[rt::rem(rt::k(K + 177 /* \\b%s\\b */), &v_word)?, v_phrase.clone(), v_line.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
            v_filled = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_filled)?)?], &[])?;
            v_entry = self::_entry(&[v_filled.clone()])?;
            if rt::is_none(&v_entry) {
                continue 'l1122;
            }
            if !rt::truthy(&self::_the_entry_is_about_the_thing(&[v_entry.clone(), rt::lower(&rt::index(&rt::split(&v_thing)?, &V::Int(-1))?)?])?) {
                continue 'l1122;
            }
            if !rt::truthy(&self::_the_entry_answers_the_ask(&[v_entry.clone(), v_filled.clone()])?) {
                continue 'l1122;
            }
            if (rt::truthy(&v_topic_domain) && !rt::eq(&rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 175 /* domain */).clone(), V::None], &[])?, &v_topic_domain)) {
                continue 'l1122;
            }
            if (rt::truthy(&rt::get(&v_last, rt::k(K + 26 /* id */))?) && rt::eq(&rt::getattr(&v_entry, "id")?, &rt::get(&v_last, rt::k(K + 26 /* id */))?)) {
                continue 'l1122;
            }
            v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
            let w1123 = v_filled.clone();
            rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1123)?;
            let w1124 = self::words(&[v_filled.clone()])?;
            rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1124)?;
            if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
                let w1125 = v_filled.clone();
                rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1125)?;
            }
            return Ok(v_reading.clone());
        }
    }
    return Ok(V::None);
}
static SIG_the_pronoun_written_as_what_it_stands_for: rt::Sig = rt::Sig { name: "the_pronoun_written_as_what_it_stands_for", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ways this thing can be written into a line, the plain one included.
pub fn _the_thing_with_a_determiner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_thing = a[0].clone();
    let mut v_ways = V::Undef;
    let mut v_first = V::Undef;
    let mut v_article = V::Undef;
    v_ways = V::list(vec![]);
    v_first = rt::lower(&rt::index(&rt::split(&v_thing)?, &V::Int(0))?)?;
    if !rt::contains(&rt::g(n::G_WITHOUT_A_DETERMINER), &v_first)? {
        v_article = if rt::contains(rt::k(K + 12 /* aeiou */), &rt::slice(&v_first, &V::None, &V::Int(1), &V::None)?)? { rt::k(K + 178 /* an */).clone() } else { rt::k(K + 179 /* a */).clone() };
        let _ = rt::method(&v_ways, "extend", &[V::list(vec![rt::add(&rt::add(&v_article, rt::k(K + 10 /*   */))?, &v_thing)?, rt::add(rt::k(K + 180 /* the  */), &v_thing)?, rt::add(rt::k(K + 174 /* my  */), &v_thing)?])], &[])?;
    }
    let _ = rt::method(&v_ways, "append", &[v_thing.clone()], &[])?;
    return Ok(v_ways.clone());
}
static SIG__the_thing_with_a_determiner: rt::Sig = rt::Sig { name: "_the_thing_with_a_determiner", params: &["thing"], positional: 1, vararg: false, kwarg: false };

/// A follow-up ask with a pronoun in it, read with the thing the store holds, or None.
///
/// "what should I feed it" after "my cat is called Fish" names nothing the knowledge base can
/// answer: carrying the topic's words gives "what should i feed it cat", which reaches no
/// entry, so the turn fell to a search hedge with the answer one entry away. The store knows
/// what the thing is, so the pronoun takes its place: "what should I feed my cat".
///
/// Only where the filled ask reaches an entry. A pointer is worth filling when there is
/// something at the other end, and a wrong subject is worse than none, so every pointer that
/// does not land exactly on an entry is left for the reply that can answer it honestly.
pub fn the_thing_it_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_last = V::Undef;
    let mut v_last_id = V::Undef;
    let mut v_word = V::Undef;
    let mut v_entry = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o1127 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1127) { o1127 } else { { let o1126 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1126) { o1126 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_ASK_CUE), "search", &[rt::lower(&v_line)?], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_THING_ITSELF), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if { let mut r1128 = false;
    'g1128: for x1129 in rt::iter(&rt::g(n::G_PROCEED))? {
    let v_phrase = x1129;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1128 = true; break 'g1128; }
    }
r1128 } {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_WORTH_DECIDING), "search", &[v_line.clone()], &[])?) || rt::truthy(&self::a_placeholder_pronoun(&[v_line.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_WHAT_IT_COSTS), "search", &[v_line.clone()], &[])?) {
        v_thing = self::the_pet_the_line_before_named(&[v_memory.clone()])?;
        if !rt::truthy(&v_thing) {
            return Ok(V::None);
        }
        v_filled = rt::method(&rt::g(n::G_THING_ITSELF), "sub", &[v_thing.clone(), v_line.clone()], &[("count", V::Int(1))])?;
        if rt::is_none(&self::_entry(&[v_filled.clone()])?) {
            return Ok(V::None);
        }
        v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w1130 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_filled)?)?], &[])?;
        rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1130)?;
        let w1131 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
        rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1131)?;
        return Ok(v_reading.clone());
    }
    if !rt::is_none(&self::_entry(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_last = if rt::isa(&v_memory, &[B::dict]) { rt::get(&v_memory, rt::k(K + 106 /* last_answer */))? } else { V::None };
    v_last_id = if rt::isa(&v_last, &[B::dict]) { rt::get(&v_last, rt::k(K + 26 /* id */))? } else { V::None };
    'l1133: for x1132 in rt::iter(&self::_the_things_the_pronoun_stands_for(&[v_memory.clone(), v_line.clone()])?)? {
        let w1134 = x1132;
        let u1134 = rt::unpack(&w1134, 2)?;
        v_thing = u1134[0].clone();
        v_word = u1134[1].clone();
        v_filled = rt::method(&rt::g(n::G_THING_ITSELF), "sub", &[v_thing.clone(), v_line.clone()], &[("count", V::Int(1))])?;
        v_entry = self::_entry(&[v_filled.clone()])?;
        if rt::is_none(&v_entry) {
            continue 'l1133;
        }
        if !rt::truthy(&self::_the_entry_is_about_the_thing(&[v_entry.clone(), v_word.clone()])?) {
            continue 'l1133;
        }
        if !rt::truthy(&self::_the_entry_answers_the_ask(&[v_entry.clone(), v_filled.clone()])?) {
            continue 'l1133;
        }
        if (rt::truthy(&v_last_id) && rt::eq(&rt::getattr(&v_entry, "id")?, &v_last_id)) {
            continue 'l1133;
        }
        v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w1135 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_filled)?)?], &[])?;
        rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1135)?;
        let w1136 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
        rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1136)?;
        return Ok(v_reading.clone());
    }
    return Ok(V::None);
}
static SIG_the_thing_it_is: rt::Sig = rt::Sig { name: "the_thing_it_is", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// What the pronoun in this line can stand for, the likeliest first, as (phrase, word).
///
/// The animal named on the line before comes first, because that is what "it" means in a pet
/// chat ("how often should I walk it") and it is the word they used. The chat's own subject
/// comes next, because a pronoun in a chat that is not about an animal points at the subject:
/// "im going to lisbon in may" then "is it expensive" is a question about Lisbon, and with only
/// the animal read here the store had nothing to fill and the turn fell to a search hedge
/// while "is lisbon expensive" was answered one entry away.
pub fn _the_things_the_pronoun_stands_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_out = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut v_mine = V::Undef;
    let mut v_word = V::Undef;
    let mut v_phrase = V::Undef;
    v_out = V::list(vec![]);
    v_pet = self::the_pet_the_line_before_named(&[v_memory.clone()])?;
    if rt::truthy(&v_pet) {
        let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_pet.clone(), rt::index(&rt::split(&v_pet)?, &V::Int(-1))?])], &[])?;
    }
    v_record = self::carried_topic(&[v_memory.clone(), v_line.clone()])?;
    v_text = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1137 = rt::get(&{ let o1139 = v_record.clone(); if rt::truthy(&o1139) { o1139 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o1137) { o1137 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&rt::g(n::G_SOMETHING_IS_BROKEN), "search", &[v_text.clone()], &[])?)) {
        return Ok(v_out.clone());
    }
    v_said = rt::add(rt::k(K + 10 /*   */), &v_text)?;
    v_mine = self::_what_they_called_theirs(&[v_said.clone()])?;
    if rt::truthy(&v_mine) {
        return Ok(rt::add(&v_out, &V::list({ let mut l1140: Vec<V> = Vec::new();
        for x1141 in rt::iter(&v_mine)? {
        let v_pair = x1141;
        if !!rt::contains(&v_out, &v_pair)? { continue; }
        l1140.push(v_pair.clone());
        }
l1140 }))?);
    }
    'l1143: for x1142 in rt::iter(&self::key_subject(&[v_text.clone(), v_memory.clone()])?)? {
        v_word = x1142;
        if rt::contains(&self::words(&[v_line.clone()])?, &v_word)? {
            continue 'l1143;
        }
        v_phrase = v_word.clone();
        if (rt::contains(&v_said, &rt::add(rt::k(K + 181 /*  my  */), &v_word)?)? || rt::truthy(&rt::method(&v_text, "startswith", &[rt::add(rt::k(K + 174 /* my  */), &v_word)?], &[])?)) {
            v_phrase = rt::add(rt::k(K + 174 /* my  */), &v_word)?;
        } else {
            if (rt::contains(&v_said, &rt::add(rt::k(K + 108 /*  the  */), &v_word)?)? || rt::truthy(&rt::method(&v_text, "startswith", &[rt::add(rt::k(K + 180 /* the  */), &v_word)?], &[])?)) {
                v_phrase = rt::add(rt::k(K + 180 /* the  */), &v_word)?;
            }
        }
        if !rt::contains(&v_out, &V::tuple(vec![v_phrase.clone(), v_word.clone()]))? {
            let _ = rt::method(&v_out, "append", &[V::tuple(vec![v_phrase.clone(), v_word.clone()])], &[])?;
        }
    }
    return Ok(v_out.clone());
}
static SIG__the_things_the_pronoun_stands_for: rt::Sig = rt::Sig { name: "_the_things_the_pronoun_stands_for", params: &["memory", "line"], positional: 2, vararg: false, kwarg: false };

/// The phrases the chat calls theirs: [("my laptop", "laptop"), ("the boiler", "boiler")].
///
/// Only a thing named as belonging to the person is read here, so a pronoun in a cost ask fills
/// with what they have and not with any noun the line happened to hold. One word only, because
/// "my car failed" is a thing and a verb, and "my car" is the thing.
pub fn _what_they_called_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_word = V::Undef;
    let mut v_pair = V::Undef;
    v_out = V::list(vec![]);
    'l1145: for x1144 in rt::iter(&rt::method(&rt::g(n::G_THEIR_OWN), "findall", &[v_text.clone()], &[])?)? {
        let w1146 = x1144;
        let u1146 = rt::unpack(&w1146, 2)?;
        v_lead = u1146[0].clone();
        v_word = u1146[1].clone();
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))? || rt::contains(&rt::g(n::G__SMALL), &v_word)? || rt::contains(&rt::g(n::G_NOT_THEIR_OWN), &v_word)?) {
            continue 'l1145;
        }
        v_pair = V::tuple(vec![rt::add(&rt::add(&rt::lower(&v_lead)?, rt::k(K + 10 /*   */))?, &v_word)?, v_word.clone()]);
        if !rt::contains(&v_out, &v_pair)? {
            let _ = rt::method(&v_out, "append", &[v_pair.clone()], &[])?;
        }
    }
    return Ok(rt::slice(&v_out, &V::None, &V::Int(3), &V::None)?);
}
static SIG__what_they_called_theirs: rt::Sig = rt::Sig { name: "_what_they_called_theirs", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// Whether what the entry is about is what the ask asked ("is it expensive to run").
pub fn _the_entry_answers_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_line = a[1].clone();
    if (rt::truthy(&rt::method(&rt::str(&rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 26 /* id */).clone(), rt::k(K + 3 /*  */).clone()], &[])?), "endswith", &[rt::k(K + 182 /* running-cost */).clone()], &[])?) || rt::truthy(&rt::method(&rt::str(&rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 26 /* id */).clone(), rt::k(K + 3 /*  */).clone()], &[])?), "endswith", &[rt::k(K + 183 /* running-costs */).clone()], &[])?)) {
        return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_NAMES_THE_RUNNING), "search", &[v_line.clone()], &[])?)));
    }
    return Ok(V::Bool(true));
}
static SIG__the_entry_answers_the_ask: rt::Sig = rt::Sig { name: "_the_entry_answers_the_ask", params: &["entry", "line"], positional: 2, vararg: false, kwarg: false };

/// Whether the entry the filled ask landed on is keyed on the thing itself.
///
/// An ask about what something costs used to be left alone here, because filling the pronoun
/// in the boiler's "how much will it cost" reached the cat's feeding entry - both keys hold
/// "much". The entry itself is the test: the trip budget entry's key names Lisbon, so
/// "is lisbon expensive" is an answer about Lisbon, and a key that does not name the thing is
/// an answer about something else.
pub fn _the_entry_is_about_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_word = a[1].clone();
    return Ok(V::Bool({ let mut r1147 = false;
    'g1147: for x1148 in rt::iter(&rt::getattr(&v_entry, "key")?)? {
    let v_group = x1148;
    if rt::contains(&v_group, &v_word)? { r1147 = true; break 'g1147; }
    }
r1147 }));
}
static SIG__the_entry_is_about_the_thing: rt::Sig = rt::Sig { name: "_the_entry_is_about_the_thing", params: &["entry", "word"], positional: 2, vararg: false, kwarg: false };

/// A bare "will it get better / go away / clear up / heal / last", read as the prognosis of
/// the thing the chat is on, or None.
///
/// A person who has just said they have a cough asks the question a friend answers without being
/// asked twice: will it go away on its own. Nothing in the line names the cough but the pronoun,
/// so the reading reached no entry, and the turn was a search hedge - "That's beyond what I know
/// well, sorry" - with the row that says most coughs settle in two to three weeks one lookup
/// away. The same held for a cold, a verruca, a burn and a sprain, which is the shape of the ask
/// rather than any one topic: the pronoun plus a word of becoming.
///
/// Three things decide whether the row may be handed over, because the prognosis of whatever the
/// pronoun last pointed at is a wrong answer, and worse than the honest hedge:
///
/// * the thing is one word. The ask is built out of what the store keeps as the thing, and the
///   store keeps a phrase when the person described something: "i planted tomatoes in pots" is
///   kept as "planted tomatoe pot", and "the warranty runs out in march" as "warranty run march".
///   Asked as a question, those reached the billiards card ("Cue games are won with the cue
///   ball, not the pot") and the running plan ("Three runs a week is plenty to start"). A
///   condition a prognosis is asked about is named in a word - a cough, a cold, a bruise.
/// * the row is keyed on how long the thing goes on. The ask is written so it reaches that row,
///   and the row it reaches is only the answer when its own key says so: the general card about
///   the thing says what the card the person has just read says, which is how "will it go away"
///   about a verruca came out as a third telling of one fact.
/// * it is not the answer already on the screen.
pub fn the_prognosis_the_line_asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_outcomes = V::Undef;
    let mut v_left = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    let mut v_already = V::Undef;
    let mut v_outcome = V::Undef;
    let mut v_written = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o1150 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1150) { o1150 } else { { let o1149 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1149) { o1149 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_YES_NO), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_WHAT_STANDS_IN), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_said = self::words(&[v_line.clone()])?;
    v_outcomes = V::list({ let mut l1151: Vec<V> = Vec::new();
    for x1152 in rt::iter(&v_said)? {
    let v_word = x1152;
    if !rt::contains(&rt::g(n::G_PROGNOSIS), &v_word)? { continue; }
    l1151.push(rt::index(&rt::g(n::G_PROGNOSIS), &v_word)?);
    }
l1151 });
    if !rt::truthy(&v_outcomes) {
        return Ok(V::None);
    }
    v_left = V::list({ let mut l1153: Vec<V> = Vec::new();
    for x1154 in rt::iter(&v_said)? {
    let v_word = x1154;
    if !(!rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? && !rt::contains(&rt::g(n::G_STANDS_IN), &v_word)? && !rt::contains(&rt::g(n::G_PROGNOSIS), &v_word)? && !rt::contains(&rt::g(n::G_WHAT_IT_IS_LIKE), &v_word)?) { continue; }
    l1153.push(v_word.clone());
    }
l1153 });
    if rt::truthy(&v_left) {
        return Ok(V::None);
    }
    if (rt::isa(&rt::get(&v_memory, rt::k(K + 46 /* person */))?, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 46 /* person */))?)) {
        return Ok(V::None);
    }
    v_thing = self::subject(&[v_memory.clone()])?;
    v_named = if rt::truthy(&v_thing) { self::words(&[v_thing.clone()])? } else { V::list(vec![]) };
    if (!rt::eq(&V::int(rt::len(&v_named)?), &V::Int(1)) || rt::meets(&rt::b(B::set, &[v_named.clone()], &[])?, &rt::g(n::G_WHO))?) {
        return Ok(V::None);
    }
    v_word = rt::index(&v_named, &V::Int(0))?;
    v_already = self::_entry(&[self::topic_text(&[v_memory.clone()])?])?;
    'l1156: for x1155 in rt::iter(&rt::b(B::dict_fromkeys, &[rt::add(&v_outcomes, &V::list(vec![rt::k(K + 184 /* last */).clone(), rt::k(K + 185 /* get better */).clone()]))?], &[])?)? {
        v_outcome = x1155;
        'l1158: for x1157 in rt::iter(&self::_the_thing_as_a_question_names_it(&[v_named.clone()])?)? {
            v_written = x1157;
            if rt::eq_str(&v_outcome, "last") {
                v_ask = rt::add(&rt::add(rt::k(K + 186 /* how long does  */), &v_written)?, rt::k(K + 187 /*  last */))?;
            } else {
                v_ask = rt::add(&rt::add(&rt::add(rt::k(K + 186 /* how long does  */), &v_written)?, rt::k(K + 188 /*  take to  */))?, &v_outcome)?;
            }
            v_entry = self::_entry(&[v_ask.clone()])?;
            if rt::is_none(&v_entry) {
                continue 'l1158;
            }
            if !rt::truthy(&self::_the_entry_is_about_the_thing(&[v_entry.clone(), v_word.clone()])?) {
                continue 'l1158;
            }
            if !rt::truthy(&self::_keyed_on_how_long(&[v_entry.clone()])?) {
                continue 'l1158;
            }
            if (!rt::is_none(&v_already) && rt::eq(&rt::getattr(&v_entry, "key")?, &rt::getattr(&v_already, "key")?)) {
                continue 'l1158;
            }
            v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
            let w1159 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&v_ask)?], &[])?;
            rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1159)?;
            let w1160 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
            rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1160)?;
            if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
                let w1161 = rt::index(&v_reading, rt::k(K + 17 /* clean */))?;
                rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1161)?;
            }
            return Ok(v_reading.clone());
        }
    }
    return Ok(V::None);
}
static SIG_the_prognosis_the_line_asks: rt::Sig = rt::Sig { name: "the_prognosis_the_line_asks", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// Whether the entry the prognosis ask reached is the row about how long the thing goes on.
pub fn _keyed_on_how_long(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    return Ok(V::Bool({ let mut r1162 = false;
    'g1162: for x1163 in rt::iter(&rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 100 /* key */).clone(), rt::k(K + 25).clone()], &[])?)? {
    let v_group = x1163;
    for x1164 in rt::iter(&rt::g(n::G_HOW_LONG_KEY))? {
    let v_phrase = x1164;
    if rt::contains(&v_group, &v_phrase)? { r1162 = true; break 'g1162; }
    }
    }
r1162 }));
}
static SIG__keyed_on_how_long: rt::Sig = rt::Sig { name: "_keyed_on_how_long", params: &["entry"], positional: 1, vararg: false, kwarg: false };

/// The thing as a question of its own would name it: as it was said, then with an article.
///
/// "i have a cough" puts "cough" in the store with no article, and the row is keyed on "how long
/// does a cough last": both are tried, the words they used first.
pub fn _the_thing_as_a_question_names_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_whole = V::Undef;
    v_whole = rt::method(rt::k(K + 10 /*   */), "join", &[v_named.clone()], &[])?;
    if rt::contains(rt::k(K + 189), &rt::index(&v_named, &V::Int(0))?)? {
        return Ok(V::list(vec![v_whole.clone()]));
    }
    return Ok(V::list(vec![v_whole.clone(), rt::add(rt::k(K + 190 /* a  */), &v_whole)?, rt::add(rt::k(K + 180 /* the  */), &v_whole)?]));
}
static SIG__the_thing_as_a_question_names_it: rt::Sig = rt::Sig { name: "_the_thing_as_a_question_names_it", params: &["named"], positional: 1, vararg: false, kwarg: false };

/// A bare yes/no about what the thing in hand is like, read with that thing in it, or None.
///
/// "is it expensive" after a trip to Rome is the cost question about Rome: the store knows the
/// chat is about Rome, and the knowledge base answers "is rome expensive" with the price row.
/// Filling the pronoun is what turns a follow-up the bot could only repeat itself over into the
/// question the person asked.
///
/// Only where the filled ask reaches a different entry than the answer already given: when the
/// pronoun's place is filled and the same entry comes back, the answer would be the one they
/// have just read, which is what this is here to stop. A wrong subject is worse than none, so
/// every fill that does not land on another entry is left to the reply that can answer honestly.
pub fn the_property_of_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_left = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_item = V::Undef;
    let mut v_already = V::Undef;
    let mut v_looked = V::Undef;
    let mut v_fallback = V::Undef;
    let mut v_money = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_found = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o1166 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1166) { o1166 } else { { let o1165 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1165) { o1165 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_YES_NO), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_WHAT_STANDS_IN), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_said = rt::b(B::set, &[self::words(&[v_line.clone()])?], &[])?;
    if !rt::meets(&v_said, &rt::g(n::G_WHAT_IT_IS_LIKE))? {
        return Ok(V::None);
    }
    v_left = V::list({ let mut l1167: Vec<V> = Vec::new();
    for x1168 in rt::iter(&self::words(&[v_line.clone()])?)? {
    let v_w = x1168;
    if !(!rt::contains(&rt::g(n::G_WHAT_IT_IS_LIKE), &v_w)? && !rt::contains(&rt::g(n::G_STOPWORDS), &v_w)? && !rt::contains(&rt::g(n::G_STANDS_IN), &v_w)?) { continue; }
    l1167.push(v_w.clone());
    }
l1167 });
    if rt::truthy(&v_left) {
        return Ok(V::None);
    }
    if (rt::isa(&rt::get(&v_memory, rt::k(K + 46 /* person */))?, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 46 /* person */))?)) {
        return Ok(V::None);
    }
    v_thing = self::subject(&[v_memory.clone()])?;
    if (!rt::truthy(&v_thing) || rt::meets(&rt::b(B::set, &[self::words(&[v_thing.clone()])?], &[])?, &rt::g(n::G_WHO))?) {
        return Ok(V::None);
    }
    v_item = V::None;
    v_already = V::None;
    v_looked = V::Int(0);
    v_fallback = V::None;
    v_money = V::Bool(rt::meets(&rt::b(B::set, &[self::words(&[v_line.clone()])?], &[])?, &rt::g(n::G_MONEY))?);
    'l1170: for x1169 in rt::iter(&self::_fills_from_the_things(&[v_line.clone(), v_understood.clone(), v_thing.clone(), v_memory.clone()])?)? {
        v_candidate = x1169;
        let z1171 = V::Int(1);
        rt::iadd(&mut v_looked, &z1171)?;
        if rt::gt(&v_looked, &rt::g(n::G_LIKE_LOOKUPS))? {
            break 'l1170;
        }
        v_found = self::_entry(&[v_candidate.clone()])?;
        if rt::is_none(&v_found) {
            continue 'l1170;
        }
        if rt::is_none(&v_already) {
            v_already = self::_entry(&[self::topic_text(&[v_memory.clone()])?])?;
        }
        if (!rt::is_none(&v_already) && rt::eq(&rt::getattr(&v_found, "key")?, &rt::getattr(&v_already, "key")?)) {
            continue 'l1170;
        }
        if (rt::truthy(&v_money) && !rt::meets(&self::_key_words_of(&[v_found.clone()])?, &rt::g(n::G_MONEY))?) {
            if rt::is_none(&v_fallback) {
                v_fallback = V::tuple(vec![v_candidate.clone(), v_found.clone()]);
            }
            continue 'l1170;
        }
        let p1172_0 = v_candidate.clone();
        let p1172_1 = v_found.clone();
        v_filled = p1172_0;
        v_item = p1172_1;
        break 'l1170;
    }
    if (rt::is_none(&v_item) && !rt::is_none(&v_fallback)) {
        let w1173 = v_fallback.clone();
        let u1173 = rt::unpack(&w1173, 2)?;
        v_filled = u1173[0].clone();
        v_item = u1173[1].clone();
    }
    if rt::is_none(&v_item) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1174 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::bound(&v_filled, "filled")?)?)?], &[])?;
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1174)?;
    let w1175 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1175)?;
    if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
        let w1176 = rt::index(&v_reading, rt::k(K + 17 /* clean */))?;
        rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1176)?;
    }
    return Ok(v_reading.clone());
}
static SIG_the_property_of_the_thing: rt::Sig = rt::Sig { name: "the_property_of_the_thing", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// A bare "how much is too much" read with the thing the chat is on in it, or None.
///
/// "i drink a lot of coffee" then "how much is too much" was answered "That's beyond what I know
/// well, sorry. Searching for it will turn up better sources" - while the knowledge base has the
/// caffeine row, keyed to exactly this ask once the coffee is in it. The person said no more and
/// no less than "the coffee we are talking about", so the reading is the same question written
/// out, and it is only taken when it lands on a row keyed to the limit words.
///
/// Only a line that names nothing of its own is widened: "how much coffee is too much" is
/// answered by the line itself, and a limit about somebody else ("how much should he have") is a
/// different question and is left alone. The row it lands on has to be keyed to the limit its own
/// self ("limit", "safe"), not merely to the words "too much": "i pay 45 a month for my phone and
/// i barely use it" / "is that too much" is a judgement on a bill, and the row it reached there
/// was the one about cutting the bill, whose paragraph answers a question nobody asked.
pub fn the_limit_of_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_already = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_candidate = V::Undef;
    let mut v_found = V::Undef;
    let mut v_keyed = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict]) || !rt::truthy(&v_memory)) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o1178 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1178) { o1178 } else { { let o1177 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1177) { o1177 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_LIMIT_ASK), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&V::list({ let mut l1179: Vec<V> = Vec::new();
    for x1180 in rt::iter(&self::words(&[v_line.clone()])?)? {
    let v_word = x1180;
    if !(!rt::contains(&rt::g(n::G_THE_LIMIT_ITSELF), &v_word)? && !rt::contains(&rt::g(n::G_STOPWORDS), &v_word)?) { continue; }
    l1179.push(v_word.clone());
    }
l1179 })) {
        return Ok(V::None);
    }
    if (rt::isa(&rt::get(&v_memory, rt::k(K + 46 /* person */))?, &[B::dict]) && rt::truthy(&rt::get(&v_memory, rt::k(K + 46 /* person */))?)) {
        return Ok(V::None);
    }
    v_thing = self::subject(&[v_memory.clone()])?;
    if (!rt::truthy(&v_thing) || rt::meets(&rt::b(B::set, &[self::words(&[v_thing.clone()])?], &[])?, &rt::g(n::G_WHO))?) {
        return Ok(V::None);
    }
    v_already = self::_entry(&[self::topic_text(&[v_memory.clone()])?])?;
    v_seen = rt::b(B::set, &[], &[])?;
    'l1182: for x1181 in rt::iter(&self::_the_limit_written_out(&[v_line.clone(), v_thing.clone(), v_memory.clone()])?)? {
        v_candidate = x1181;
        if rt::contains(&v_seen, &v_candidate)? {
            continue 'l1182;
        }
        let _ = rt::method(&v_seen, "add", &[v_candidate.clone()], &[])?;
        if rt::gt(&V::int(rt::len(&v_seen)?), &rt::g(n::G_LIKE_LOOKUPS))? {
            break 'l1182;
        }
        v_found = self::_entry(&[v_candidate.clone()])?;
        if rt::is_none(&v_found) {
            continue 'l1182;
        }
        v_keyed = self::_key_words_of(&[v_found.clone()])?;
        if !rt::meets(&v_keyed, &rt::const_set(rt::k(K + 191), true))? {
            continue 'l1182;
        }
        if (!rt::is_none(&v_already) && rt::eq(&rt::getattr(&v_found, "key")?, &rt::getattr(&v_already, "key")?)) {
            continue 'l1182;
        }
        v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w1183 = v_candidate.clone();
        rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1183)?;
        let w1184 = self::words(&[v_candidate.clone()])?;
        rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1184)?;
        if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
            let w1185 = v_candidate.clone();
            rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1185)?;
        }
        return Ok(v_reading.clone());
    }
    return Ok(V::None);
}
static SIG_the_limit_of_the_thing: rt::Sig = rt::Sig { name: "the_limit_of_the_thing", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask with the thing in it, the thing's own name before the doing word beside it.
///
/// The store keeps the gist of the line that put the thing in hand there, so "i drink a lot of
/// coffee" leaves "drink coffee": the limit row is keyed to the coffee, not to the drinking, and
/// a single word of the gist that is not a verb is the thing's own name.
pub fn _the_limit_written_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_whole = V::Undef;
    let mut v_named = V::Undef;
    let mut v_parts = V::Undef;
    let mut v_key = V::Undef;
    let mut v_word = V::Undef;
    let mut v_one = V::Undef;
    let mut v_said = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    v_whole = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&{ let o1186 = v_thing.clone(); if rt::truthy(&o1186) { o1186 } else { rt::k(K + 3 /*  */).clone() } }))?], &[])?;
    v_named = V::list({ let mut l1187: Vec<V> = Vec::new();
    for x1188 in rt::iter(&rt::split(&v_whole)?)? {
    let v_word = x1188;
    if !!rt::truthy(&self::_a_doing_word(&[v_word.clone()])?) { continue; }
    l1187.push(v_word.clone());
    }
l1187 });
    v_parts = rt::add(&rt::add(&v_named, &V::list(vec![v_whole.clone()]))?, &V::list({ let mut l1189: Vec<V> = Vec::new();
    for x1190 in rt::iter(&rt::split(&v_whole)?)? {
    let v_word = x1190;
    if !!rt::contains(&v_named, &v_word)? { continue; }
    l1189.push(v_word.clone());
    }
l1189 }))?;
    let r1191: Result<(), rt::Exc> = 't1191: {
        v_key = rt::tr!('t1191, self::key_subject(&[v_line.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e1191) = r1191 {
        {
            v_key = V::list(vec![]);
        }
    }
    'l1194: for x1192 in rt::iter(&{ let o1193 = v_key.clone(); if rt::truthy(&o1193) { o1193 } else { rt::k(K + 25).clone() } })? {
        v_word = x1192;
        if (rt::isa(&v_word, &[B::str]) && rt::truthy(&rt::strip(&v_word)?) && !rt::contains(&v_parts, &rt::strip(&v_word)?)?) {
            let _ = rt::method(&v_parts, "append", &[rt::strip(&v_word)?], &[])?;
        }
    }
    'l1196: for x1195 in rt::iter(&v_parts)? {
        v_one = x1195;
        'l1198: for x1197 in rt::iter(&rt::g(n::G_THE_LIMIT))? {
            v_said = x1197;
            yielded.push(rt::method(&v_said, "format", &[], &[("thing", v_one.clone())])?);
        }
    }
    Ok(rt::generator(yielded))
}
static SIG__the_limit_written_out: rt::Sig = rt::Sig { name: "_the_limit_written_out", params: &["line", "thing", "memory"], positional: 3, vararg: false, kwarg: false };

/// True for a word that says what is done rather than what it is done to ("drink", "put").
pub fn _a_doing_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let _ = rt::import_from(crate::understanding::ID, "kinds")?;
    return Ok(V::Bool((rt::contains(&rt::g(crate::understanding::kinds::n::G_VERB_FORMS), &v_word)? || rt::contains(&rt::g(crate::understanding::kinds::n::G_VERBISH), &v_word)?)));
}
static SIG__a_doing_word: rt::Sig = rt::Sig { name: "_a_doing_word", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Every ask the line means, the gist of the thing first and then the words of its key.
///
/// The store's word for the thing in hand is the gist of the line that put it there - "car failed
/// mot broken", "washing machine making bang" - and the price entries are keyed on the short
/// noun: "how much does a car failed mot broken cost" is nothing, and "how much does mot cost"
/// is the MOT fee. `key_subject` is the entry's own subject, so it is the second thing to write
/// the ask with.
pub fn _fills_from_the_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_thing = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_seen = V::Undef;
    let mut v_things = V::Undef;
    let mut v_key = V::Undef;
    let mut v_word = V::Undef;
    let mut v_one = V::Undef;
    let mut v_ask = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    v_seen = rt::b(B::set, &[], &[])?;
    v_things = V::list(vec![v_thing.clone()]);
    let r1199: Result<(), rt::Exc> = 't1199: {
        v_key = rt::tr!('t1199, self::key_subject(&[rt::str(&{ let o1201 = rt::tr!('t1199, rt::get(&v_understood, rt::k(K + 17 /* clean */))); if rt::truthy(&o1201) { o1201 } else { { let o1200 = rt::tr!('t1199, rt::get(&v_understood, rt::k(K + 20 /* text */))); if rt::truthy(&o1200) { o1200 } else { rt::k(K + 3 /*  */).clone() } } } }), v_memory.clone()]));
        Ok(())
    };
    if let Err(e1199) = r1199 {
        {
            v_key = V::list(vec![]);
        }
    }
    'l1204: for x1202 in rt::iter(&{ let o1203 = v_key.clone(); if rt::truthy(&o1203) { o1203 } else { rt::k(K + 25).clone() } })? {
        v_word = x1202;
        if (rt::isa(&v_word, &[B::str]) && rt::truthy(&rt::strip(&v_word)?)) {
            let _ = rt::method(&v_things, "append", &[v_word.clone()], &[])?;
        }
    }
    'l1206: for x1205 in rt::iter(&v_things)? {
        v_one = x1205;
        'l1208: for x1207 in rt::iter(&self::_fills(&[v_line.clone(), v_one.clone()])?)? {
            v_ask = x1207;
            if !rt::contains(&v_seen, &v_ask)? {
                let _ = rt::method(&v_seen, "add", &[v_ask.clone()], &[])?;
                yielded.push(v_ask.clone());
            }
        }
    }
    Ok(rt::generator(yielded))
}
static SIG__fills_from_the_things: rt::Sig = rt::Sig { name: "_fills_from_the_things", params: &["line", "understood", "thing", "memory"], positional: 4, vararg: false, kwarg: false };

/// The asks the line means, written out with the thing in it, best first.
///
/// "is it expensive" about a banging boiler is the question a person asks before ringing an
/// engineer: what will this cost. Written as "is boiler expensive" the price rows come second
/// to the running-cost ones, because both rows are keyed on the machine and the dear word; the
/// money phrasing reaches the fitted-price row the question is about. So a money word is asked
/// as a money question, and everything else keeps the yes/no the person typed.
///
/// Two asks at most: a knowledge lookup is the expensive part of this, and the second wording
/// is only there for the rows the first one misses.
pub fn _fills(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_whole = V::Undef;
    let mut v_said = V::Undef;
    v_whole = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::str(&v_thing))?], &[])?;
    v_said = rt::method(&rt::g(n::G_WHAT_STANDS_IN), "sub", &[v_whole.clone(), v_line.clone()], &[("count", V::Int(1))])?;
    if rt::meets(&rt::b(B::set, &[self::words(&[v_line.clone()])?], &[])?, &rt::g(n::G_MONEY))? {
        return Ok(V::list(vec![rt::add(&rt::add(rt::k(K + 192 /* how much does  */), &v_whole)?, rt::k(K + 193 /*  cost */))?, rt::add(&rt::add(rt::k(K + 194 /* is  */), &v_whole)?, rt::k(K + 195 /*  expensive */))?]));
    }
    return Ok(V::list(vec![v_said.clone()]));
}
static SIG__fills: rt::Sig = rt::Sig { name: "_fills", params: &["line", "thing"], positional: 2, vararg: false, kwarg: false };

/// A question about how early to be there, in a chat about a flight, read as the airport.
///
/// Only when the line asks about the time and the pronoun is all the place it names: a line that
/// names where ("how early should i be at the airport") is already answered from its own words,
/// and one that asks about anything else ("how long does it take to get there") is a different
/// question. The filled line also has to reach an entry of its own, and not the one in hand, so
/// this can only add an answer where the line had none.
pub fn the_airport_there_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_found = V::Undef;
    let mut v_already = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o1210 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1210) { o1210 } else { { let o1209 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1209) { o1209 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_line) || !rt::contains(&self::words(&[v_line.clone()])?, rt::k(K + 196 /* there */))? || !rt::truthy(&rt::method(&rt::g(n::G_ASKS_HOW_EARLY_THERE), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_trip = self::topic_text(&[v_memory.clone()])?;
    if (!rt::truthy(&v_trip) || !rt::truthy(&rt::method(&rt::g(n::G_A_FLIGHT_IN_THE_TOPIC), "search", &[v_trip.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_filled = rt::b(B::re_sub, &[rt::k(K + 197 /* \\bthere\\b */).clone(), rt::g(n::G_THE_AIRPORT), v_line.clone()], &[("count", V::Int(1)), ("flags", V::Int(2))])?;
    if rt::eq(&v_filled, &v_line) {
        return Ok(V::None);
    }
    v_found = self::_entry(&[v_filled.clone()])?;
    if rt::is_none(&v_found) {
        return Ok(V::None);
    }
    v_already = self::_entry(&[v_trip.clone()])?;
    if (!rt::is_none(&v_already) && rt::eq(&rt::getattr(&v_found, "key")?, &rt::getattr(&v_already, "key")?)) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1211 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_filled)?)?], &[])?;
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1211)?;
    let w1212 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1212)?;
    if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
        let w1213 = rt::index(&v_reading, rt::k(K + 17 /* clean */))?;
        rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1213)?;
    }
    return Ok(v_reading.clone());
}
static SIG_the_airport_there_is: rt::Sig = rt::Sig { name: "the_airport_there_is", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// A line whose subject is a bare "he"/"she", read with the animal the chat is on, or None.
///
/// "we got a puppy last week" then "he keeps biting the kids" is the puppy biting: the pronoun
/// was read as the animal (the understanding engine points it there, because the store holds a
/// puppy and no person), but nothing put it back into the question, so the line reached the
/// entry for a child who bites at nursery and the person got advice about a toddler. Read with
/// the animal it is "my puppy keeps biting the kids", which is the answer they asked for.
///
/// Only when the reading itself points the pronoun at an animal the store holds, and only when
/// the filled line lands on an entry that names that animal: a person the chat is on ("my son
/// is 8" then "he keeps biting the kids") points the pronoun at the son, so the line is left
/// alone, and an animal with nothing to say about the trouble buys nothing either.
pub fn the_animal_the_subject_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_opens = V::Undef;
    let mut v_ref = V::Undef;
    let mut v_who = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_item = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_keyed = V::Undef;
    let mut v_reading = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o1215 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1215) { o1215 } else { { let o1214 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1214) { o1214 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_line) || rt::truthy(&rt::method(&rt::g(n::G_PET_WORD), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_opens = rt::method(&rt::g(n::G_HE_OR_SHE_OPENS), "match", &[v_line.clone()], &[])?;
    if rt::is_none(&v_opens) {
        return Ok(V::None);
    }
    v_ref = if rt::isa(&rt::get(&v_understood, rt::k(K + 114 /* ref */))?, &[B::dict]) { rt::get(&v_understood, rt::k(K + 114 /* ref */))? } else { V::dict(rt::Dict::default()) };
    v_who = rt::str(&{ let o1218 = rt::get(&v_ref, rt::k(K + 199 /* he */))?; if rt::truthy(&o1218) { o1218 } else { { let o1217 = rt::get(&v_ref, rt::k(K + 198 /* she */))?; if rt::truthy(&o1217) { o1217 } else { rt::k(K + 3 /*  */).clone() } } } });
    if (!rt::truthy(&v_who) || !rt::truthy(&rt::method(&rt::g(n::G_PET_WORD), "search", &[v_who.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_thing = { let o1219 = self::the_pet_the_line_before_named(&[v_memory.clone()])?; if rt::truthy(&o1219) { o1219 } else { self::_called(&[v_who.clone()])? } };
    v_filled = rt::add(&rt::add(&rt::add(&rt::method(&v_opens, "group", &[rt::k(K + 200 /* lead */).clone()], &[])?, &v_thing)?, rt::k(K + 10 /*   */))?, &rt::method(&rt::slice(&v_line, &rt::method(&v_opens, "end", &[], &[])?, &V::None, &V::None)?, "lstrip", &[], &[])?)?;
    v_item = self::_entry(&[v_filled.clone()])?;
    if rt::is_none(&v_item) {
        return Ok(V::None);
    }
    if rt::is(&v_item, &self::_entry(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    v_kind = rt::method(&rt::lower(&rt::index(&rt::split(&v_thing)?, &V::Int(-1))?)?, "rstrip", &[rt::k(K + 8 /* s */).clone()], &[])?;
    v_keyed = self::_key_words_of(&[v_item.clone()])?;
    if (!rt::contains(&v_keyed, &v_kind)? && !rt::contains(&V::set({ let mut t1220 = rt::Set::default();
    for x1221 in rt::iter(&v_keyed)? {
    let v_word = x1221;
    let y1220 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t1220, y1220)?;
    }
t1220 }), &v_kind)?) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1222 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_filled)?)?], &[])?;
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1222)?;
    let w1223 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1223)?;
    return Ok(v_reading.clone());
}
static SIG_the_animal_the_subject_is: rt::Sig = rt::Sig { name: "the_animal_the_subject_is", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The animal a line or an answer names, as the family word: a puppy is a dog.
pub fn _the_kind_of_animal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l1226: for x1224 in rt::iter(&rt::method(&rt::g(n::G_PET_WORD), "findall", &[rt::str(&{ let o1225 = v_text.clone(); if rt::truthy(&o1225) { o1225 } else { rt::k(K + 3 /*  */).clone() } })], &[])?)? {
        v_word = x1224;
        v_word = rt::method(&rt::method(&rt::g(n::G_PET_ONE), "get", &[rt::lower(&v_word)?, rt::lower(&v_word)?], &[])?, "rstrip", &[rt::k(K + 8 /* s */).clone()], &[])?;
        let _ = rt::method(&v_found, "add", &[rt::method(&rt::g(n::G_BABY_OF), "get", &[v_word.clone(), v_word.clone()], &[])?], &[])?;
    }
    return Ok(v_found.clone());
}
static SIG__the_kind_of_animal: rt::Sig = rt::Sig { name: "_the_kind_of_animal", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the answer in hand is about a person or another animal than the one the chat is on.
///
/// "we got a puppy last week" then "he keeps biting the kids" gets the entry for a child who
/// bites at nursery: the advice is real and tells the person to put their child down, which is
/// nothing to do with a puppy. The same line read with the puppy reaches the puppy's own entry,
/// and that one is the answer. The question is only ever asked when the filled line already
/// reaches an entry keyed on the animal (`the_animal_the_subject_is`), so what is left to
/// decide is whether the answer in hand fits the animal at all.
///
/// A line whose own answer is about the animal in the chat keeps it: after "i cant sleep since
/// we got the puppy", "he cries when i leave the room" is answered from the entry for a baby's
/// separation anxiety, and that advice - short practice exits, always coming back - is the
/// right answer for a puppy too, so it is not thrown away for the one on leaving a dog alone.
pub fn answers_about_another_creature(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_answer = a[0].clone();
    let mut v_what_the_line_is = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_named = V::Undef;
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&rt::split(&rt::str(&{ let o1227 = v_answer.clone(); if rt::truthy(&o1227) { o1227 } else { rt::k(K + 3 /*  */).clone() } }))?, &V::None, &V::Int(60), &V::None)?], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CHILD_CARE), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_kind = self::_the_kind_of_animal(&[v_what_the_line_is.clone()])?;
    v_named = self::_the_kind_of_animal(&[v_said.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_named) && !rt::meets(&v_kind, &v_named)?)));
}
static SIG_answers_about_another_creature: rt::Sig = rt::Sig { name: "answers_about_another_creature", params: &["answer", "what_the_line_is"], positional: 2, vararg: false, kwarg: false };

/// "my dog" from the animal the reading points at, which the reading may already say "my" in.
pub fn _called(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_who = a[0].clone();
    v_who = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::strip(&rt::str(&{ let o1228 = v_who.clone(); if rt::truthy(&o1228) { o1228 } else { rt::k(K + 3 /*  */).clone() } }))?)?)?], &[])?;
    if !rt::truthy(&v_who) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    return Ok(if rt::contains(rt::k(K + 201), &rt::index(&rt::split(&v_who)?, &V::Int(0))?)? { v_who.clone() } else { rt::add(rt::k(K + 174 /* my  */), &v_who)? });
}
static SIG__called: rt::Sig = rt::Sig { name: "_called", params: &["who"], positional: 1, vararg: false, kwarg: false };

/// "my puppy" when the puppy was named a turn or two before, else "".
///
/// "and the biting" three lines into a puppy chat names no animal at all, so the pronoun rule's
/// one turn is too short and the newest animal the person named is what the line is about. Only
/// a few turns back: a pet named before a change of subject is not what a bare detail ask means
/// now, and a line with an animal of its own never comes here.
pub fn _the_pet_the_turns_before_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_back = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_turns = V::Undef;
    let mut v_user = V::Undef;
    let mut v_lines = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    v_thing = self::the_pet_the_line_before_named(&[v_memory.clone()])?;
    if rt::truthy(&v_thing) {
        return Ok(v_thing.clone());
    }
    v_turns = if rt::isa(&rt::get(&v_memory, rt::k(K + 19 /* turns */))?, &[B::list]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::list(vec![]) };
    v_user = if rt::isa(&rt::get(&v_memory, rt::k(K + 57 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 57 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_lines = V::list(vec![]);
    'l1231: for x1230 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x1230;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 57 /* user */))? } else { V::None };
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            let _ = rt::method(&v_lines, "append", &[v_said.clone()], &[])?;
        }
        if rt::gt(&V::int(rt::len(&v_lines)?), &v_back)? {
            break 'l1231;
        }
    }
    'l1233: for x1232 in rt::iter(&rt::slice(&v_lines, &V::Int(1), &rt::add(&v_back, &V::Int(1))?, &V::None)?)? {
        v_line = x1232;
        v_found = self::the_pet_the_line_before_named(&[{ let mut d1234 = rt::Dict::default();
rt::dict_put(&mut d1234, rt::k(K + 19 /* turns */).clone(), V::list(vec![{ let mut d1235 = rt::Dict::default();
rt::dict_put(&mut d1235, rt::k(K + 57 /* user */).clone(), v_line.clone())?;
V::dict(d1235) }]))?;
rt::dict_put(&mut d1234, rt::k(K + 57 /* user */).clone(), v_user.clone())?;
V::dict(d1234) }])?;
        if rt::truthy(&v_found) {
            return Ok(v_found.clone());
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_pet_the_turns_before_named: rt::Sig = rt::Sig { name: "_the_pet_the_turns_before_named", params: &["memory", "back"], positional: 2, vararg: false, kwarg: false };

/// "the chewing" when that is a detail of the animal the store holds, and nothing else.
///
/// The same reading `the_thing_a_detail_belongs_to` makes, without asking which entry the filled
/// ask lands on: it says the line is about a detail of the animal they told us about, which is
/// what tells an answer already given that the detail is what the line is asking about.
pub fn a_detail_of_the_thing_we_hold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_the_kind_the_line_leaves_out(&[v_understood.clone(), v_memory.clone()])?)));
}
static SIG_a_detail_of_the_thing_we_hold: rt::Sig = rt::Sig { name: "a_detail_of_the_thing_we_hold", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// (line, kind) when the line names a detail and leaves out the animal the store holds.
pub fn _the_kind_the_line_leaves_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_kind = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::isa(&v_memory, &[B::dict])) {
        return Ok(V::None);
    }
    v_line = rt::strip(&rt::str(&{ let o1237 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1237) { o1237 } else { { let o1236 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1236) { o1236 } else { rt::k(K + 3 /*  */).clone() } } } }))?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_ASK_CUE), "search", &[rt::lower(&v_line)?], &[])?)) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_PET_WORD), "search", &[v_line.clone()], &[])?) || { let mut r1238 = false;
    'g1238: for x1239 in rt::iter(&rt::g(n::G_PROCEED))? {
    let v_phrase = x1239;
    if rt::contains(&rt::lower(&v_line)?, &v_phrase)? { r1238 = true; break 'g1238; }
    }
r1238 }) {
        return Ok(V::None);
    }
    v_thing = self::_the_pet_the_turns_before_named(&[v_memory.clone(), V::Int(3)])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_kind = rt::index(&rt::split(&v_thing)?, &V::Int(-1))?;
    if rt::contains(&self::words(&[v_line.clone()])?, &v_kind)? {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![v_line.clone(), v_kind.clone()]));
}
static SIG__the_kind_the_line_leaves_out: rt::Sig = rt::Sig { name: "_the_kind_the_line_leaves_out", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The ask read with the kind of thing the store holds, when the ask names only a detail.
///
/// "we got a puppy called Biscuit" then "how do I stop the chewing" names the trouble and not
/// the animal, and on its own "the chewing" reaches the answer about chewing a pen at a desk -
/// a confident answer about the wrong thing. The store knows what the thing is, so its kind is
/// put beside the detail: "how do I stop the chewing puppy" reaches the puppy's own entry. The
/// same holds for a cat, a dog or a rabbit called anything at all, because the kind is read from
/// the store and never from the line.
///
/// Only where the filled ask lands exactly on an entry keyed to the kind the line has not
/// named, so a line that names its own subject ("how do I stop the slugs" after a puppy) and a
/// detail that belongs to nothing the store holds are both left to the reading they already
/// have.
pub fn the_thing_a_detail_belongs_to(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_line = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_filled = V::Undef;
    let mut v_item = V::Undef;
    let mut v_keyed = V::Undef;
    let mut v_said = V::Undef;
    let mut v_trouble = V::Undef;
    let mut v_reading = V::Undef;
    v_found = self::_the_kind_the_line_leaves_out(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    let w1240 = v_found.clone();
    let u1240 = rt::unpack(&w1240, 2)?;
    v_line = u1240[0].clone();
    v_kind = u1240[1].clone();
    v_filled = rt::add(&rt::add(&v_line, rt::k(K + 10 /*   */))?, &v_kind)?;
    v_item = self::_entry(&[v_filled.clone()])?;
    if rt::is_none(&v_item) {
        return Ok(V::None);
    }
    v_keyed = self::_key_words_of(&[v_item.clone()])?;
    if (!rt::contains(&v_keyed, &v_kind)? && !rt::contains(&v_keyed, &self::stem(&[v_kind.clone()])?)?) {
        return Ok(V::None);
    }
    v_said = V::list({ let mut l1241: Vec<V> = Vec::new();
    for x1242 in rt::iter(&self::words(&[v_line.clone()])?)? {
    let v_word = x1242;
    if !(!rt::contains(&rt::g(n::G_ASK_PART), &v_word)? && !rt::contains(&rt::g(n::G_ASK_ONLY), &v_word)? && !rt::contains(&rt::g(n::G_STAND_IN), &v_word)? && !rt::contains(&rt::g(n::G_STOPWORDS), &v_word)?) { continue; }
    l1241.push(v_word.clone());
    }
l1241 });
    v_trouble = V::list({ let mut l1243: Vec<V> = Vec::new();
    for x1244 in rt::iter(&v_said)? {
    let v_word = x1244;
    if !!rt::contains(&rt::g(n::G_IMPERATIVE), &v_word)? { continue; }
    l1243.push(v_word.clone());
    }
l1243 });
    if !rt::truthy(&self::_names_it(&[{ let o1245 = v_trouble.clone(); if rt::truthy(&o1245) { o1245 } else { v_said.clone() } }, v_item.clone()])?) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1246 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_filled)?)?], &[])?;
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1246)?;
    let w1247 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1247)?;
    return Ok(v_reading.clone());
}
static SIG_the_thing_a_detail_belongs_to: rt::Sig = rt::Sig { name: "the_thing_a_detail_belongs_to", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// "my cat" when the line before named a pet the store holds, else "".
///
/// The thing a pronoun points at is what the line before it named: "how often should I walk it"
/// straight after "I have a dog". A pet mentioned ten turns ago is not what "it" means now -
/// "my boiler is broken" then "how much will it cost" is about the boiler, and filing the cat
/// into that line would answer a different question.
pub fn the_pet_the_line_before_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turns = V::Undef;
    let mut v_before = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    let mut v_named = V::Undef;
    let mut v_word = V::Undef;
    let mut v_user = V::Undef;
    let mut v_babies = V::Undef;
    let mut v_pet = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_match = V::Undef;
    v_turns = if rt::isa(&rt::get(&v_memory, rt::k(K + 19 /* turns */))?, &[B::list]) { rt::get(&v_memory, rt::k(K + 19 /* turns */))? } else { V::list(vec![]) };
    v_before = rt::k(K + 3 /*  */).clone();
    'l1249: for x1248 in rt::iter(&rt::b(B::reversed, &[v_turns.clone()], &[])?)? {
        v_turn = x1248;
        v_said = if rt::isa(&v_turn, &[B::dict]) { rt::get(&v_turn, rt::k(K + 57 /* user */))? } else { V::None };
        if (rt::isa(&v_said, &[B::str]) && rt::truthy(&rt::strip(&v_said)?)) {
            v_before = v_said.clone();
            break 'l1249;
        }
    }
    if !rt::truthy(&v_before) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    v_named = V::dict(rt::Dict::default());
    'l1252: for x1251 in rt::iter(&rt::method(&rt::g(n::G_PET_WORD), "findall", &[v_before.clone()], &[])?)? {
        v_word = x1251;
        v_word = rt::method(&rt::g(n::G_PET_ONE), "get", &[rt::lower(&v_word)?, rt::lower(&v_word)?], &[])?;
        let _ = rt::method(&v_named, "setdefault", &[rt::method(&rt::g(n::G_BABY_OF), "get", &[v_word.clone(), v_word.clone()], &[])?, v_word.clone()], &[])?;
    }
    v_user = if rt::isa(&rt::get(&v_memory, rt::k(K + 57 /* user */))?, &[B::dict]) { rt::get(&v_memory, rt::k(K + 57 /* user */))? } else { V::dict(rt::Dict::default()) };
    v_babies = rt::b(B::set, &[], &[])?;
    'l1256: for x1254 in rt::iter(&{ let o1255 = rt::get(&v_user, rt::k(K + 160 /* pets */))?; if rt::truthy(&o1255) { o1255 } else { V::list(vec![]) } })? {
        v_pet = x1254;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l1256;
        }
        v_kind = rt::method(&rt::lower(&rt::strip(&rt::str(&{ let o1257 = rt::get(&v_pet, rt::k(K + 161 /* animal */))?; if rt::truthy(&o1257) { o1257 } else { rt::k(K + 3 /*  */).clone() } }))?)?, "rstrip", &[rt::k(K + 8 /* s */).clone()], &[])?;
        if rt::contains(&rt::g(n::G_BABY_OF), &v_kind)? {
            let _ = rt::method(&v_babies, "add", &[rt::index(&rt::g(n::G_BABY_OF), &v_kind)?], &[])?;
        }
    }
    let _ = rt::import_from(crate::understanding::ID, "breeds")?;
    'l1259: for x1258 in rt::iter(&rt::method(&rt::g(crate::understanding::breeds::n::G_BREED_RE), "finditer", &[v_before.clone()], &[])?)? {
        v_match = x1258;
        if !rt::truthy(&crate::understanding::breeds::a_frame_before(&[v_before.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
            continue 'l1259;
        }
        v_kind = crate::understanding::breeds::the_kind_of(&[rt::method(&v_match, "group", &[V::Int(0)], &[])?])?;
        if (rt::truthy(&v_kind) && !rt::contains(&v_babies, &v_kind)?) {
            let _ = rt::method(&v_named, "setdefault", &[v_kind.clone(), v_kind.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_named) {
        return Ok(rt::k(K + 3 /*  */).clone());
    }
    'l1262: for x1260 in rt::iter(&rt::b(B::reversed, &[{ let o1261 = rt::get(&v_user, rt::k(K + 160 /* pets */))?; if rt::truthy(&o1261) { o1261 } else { V::list(vec![]) } }], &[])?)? {
        v_pet = x1260;
        if !rt::isa(&v_pet, &[B::dict]) {
            continue 'l1262;
        }
        v_kind = rt::get(&v_pet, rt::k(K + 161 /* animal */))?;
        if (!rt::isa(&v_kind, &[B::str]) || !rt::truthy(&rt::strip(&v_kind)?)) {
            continue 'l1262;
        }
        v_kind = rt::method(&rt::g(n::G_BABY_OF), "get", &[rt::method(&rt::lower(&rt::strip(&v_kind)?)?, "rstrip", &[rt::k(K + 8 /* s */).clone()], &[])?, rt::method(&rt::lower(&rt::strip(&v_kind)?)?, "rstrip", &[rt::k(K + 8 /* s */).clone()], &[])?], &[])?;
        if rt::contains(&v_named, &v_kind)? {
            return Ok(rt::add(rt::k(K + 174 /* my  */), &rt::index(&v_named, &v_kind)?)?);
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG_the_pet_the_line_before_named: rt::Sig = rt::Sig { name: "the_pet_the_line_before_named", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The bare "how do i keep it up" as the carrying-on question, or None.
///
/// Only when the topic in hand is an activity, and only for the ask that says nothing else: the
/// reading is handed back with the question in place of those words and nothing else changed, so
/// the sentence has one subject - carrying on - and the knowledge base answers it.
pub fn _carrying_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_found = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_reading = V::Undef;
    v_line = rt::str(&{ let o1264 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1264) { o1264 } else { { let o1263 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1263) { o1263 } else { rt::k(K + 3 /*  */).clone() } } } });
    v_found = rt::method(&rt::g(n::G_KEEP_IT_UP), "search", &[v_line.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_record = { let o1266 = self::carried_topic(&[v_memory.clone(), v_line.clone()])?; if rt::truthy(&o1266) { o1266 } else { V::dict(rt::Dict::default()) } };
    v_text = rt::str(&{ let o1267 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1267) { o1267 } else { rt::k(K + 3 /*  */).clone() } });
    if (!rt::truthy(&rt::strip(&v_text)?) || !rt::truthy(&rt::method(&rt::g(n::G_AN_ACTIVITY), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_text = rt::strip(&rt::add(&rt::add(&rt::slice(&v_line, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?, &rt::g(n::G_STAYING_WITH_IT))?, &rt::slice(&v_line, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?)?;
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1268 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1268)?;
    let w1269 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1269)?;
    if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
        let w1270 = rt::index(&v_reading, rt::k(K + 17 /* clean */))?;
        rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1270)?;
    }
    return Ok(v_reading.clone());
}
static SIG__carrying_on: rt::Sig = rt::Sig { name: "_carrying_on", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// The things a turn took off the thing in hand: "no cheese though" gives {"cheese"}.
///
/// A limit is not a subject. The turn after one was widened with the thing that had just been
/// taken away - "and how long does that take" after a frittata and "no cheese though" was read
/// as how long the cheese takes - which reaches nothing, so the dish's own time, one entry away
/// and already on the screen, was lost.
pub fn _what_the_turn_took_away(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_word = V::Undef;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1272 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1272) { o1272 } else { { let o1271 = rt::get(&v_record, rt::k(K + 57 /* user */))?; if rt::truthy(&o1271) { o1271 } else { rt::k(K + 3 /*  */).clone() } } } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G_LIMIT_LINE), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_taken = rt::b(B::set, &[], &[])?;
    'l1274: for x1273 in rt::iter(&rt::split(&rt::method(&v_found, "group", &[rt::k(K + 109 /* thing */).clone()], &[])?)?)? {
        v_word = x1273;
        if (rt::contains(&rt::g(n::G_STOPWORDS), &v_word)? || rt::lt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
            continue 'l1274;
        }
        let _ = rt::method(&v_taken, "add", &[self::stem(&[v_word.clone()])?], &[])?;
    }
    return Ok(v_taken.clone());
}
static SIG__what_the_turn_took_away: rt::Sig = rt::Sig { name: "_what_the_turn_took_away", params: &["record", "memory"], positional: 2, vararg: false, kwarg: false };

/// This line read with the record's subject put back in, or None when that reaches nothing.
pub fn _widened(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_record = a[2].clone();
    let mut v_memory = a[3].clone();
    let mut v_topic_text = V::Undef;
    let mut v_taken = V::Undef;
    let mut v_subject_words = V::Undef;
    let mut v_text = V::Undef;
    let _ = rt::import_from(crate::memory::when::ID, "asks_what_today_is")?;
    if rt::truthy(&crate::memory::when::asks_what_today_is(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::None);
    }
    v_topic_text = rt::str(&{ let o1275 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1275) { o1275 } else { rt::k(K + 3 /*  */).clone() } });
    if !rt::truthy(&rt::strip(&v_topic_text)?) {
        return Ok(V::None);
    }
    v_taken = self::_what_the_turn_took_away(&[v_record.clone(), v_memory.clone()])?;
    if rt::truthy(&self::leans_on_topic(&[v_understood.clone(), v_memory.clone()])?) {
        v_subject_words = self::_subject_words_to_carry(&[v_record.clone(), v_line.clone(), v_memory.clone()])?;
        if rt::truthy(&v_taken) {
            v_subject_words = V::list({ let mut l1276: Vec<V> = Vec::new();
            for x1277 in rt::iter(&v_subject_words)? {
            let v_word = x1277;
            if !!rt::contains(&v_taken, &self::stem(&[rt::lower(&rt::str(&v_word))?])?)? { continue; }
            l1276.push(v_word.clone());
            }
l1276 });
        }
        if (!rt::truthy(&v_subject_words) || { let mut r1278 = true;
        'g1278: for x1279 in rt::iter(&v_subject_words)? {
        let v_word = x1279;
        if !rt::contains(&self::words(&[v_line.clone()])?, &v_word)? { r1278 = false; break 'g1278; }
        }
r1278 }) {
            return Ok(V::None);
        }
        v_text = self::widen(&[v_line.clone(), v_subject_words.clone(), v_topic_text.clone()])?;
        if !rt::is_none(&v_text) {
            return Ok(v_text.clone());
        }
        return Ok(self::carry_the_ask(&[v_line.clone(), v_topic_text.clone(), V::None, V::None])?);
    }
    return Ok(self::carry_the_ask(&[v_line.clone(), v_topic_text.clone(), V::None, V::None])?);
}
static SIG__widened: rt::Sig = rt::Sig { name: "_widened", params: &["line", "understood", "record", "memory"], positional: 4, vararg: false, kwarg: false };

/// This turn read as the length of the aim the chat is on, when it asks only a length.
///
/// "im trying to get fit before the holiday" / "how long will it take": the line names nothing of
/// its own, so the "it" is filled in from the topic - and the only noun the chat has is the
/// deadline, so the length of getting fit is answered with the package-travel rules. The aim on
/// the line before is what the length is about; `bot/memory/named.py` writes that question out
/// ("how long does it take to get fit") and keeps it only where an entry answers a length, so a
/// line that reaches nothing is still answered by whatever reaches it.
pub fn _the_length_of_the_aim(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_reading = V::Undef;
    v_line = rt::str(&{ let o1281 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1281) { o1281 } else { { let o1280 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1280) { o1280 } else { rt::k(K + 3 /*  */).clone() } } } });
    if !rt::truthy(&v_line) {
        return Ok(V::None);
    }
    let r1282: Result<(), rt::Exc> = 't1282: {
        let _ = rt::tr!('t1282, rt::import_from(crate::memory::ID, "named"));
        v_asked = rt::tr!('t1282, crate::memory::named::a_goal_measured(&[v_line.clone(), v_memory.clone()]));
        Ok(())
    };
    if let Err(e1282) = r1282 {
        {
            return Ok(V::None);
        }
    }
    if !rt::truthy(&v_asked) {
        return Ok(V::None);
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1283 = v_asked.clone();
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1283)?;
    let w1284 = self::words(&[v_asked.clone()])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1284)?;
    if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
        let w1285 = v_asked.clone();
        rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1285)?;
    }
    return Ok(v_reading.clone());
}
static SIG__the_length_of_the_aim: rt::Sig = rt::Sig { name: "_the_length_of_the_aim", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// "we are having a barbecue" read as the food for it, when its own words reach nothing.
///
/// A plan announced is the thing the chat is on, and the next turns add to it ("one of my
/// friends is a vegetarian", "there will be nine of us"). The first turn itself reached no
/// entry, so it was answered with a listening line and the plan never started. The food for a
/// gathering is what a friend offers first, and the entry that holds it is keyed on the
/// gathering's own word only for a party or a picnic, so both forms are tried and only one that
/// reaches an entry is used.
pub fn _a_gathering_read_as_the_food(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_said = V::Undef;
    let mut v_gathering = V::Undef;
    let mut v_candidate = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    if (!rt::eq_str(&rt::get(&v_understood, rt::k(K + 33 /* kind */))?, "statement") || rt::truthy(&rt::get(&v_understood, rt::k(K + 66 /* asks */))?)) {
        return Ok(V::None);
    }
    v_said = rt::b(B::set, &[self::words(&[v_line.clone()])?], &[])?;
    v_gathering = rt::bit_and(&v_said, &rt::g(n::G_GATHERING_WORDS))?;
    if (!rt::truthy(&v_gathering) || !rt::truthy(&rt::method(&rt::g(n::G_PUTTING_ON), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    if !rt::is_none(&self::_entry(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_TOO_SOON_TO_COOK), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FOR_SOMEBODY), "search", &[v_line.clone()], &[])?) {
        return Ok(V::None);
    }
    'l1287: for x1286 in rt::iter(&V::list(vec![rt::add(&rt::method(rt::k(K + 10 /*   */), "join", &[rt::b(B::sorted, &[v_gathering.clone()], &[])?], &[])?, rt::k(K + 202 /*  food */))?, rt::k(K + 203 /* party food */).clone()]))? {
        v_candidate = x1286;
        if !rt::is_none(&self::_entry(&[v_candidate.clone()])?) {
            return Ok(v_candidate.clone());
        }
    }
    return Ok(V::None);
}
static SIG__a_gathering_read_as_the_food: rt::Sig = rt::Sig { name: "_a_gathering_read_as_the_food", params: &["understood", "line", "memory"], positional: 3, vararg: false, kwarg: false };

/// The line read with the topic's own words, phrase and all, or None when that reaches nothing.
///
/// The topic lends its words one at a time and its gist is a single word, so a phrase the
/// knowledge base keys on is split and nothing matches: after "im learning to drive", "how many
/// lessons will i need" was widened to "learning drive", which reaches no entry, and the person
/// got the search hedge with the answer one phrase away. Reading the topic back in whole keeps
/// the particle that makes the phrase ("learn to drive", "get married", "pass my test"), and it
/// is only asked for when every narrower widening has reached nothing.
pub fn _the_whole_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_record_text = a[1].clone();
    let mut v_memory = a[2].clone();
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_said = V::Undef;
    let mut v_widened = V::Undef;
    let mut v_reached = V::Undef;
    let mut v_last = V::Undef;
    let mut v_score = V::Undef;
    if !rt::truthy(&self::_leads_a_question(&[v_line.clone()])?) {
        return Ok(V::None);
    }
    let p1288_0 = V::None;
    let p1288_1 = V::Int(-1);
    v_best = p1288_0;
    v_best_score = p1288_1;
    'l1290: for x1289 in rt::iter(&self::_the_things_the_chat_named(&[v_record_text.clone(), v_memory.clone(), v_line.clone()])?)? {
        v_said = x1289;
        v_widened = rt::add(&rt::add(&rt::str(&v_line), rt::k(K + 10 /*   */))?, &v_said)?;
        v_reached = self::_entry(&[v_widened.clone()])?;
        if rt::is_none(&v_reached) {
            continue 'l1290;
        }
        v_last = rt::get(&{ let o1292 = v_memory.clone(); if rt::truthy(&o1292) { o1292 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 106 /* last_answer */))?;
        if (rt::isa(&v_last, &[B::dict]) && rt::eq(&rt::get(&v_last, rt::k(K + 26 /* id */))?, &rt::b(B::getattr_, &[v_reached.clone(), rt::k(K + 26 /* id */).clone(), V::None], &[])?)) {
            continue 'l1290;
        }
        if rt::truthy(&self::_already_answered_here(&[v_reached.clone(), v_memory.clone()])?) {
            continue 'l1290;
        }
        if !rt::truthy(&self::_the_answer_is_about_what_the_line_names(&[v_reached.clone(), v_line.clone()])?) {
            continue 'l1290;
        }
        v_score = self::_how_much_of_the_thing_the_entry_uses(&[v_reached.clone(), v_said.clone()])?;
        if rt::gt(&v_score, &v_best_score)? {
            let p1293_0 = v_widened.clone();
            let p1293_1 = v_score.clone();
            v_best = p1293_0;
            v_best_score = p1293_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_whole_topic: rt::Sig = rt::Sig { name: "_the_whole_topic", params: &["line", "record_text", "memory"], positional: 3, vararg: false, kwarg: false };

/// True when the entry's own answer talks about the thing the line asks about.
///
/// An entry is keyed on the words people use for its subject, so an entry about moving house
/// with children is keyed on "school" while its answer is about council tax, the GP and the
/// meters. After "we are thinking of moving to leeds", "what are the schools like" was widened
/// to reach it and got a list of admin for a different question; the search hedge it had before
/// was the better reply. So the answer the widening reaches has to use one of the line's own
/// words - the driving lessons answer says "lessons", the wedding budget answer says "costs" -
/// and a line with no content word of its own is let through, because there is nothing to check.
pub fn _the_answer_is_about_what_the_line_names(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_line = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_named = V::Undef;
    let mut v_said = V::Undef;
    v_asked = V::list({ let mut l1294: Vec<V> = Vec::new();
    for x1295 in rt::iter(&self::keywords(&[v_line.clone()])?)? {
    let v_word = x1295;
    if !rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? { continue; }
    l1294.push(v_word.clone());
    }
l1294 });
    if !rt::truthy(&v_asked) {
        return Ok(V::Bool(true));
    }
    v_named = V::list({ let mut l1296: Vec<V> = Vec::new();
    for x1297 in rt::iter(&v_asked)? {
    let v_word = x1297;
    if !!rt::contains(&rt::g(n::G_ASK_SHAPE_WORDS), &v_word)? { continue; }
    l1296.push(v_word.clone());
    }
l1296 });
    if !rt::truthy(&v_named) {
        return Ok(V::Bool(false));
    }
    v_said = self::words(&[rt::str(&{ let o1298 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 111 /* reply */).clone(), rt::k(K + 3 /*  */).clone()], &[])?; if rt::truthy(&o1298) { o1298 } else { rt::k(K + 3 /*  */).clone() } })])?;
    return Ok(V::Bool({ let mut r1299 = false;
    'g1299: for x1300 in rt::iter(&v_named)? {
    let v_word = x1300;
    for x1301 in rt::iter(&v_said)? {
    let v_token = x1301;
    if rt::truthy(&self::alike(&[v_word.clone(), v_token.clone()])?) { r1299 = true; break 'g1299; }
    }
    }
r1299 }));
}
static SIG__the_answer_is_about_what_the_line_names: rt::Sig = rt::Sig { name: "_the_answer_is_about_what_the_line_names", params: &["entry", "line"], positional: 2, vararg: false, kwarg: false };

/// True when the reply the entry gives has already been said in this conversation.
pub fn _already_answered_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_reply = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_turn = V::Undef;
    let mut v_said = V::Undef;
    v_reply = rt::strip(&rt::str(&{ let o1302 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 111 /* reply */).clone(), rt::k(K + 3 /*  */).clone()], &[])?; if rt::truthy(&o1302) { o1302 } else { rt::k(K + 3 /*  */).clone() } }))?;
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    v_opening = rt::method(rt::k(K + 10 /*   */), "join", &[rt::slice(&rt::split(&rt::lower(&v_reply)?)?, &V::None, &V::Int(8), &V::None)?], &[])?;
    'l1307: for x1303 in rt::iter(&{ let o1304 = rt::get(&{ let o1306 = v_memory.clone(); if rt::truthy(&o1306) { o1306 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 19 /* turns */))?; if rt::truthy(&o1304) { o1304 } else { V::list(vec![]) } })? {
        v_turn = x1303;
        if !rt::isa(&v_turn, &[B::dict]) {
            continue 'l1307;
        }
        v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o1308 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o1308) { o1308 } else { rt::k(K + 3 /*  */).clone() } }))?)?], &[])?;
        if (rt::truthy(&v_said) && rt::truthy(&rt::method(&v_said, "startswith", &[v_opening.clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__already_answered_here: rt::Sig = rt::Sig { name: "_already_answered_here", params: &["entry", "memory"], positional: 2, vararg: false, kwarg: false };

/// How many of the thing's own content words the entry the widening reached is keyed on.
pub fn _how_much_of_the_thing_the_entry_uses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_said = a[1].clone();
    let mut v_keyed = V::Undef;
    v_keyed = self::_key_words_of(&[v_entry.clone()])?;
    return Ok(V::int(rt::len(&V::list({ let mut l1309: Vec<V> = Vec::new();
    for x1310 in rt::iter(&self::keywords(&[v_said.clone()])?)? {
    let v_word = x1310;
    if !(rt::gt(&V::int(rt::len(&v_word)?), &V::Int(2))? && { let mut r1311 = false;
    'g1311: for x1312 in rt::iter(&v_keyed)? {
    let v_key = x1312;
    if rt::truthy(&self::alike(&[v_word.clone(), v_key.clone()])?) { r1311 = true; break 'g1311; }
    }
r1311 }) { continue; }
    l1309.push(v_word.clone());
    }
l1309 }))?));
}
static SIG__how_much_of_the_thing_the_entry_uses: rt::Sig = rt::Sig { name: "_how_much_of_the_thing_the_entry_uses", params: &["entry", "said"], positional: 2, vararg: false, kwarg: false };

/// The things the chat has named, newest first, to read a follow-up against.
///
/// The topic the line leans on is not always the one that can answer it. "im learning to drive"
/// then "my test is in march" then "how many lessons will i need": the newest thing the chat
/// named is the date, and read against the date the ask reaches nothing, but the plan two lines
/// back reaches the lessons answer in full. A follow-up is read against the newest thing that
/// can answer it, which is the rule the picture is worth: the chat is still on the plan.
pub fn _the_things_the_chat_named(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_record_text = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_line = a[2].clone();
    let mut v_seen = V::Undef;
    let mut v_texts = V::Undef;
    let mut v_record = V::Undef;
    let mut v_text = V::Undef;
    let mut v_said = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    v_seen = V::list(vec![]);
    v_texts = V::list(vec![rt::str(&{ let o1313 = v_record_text.clone(); if rt::truthy(&o1313) { o1313 } else { rt::k(K + 3 /*  */).clone() } })]);
    if rt::truthy(&self::_leads_a_question(&[v_line.clone()])?) {
        'l1318: for x1314 in rt::iter(&rt::b(B::reversed, &[rt::slice(&rt::b(B::list, &[{ let o1315 = rt::get(&{ let o1317 = v_memory.clone(); if rt::truthy(&o1317) { o1317 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 23 /* topics */))?; if rt::truthy(&o1315) { o1315 } else { V::list(vec![]) } }], &[])?, &V::Int(-4), &V::None, &V::None)?], &[])?)? {
            v_record = x1314;
            if rt::isa(&v_record, &[B::dict]) {
                let _ = rt::method(&v_texts, "append", &[rt::str(&{ let o1319 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1319) { o1319 } else { rt::k(K + 3 /*  */).clone() } })], &[])?;
            }
        }
    }
    'l1321: for x1320 in rt::iter(&v_texts)? {
        v_text = x1320;
        v_said = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
        if (!rt::truthy(&v_said) || rt::gt(&V::int(rt::len(&rt::split(&v_said)?)?), &V::Int(12))?) {
            continue 'l1321;
        }
        if rt::contains(&v_seen, &rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_said.clone()])?], &[])?)? {
            continue 'l1321;
        }
        let _ = rt::method(&v_seen, "append", &[rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_said.clone()])?], &[])?], &[])?;
        yielded.push(v_said.clone());
    }
    Ok(rt::generator(yielded))
}
static SIG__the_things_the_chat_named: rt::Sig = rt::Sig { name: "_the_things_the_chat_named", params: &["record_text", "memory", "line"], positional: 3, vararg: false, kwarg: false };

/// This turn's reading with the current topic's subject put back in, when the line leans
/// on it: 'and if I stuff it?' after a chicken is read as being about the chicken.
///
/// A correction is read as the topic it corrected, because memory_store has already rewritten
/// the topic with what they meant: 'sorry, I meant Florence' re-asks the Florence question.
/// Only lines the reading alone cannot answer are widened, so an answer that already fits is
/// never replaced by a guess.
pub fn followup_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_carrying_on = V::Undef;
    let mut v_slot = V::Undef;
    let mut v_aim_length = V::Undef;
    let mut v_filled_in = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_prognosis = V::Undef;
    let mut v_property_ask = V::Undef;
    let mut v_animal = V::Undef;
    let mut v_airport = V::Undef;
    let mut v_limit_ask = V::Undef;
    let mut v_line = V::Undef;
    let mut v_gathering = V::Undef;
    let mut v_reading = V::Undef;
    let mut v_period = V::Undef;
    let mut v_meal = V::Undef;
    let mut v_trip = V::Undef;
    let mut v_record = V::Undef;
    let mut v_same_ask = V::Undef;
    let mut v_brought = V::Undef;
    let mut v_situated = V::Undef;
    let mut v_leaning = V::Undef;
    let mut v_newer = V::Undef;
    let mut v_text = V::Undef;
    let mut v_extra = V::Undef;
    let mut v_not_doing = V::Undef;
    let mut v_word = V::Undef;
    let mut v_widened = V::Undef;
    let mut v_found = V::Undef;
    let mut v_said_whole = V::Undef;
    let mut v_item = V::Undef;
    let mut v_subject_words = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(v_understood.clone());
    }
    v_carrying_on = self::_carrying_on(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_carrying_on) {
        return Ok(v_carrying_on.clone());
    }
    v_slot = self::next_slot_reading(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_slot) {
        return Ok(v_slot.clone());
    }
    if rt::truthy(&self::_after_an_emergency(&[v_memory.clone()])?) {
        return Ok(v_understood.clone());
    }
    if rt::truthy(&self::_after_a_correction(&[v_memory.clone()])?) {
        return Ok(v_understood.clone());
    }
    v_aim_length = self::_the_length_of_the_aim(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_aim_length) {
        return Ok(v_aim_length.clone());
    }
    v_filled_in = self::the_pronoun_written_as_what_it_stands_for(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_filled_in) {
        return Ok(v_filled_in.clone());
    }
    v_pointed = self::the_thing_it_is(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_pointed) {
        return Ok(v_pointed.clone());
    }
    v_prognosis = self::the_prognosis_the_line_asks(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_prognosis) {
        return Ok(v_prognosis.clone());
    }
    v_property_ask = self::the_property_of_the_thing(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_property_ask) {
        return Ok(v_property_ask.clone());
    }
    v_animal = self::the_animal_the_subject_is(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_animal) {
        return Ok(v_animal.clone());
    }
    v_airport = self::the_airport_there_is(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_airport) {
        return Ok(v_airport.clone());
    }
    v_limit_ask = self::the_limit_of_the_thing(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_limit_ask) {
        return Ok(v_limit_ask.clone());
    }
    v_line = crate::memory::filler::without_the_shrug(&[rt::str(&{ let o1323 = rt::get(&v_understood, rt::k(K + 17 /* clean */))?; if rt::truthy(&o1323) { o1323 } else { { let o1322 = rt::get(&v_understood, rt::k(K + 20 /* text */))?; if rt::truthy(&o1322) { o1322 } else { rt::k(K + 3 /*  */).clone() } } } })])?;
    v_gathering = self::_a_gathering_read_as_the_food(&[v_understood.clone(), v_line.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_gathering) {
        v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w1324 = v_gathering.clone();
        rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1324)?;
        let w1325 = self::words(&[v_gathering.clone()])?;
        rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1325)?;
        if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
            let w1326 = v_gathering.clone();
            rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1326)?;
        }
        return Ok(v_reading.clone());
    }
    v_period = self::the_period_they_ask_about(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_period) {
        v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w1327 = v_period.clone();
        rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1327)?;
        let w1328 = self::words(&[v_period.clone()])?;
        rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1328)?;
        if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
            let w1329 = v_period.clone();
            rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1329)?;
        }
        return Ok(v_reading.clone());
    }
    v_meal = self::meal_follow_up(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_meal) {
        return Ok(v_meal.clone());
    }
    v_trip = self::the_weather_of_the_trip(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_trip) {
        v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w1330 = v_trip.clone();
        rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1330)?;
        let w1331 = self::words(&[v_trip.clone()])?;
        rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1331)?;
        if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
            let w1332 = v_trip.clone();
            rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1332)?;
        }
        return Ok(v_reading.clone());
    }
    v_record = self::carried_topic(&[v_memory.clone(), v_line.clone()])?;
    if (rt::is_none(&v_record) || rt::truthy(&self::left_for_a_blank(&[v_memory.clone(), v_line.clone()])?)) {
        return Ok(v_understood.clone());
    }
    v_same_ask = self::how_much_of_the_thing_in_hand(&[v_line.clone(), v_memory.clone()])?;
    if rt::truthy(&v_same_ask) {
        v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w1333 = v_same_ask.clone();
        rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1333)?;
        let w1334 = self::words(&[v_same_ask.clone()])?;
        rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1334)?;
        if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
            let w1335 = v_same_ask.clone();
            rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1335)?;
        }
        return Ok(v_reading.clone());
    }
    v_brought = self::the_thing_the_subject_brings(&[v_understood.clone(), v_memory.clone()])?;
    if !rt::is_none(&v_brought) {
        v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w1336 = v_brought.clone();
        rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1336)?;
        let w1337 = self::words(&[v_brought.clone()])?;
        rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1337)?;
        if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
            let w1338 = v_brought.clone();
            rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1338)?;
        }
        return Ok(v_reading.clone());
    }
    if rt::truthy(&self::elided_ask(&[v_line.clone()])?) {
        v_situated = self::carry_the_ask(&[v_line.clone(), rt::str(&{ let o1339 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1339) { o1339 } else { rt::k(K + 3 /*  */).clone() } }), v_understood.clone(), v_memory.clone()])?;
        if !rt::is_none(&v_situated) {
            v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
            let w1340 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_situated))?)?], &[])?;
            rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1340)?;
        }
    }
    v_leaning = self::_the_turn_we_lean_on(&[v_understood.clone(), v_memory.clone()])?;
    if (!rt::is_none(&v_leaning) && rt::truthy(&self::_said_later_than(&[v_leaning.clone(), v_record.clone()])?)) {
        v_newer = self::_widened(&[v_line.clone(), v_understood.clone(), v_leaning.clone(), v_memory.clone()])?;
        if !rt::is_none(&v_newer) {
            v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
            let w1341 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_newer))?)?], &[])?;
            rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1341)?;
            let w1342 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
            rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1342)?;
            if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
                let w1343 = rt::index(&v_reading, rt::k(K + 17 /* clean */))?;
                rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1343)?;
            }
            return Ok(v_reading.clone());
        }
    }
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 155 /* intent */))?, "correction") {
        v_text = rt::str(&{ let o1344 = rt::get(&{ let o1346 = v_record.clone(); if rt::truthy(&o1346) { o1346 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o1344) { o1344 } else { rt::k(K + 3 /*  */).clone() } });
        if (!rt::truthy(&rt::strip(&v_text)?) || rt::eq(&rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_text.clone()])?], &[])?, &rt::method(rt::k(K + 10 /*   */), "join", &[self::words(&[v_line.clone()])?], &[])?)) {
            return Ok(v_understood.clone());
        }
    } else {
        if (rt::truthy(&self::bare_question(&[v_understood.clone(), v_memory.clone()])?) && rt::is_none(&self::carry_the_ask(&[v_line.clone(), rt::str(&{ let o1347 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1347) { o1347 } else { rt::k(K + 3 /*  */).clone() } }), v_understood.clone(), v_memory.clone()])?)) {
            v_extra = V::list(vec![]);
            v_not_doing = self::_what_they_are_not_doing(&[{ let o1348 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1348) { o1348 } else { rt::k(K + 3 /*  */).clone() } }])?;
            'l1350: for x1349 in rt::iter(&self::_subject_words_to_carry(&[v_record.clone(), v_line.clone(), v_memory.clone()])?)? {
                v_word = x1349;
                if rt::contains(&v_not_doing, &v_word)? {
                    continue 'l1350;
                }
                if rt::truthy(&self::_how_they_feel(&[v_word.clone()])?) {
                    continue 'l1350;
                }
                if (!rt::contains(&self::words(&[v_line.clone()])?, &v_word)? && !rt::contains(&v_extra, &v_word)?) {
                    let _ = rt::method(&v_extra, "append", &[v_word.clone()], &[])?;
                }
            }
            if !rt::truthy(&v_extra) {
                return Ok(v_understood.clone());
            }
            v_widened = rt::add(&rt::add(&v_line, rt::k(K + 10 /*   */))?, &rt::method(rt::k(K + 10 /*   */), "join", &[v_extra.clone()], &[])?)?;
            v_found = self::_entry(&[v_widened.clone()])?;
            if rt::is_none(&v_found) {
                v_said_whole = rt::method(rt::k(K + 10 /*   */), "join", &[rt::add(&rt::split(&rt::str(&{ let o1351 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1351) { o1351 } else { rt::k(K + 3 /*  */).clone() } }))?, &V::list(vec![v_line.clone()]))?], &[])?;
                v_item = self::_entry(&[v_said_whole.clone()])?;
                if (rt::is_none(&v_item) || !{ let mut r1352 = false;
                'g1352: for x1353 in rt::iter(&v_extra)? {
                let v_word = x1353;
                if rt::truthy(&self::_keyed_to(&[self::_key_words_of(&[v_item.clone()])?, v_word.clone()])?) { r1352 = true; break 'g1352; }
                }
r1352 }) {
                    return Ok(v_understood.clone());
                }
                v_text = v_said_whole.clone();
            } else {
                v_text = v_widened.clone();
            }
        } else {
            if !rt::truthy(&self::_still_the_topic(&[v_record.clone(), v_memory.clone()])?) {
                return Ok(v_understood.clone());
            } else {
                if rt::truthy(&self::leans_on_topic(&[v_understood.clone(), v_memory.clone()])?) {
                    v_subject_words = self::_subject_words_to_carry(&[v_record.clone(), v_line.clone(), v_memory.clone()])?;
                    if (!rt::truthy(&v_subject_words) || { let mut r1354 = true;
                    'g1354: for x1355 in rt::iter(&v_subject_words)? {
                    let v_word = x1355;
                    if !rt::contains(&self::words(&[v_line.clone()])?, &v_word)? { r1354 = false; break 'g1354; }
                    }
r1354 }) {
                        return Ok(v_understood.clone());
                    }
                    v_text = self::widen(&[v_line.clone(), v_subject_words.clone(), rt::str(&{ let o1356 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1356) { o1356 } else { rt::k(K + 3 /*  */).clone() } })])?;
                    if rt::is_none(&v_text) {
                        v_text = self::carry_the_ask(&[v_line.clone(), rt::str(&{ let o1357 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1357) { o1357 } else { rt::k(K + 3 /*  */).clone() } }), v_understood.clone(), v_memory.clone()])?;
                    }
                    if rt::is_none(&v_text) {
                        v_text = self::_constrains_the_ask(&[v_line.clone(), rt::str(&{ let o1358 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1358) { o1358 } else { rt::k(K + 3 /*  */).clone() } })])?;
                    }
                    if rt::is_none(&v_text) {
                        v_text = self::_the_whole_topic(&[v_line.clone(), rt::str(&{ let o1359 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1359) { o1359 } else { rt::k(K + 3 /*  */).clone() } }), v_memory.clone()])?;
                    }
                    if rt::is_none(&v_text) {
                        return Ok(v_understood.clone());
                    }
                } else {
                    v_text = self::carry_the_ask(&[v_line.clone(), rt::str(&{ let o1360 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1360) { o1360 } else { rt::k(K + 3 /*  */).clone() } }), v_understood.clone(), v_memory.clone()])?;
                    if rt::is_none(&v_text) {
                        v_text = self::_constrains_the_ask(&[v_line.clone(), rt::str(&{ let o1361 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1361) { o1361 } else { rt::k(K + 3 /*  */).clone() } })])?;
                    }
                    if rt::is_none(&v_text) {
                        v_text = self::_the_whole_topic(&[v_line.clone(), rt::str(&{ let o1362 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1362) { o1362 } else { rt::k(K + 3 /*  */).clone() } }), v_memory.clone()])?;
                    }
                    if rt::is_none(&v_text) {
                        return Ok(v_understood.clone());
                    }
                }
            }
        }
    }
    v_reading = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w1363 = rt::method(rt::k(K + 10 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_text))?)?], &[])?;
    rt::set_index(&v_reading, rt::k(K + 17 /* clean */), w1363)?;
    let w1364 = self::words(&[rt::index(&v_reading, rt::k(K + 17 /* clean */))?])?;
    rt::set_index(&v_reading, rt::k(K + 21 /* words */), w1364)?;
    if rt::contains(&v_reading, rt::k(K + 171 /* norm_text */))? {
        let w1365 = rt::index(&v_reading, rt::k(K + 17 /* clean */))?;
        rt::set_index(&v_reading, rt::k(K + 171 /* norm_text */), w1365)?;
    }
    return Ok(v_reading.clone());
}
static SIG_followup_reading: rt::Sig = rt::Sig { name: "followup_reading", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

/// File the line, and note what filing it put on the record the chat is on.
///
/// The words a line adds are what the next line is looked up with, so they are worth keeping
/// ("does beer work" after the slugs is still about the slugs). But the reply to that line can be
/// a step back - "I don't know enough to answer that honestly" - and then nothing about the thing
/// was answered: what the turn added is taken back once the reply is known, in
/// `the_step_back_takes_its_words_back`.
pub fn note(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_kind = a[2].clone();
    let mut v_before = V::Undef;
    let mut v_previous = V::Undef;
    let mut v_record = V::Undef;
    let _ = self::_the_step_back_is_undone(&[v_memory.clone()])?;
    v_before = self::_the_words_before_the_turn(&[v_memory.clone()])?;
    v_previous = self::current(&[v_memory.clone()])?;
    v_record = self::_note(&[v_memory.clone(), v_text.clone(), v_kind.clone()])?;
    let _ = self::_the_words_this_turn(&[v_memory.clone(), v_before.clone(), v_record.clone(), v_previous.clone()])?;
    return Ok(v_record.clone());
}
static SIG_note: rt::Sig = rt::Sig { name: "note", params: &["memory", "text", "kind"], positional: 3, vararg: false, kwarg: false };

/// What the bot said last, from the history the store keeps.
pub fn _the_reply_to_the_turn_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_turn = V::Undef;
    'l1368: for x1366 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o1367 = rt::get(&v_memory, rt::k(K + 19 /* turns */))?; if rt::truthy(&o1367) { o1367 } else { rt::k(K + 25).clone() } }], &[])?], &[])?)? {
        v_turn = x1366;
        if (rt::isa(&v_turn, &[B::dict]) && rt::truthy(&rt::get(&v_turn, rt::k(K + 40 /* bot */))?)) {
            return Ok(rt::str(&{ let o1369 = rt::get(&v_turn, rt::k(K + 40 /* bot */))?; if rt::truthy(&o1369) { o1369 } else { rt::k(K + 3 /*  */).clone() } }));
        }
    }
    return Ok(rt::k(K + 3 /*  */).clone());
}
static SIG__the_reply_to_the_turn_before: rt::Sig = rt::Sig { name: "_the_reply_to_the_turn_before", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Take back the words the turn before added when its reply was a step back.
///
/// The reply is composed after the store has filed the line, so what the turn added is noted
/// then and taken back here, at the start of the next turn. The store observes before any module
/// answers, so the next line is still looked up with the record as it stood when the step back
/// was the answer to the line before it.
pub fn _the_step_back_is_undone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_said = V::Undef;
    if !(rt::contains(&v_memory, &rt::g(n::G_WORDS_THIS_TURN))? || rt::contains(&v_memory, &rt::g(n::G_TURN_TOPIC))?) {
        return Ok(V::None);
    }
    v_said = self::_the_reply_to_the_turn_before(&[v_memory.clone()])?;
    if !rt::truthy(&v_said) {
        let _ = rt::method(&v_memory, "pop", &[rt::g(n::G_WORDS_THIS_TURN), V::None], &[])?;
        let _ = rt::method(&v_memory, "pop", &[rt::g(n::G_TURN_TOPIC), V::None], &[])?;
        return Ok(V::None);
    }
    return Ok(self::the_step_back_takes_its_words_back(&[v_memory.clone(), v_said.clone()])?);
}
static SIG__the_step_back_is_undone: rt::Sig = rt::Sig { name: "_the_step_back_is_undone", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// The words each record holds, by the words of the line it came from.
pub fn _the_words_before_the_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_held = V::Undef;
    let mut v_record = V::Undef;
    v_held = V::dict(rt::Dict::default());
    'l1372: for x1371 in rt::iter(&self::_the_records(&[v_memory.clone()])?)? {
        v_record = x1371;
        let w1374 = rt::b(B::list, &[{ let o1373 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o1373) { o1373 } else { rt::k(K + 25).clone() } }], &[])?;
        rt::set_index(&v_held, &rt::str(&{ let o1375 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1375) { o1375 } else { rt::k(K + 3 /*  */).clone() } }), w1374)?;
    }
    return Ok(v_held.clone());
}
static SIG__the_words_before_the_turn: rt::Sig = rt::Sig { name: "_the_words_before_the_turn", params: &["memory"], positional: 1, vararg: false, kwarg: false };

pub fn _the_records(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_record = V::Undef;
    let mut yielded: Vec<V> = Vec::new();
    'l1378: for x1376 in rt::iter(&rt::add(&V::list(vec![rt::get(&v_memory, rt::k(K + 22 /* topic */))?]), &rt::b(B::list, &[{ let o1377 = rt::get(&v_memory, rt::k(K + 23 /* topics */))?; if rt::truthy(&o1377) { o1377 } else { rt::k(K + 25).clone() } }], &[])?)?)? {
        v_record = x1376;
        if rt::isa(&v_record, &[B::dict]) {
            yielded.push(v_record.clone());
        }
    }
    Ok(rt::generator(yielded))
}
static SIG__the_records: rt::Sig = rt::Sig { name: "_the_records", params: &["memory"], positional: 1, vararg: false, kwarg: false };

/// Note what this turn added to the record, and which record it left in place.
pub fn _the_words_this_turn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_before = a[1].clone();
    let mut v_record = a[2].clone();
    let mut v_previous = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_added = V::Undef;
    let _ = rt::method(&v_memory, "pop", &[rt::g(n::G_WORDS_THIS_TURN), V::None], &[])?;
    let _ = rt::method(&v_memory, "pop", &[rt::g(n::G_TURN_TOPIC), V::None], &[])?;
    if !rt::isa(&v_record, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::str(&{ let o1379 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1379) { o1379 } else { rt::k(K + 3 /*  */).clone() } });
    v_added = V::list({ let mut l1380: Vec<V> = Vec::new();
    for x1381 in rt::iter(&{ let o1382 = rt::get(&v_record, rt::k(K + 21 /* words */))?; if rt::truthy(&o1382) { o1382 } else { rt::k(K + 25).clone() } })? {
    let v_word = x1381;
    if !!rt::contains(&rt::method(&v_before, "get", &[v_said.clone(), rt::k(K + 25).clone()], &[])?, &v_word)? { continue; }
    l1380.push(v_word.clone());
    }
l1380 });
    if rt::truthy(&v_added) {
        let w1384 = { let mut d1383 = rt::Dict::default();
rt::dict_put(&mut d1383, rt::k(K + 20 /* text */).clone(), v_said.clone())?;
rt::dict_put(&mut d1383, rt::k(K + 21 /* words */).clone(), v_added.clone())?;
V::dict(d1383) };
        rt::set_index(&v_memory, &rt::g(n::G_WORDS_THIS_TURN), w1384)?;
    }
    let w1388 = { let mut d1385 = rt::Dict::default();
rt::dict_put(&mut d1385, rt::k(K + 20 /* text */).clone(), v_said.clone())?;
rt::dict_put(&mut d1385, rt::k(K + 28 /* of */).clone(), rt::str(&{ let o1386 = rt::get(&v_record, rt::k(K + 28 /* of */))?; if rt::truthy(&o1386) { o1386 } else { rt::k(K + 3 /*  */).clone() } }))?;
rt::dict_put(&mut d1385, rt::k(K + 204 /* was */).clone(), if rt::isa(&v_previous, &[B::dict]) { rt::str(&{ let o1387 = rt::get(&v_previous, rt::k(K + 20 /* text */))?; if rt::truthy(&o1387) { o1387 } else { rt::k(K + 3 /*  */).clone() } }) } else { rt::k(K + 3 /*  */).clone() })?;
V::dict(d1385) };
    rt::set_index(&v_memory, &rt::g(n::G_TURN_TOPIC), w1388)?;
    Ok(V::None)
}
static SIG__the_words_this_turn: rt::Sig = rt::Sig { name: "_the_words_this_turn", params: &["memory", "before", "record", "previous"], positional: 4, vararg: false, kwarg: false };

/// True when the reply is one of the pools that say the bot cannot answer this.
pub fn _a_step_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let _ = rt::import_from(crate::compose::ID, "fallback")?;
    let r1389: Result<(), rt::Exc> = 't1389: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t1389, rt::call(&rt::g(crate::compose::fallback::n::G_is_a_hedge), &[rt::tr!('t1389, rt::strip(&rt::str(&{ let o1390 = v_reply.clone(); if rt::truthy(&o1390) { o1390 } else { rt::k(K + 3 /*  */).clone() } })))], &[])))));
        Ok(())
    };
    if let Err(e1389) = r1389 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG__a_step_back: rt::Sig = rt::Sig { name: "_a_step_back", params: &["reply"], positional: 1, vararg: false, kwarg: false };

/// Put back the thing the chat was on when this turn's detail about it was only stepped back from.
pub fn _the_detail_steps_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_noted = V::Undef;
    let mut v_back = V::Undef;
    let mut v_record = V::Undef;
    let mut v_older = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_said = V::Undef;
    let mut v_topics = V::Undef;
    v_noted = rt::method(&v_memory, "pop", &[rt::g(n::G_TURN_TOPIC), V::None], &[])?;
    if (!rt::isa(&v_noted, &[B::dict]) || !rt::truthy(&self::_a_step_back(&[v_reply.clone()])?)) {
        return Ok(V::None);
    }
    v_back = { let o1392 = rt::str(&{ let o1393 = rt::get(&v_noted, rt::k(K + 28 /* of */))?; if rt::truthy(&o1393) { o1393 } else { rt::k(K + 3 /*  */).clone() } }); if rt::truthy(&o1392) { o1392 } else { rt::str(&{ let o1391 = rt::get(&v_noted, rt::k(K + 204 /* was */))?; if rt::truthy(&o1391) { o1391 } else { rt::k(K + 3 /*  */).clone() } }) } };
    if (!rt::truthy(&v_back) || rt::eq(&v_back, &rt::str(&{ let o1394 = rt::get(&v_noted, rt::k(K + 20 /* text */))?; if rt::truthy(&o1394) { o1394 } else { rt::k(K + 3 /*  */).clone() } }))) {
        return Ok(V::None);
    }
    v_record = self::current(&[v_memory.clone()])?;
    if (!rt::isa(&v_record, &[B::dict]) || !rt::eq(&rt::str(&{ let o1396 = rt::get(&v_record, rt::k(K + 20 /* text */))?; if rt::truthy(&o1396) { o1396 } else { rt::k(K + 3 /*  */).clone() } }), &rt::str(&{ let o1395 = rt::get(&v_noted, rt::k(K + 20 /* text */))?; if rt::truthy(&o1395) { o1395 } else { rt::k(K + 3 /*  */).clone() } }))) {
        return Ok(V::None);
    }
    v_older = V::None;
    'l1399: for x1397 in rt::iter(&{ let o1398 = rt::get(&v_memory, rt::k(K + 23 /* topics */))?; if rt::truthy(&o1398) { o1398 } else { rt::k(K + 25).clone() } })? {
        v_kept = x1397;
        if (rt::isa(&v_kept, &[B::dict]) && rt::eq(&rt::str(&{ let o1400 = rt::get(&v_kept, rt::k(K + 20 /* text */))?; if rt::truthy(&o1400) { o1400 } else { rt::k(K + 3 /*  */).clone() } }), &v_back)) {
            v_older = v_kept.clone();
        }
    }
    if !rt::isa(&v_older, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::b(B::dict, &[v_older.clone()], &[])?;
    let w1401 = v_said.clone();
    rt::set_index(&v_memory, rt::k(K + 22 /* topic */), w1401)?;
    v_topics = rt::get(&v_memory, rt::k(K + 23 /* topics */))?;
    if rt::isa(&v_topics, &[B::list]) {
        let w1407 = V::list({ let mut l1402: Vec<V> = Vec::new();
        for x1403 in rt::iter(&v_topics)? {
        let v_other = x1403;
        if !(!rt::is(&v_other, &v_older) && !rt::eq(&rt::str(&{ let o1404 = rt::get(&{ let o1406 = v_other.clone(); if rt::truthy(&o1406) { o1406 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 20 /* text */))?; if rt::truthy(&o1404) { o1404 } else { rt::k(K + 3 /*  */).clone() } }), &v_back)) { continue; }
        l1402.push(v_other.clone());
        }
l1402 });
        rt::set_slice(&v_topics, &V::None, &V::None, &w1407)?;
        let _ = rt::method(&v_topics, "append", &[v_said.clone()], &[])?;
    }
    return Ok(v_said.clone());
}
static SIG__the_detail_steps_back: rt::Sig = rt::Sig { name: "_the_detail_steps_back", params: &["memory", "reply"], positional: 2, vararg: false, kwarg: false };

/// Undo this turn's word merge when the turn stepped back, so the next line is not looked up
/// with words nobody answered.
pub fn the_step_back_takes_its_words_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reply = a[1].clone();
    let mut v_noted = V::Undef;
    let mut v_words = V::Undef;
    let mut v_took_back = V::Undef;
    let mut v_kept = V::Undef;
    let _ = self::_the_detail_steps_back(&[v_memory.clone(), v_reply.clone()])?;
    v_noted = rt::method(&v_memory, "pop", &[rt::g(n::G_WORDS_THIS_TURN), V::None], &[])?;
    if (!rt::isa(&v_noted, &[B::dict]) || !rt::truthy(&self::_a_step_back(&[v_reply.clone()])?)) {
        return Ok(V::None);
    }
    v_words = rt::b(B::list, &[{ let o1408 = rt::get(&v_noted, rt::k(K + 21 /* words */))?; if rt::truthy(&o1408) { o1408 } else { rt::k(K + 25).clone() } }], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_took_back = V::None;
    'l1410: for x1409 in rt::iter(&self::_the_records(&[v_memory.clone()])?)? {
        v_kept = x1409;
        if !rt::eq(&rt::str(&{ let o1412 = rt::get(&v_kept, rt::k(K + 20 /* text */))?; if rt::truthy(&o1412) { o1412 } else { rt::k(K + 3 /*  */).clone() } }), &rt::str(&{ let o1411 = rt::get(&v_noted, rt::k(K + 20 /* text */))?; if rt::truthy(&o1411) { o1411 } else { rt::k(K + 3 /*  */).clone() } })) {
            continue 'l1410;
        }
        let w1416 = V::list({ let mut l1413: Vec<V> = Vec::new();
        for x1414 in rt::iter(&{ let o1415 = rt::get(&v_kept, rt::k(K + 21 /* words */))?; if rt::truthy(&o1415) { o1415 } else { rt::k(K + 25).clone() } })? {
        let v_word = x1414;
        if !!rt::contains(&v_words, &v_word)? { continue; }
        l1413.push(v_word.clone());
        }
l1413 });
        rt::set_index(&v_kept, rt::k(K + 21 /* words */), w1416)?;
        v_took_back = rt::index(&v_kept, rt::k(K + 21 /* words */))?;
    }
    return Ok(v_took_back.clone());
}
static SIG_the_step_back_takes_its_words_back: rt::Sig = rt::Sig { name: "the_step_back_takes_its_words_back", params: &["memory", "reply"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_NEGATIVE, rt::import_from(crate::understanding::kinds::ID, "NEGATIVE")?);
    rt::gset(n::G_POSITIVE, rt::import_from(crate::understanding::kinds::ID, "POSITIVE")?);
    rt::gset(n::G_without_the_shrug, rt::import_from(crate::memory::filler::ID, "without_the_shrug")?);
    rt::gset(n::G_quoted, rt::import_from(crate::memory::ID, "quotes")?);
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 205 /* [a-z0-9]+(?:'[a-z]+)? */), &V::Int(0))?);
    rt::gset(n::G_STOPWORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 206))?], &[])?);
    rt::gset(n::G_ACKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 207))?], &[])?);
    rt::gset(n::G_GREET, rt::b(B::frozenset, &[rt::split(rt::k(K + 208))?], &[])?);
    rt::gset(n::G_REFERRING, rt::b(B::frozenset, &[rt::split(rt::k(K + 209))?], &[])?);
    rt::gset(n::G_ORDERING, rt::b(B::frozenset, &[rt::split(rt::k(K + 210))?], &[])?);
    rt::gset(n::G_ABOUT_ANOTHER, rt::pattern(rt::k(K + 211 /* \\b(?:what|how) about\\b */), &V::Int(0))?);
    rt::gset(n::G_PART_OF_THE_ONE, rt::pattern(rt::k(K + 212), &V::Int(0))?);
    rt::gset(n::G_CONTINUATION_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 213))?], &[])?);
    rt::gset(n::G_MEASURE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 214))?], &[])?);
    rt::gset(n::G_PROPERTY, rt::pattern(rt::k(K + 215), &V::Int(0))?);
    rt::gset(n::G_KIND_ASK, rt::pattern(rt::k(K + 216), &V::Int(0))?);
    rt::gset(n::G_SWITCHERS, rt::k(K + 217).clone());
    rt::gset(n::G_RETURN_LEAD, rt::pattern(rt::k(K + 218), &V::Int(0))?);
    rt::gset(n::G_CASUAL_LEAD, rt::pattern(rt::k(K + 219), &V::Int(0))?);
    rt::gset(n::G_CASUAL_OPEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 220 /* a an the my our your that this those these */))?], &[])?);
    rt::gset(n::G_CASUAL_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 221))?], &[])?);
    rt::gset(n::G_RETURN_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 222))?], &[])?);
    rt::gset(n::G_RETURN_ASKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 223))?], &[])?);
    rt::gset(n::G_RETURN_ASKS, rt::bit_or(&rt::g_checked(n::G_RETURN_ASKS, "RETURN_ASKS")?, &rt::freeze({ let mut t1417 = rt::Set::default();
    for x1418 in rt::iter(rt::k(K + 224))? {
    let v_word = x1418;
    let y1417 = rt::add(&v_word, rt::k(K + 8 /* s */))?;
    rt::set_put(&mut t1417, y1417)?;
    }
t1417 }))?);
    rt::gset(n::G_words, rt::def(&SIG_words, vec![], self::words));
    rt::gset(n::G_stem, rt::def(&SIG_stem, vec![], self::stem));
    rt::gset(n::G_keywords, rt::def(&SIG_keywords, vec![], self::keywords));
    rt::gset(n::G_NOT_DOING, rt::pattern(rt::k(K + 225), &V::Int(2))?);
    rt::gset(n::G__what_they_are_not_doing, rt::def(&SIG__what_they_are_not_doing, vec![], self::_what_they_are_not_doing));
    rt::gset(n::G_ENDINGS, rt::k(K + 226).clone());
    rt::gset(n::G_forms, rt::def(&SIG_forms, vec![], self::forms));
    rt::gset(n::G_content, rt::def(&SIG_content, vec![], self::content));
    rt::gset(n::G_is_ack, rt::def(&SIG_is_ack, vec![], self::is_ack));
    rt::gset(n::G_is_small_talk, rt::def(&SIG_is_small_talk, vec![V::Undef, V::None], self::is_small_talk));
    rt::gset(n::G__a_place_the_line_moves, rt::def(&SIG__a_place_the_line_moves, vec![], self::_a_place_the_line_moves));
    rt::gset(n::G__asks_about_the_bot, rt::def(&SIG__asks_about_the_bot, vec![], self::_asks_about_the_bot));
    rt::gset(n::G__note, rt::def(&SIG__note, vec![V::Undef, V::Undef, V::None], self::_note));
    rt::gset(n::G__the_record_they_came_back_to, rt::def(&SIG__the_record_they_came_back_to, vec![], self::_the_record_they_came_back_to));
    rt::gset(n::G__back_to, rt::def(&SIG__back_to, vec![], self::_back_to));
    rt::gset(n::G_AIM_FRAME, rt::pattern(rt::k(K + 227), &V::Int(2))?);
    rt::gset(n::G_A_DEADLINE, rt::pattern(rt::k(K + 228 /* \\b(?:before|by|until|till|in time for|ready for|ahead of)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_aim_without_its_deadline, rt::def(&SIG__the_aim_without_its_deadline, vec![], self::_the_aim_without_its_deadline));
    rt::gset(n::G__asks_which_kind, rt::def(&SIG__asks_which_kind, vec![], self::_asks_which_kind));
    rt::gset(n::G_ASPECT_OF_IT, rt::pattern(rt::k(K + 229), &V::Int(2))?);
    rt::gset(n::G_ASPECT_IS_A_PRONOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 230))?], &[])?);
    rt::gset(n::G__asks_an_aspect_of_the_thing, rt::def(&SIG__asks_an_aspect_of_the_thing, vec![], self::_asks_an_aspect_of_the_thing));
    rt::gset(n::G__reaches_another_thing, rt::def(&SIG__reaches_another_thing, vec![], self::_reaches_another_thing));
    rt::gset(n::G_OWN_THING, rt::pattern(rt::k(K + 231 /* \\b(?:my|our|your|his|her|their|the)\\s+([a-z]+) */), &V::Int(0))?);
    rt::gset(n::G__names_a_thing_of_its_own, rt::def(&SIG__names_a_thing_of_its_own, vec![V::Undef, V::Undef, V::None], self::_names_a_thing_of_its_own));
    rt::gset(n::G__names_a_place_of_its_own, rt::def(&SIG__names_a_place_of_its_own, vec![V::Undef, V::Undef, V::None], self::_names_a_place_of_its_own));
    rt::gset(n::G__only_adds_a_person_to_the_thing, rt::def(&SIG__only_adds_a_person_to_the_thing, vec![], self::_only_adds_a_person_to_the_thing));
    rt::gset(n::G_JOINS_THE_THING, rt::pattern(rt::k(K + 232 /* \\b(?:too|as well|along|coming|comes|with (?:me|us))\\b */), &V::Int(0))?);
    rt::gset(n::G_ABOUT_THE_PERSON, rt::pattern(rt::k(K + 233), &V::Int(0))?);
    rt::gset(n::G_PRONOUN_PERSON, rt::pattern(rt::k(K + 234 /* \\b(?:he|she|they|him|her|them)\\b */), &V::Int(0))?);
    rt::gset(n::G_MEASURE, rt::b(B::frozenset, &[rt::const_set(rt::k(K + 235), false)], &[])?);
    rt::gset(n::G__another_area, rt::def(&SIG__another_area, vec![], self::_another_area));
    rt::gset(n::G__a_detail_of_what_we_are_on, rt::def(&SIG__a_detail_of_what_we_are_on, vec![], self::_a_detail_of_what_we_are_on));
    rt::gset(n::G__a_part_of_the_record, rt::def(&SIG__a_part_of_the_record, vec![], self::_a_part_of_the_record));
    rt::gset(n::G__names_another_subject, rt::def(&SIG__names_another_subject, vec![V::Undef, V::Undef, V::None], self::_names_another_subject));
    rt::gset(n::G__leans_back, rt::def(&SIG__leans_back, vec![], self::_leans_back));
    rt::gset(n::G__points_at_the_record, rt::def(&SIG__points_at_the_record, vec![V::Undef, V::Undef, V::None], self::_points_at_the_record));
    rt::gset(n::G__leads_a_question, rt::def(&SIG__leads_a_question, vec![], self::_leads_a_question));
    rt::gset(n::G__switches, rt::def(&SIG__switches, vec![], self::_switches));
    rt::gset(n::G__LEADS_IN, rt::pattern(rt::k(K + 236), &V::Int(2))?);
    rt::gset(n::G_opens_by_switching, rt::def(&SIG_opens_by_switching, vec![], self::opens_by_switching));
    rt::gset(n::G_CORRECTION_NOISE, rt::b(B::frozenset, &[rt::split(rt::k(K + 237))?], &[])?);
    rt::gset(n::G_DETAIL_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 238))?], &[])?);
    rt::gset(n::G__without_switchers, rt::def(&SIG__without_switchers, vec![], self::_without_switchers));
    rt::gset(n::G__only_details, rt::def(&SIG__only_details, vec![], self::_only_details));
    rt::gset(n::G_A_THING_ON_ITS_WAY, rt::pattern(rt::k(K + 239), &V::Int(2))?);
    rt::gset(n::G_NAMES_THE_THING, rt::pattern(rt::k(K + 240), &V::Int(2))?);
    rt::gset(n::G_FRESH_NAMES, V::Int(3));
    rt::gset(n::G__the_plan_a_correction_renames, rt::def(&SIG__the_plan_a_correction_renames, vec![], self::_the_plan_a_correction_renames));
    rt::gset(n::G_MY_THING_IS, rt::pattern(rt::k(K + 241 /* ^\\W*(?:my|our|the)\\s+([a-z]+)\\s+(?:is|are|was|were)\\b */), &V::Int(0))?);
    rt::gset(n::G_SHORTHAND, rt::pattern(rt::k(K + 242 /* ^\\d+(?:\\.\\d+)?\\s*[km]$|^\\d+(?:\\.\\d+)?\\s*(?:k|m)\\b */), &V::Int(0))?);
    rt::gset(n::G_RECENT_TURNS, V::Int(3));
    rt::gset(n::G_FRESH_WORDS, V::Int(2));
    rt::gset(n::G__is_a_quantity, rt::def(&SIG__is_a_quantity, vec![], self::_is_a_quantity));
    rt::gset(n::G_WHEN_OR_AMOUNT, rt::pattern(rt::k(K + 243), &V::Int(0))?);
    rt::gset(n::G_NAMED_THING, rt::pattern(rt::k(K + 244 /* \\b(?:my|our|your|his|her|their|the|a|an|some|any)\\s+[a-z] */), &V::Int(0))?);
    rt::gset(n::G__is_a_when_or_how_often, rt::def(&SIG__is_a_when_or_how_often, vec![], self::_is_a_when_or_how_often));
    rt::gset(n::G_CONSTRAINT_IS, rt::pattern(rt::k(K + 245), &V::Int(0))?);
    rt::gset(n::G_ON_A_BUDGET, rt::pattern(rt::k(K + 246), &V::Int(0))?);
    rt::gset(n::G__only_names_the_constraint, rt::def(&SIG__only_names_the_constraint, vec![], self::_only_names_the_constraint));
    rt::gset(n::G__adds_a_detail, rt::def(&SIG__adds_a_detail, vec![], self::_adds_a_detail));
    rt::gset(n::G_WHO, rt::b(B::frozenset, &[rt::split(rt::k(K + 247))?], &[])?);
    rt::gset(n::G_WHO_SAID, rt::pattern(&rt::add(&rt::add(rt::k(K + 248 /* \\b(?:my|our)\\s+( */), &rt::method(rt::k(K + 64 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_WHO, "WHO")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 249 /* )(?:'s|s)?\\b */))?, &V::Int(0))?);
    rt::gset(n::G_WHO_SAID_THIRD, rt::pattern(&rt::add(&rt::add(rt::k(K + 250 /* \\b(?:his|her|their)\\s+( */), &rt::method(rt::k(K + 64 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_WHO, "WHO")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 249 /* )(?:'s|s)?\\b */))?, &V::Int(0))?);
    rt::gset(n::G_person, rt::def(&SIG_person, vec![], self::person));
    rt::gset(n::G_A_BARE_PRONOUN_SUBJECT, rt::pattern(rt::k(K + 251), &V::Int(0))?);
    rt::gset(n::G_A_QUESTION_THEY_ASK, rt::pattern(rt::k(K + 252), &V::Int(0))?);
    rt::gset(n::G__named_inside_a_question, rt::def(&SIG__named_inside_a_question, vec![], self::_named_inside_a_question));
    rt::gset(n::G_person_named, rt::def(&SIG_person_named, vec![V::Undef, V::None], self::person_named));
    rt::gset(n::G_about, rt::def(&SIG_about, vec![], self::about));
    rt::gset(n::G_PERSON_TROUBLE, V::tuple(vec![V::tuple(vec![rt::k(K + 50 /* homeward */).clone(), rt::pattern(rt::k(K + 253), &V::Int(0))?]), V::tuple(vec![rt::k(K + 254 /* hospital */).clone(), rt::pattern(rt::k(K + 255), &V::Int(0))?]), V::tuple(vec![rt::k(K + 254 /* hospital */).clone(), rt::pattern(rt::k(K + 256), &V::Int(0))?]), V::tuple(vec![rt::k(K + 48 /* known */).clone(), rt::pattern(rt::k(K + 257), &V::Int(0))?]), V::tuple(vec![rt::k(K + 258 /* care */).clone(), rt::pattern(rt::k(K + 259), &V::Int(0))?]), V::tuple(vec![rt::k(K + 49 /* memory */).clone(), rt::pattern(rt::k(K + 260), &V::Int(0))?]), V::tuple(vec![rt::k(K + 51 /* falls */).clone(), rt::pattern(rt::k(K + 261), &V::Int(0))?]), V::tuple(vec![rt::k(K + 262 /* low */).clone(), rt::pattern(rt::k(K + 263), &V::Int(0))?]), V::tuple(vec![rt::k(K + 264 /* sleep */).clone(), rt::pattern(rt::k(K + 265), &V::Int(0))?]), V::tuple(vec![rt::k(K + 266 /* ill */).clone(), rt::pattern(rt::k(K + 267), &V::Int(0))?])]));
    rt::gset(n::G_YOUNG_PERSON, rt::pattern(rt::k(K + 268), &V::Int(0))?);
    rt::gset(n::G_FELL_OUT, rt::pattern(rt::k(K + 269), &V::Int(0))?);
    rt::gset(n::G_FALLS_FINE, rt::pattern(rt::k(K + 270), &V::Int(0))?);
    rt::gset(n::G_A_JOB_AT, rt::pattern(rt::k(K + 271), &V::Int(0))?);
    rt::gset(n::G_SOMETHING_WRONG, rt::pattern(rt::k(K + 272), &V::Int(0))?);
    rt::gset(n::G_CHANGE, rt::pattern(rt::k(K + 273), &V::Int(0))?);
    rt::gset(n::G_A_WORRY_AFTER, rt::pattern(rt::k(K + 274), &V::Int(0))?);
    rt::gset(n::G_A_CHILDS_PERSON, rt::pattern(rt::k(K + 275), &V::Int(0))?);
    rt::gset(n::G_A_GROWN_AGE, rt::pattern(rt::k(K + 276), &V::Int(0))?);
    rt::gset(n::G_REPEATED_SAID, rt::pattern(rt::k(K + 277), &V::Int(0))?);
    rt::gset(n::G_trouble, rt::def(&SIG_trouble, vec![], self::trouble));
    rt::gset(n::G__keep_person, rt::def(&SIG__keep_person, vec![], self::_keep_person));
    rt::gset(n::G__after_an_emergency, rt::def(&SIG__after_an_emergency, vec![], self::_after_an_emergency));
    rt::gset(n::G_CORRECTION_LINE, rt::pattern(rt::k(K + 278), &V::Int(2))?);
    rt::gset(n::G__after_a_correction, rt::def(&SIG__after_a_correction, vec![], self::_after_a_correction));
    rt::gset(n::G_INSIDE_A_SAFETY_THREAD, rt::k(K + 279).clone());
    rt::gset(n::G_in_a_safety_thread, rt::def(&SIG_in_a_safety_thread, vec![], self::in_a_safety_thread));
    rt::gset(n::G_WH_WORD_WITHOUT_ITS_APOSTROPHE, rt::pattern(rt::k(K + 280 /* \\b(what|how|when|where|why|who|which)s\\b */), &V::Int(0))?);
    rt::gset(n::G__the_apostrophe_back, rt::def(&SIG__the_apostrophe_back, vec![], self::_the_apostrophe_back));
    rt::gset(n::G_return_target, rt::def(&SIG_return_target, vec![], self::return_target));
    rt::gset(n::G_HELPER_ASKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 281))?], &[])?);
    rt::gset(n::G_ING_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 282))?], &[])?);
    rt::gset(n::G_VERB_PHRASE_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 283))?], &[])?);
    rt::gset(n::G_MODALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 284 /* would could should can will shall may might must ought */))?], &[])?);
    rt::gset(n::G__a_question_after_the_thing, rt::def(&SIG__a_question_after_the_thing, vec![], self::_a_question_after_the_thing));
    rt::gset(n::G__the_thing, rt::def(&SIG__the_thing, vec![], self::_the_thing));
    rt::gset(n::G__asks, rt::def(&SIG__asks, vec![], self::_asks));
    rt::gset(n::G_asks_after, rt::def(&SIG_asks_after, vec![], self::asks_after));
    rt::gset(n::G_the_thing_asked_again, rt::def(&SIG_the_thing_asked_again, vec![V::Undef, rt::k(K + 3 /*  */).clone()], self::the_thing_asked_again));
    rt::gset(n::G_the_thing_went_back_to, rt::def(&SIG_the_thing_went_back_to, vec![], self::the_thing_went_back_to));
    rt::gset(n::G__resume, rt::def(&SIG__resume, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::_resume));
    rt::gset(n::G__the_answer_on_the_return, rt::def(&SIG__the_answer_on_the_return, vec![], self::_the_answer_on_the_return));
    rt::gset(n::G_resumed, rt::def(&SIG_resumed, vec![], self::resumed));
    rt::gset(n::G_current, rt::def(&SIG_current, vec![], self::current));
    rt::gset(n::G__forms, rt::def(&SIG__forms, vec![], self::_forms));
    rt::gset(n::G_alike, rt::def(&SIG_alike, vec![], self::alike));
    rt::gset(n::G_find, rt::def(&SIG_find, vec![], self::find));
    rt::gset(n::G_LEAD_ACKS, rt::bit_or(&rt::g_checked(n::G_ACKS, "ACKS")?, &rt::g_checked(n::G_GREET, "GREET")?)?);
    rt::gset(n::G__this_line, rt::def(&SIG__this_line, vec![], self::_this_line));
    rt::gset(n::G_is_follow_up, rt::def(&SIG_is_follow_up, vec![], self::is_follow_up));
    rt::gset(n::G_context, rt::def(&SIG_context, vec![V::Undef, V::Int(2)], self::context));
    rt::gset(n::G_expand, rt::def(&SIG_expand, vec![], self::expand));
    rt::gset(n::G_MEASURED, rt::b(B::frozenset, &[rt::k(K + 285).clone()], &[])?);
    rt::gset(n::G_PROCEED, rt::k(K + 286).clone());
    rt::gset(n::G_ASK_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 287))?], &[])?);
    rt::gset(n::G__LEAD_QUESTION, rt::pattern(rt::k(K + 288), &V::Int(2))?);
    rt::gset(n::G__RELATION, rt::pattern(rt::k(K + 289), &V::Int(0))?);
    rt::gset(n::G__FRAME_ASK, rt::pattern(rt::k(K + 290), &V::Int(0))?);
    rt::gset(n::G__WITHOUT_CLAUSE, rt::pattern(rt::k(K + 291 /* \\s*\\bwithout\\b.*$ */), &V::Int(0))?);
    rt::gset(n::G__VERBS, rt::k(K + 292).clone());
    rt::gset(n::G__WISH, rt::k(K + 293).clone());
    rt::gset(n::G__ACTION, rt::k(K + 294).clone());
    rt::gset(n::G__PHRASAL, rt::k(K + 295).clone());
    rt::gset(n::G__PHRASAL_RE, rt::pattern(&rt::add(&rt::add(rt::k(K + 296 /* \\b(?: */), &rt::method(rt::k(K + 64 /* | */), "join", &[rt::b(B::sorted, &[rt::generator({ let mut l1419: Vec<V> = Vec::new();
    for x1420 in rt::iter(&rt::g_checked(n::G__PHRASAL, "_PHRASAL")?)? {
    let v_p = x1420;
    l1419.push(rt::b(B::re_escape, &[v_p.clone()], &[])?);
    }
l1419 })], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 65 /* )\\b */))?, &V::Int(0))?);
    rt::gset(n::G__gerund, rt::def(&SIG__gerund, vec![], self::_gerund));
    rt::gset(n::G__VERB_WORDS, rt::b(B::tuple, &[rt::b(B::sorted, &[rt::bit_or(&V::set({ let mut t1421 = rt::Set::default();
    for x1422 in rt::iter(&rt::g_checked(n::G__VERBS, "_VERBS")?)? {
    let v_v = x1422;
    let y1421 = v_v.clone();
    rt::set_put(&mut t1421, y1421)?;
    }
t1421 }), &V::set({ let mut t1423 = rt::Set::default();
    for x1424 in rt::iter(&rt::g_checked(n::G__VERBS, "_VERBS")?)? {
    let v_v = x1424;
    if !rt::gt(&V::int(rt::len(&v_v)?), &V::Int(2))? { continue; }
    let y1423 = self::_gerund(&[v_v.clone()])?;
    rt::set_put(&mut t1423, y1423)?;
    }
t1423 }))?], &[])?], &[])?);
    rt::gset(n::G__WISH_RE, rt::pattern(&rt::add(&rt::add(rt::k(K + 297), &rt::method(rt::k(K + 64 /* | */), "join", &[rt::b(B::sorted, &[rt::bit_or(&rt::b(B::set, &[rt::g_checked(n::G__WISH, "_WISH")?], &[])?, &rt::b(B::set, &[rt::g_checked(n::G__ACTION, "_ACTION")?], &[])?)?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?], &[])?)?, rt::k(K + 298))?, &V::Int(0))?);
    rt::gset(n::G__LEAD, rt::pattern(&rt::add(&rt::add(rt::k(K + 299), &rt::method(rt::k(K + 64 /* | */), "join", &[rt::g_checked(n::G__VERB_WORDS, "_VERB_WORDS")?], &[])?)?, rt::k(K + 300 /* )\\s+)(?:a|an|the|my|our|some|any|two|three|this|that)?\\s* */))?, &V::Int(0))?);
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G__CORRECTION_LEAD, rt::pattern(rt::k(K + 301), &V::Int(2))?);
    rt::gset(n::G__TIME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 302))?], &[])?);
    rt::gset(n::G__CONSIDERING, rt::pattern(rt::k(K + 303), &V::Int(0))?);
    rt::gset(n::G__BUYING_A_STATE, rt::pattern(rt::k(K + 304), &V::Int(0))?);
    rt::gset(n::G__MAX_SUBJECT, V::Int(4));
    rt::gset(n::G__strip_considering, rt::def(&SIG__strip_considering, vec![], self::_strip_considering));
    rt::gset(n::G__A_FIGURE, rt::b(B::frozenset, &[rt::split(rt::k(K + 305))?], &[])?);
    rt::gset(n::G__HANDOFF_THROAT, rt::pattern(rt::k(K + 306), &V::Int(0))?);
    rt::gset(n::G__only_a_handoff, rt::def(&SIG__only_a_handoff, vec![], self::_only_a_handoff));
    rt::gset(n::G__DATE_OCCASIONS, rt::freeze({ let mut t1425 = rt::Set::default();
    for x1426 in rt::iter(&rt::split(rt::k(K + 307 /* birthday birthdays anniversary christmas xmas easter */))?)? {
    let v_word = x1426;
    let y1425 = self::stem(&[v_word.clone()])?;
    rt::set_put(&mut t1425, y1425)?;
    }
t1425 }));
    rt::gset(n::G__DATE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 308 /* next last this coming on in at the of */))?], &[])?);
    rt::gset(n::G__MAKING_A_THING, rt::pattern(rt::k(K + 309), &V::Int(0))?);
    rt::gset(n::G__PEOPLE, rt::b(B::frozenset, &[], &[])?);
    rt::gset(n::G__the_people, rt::def(&SIG__the_people, vec![], self::_the_people));
    rt::gset(n::G__a_word_of_a_date, rt::def(&SIG__a_word_of_a_date, vec![], self::_a_word_of_a_date));
    rt::gset(n::G__only_a_date, rt::def(&SIG__only_a_date, vec![], self::_only_a_date));
    rt::gset(n::G__the_thing_after_a_date, rt::def(&SIG__the_thing_after_a_date, vec![], self::_the_thing_after_a_date));
    rt::gset(n::G_gist, rt::def(&SIG_gist, vec![], self::gist));
    rt::gset(n::G__ROOM_LIMIT, rt::pattern(rt::k(K + 310), &V::Int(0))?);
    rt::gset(n::G__HOME_SPACES, rt::b(B::frozenset, &[rt::k(K + 311).clone()], &[])?);
    rt::gset(n::G__room_limit, rt::def(&SIG__room_limit, vec![], self::_room_limit));
    rt::gset(n::G__thing_of, rt::def(&SIG__thing_of, vec![], self::_thing_of));
    rt::gset(n::G__about_record, rt::def(&SIG__about_record, vec![], self::_about_record));
    rt::gset(n::G__names_nothing, rt::def(&SIG__names_nothing, vec![], self::_names_nothing));
    rt::gset(n::G_subject, rt::def(&SIG_subject, vec![], self::subject));
    rt::gset(n::G_topic_text, rt::def(&SIG_topic_text, vec![], self::topic_text));
    rt::gset(n::G_DURATION_ASK, rt::pattern(rt::k(K + 312), &V::Int(0))?);
    rt::gset(n::G_DURATION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 313))?], &[])?);
    rt::gset(n::G_ACTION, rt::b(B::frozenset, &[rt::split(rt::k(K + 314))?], &[])?);
    rt::gset(n::G_MAX_ACTION, V::Int(6));
    rt::gset(n::G_PERSON_LEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 315))?], &[])?);
    rt::gset(n::G_ACTION_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 316 /* to of about */))?], &[])?);
    rt::gset(n::G__the_action_word, rt::def(&SIG__the_action_word, vec![], self::_the_action_word));
    rt::gset(n::G_action, rt::def(&SIG_action, vec![], self::action));
    rt::gset(n::G_written_out, rt::def(&SIG_written_out, vec![], self::written_out));
    rt::gset(n::G_ONE_ATTRIBUTE, V::tuple(vec![V::tuple(vec![rt::pattern(rt::k(K + 317 /* \\b(?:temperature|heat)\\b */), &V::Int(0))?, rt::k(K + 318 /* oven temperature for {thing} */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 319 /* \\b(?:time|timing|duration)\\b */), &V::Int(0))?, rt::k(K + 320 /* how long does {thing} take */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 321 /* \\b(?:size)\\b */), &V::Int(0))?, rt::k(K + 322 /* what size {thing} do i need */).clone()]), V::tuple(vec![rt::pattern(rt::k(K + 323 /* \\b(?:price|cost)\\b */), &V::Int(0))?, rt::k(K + 324 /* how much does {thing} cost */).clone()])]));
    rt::gset(n::G_ATTRIBUTE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 325))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 326))?], &[])?);
    rt::gset(n::G_A_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 327))?], &[])?);
    rt::gset(n::G__named_a_thing, rt::def(&SIG__named_a_thing, vec![], self::_named_a_thing));
    rt::gset(n::G__the_thing_on_the_table, rt::def(&SIG__the_thing_on_the_table, vec![], self::_the_thing_on_the_table));
    rt::gset(n::G_attribute_of_the_thing, rt::def(&SIG_attribute_of_the_thing, vec![], self::attribute_of_the_thing));
    rt::gset(n::G_DETAIL, rt::pattern(rt::k(K + 328), &V::Int(2))?);
    rt::gset(n::G_key_subject, rt::def(&SIG_key_subject, vec![V::Undef, V::None], self::key_subject));
    rt::gset(n::G_ASK_PART, rt::b(B::frozenset, &[rt::split(rt::k(K + 329))?], &[])?);
    rt::gset(n::G_PRICE_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 330))?], &[])?);
    rt::gset(n::G_ASKS_FOR_ADVICE, rt::b(B::frozenset, &[rt::split(rt::k(K + 331))?], &[])?);
    rt::gset(n::G__the_part_a_complaint_is_about, rt::def(&SIG__the_part_a_complaint_is_about, vec![], self::_the_part_a_complaint_is_about));
    rt::gset(n::G_CAUSE_OF_THE_COMPLAINT, rt::pattern(rt::k(K + 332 /* \\b(?:since|after|because|from)\\b */), &V::Int(0))?);
    rt::gset(n::G__the_cause_words, rt::def(&SIG__the_cause_words, vec![], self::_the_cause_words));
    rt::gset(n::G__subject_words_to_carry, rt::def(&SIG__subject_words_to_carry, vec![], self::_subject_words_to_carry));
    rt::gset(n::G__key_subject, rt::def(&SIG__key_subject, vec![], self::_key_subject));
    rt::gset(n::G__said, rt::def(&SIG__said, vec![], self::_said));
    rt::gset(n::G__where_the_topic_lands, rt::def(&SIG__where_the_topic_lands, vec![], self::_where_the_topic_lands));
    rt::gset(n::G_an_entry_for, rt::def(&SIG_an_entry_for, vec![], self::an_entry_for));
    rt::gset(n::G__entry, rt::def(&SIG__entry, vec![], self::_entry));
    rt::gset(n::G_REFERRING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 333))?], &[])?);
    rt::gset(n::G_DUMMY_IT, rt::pattern(rt::k(K + 334), &V::Int(0))?);
    rt::gset(n::G_ASK_MORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 335))?], &[])?);
    rt::gset(n::G_STAND_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 336))?], &[])?);
    rt::gset(n::G_ABOUT_THE_CHAT, rt::pattern(rt::k(K + 337), &V::Int(0))?);
    rt::gset(n::G_ASK_CUE, rt::pattern(rt::k(K + 338), &V::Int(0))?);
    rt::gset(n::G_ELIDED_ASK, rt::pattern(rt::k(K + 339), &V::Int(0))?);
    rt::gset(n::G_SAME_ASK, rt::pattern(rt::k(K + 340), &V::Int(2))?);
    rt::gset(n::G_COUNTING, rt::b(B::frozenset, &[rt::split(rt::k(K + 341))?], &[])?);
    rt::gset(n::G_THE_TAIL, rt::pattern(rt::k(K + 342 /* \\b(?:in|for|of|at|on|with|from|into|about)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_last_question, rt::def(&SIG__the_last_question, vec![], self::_the_last_question));
    rt::gset(n::G_how_much_of_the_thing_in_hand, rt::def(&SIG_how_much_of_the_thing_in_hand, vec![], self::how_much_of_the_thing_in_hand));
    rt::gset(n::G_elided_ask, rt::def(&SIG_elided_ask, vec![], self::elided_ask));
    rt::gset(n::G_names_nothing, rt::def(&SIG_names_nothing, vec![], self::names_nothing));
    rt::gset(n::G__content_words, rt::def(&SIG__content_words, vec![], self::_content_words));
    rt::gset(n::G_LONG_IT_TAKES, rt::pattern(rt::k(K + 343), &V::Int(2))?);
    rt::gset(n::G_TOPIC_OPENS_WITH, rt::pattern(rt::k(K + 344), &V::Int(2))?);
    rt::gset(n::G__the_topic_phrase, rt::def(&SIG__the_topic_phrase, vec![], self::_the_topic_phrase));
    rt::gset(n::G__a_length_of_the_job, rt::def(&SIG__a_length_of_the_job, vec![], self::_a_length_of_the_job));
    rt::gset(n::G_STAY_ASK, rt::pattern(rt::k(K + 345 /* \\b(?:how (?:many|much) (?:days|nights|time)|how long)\\b */), &V::Int(0))?);
    rt::gset(n::G_STAY_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 346))?], &[])?);
    rt::gset(n::G_TRIP_FRAME, rt::pattern(rt::k(K + 347), &V::Int(2))?);
    rt::gset(n::G_LIVES_THERE, rt::pattern(rt::k(K + 348), &V::Int(2))?);
    rt::gset(n::G_the_city_of, rt::def(&SIG_the_city_of, vec![], self::the_city_of));
    rt::gset(n::G_the_country_of, rt::def(&SIG_the_country_of, vec![], self::the_country_of));
    rt::gset(n::G_asks_how_long_to_stay, rt::def(&SIG_asks_how_long_to_stay, vec![], self::asks_how_long_to_stay));
    rt::gset(n::G_going_there, rt::def(&SIG_going_there, vec![], self::going_there));
    rt::gset(n::G_a_stay_with_the_place, rt::def(&SIG_a_stay_with_the_place, vec![], self::a_stay_with_the_place));
    rt::gset(n::G_POINTING_WORD, rt::pattern(rt::k(K + 349 /* \\b(?:it|that|this|those|these|them|they|one|ones)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_ways_of_saying_it, rt::def(&SIG__the_ways_of_saying_it, vec![], self::_the_ways_of_saying_it));
    rt::gset(n::G_A_VERDICT, rt::bit_or(&rt::g_checked(n::G_NEGATIVE, "NEGATIVE")?, &rt::g_checked(n::G_POSITIVE, "POSITIVE")?)?);
    rt::gset(n::G_A_BARE_MEASURE, rt::pattern(rt::k(K + 350), &V::Int(0))?);
    rt::gset(n::G_MEASURE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 351))?], &[])?);
    rt::gset(n::G__the_last_answer, rt::def(&SIG__the_last_answer, vec![], self::_the_last_answer));
    rt::gset(n::G__the_topics_on_the_chat, rt::def(&SIG__the_topics_on_the_chat, vec![V::None, V::None], self::_the_topics_on_the_chat));
    rt::gset(n::G__the_thing_a_measure_is_of, rt::def(&SIG__the_thing_a_measure_is_of, vec![V::Undef, V::None, V::None], self::_the_thing_a_measure_is_of));
    rt::gset(n::G__with_the_word_before, rt::def(&SIG__with_the_word_before, vec![], self::_with_the_word_before));
    rt::gset(n::G__how_they_feel, rt::def(&SIG__how_they_feel, vec![], self::_how_they_feel));
    rt::gset(n::G__keyed_to, rt::def(&SIG__keyed_to, vec![], self::_keyed_to));
    rt::gset(n::G__a_measure_of_the_topic, rt::def(&SIG__a_measure_of_the_topic, vec![V::Undef, V::None, V::None], self::_a_measure_of_the_topic));
    rt::gset(n::G_carry_the_ask, rt::def(&SIG_carry_the_ask, vec![V::Undef, V::Undef, V::None, V::None], self::carry_the_ask));
    rt::gset(n::G_ADVICE_ONLY, rt::pattern(rt::k(K + 352), &V::Int(2))?);
    rt::gset(n::G__the_ask_with_its_doing, rt::def(&SIG__the_ask_with_its_doing, vec![V::Undef, V::Undef, V::None], self::_the_ask_with_its_doing));
    rt::gset(n::G_the_advice_ask_with_its_doing, rt::def(&SIG_the_advice_ask_with_its_doing, vec![], self::the_advice_ask_with_its_doing));
    rt::gset(n::G__the_answer_covers_it, rt::def(&SIG__the_answer_covers_it, vec![V::Undef, V::Undef, V::None], self::_the_answer_covers_it));
    rt::gset(n::G_ABOUT_A_BARE_THING, rt::pattern(rt::k(K + 353), &V::Int(2))?);
    rt::gset(n::G__with_the_article, rt::def(&SIG__with_the_article, vec![], self::_with_the_article));
    rt::gset(n::G_A_FREQUENCY, rt::pattern(rt::k(K + 354), &V::Int(2))?);
    rt::gset(n::G__only_said_as_a_frequency, rt::def(&SIG__only_said_as_a_frequency, vec![], self::_only_said_as_a_frequency));
    rt::gset(n::G_PROPERTY_ASK, rt::pattern(rt::k(K + 355), &V::Int(0))?);
    rt::gset(n::G__asks_a_property_and_nothing_else, rt::def(&SIG__asks_a_property_and_nothing_else, vec![], self::_asks_a_property_and_nothing_else));
    rt::gset(n::G__carry_the_words, rt::def(&SIG__carry_the_words, vec![], self::_carry_the_words));
    rt::gset(n::G__elided_situated_cache, V::dict(rt::Dict::default()));
    rt::gset(n::G__an_elided_ask_situated, rt::def(&SIG__an_elided_ask_situated, vec![V::Undef, V::Undef, V::None], self::_an_elided_ask_situated));
    rt::gset(n::G_ABOUT_NAMED, rt::pattern(rt::k(K + 356), &V::Int(2))?);
    rt::gset(n::G__ABOUT_TAIL_PRONOUN, rt::pattern(rt::k(K + 357 /* \\s+(?:for|about|with)\\s+(?:it|them|him|her|that|this)\\s*$ */), &V::Int(2))?);
    rt::gset(n::G_ABOUT_MOST_WORDS, V::Int(5));
    rt::gset(n::G_DEFINITE_OPEN, rt::pattern(rt::k(K + 358), &V::Int(2))?);
    rt::gset(n::G_ANSWER_OPENING, V::Int(90));
    rt::gset(n::G__the_same_answer_again, rt::def(&SIG__the_same_answer_again, vec![], self::_the_same_answer_again));
    rt::gset(n::G_the_thing_the_subject_brings, rt::def(&SIG_the_thing_the_subject_brings, vec![], self::the_thing_the_subject_brings));
    rt::gset(n::G_follows_on, rt::def(&SIG_follows_on, vec![], self::follows_on));
    rt::gset(n::G_keeps_away, rt::def(&SIG_keeps_away, vec![V::Undef, V::Undef, V::None], self::keeps_away));
    rt::gset(n::G__kept_away_from, rt::def(&SIG__kept_away_from, vec![], self::_kept_away_from));
    rt::gset(n::G__names_it, rt::def(&SIG__names_it, vec![], self::_names_it));
    rt::gset(n::G__key_words_of, rt::def(&SIG__key_words_of, vec![], self::_key_words_of));
    rt::gset(n::G__names_it_as_written, rt::def(&SIG__names_it_as_written, vec![], self::_names_it_as_written));
    rt::gset(n::G__asked_only, rt::def(&SIG__asked_only, vec![], self::_asked_only));
    rt::gset(n::G__a_sky_ask, rt::def(&SIG__a_sky_ask, vec![], self::_a_sky_ask));
    rt::gset(n::G__the_step_they_report, rt::def(&SIG__the_step_they_report, vec![], self::_the_step_they_report));
    rt::gset(n::G_widen, rt::def(&SIG_widen, vec![], self::widen));
    rt::gset(n::G_CONSTRAINT, rt::pattern(rt::k(K + 359), &V::Int(2))?);
    rt::gset(n::G_CONSTRAINT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 360))?], &[])?);
    rt::gset(n::G_adds_only_a_constraint, rt::def(&SIG_adds_only_a_constraint, vec![], self::adds_only_a_constraint));
    rt::gset(n::G__constrains_the_ask, rt::def(&SIG__constrains_the_ask, vec![], self::_constrains_the_ask));
    rt::gset(n::G_SENTENCE, rt::pattern(rt::k(K + 361 /* (?<=[.!?])\\s+ */), &V::Int(0))?);
    rt::gset(n::G_JOINED_ON, rt::pattern(rt::k(K + 362), &V::Int(2))?);
    rt::gset(n::G_NUMBER, rt::pattern(rt::k(K + 45 /* \\d */), &V::Int(0))?);
    rt::gset(n::G_TIME, rt::pattern(rt::k(K + 363 /* \\d[^.]{0,15}?\\b(?:min\\w*|hour\\w*|hrs?)\\b */), &V::Int(2))?);
    rt::gset(n::G_AMOUNT, rt::pattern(rt::k(K + 364), &V::Int(2))?);
    rt::gset(n::G_AMOUNT_ANSWER, rt::pattern(rt::k(K + 365), &V::Int(2))?);
    rt::gset(n::G_RATE, rt::pattern(rt::k(K + 366 /* \\bper (?:kilo|kg|500g|pound|lb|person|head|each)\\b */), &V::Int(2))?);
    rt::gset(n::G_RATE_BY_WEIGHT, rt::pattern(rt::k(K + 367), &V::Int(2))?);
    rt::gset(n::G_OWN_SIZE, rt::pattern(rt::k(K + 368), &V::Int(2))?);
    rt::gset(n::G_PLUS_MINUTES, rt::pattern(rt::k(K + 369 /* \\bplus\\s+(\\d+)\\s*(?:minutes?|mins?)\\b */), &V::Int(2))?);
    rt::gset(n::G_WEIGHT_IN_GRAMS, rt::k(K + 370).clone());
    rt::gset(n::G_TIME_SPAN, rt::pattern(rt::k(K + 371), &V::Int(2))?);
    rt::gset(n::G_DURATION, rt::pattern(rt::k(K + 372), &V::Int(2))?);
    rt::gset(n::G_SPAN_ADJECTIVE, rt::pattern(rt::k(K + 373), &V::Int(2))?);
    rt::gset(n::G_LENGTH_ASK, rt::pattern(rt::k(K + 374), &V::Int(2))?);
    rt::gset(n::G_THRESHOLD_SPAN, rt::pattern(rt::k(K + 375), &V::Int(2))?);
    rt::gset(n::G_CLAUSE, rt::pattern(rt::k(K + 376), &V::Int(0))?);
    rt::gset(n::G_ASIDE, rt::pattern(rt::k(K + 377 /* \\([^()]*\\) */), &V::Int(0))?);
    rt::gset(n::G_SHIELD, rt::k(K + 378 /* \u{0} */).clone());
    rt::gset(n::G__clauses_of, rt::def(&SIG__clauses_of, vec![], self::_clauses_of));
    rt::gset(n::G_WARNING_SPAN, rt::pattern(rt::k(K + 379), &V::Int(2))?);
    rt::gset(n::G_FREQUENCY, rt::pattern(rt::k(K + 380), &V::Int(2))?);
    rt::gset(n::G_NOT_A_QUANTITY, rt::k(K + 381).clone());
    rt::gset(n::G_HYPOTHETICAL, rt::pattern(&rt::add(&rt::add(rt::k(K + 382), &rt::g_checked(n::G_NOT_A_QUANTITY, "NOT_A_QUANTITY")?)?, rt::k(K + 65 /* )\\b */))?, &V::Int(2))?);
    rt::gset(n::G_ANSWER_KEPT, V::Int(4));
    rt::gset(n::G_remember_answer, rt::def(&SIG_remember_answer, vec![], self::remember_answer));
    rt::gset(n::G_entry_answer, rt::def(&SIG_entry_answer, vec![], self::entry_answer));
    rt::gset(n::G_ACKED_IN_BETWEEN, V::Int(2));
    rt::gset(n::G_answer_in_hand, rt::def(&SIG_answer_in_hand, vec![], self::answer_in_hand));
    rt::gset(n::G_newest_answer, rt::def(&SIG_newest_answer, vec![], self::newest_answer));
    rt::gset(n::G_REPEAT, rt::k(K + 383).clone());
    rt::gset(n::G_REPEAT_LEADS, rt::k(K + 384).clone());
    rt::gset(n::G__carries, rt::def(&SIG__carries, vec![], self::_carries));
    rt::gset(n::G_ACK, rt::pattern(rt::k(K + 385), &V::Int(2))?);
    rt::gset(n::G_WARM_ACK, rt::pattern(rt::k(K + 386 /* \\b(?:glad|pleased|happy|delighted)\\b */), &V::Int(2))?);
    rt::gset(n::G_ACK_COURTESY, rt::pattern(rt::k(K + 387), &V::Int(2))?);
    rt::gset(n::G_A_CLOSE, rt::pattern(rt::k(K + 388), &V::Int(2))?);
    rt::gset(n::G_CLOSE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 389))?], &[])?);
    rt::gset(n::G__only_a_close, rt::def(&SIG__only_a_close, vec![], self::_only_a_close));
    rt::gset(n::G_SHORT_TURN, V::Int(12));
    rt::gset(n::G_only_acknowledges, rt::def(&SIG_only_acknowledges, vec![], self::only_acknowledges));
    rt::gset(n::G_LOOK_BACK, V::Int(3));
    rt::gset(n::G__hands_the_subject_back, rt::def(&SIG__hands_the_subject_back, vec![], self::_hands_the_subject_back));
    rt::gset(n::G_FIGURE, rt::pattern(rt::k(K + 390 /* \\b\\d+(?:[.,]\\d+)?\\b */), &V::Int(0))?);
    rt::gset(n::G_POINTS_AT_THE_ANSWER, rt::b(B::frozenset, &[rt::split(rt::k(K + 391 /* \nback instead anyway though\n */))?], &[])?);
    rt::gset(n::G__the_opening_of, rt::def(&SIG__the_opening_of, vec![], self::_the_opening_of));
    rt::gset(n::G_said_again, rt::def(&SIG_said_again, vec![V::Undef, V::Undef, V::None], self::said_again));
    rt::gset(n::G__said_later_than, rt::def(&SIG__said_later_than, vec![], self::_said_later_than));
    rt::gset(n::G__the_turn_we_lean_on, rt::def(&SIG__the_turn_we_lean_on, vec![], self::_the_turn_we_lean_on));
    rt::gset(n::G__the_turn_that_answered, rt::def(&SIG__the_turn_that_answered, vec![V::Undef, V::Undef, V::Int(6)], self::_the_turn_that_answered));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__ASKING_VERBS, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G__VERB_WORDS, "_VERB_WORDS")?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(n::G__ACTION, "_ACTION")?], &[])?)?);
    rt::gset(n::G__answer_about, rt::def(&SIG__answer_about, vec![V::Undef, V::Undef, V::Int(6)], self::_answer_about));
    rt::gset(n::G_answer_about, rt::def(&SIG_answer_about, vec![], self::answer_about));
    rt::gset(n::G__the_trip_of_theirs, rt::def(&SIG__the_trip_of_theirs, vec![], self::_the_trip_of_theirs));
    rt::gset(n::G_the_place_they_are_on, rt::def(&SIG_the_place_they_are_on, vec![], self::the_place_they_are_on));
    rt::gset(n::G_about_a_place_they_left_behind, rt::def(&SIG_about_a_place_they_left_behind, vec![], self::about_a_place_they_left_behind));
    rt::gset(n::G_ASKS_A_FREQUENCY, rt::pattern(rt::k(K + 392 /* \\bhow (?:often|regularly|frequently)\\b|\\bhow many times\\b */), &V::Int(2))?);
    rt::gset(n::G_same_as_before, rt::def(&SIG_same_as_before, vec![], self::same_as_before));
    rt::gset(n::G_ADVICE_ASK, rt::pattern(rt::k(K + 393), &V::Int(2))?);
    rt::gset(n::G_ADVICE_NAMES_A_THING, rt::pattern(rt::k(K + 394), &V::Int(2))?);
    rt::gset(n::G_PAIRING, rt::pattern(rt::k(K + 395), &V::Int(2))?);
    rt::gset(n::G_PAIRING_OWN, rt::pattern(rt::k(K + 396), &V::Int(2))?);
    rt::gset(n::G_pairing, rt::def(&SIG_pairing, vec![], self::pairing));
    rt::gset(n::G_IMPERATIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 397))?], &[])?);
    rt::gset(n::G_SENDS_YOU_ON, rt::b(B::frozenset, &[rt::split(rt::k(K + 398 /* see call phone ring book ask get */))?], &[])?);
    rt::gset(n::G_WHEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 399))?], &[])?);
    rt::gset(n::G__doing_word, rt::def(&SIG__doing_word, vec![], self::_doing_word));
    rt::gset(n::G__opening_instruction, rt::def(&SIG__opening_instruction, vec![], self::_opening_instruction));
    rt::gset(n::G_RED_FLAG, rt::pattern(rt::k(K + 400), &V::Int(2))?);
    rt::gset(n::G_ASKS_THEM_BACK, rt::pattern(rt::k(K + 401), &V::Int(2))?);
    rt::gset(n::G__doing_part, rt::def(&SIG__doing_part, vec![], self::_doing_part));
    rt::gset(n::G__says_it_again, rt::def(&SIG__says_it_again, vec![], self::_says_it_again));
    rt::gset(n::G_A_CEILING_ASK, rt::pattern(rt::k(K + 402), &V::Int(2))?);
    rt::gset(n::G_A_CEILING_WORD, rt::pattern(rt::k(K + 403), &V::Int(2))?);
    rt::gset(n::G__A_RATE, rt::pattern(rt::k(K + 404), &V::Int(2))?);
    rt::gset(n::G__the_rates_in, rt::def(&SIG__the_rates_in, vec![], self::_the_rates_in));
    rt::gset(n::G__a_rate_that_fits, rt::def(&SIG__a_rate_that_fits, vec![], self::_a_rate_that_fits));
    rt::gset(n::G__a_comma_that_ends_a_clause, rt::def(&SIG__a_comma_that_ends_a_clause, vec![], self::_a_comma_that_ends_a_clause));
    rt::gset(n::G__pick_amount, rt::def(&SIG__pick_amount, vec![V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::_pick_amount));
    rt::gset(n::G__pick_sentence, rt::def(&SIG__pick_sentence, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false)], self::_pick_sentence));
    rt::gset(n::G_said_on_its_own, rt::def(&SIG_said_on_its_own, vec![], self::said_on_its_own));
    rt::gset(n::G__the_sentence_it_answers, rt::def(&SIG__the_sentence_it_answers, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false)], self::_the_sentence_it_answers));
    rt::gset(n::G_AFTERWARDS, rt::pattern(rt::k(K + 405), &V::Int(2))?);
    rt::gset(n::G_TOTAL, rt::pattern(rt::k(K + 406 /* \\b(?:so|takes|total|in all|altogether)\\b */), &V::Int(2))?);
    rt::gset(n::G__time_of, rt::def(&SIG__time_of, vec![], self::_time_of));
    rt::gset(n::G_OPTION, rt::pattern(rt::k(K + 407), &V::Int(2))?);
    rt::gset(n::G__option_range, rt::def(&SIG__option_range, vec![], self::_option_range));
    rt::gset(n::G_QUOTE_MARK, rt::pattern(rt::k(K + 408 /* (?<![A-Za-z])'|'(?![A-Za-z])|\\\" */), &V::Int(0))?);
    rt::gset(n::G__quoted, rt::def(&SIG__quoted, vec![], self::_quoted));
    rt::gset(n::G_OPTION_ANY, rt::pattern(rt::k(K + 409), &V::Int(2))?);
    rt::gset(n::G__the_option_for_the_topic, rt::def(&SIG__the_option_for_the_topic, vec![], self::_the_option_for_the_topic));
    rt::gset(n::G_TIME_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 410))?], &[])?);
    rt::gset(n::G__only_a_marker, rt::def(&SIG__only_a_marker, vec![], self::_only_a_marker));
    rt::gset(n::G__duration_clauses, rt::def(&SIG__duration_clauses, vec![], self::_duration_clauses));
    rt::gset(n::G__only_a_cadence, rt::def(&SIG__only_a_cadence, vec![], self::_only_a_cadence));
    rt::gset(n::G_A_WEATHER_WINDOW, rt::pattern(rt::k(K + 411), &V::Int(2))?);
    rt::gset(n::G__a_window_in_the_weather, rt::def(&SIG__a_window_in_the_weather, vec![], self::_a_window_in_the_weather));
    rt::gset(n::G__not_a_length, rt::def(&SIG__not_a_length, vec![], self::_not_a_length));
    rt::gset(n::G__duration_clause, rt::def(&SIG__duration_clause, vec![], self::_duration_clause));
    rt::gset(n::G__shorten, rt::def(&SIG__shorten, vec![], self::_shorten));
    rt::gset(n::G_PERIODS, rt::k(K + 412).clone());
    rt::gset(n::G_PERIOD_ASK, rt::pattern(rt::k(K + 413), &V::Int(2))?);
    rt::gset(n::G_PERIOD_LEAD, rt::pattern(rt::k(K + 414), &V::Int(2))?);
    rt::gset(n::G__asked_period, rt::def(&SIG__asked_period, vec![], self::_asked_period));
    rt::gset(n::G_FIGURED, rt::pattern(rt::k(K + 415), &V::Int(2))?);
    rt::gset(n::G__in_period, rt::def(&SIG__in_period, vec![], self::_in_period));
    rt::gset(n::G__pick_duration, rt::def(&SIG__pick_duration, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::_pick_duration));
    rt::gset(n::G__step_they_asked_for, rt::def(&SIG__step_they_asked_for, vec![], self::_step_they_asked_for));
    rt::gset(n::G__time_in_words, rt::def(&SIG__time_in_words, vec![], self::_time_in_words));
    rt::gset(n::G_time_for_amount, rt::def(&SIG_time_for_amount, vec![], self::time_for_amount));
    rt::gset(n::G__already_for_this_size, rt::def(&SIG__already_for_this_size, vec![], self::_already_for_this_size));
    rt::gset(n::G__in_grams, rt::def(&SIG__in_grams, vec![], self::_in_grams));
    rt::gset(n::G__names_another_thing, rt::def(&SIG__names_another_thing, vec![V::Undef, V::Undef, rt::k(K + 25).clone()], self::_names_another_thing));
    rt::gset(n::G_sized_reply, rt::def(&SIG_sized_reply, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 25).clone()], self::sized_reply));
    rt::gset(n::G__sized_reply, rt::def(&SIG__sized_reply, vec![], self::_sized_reply));
    rt::gset(n::G__times_asked, rt::def(&SIG__times_asked, vec![], self::_times_asked));
    rt::gset(n::G__rate_said, rt::def(&SIG__rate_said, vec![], self::_rate_said));
    rt::gset(n::G__phrase, rt::def(&SIG__phrase, vec![], self::_phrase));
    rt::gset(n::G_has_time, rt::def(&SIG_has_time, vec![], self::has_time));
    rt::gset(n::G__worked_out_for_this_line, rt::def(&SIG__worked_out_for_this_line, vec![], self::_worked_out_for_this_line));
    rt::gset(n::G__ASKS_WHAT_I_AM, rt::pattern(rt::k(K + 416), &V::Int(0))?);
    rt::gset(n::G_asks_only, rt::def(&SIG_asks_only, vec![], self::asks_only));
    rt::gset(n::G__earlier_subject_sentence, rt::def(&SIG__earlier_subject_sentence, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Int(2)], self::_earlier_subject_sentence));
    rt::gset(n::G__repeats_the_question, rt::def(&SIG__repeats_the_question, vec![], self::_repeats_the_question));
    rt::gset(n::G_already_said, rt::def(&SIG_already_said, vec![V::Undef, V::Undef, V::Int(3)], self::already_said));
    rt::gset(n::G_STEP_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 417))?], &[])?);
    rt::gset(n::G__names_something_new, rt::def(&SIG__names_something_new, vec![], self::_names_something_new));
    rt::gset(n::G_REQUEST_A_THING, rt::pattern(rt::k(K + 418), &V::Int(2))?);
    rt::gset(n::G_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 419 /* a an the my our another some this that */))?], &[])?);
    rt::gset(n::G__named_a_fresh_thing, rt::def(&SIG__named_a_fresh_thing, vec![V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::_named_a_fresh_thing));
    rt::gset(n::G_MOVED_KEEP, V::Int(8));
    rt::gset(n::G__the_thing_the_chat_moved_to, rt::def(&SIG__the_thing_the_chat_moved_to, vec![V::Undef, V::Undef, V::Undef, rt::g_checked(n::G_MOVED_KEEP, "MOVED_KEEP")?], self::_the_thing_the_chat_moved_to));
    rt::gset(n::G_left_for_a_blank, rt::def(&SIG_left_for_a_blank, vec![], self::left_for_a_blank));
    rt::gset(n::G_POINTS_BACK, rt::pattern(rt::k(K + 420 /* \\b(?:it|that|this|those|these|they|them|its)\\b|\\bthe one\\b */), &V::Int(2))?);
    rt::gset(n::G_A_QUESTION, rt::pattern(rt::k(K + 421), &V::Int(2))?);
    rt::gset(n::G__a_question, rt::def(&SIG__a_question, vec![], self::_a_question));
    rt::gset(n::G_BARE_ASK, rt::pattern(rt::k(K + 422), &V::Int(2))?);
    rt::gset(n::G_BARE_WORDS, V::Int(8));
    rt::gset(n::G_bare_question, rt::def(&SIG_bare_question, vec![], self::bare_question));
    rt::gset(n::G_ASKS_ABOUT_THEMSELVES, rt::pattern(rt::k(K + 423), &V::Int(0))?);
    rt::gset(n::G__still_the_topic, rt::def(&SIG__still_the_topic, vec![], self::_still_the_topic));
    rt::gset(n::G_carried_topic, rt::def(&SIG_carried_topic, vec![], self::carried_topic));
    rt::gset(n::G_leans_on_topic, rt::def(&SIG_leans_on_topic, vec![], self::leans_on_topic));
    rt::gset(n::G__only_the_topics_own_words, rt::def(&SIG__only_the_topics_own_words, vec![], self::_only_the_topics_own_words));
    rt::gset(n::G_NEXT_SLOT, rt::pattern(rt::k(K + 424), &V::Int(0))?);
    rt::gset(n::G_ASK_SLOT, rt::pattern(rt::k(K + 425 /* \\bfor\\s+([a-z0-9' ]{2,24})$ */), &V::Int(0))?);
    rt::gset(n::G_ASK_WORDS, rt::pattern(rt::k(K + 426), &V::Int(0))?);
    rt::gset(n::G_next_slot_reading, rt::def(&SIG_next_slot_reading, vec![], self::next_slot_reading));
    rt::gset(n::G_TWO_PETS_ASK, rt::pattern(rt::k(K + 427), &V::Int(2))?);
    rt::gset(n::G_PET_WORD, rt::pattern(rt::k(K + 428), &V::Int(2))?);
    rt::gset(n::G_PET_ONE, rt::k(K + 429).clone());
    rt::gset(n::G_PET_ARRIVING, rt::pattern(rt::k(K + 430), &V::Int(2))?);
    rt::gset(n::G_PET_EXISTING, rt::pattern(rt::k(K + 431 /* \\b(?:already|existing|older|old|has been|have had)\\b */), &V::Int(2))?);
    rt::gset(n::G__introduction_covered, rt::def(&SIG__introduction_covered, vec![], self::_introduction_covered));
    rt::gset(n::G_introduction_question, rt::def(&SIG_introduction_question, vec![], self::introduction_question));
    rt::gset(n::G_WEATHER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 432))?], &[])?);
    rt::gset(n::G_MONTH_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 433))?], &[])?);
    rt::gset(n::G_WEATHER_NOISE, rt::b(B::frozenset, &[rt::split(rt::k(K + 434))?], &[])?);
    rt::gset(n::G_NOW_AND_HERE, rt::pattern(rt::k(K + 435), &V::Int(0))?);
    rt::gset(n::G_WEATHER_ASKS, rt::pattern(rt::k(K + 436), &V::Int(0))?);
    rt::gset(n::G_the_weather_ask, rt::def(&SIG_the_weather_ask, vec![], self::the_weather_ask));
    rt::gset(n::G_the_place_and_month, rt::def(&SIG_the_place_and_month, vec![], self::the_place_and_month));
    rt::gset(n::G_PERIOD_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 437))?], &[])?);
    rt::gset(n::G_SEASONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 438 /* spring summer autumn fall winter */))?], &[])?);
    rt::gset(n::G__the_period_in, rt::def(&SIG__the_period_in, vec![], self::_the_period_in));
    rt::gset(n::G__a_period_and_nothing_else, rt::def(&SIG__a_period_and_nothing_else, vec![], self::_a_period_and_nothing_else));
    rt::gset(n::G_the_period_they_ask_about, rt::def(&SIG_the_period_they_ask_about, vec![], self::the_period_they_ask_about));
    rt::gset(n::G__the_answer_was_about_the_weather, rt::def(&SIG__the_answer_was_about_the_weather, vec![], self::_the_answer_was_about_the_weather));
    rt::gset(n::G__the_place_the_chat_is_on, rt::def(&SIG__the_place_the_chat_is_on, vec![], self::_the_place_the_chat_is_on));
    rt::gset(n::G__with_the_period, rt::def(&SIG__with_the_period, vec![], self::_with_the_period));
    rt::gset(n::G_MEAL_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 439 /* breakfast lunch dinner supper brunch */))?], &[])?);
    rt::gset(n::G_MEAL_ONLY, rt::b(B::frozenset, &[rt::split(rt::k(K + 440))?], &[])?);
    rt::gset(n::G_OPENS_A_FOLLOW_UP, rt::pattern(rt::k(K + 441 /* ^(?:and|also|then|or|so|what about|how about|whats|same)\\b */), &V::Int(2))?);
    rt::gset(n::G__the_meal_in, rt::def(&SIG__the_meal_in, vec![], self::_the_meal_in));
    rt::gset(n::G__a_meal_and_nothing_else, rt::def(&SIG__a_meal_and_nothing_else, vec![], self::_a_meal_and_nothing_else));
    rt::gset(n::G_the_meal_they_ask_about, rt::def(&SIG_the_meal_they_ask_about, vec![], self::the_meal_they_ask_about));
    rt::gset(n::G_meal_follow_up, rt::def(&SIG_meal_follow_up, vec![], self::meal_follow_up));
    rt::gset(n::G__with_the_meal, rt::def(&SIG__with_the_meal, vec![], self::_with_the_meal));
    rt::gset(n::G_the_weather_of_the_trip, rt::def(&SIG_the_weather_of_the_trip, vec![], self::the_weather_of_the_trip));
    rt::gset(n::G_A_TRIP_TAKEN, rt::pattern(rt::k(K + 442), &V::Int(2))?);
    rt::gset(n::G__the_trip_said, rt::def(&SIG__the_trip_said, vec![], self::_the_trip_said));
    rt::gset(n::G__the_lines_said, rt::def(&SIG__the_lines_said, vec![], self::_the_lines_said));
    rt::gset(n::G_THING_ITSELF, rt::pattern(rt::k(K + 443 /* \\b(it|its|them|they)\\b */), &V::Int(2))?);
    rt::gset(n::G_IT_IS_PART_OF_THE_PHRASE, rt::k(K + 444).clone());
    rt::gset(n::G_BABY_OF, rt::k(K + 445).clone());
    rt::gset(n::G_WHAT_IT_COSTS, rt::pattern(rt::k(K + 446), &V::Int(2))?);
    rt::gset(n::G_WORTH_DECIDING, rt::pattern(rt::k(K + 447), &V::Int(2))?);
    rt::gset(n::G_PLACEHOLDER_PRONOUN, rt::pattern(rt::k(K + 448), &V::Int(2))?);
    rt::gset(n::G_A_NEW_ONE, rt::pattern(rt::k(K + 449), &V::Int(2))?);
    rt::gset(n::G_a_placeholder_pronoun, rt::def(&SIG_a_placeholder_pronoun, vec![], self::a_placeholder_pronoun));
    rt::gset(n::G_the_ask_about_the_thing_it_points_at, rt::def(&SIG_the_ask_about_the_thing_it_points_at, vec![], self::the_ask_about_the_thing_it_points_at));
    rt::gset(n::G_POINTING_WORDS, rt::k(K + 450).clone());
    rt::gset(n::G_the_pronoun_written_as_what_it_stands_for, rt::def(&SIG_the_pronoun_written_as_what_it_stands_for, vec![], self::the_pronoun_written_as_what_it_stands_for));
    rt::gset(n::G_WITHOUT_A_DETERMINER, rt::b(B::frozenset, &[rt::split(rt::k(K + 451))?], &[])?);
    rt::gset(n::G__the_thing_with_a_determiner, rt::def(&SIG__the_thing_with_a_determiner, vec![], self::_the_thing_with_a_determiner));
    rt::gset(n::G_the_thing_it_is, rt::def(&SIG_the_thing_it_is, vec![], self::the_thing_it_is));
    rt::gset(n::G_SOMETHING_IS_BROKEN, rt::pattern(rt::k(K + 452), &V::Int(2))?);
    rt::gset(n::G__the_things_the_pronoun_stands_for, rt::def(&SIG__the_things_the_pronoun_stands_for, vec![], self::_the_things_the_pronoun_stands_for));
    rt::gset(n::G_THEIR_OWN, rt::pattern(rt::k(K + 453 /* \\b(my|the)\\s+([a-z']+) */), &V::Int(2))?);
    rt::gset(n::G_NOT_THEIR_OWN, rt::b(B::frozenset, &[rt::split(rt::k(K + 454))?], &[])?);
    rt::gset(n::G__SMALL, rt::b(B::frozenset, &[rt::split(rt::k(K + 455))?], &[])?);
    rt::gset(n::G__what_they_called_theirs, rt::def(&SIG__what_they_called_theirs, vec![], self::_what_they_called_theirs));
    rt::gset(n::G_NAMES_THE_RUNNING, rt::pattern(rt::k(K + 456), &V::Int(2))?);
    rt::gset(n::G__the_entry_answers_the_ask, rt::def(&SIG__the_entry_answers_the_ask, vec![], self::_the_entry_answers_the_ask));
    rt::gset(n::G__the_entry_is_about_the_thing, rt::def(&SIG__the_entry_is_about_the_thing, vec![], self::_the_entry_is_about_the_thing));
    rt::gset(n::G_WHAT_IT_IS_LIKE, rt::b(B::frozenset, &[rt::split(rt::k(K + 457))?], &[])?);
    rt::gset(n::G_WHAT_STANDS_IN, rt::pattern(rt::k(K + 458 /* \\b(?:it|its|they|them|that|this|those|these)\\b */), &V::Int(2))?);
    rt::gset(n::G_STANDS_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 459 /* it its they them that this those these */))?], &[])?);
    rt::gset(n::G_MONEY, rt::b(B::frozenset, &[rt::split(rt::k(K + 460))?], &[])?);
    rt::gset(n::G_YES_NO, rt::pattern(rt::k(K + 461), &V::Int(2))?);
    rt::gset(n::G_PROGNOSIS, rt::k(K + 462).clone());
    rt::gset(n::G_the_prognosis_the_line_asks, rt::def(&SIG_the_prognosis_the_line_asks, vec![], self::the_prognosis_the_line_asks));
    rt::gset(n::G_HOW_LONG_KEY, rt::b(B::frozenset, &[rt::k(K + 463).clone()], &[])?);
    rt::gset(n::G__keyed_on_how_long, rt::def(&SIG__keyed_on_how_long, vec![], self::_keyed_on_how_long));
    rt::gset(n::G__the_thing_as_a_question_names_it, rt::def(&SIG__the_thing_as_a_question_names_it, vec![], self::_the_thing_as_a_question_names_it));
    rt::gset(n::G_the_property_of_the_thing, rt::def(&SIG_the_property_of_the_thing, vec![], self::the_property_of_the_thing));
    rt::gset(n::G_LIKE_LOOKUPS, V::Int(4));
    rt::gset(n::G_LIMIT_ASK, rt::pattern(rt::k(K + 464), &V::Int(2))?);
    rt::gset(n::G_THE_LIMIT_ITSELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 465))?], &[])?);
    rt::gset(n::G_THE_LIMIT, rt::k(K + 466).clone());
    rt::gset(n::G_the_limit_of_the_thing, rt::def(&SIG_the_limit_of_the_thing, vec![], self::the_limit_of_the_thing));
    rt::gset(n::G__the_limit_written_out, rt::def(&SIG__the_limit_written_out, vec![], self::_the_limit_written_out));
    rt::gset(n::G__a_doing_word, rt::def(&SIG__a_doing_word, vec![], self::_a_doing_word));
    rt::gset(n::G__fills_from_the_things, rt::def(&SIG__fills_from_the_things, vec![], self::_fills_from_the_things));
    rt::gset(n::G__fills, rt::def(&SIG__fills, vec![], self::_fills));
    rt::gset(n::G_HE_OR_SHE_OPENS, rt::pattern(rt::k(K + 467), &V::Int(2))?);
    rt::gset(n::G_ASKS_HOW_EARLY_THERE, rt::pattern(rt::k(K + 468), &V::Int(2))?);
    rt::gset(n::G_A_FLIGHT_IN_THE_TOPIC, rt::pattern(rt::k(K + 469), &V::Int(2))?);
    rt::gset(n::G_THE_AIRPORT, rt::k(K + 470 /* at the airport */).clone());
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_the_airport_there_is, rt::def(&SIG_the_airport_there_is, vec![], self::the_airport_there_is));
    rt::gset(n::G_the_animal_the_subject_is, rt::def(&SIG_the_animal_the_subject_is, vec![], self::the_animal_the_subject_is));
    rt::gset(n::G_CHILD_CARE, rt::pattern(rt::k(K + 471), &V::Int(2))?);
    rt::gset(n::G__the_kind_of_animal, rt::def(&SIG__the_kind_of_animal, vec![], self::_the_kind_of_animal));
    rt::gset(n::G_answers_about_another_creature, rt::def(&SIG_answers_about_another_creature, vec![], self::answers_about_another_creature));
    rt::gset(n::G__called, rt::def(&SIG__called, vec![], self::_called));
    rt::gset(n::G__the_pet_the_turns_before_named, rt::def(&SIG__the_pet_the_turns_before_named, vec![V::Undef, V::Int(3)], self::_the_pet_the_turns_before_named));
    rt::gset(n::G_a_detail_of_the_thing_we_hold, rt::def(&SIG_a_detail_of_the_thing_we_hold, vec![], self::a_detail_of_the_thing_we_hold));
    rt::gset(n::G__the_kind_the_line_leaves_out, rt::def(&SIG__the_kind_the_line_leaves_out, vec![], self::_the_kind_the_line_leaves_out));
    rt::gset(n::G_the_thing_a_detail_belongs_to, rt::def(&SIG_the_thing_a_detail_belongs_to, vec![], self::the_thing_a_detail_belongs_to));
    rt::gset(n::G_the_pet_the_line_before_named, rt::def(&SIG_the_pet_the_line_before_named, vec![], self::the_pet_the_line_before_named));
    rt::gset(n::G_KEEP_IT_UP, rt::pattern(rt::k(K + 472), &V::Int(2))?);
    rt::gset(n::G_STAYING_WITH_IT, rt::k(K + 473 /* how do i stay motivated */).clone());
    rt::gset(n::G_AN_ACTIVITY, rt::pattern(rt::k(K + 474), &V::Int(2))?);
    rt::gset(n::G__carrying_on, rt::def(&SIG__carrying_on, vec![], self::_carrying_on));
    rt::gset(n::G_LIMIT_LINE, rt::pattern(rt::k(K + 475), &V::Int(2))?);
    rt::gset(n::G__what_the_turn_took_away, rt::def(&SIG__what_the_turn_took_away, vec![], self::_what_the_turn_took_away));
    rt::gset(n::G__widened, rt::def(&SIG__widened, vec![], self::_widened));
    rt::gset(n::G__the_length_of_the_aim, rt::def(&SIG__the_length_of_the_aim, vec![], self::_the_length_of_the_aim));
    rt::gset(n::G_GATHERING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 476))?], &[])?);
    rt::gset(n::G_TOO_SOON_TO_COOK, rt::pattern(rt::k(K + 477), &V::Int(2))?);
    rt::gset(n::G_FOR_SOMEBODY, rt::pattern(rt::k(K + 478), &V::Int(2))?);
    rt::gset(n::G_PUTTING_ON, rt::pattern(rt::k(K + 479), &V::Int(0))?);
    rt::gset(n::G__a_gathering_read_as_the_food, rt::def(&SIG__a_gathering_read_as_the_food, vec![], self::_a_gathering_read_as_the_food));
    rt::gset(n::G__the_whole_topic, rt::def(&SIG__the_whole_topic, vec![V::Undef, V::Undef, V::None], self::_the_whole_topic));
    rt::gset(n::G_ASK_SHAPE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 480))?], &[])?);
    rt::gset(n::G__the_answer_is_about_what_the_line_names, rt::def(&SIG__the_answer_is_about_what_the_line_names, vec![], self::_the_answer_is_about_what_the_line_names));
    rt::gset(n::G__already_answered_here, rt::def(&SIG__already_answered_here, vec![], self::_already_answered_here));
    rt::gset(n::G__how_much_of_the_thing_the_entry_uses, rt::def(&SIG__how_much_of_the_thing_the_entry_uses, vec![], self::_how_much_of_the_thing_the_entry_uses));
    rt::gset(n::G__the_things_the_chat_named, rt::def(&SIG__the_things_the_chat_named, vec![V::Undef, V::Undef, rt::k(K + 3 /*  */).clone()], self::_the_things_the_chat_named));
    rt::gset(n::G_followup_reading, rt::def(&SIG_followup_reading, vec![], self::followup_reading));
    rt::gset(n::G_WORDS_THIS_TURN, rt::k(K + 481 /* words_this_turn */).clone());
    rt::gset(n::G_TURN_TOPIC, rt::k(K + 482 /* topic_this_turn */).clone());
    rt::gset(n::G_note, rt::def(&SIG_note, vec![V::Undef, V::Undef, V::None], self::note));
    rt::gset(n::G__the_reply_to_the_turn_before, rt::def(&SIG__the_reply_to_the_turn_before, vec![], self::_the_reply_to_the_turn_before));
    rt::gset(n::G__the_step_back_is_undone, rt::def(&SIG__the_step_back_is_undone, vec![], self::_the_step_back_is_undone));
    rt::gset(n::G__the_words_before_the_turn, rt::def(&SIG__the_words_before_the_turn, vec![], self::_the_words_before_the_turn));
    rt::gset(n::G__the_records, rt::def(&SIG__the_records, vec![], self::_the_records));
    rt::gset(n::G__the_words_this_turn, rt::def(&SIG__the_words_this_turn, vec![], self::_the_words_this_turn));
    rt::gset(n::G__a_step_back, rt::def(&SIG__a_step_back, vec![], self::_a_step_back));
    rt::gset(n::G__the_detail_steps_back, rt::def(&SIG__the_detail_steps_back, vec![], self::_the_detail_steps_back));
    rt::gset(n::G_the_step_back_takes_its_words_back, rt::def(&SIG_the_step_back_takes_its_words_back, vec![], self::the_step_back_takes_its_words_back));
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
