//! Generated from `bot/knowledge/lookup.py` by tools/py2rs.py.
//!
//! Find the knowledge entry a line is about, by meaning rather than by wording.
//!
//! Every domain module in bot/knowledge/ exposes ENTRIES, a list of Entry built with
//! entry(). An Entry says what it is about with `key` (single words or short phrases,
//! optionally a tuple of alternatives) and how to answer with `reply`. The matcher finds
//! the entry whose key words the line actually contains, so one fact answers every way
//! of asking for it: "how long do I roast a chicken", "chicken cooking time" and
//! "2kg chicken, how long?" all reach the same entry.
//!
//!     entry("roast-chicken", ("chicken", ("roast", "oven", "cook", "time")),
//!           "About 20 minutes per 500g at 190C (170C fan), plus 20 minutes: ...")
//!
//! Matching is deliberately strict. Words match loosely (eggs/egg, cooking/cook), a
//! phrase matches a short run of words, a phrase scores 3 and a single word 2, and a
//! line needs MIN_SCORE (4) to be answered at all. So two signals are needed, and a line
//! that only mentions a topic in passing ("my chicken pox") falls through to a module
//! that can help, or to "I don't know", instead of getting the wrong canned answer.
//!
//! The one exception is a misspelt key word. People type "chiken" and "radiatior", so a
//! line word that is no key word at all and is a single slip (one letter wrong, missing,
//! extra, or swapped with its neighbour) away from exactly one key word is read as that
//! key word. Three things keep that from turning a real word into a fact: the word must be
//! one the engine does not already read, in any of its forms ("leaving" is a form of
//! "leave", so a charging phone does not become a changing leaf), the slip must lead to a
//! single word family ("radiaters" is one answer, "lips" is not), and a slip never lifts a
//! line past the entry's avoid list, not even an ambiguous one ("brest" is a whole-bird
//! question neither way).

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 215;
const K: u32 = 35418;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 17816;
    pub const G__DREAM: u32 = 17817;
    pub const G_string: u32 = 17818;
    pub const G_SLIPS: u32 = 17819;
    pub const G_lexicon: u32 = 17820;
    pub const G_COMMON_WORDS: u32 = 17821;
    pub const G_TIME_WORDS: u32 = 17822;
    pub const G_GRAMMAR_ONLY: u32 = 17823;
    pub const G_names_a_thing: u32 = 17824;
    pub const G_WORD: u32 = 17825;
    pub const G_ASKING_MODALS: u32 = 17826;
    pub const G_ASKING_SUBJECTS: u32 = 17827;
    pub const G__asking_with: u32 = 17828;
    pub const G_MIN_SCORE: u32 = 17829;
    pub const G_MODAL_PHRASES: u32 = 17830;
    pub const G_FEELING_WORDS: u32 = 17831;
    pub const G_ASK_ABOUT: u32 = 17832;
    pub const G_ORIGIN_ASK: u32 = 17833;
    pub const G_NOT_A_NOSE: u32 = 17834;
    pub const G_TOOTH_OUT: u32 = 17835;
    pub const G_TOOTH_OR_GUM: u32 = 17836;
    pub const G_WORD_WEIGHT: u32 = 17837;
    pub const G_PHRASE_WEIGHT: u32 = 17838;
    pub const G__SAVING_VERB: u32 = 17839;
    pub const G__SAVING_FOR_A_TRIP: u32 = 17840;
    pub const G__AFFORD_THE_TRIP: u32 = 17841;
    pub const G_saving_for_a_trip: u32 = 17842;
    pub const G_PRESENT_ASK: u32 = 17843;
    pub const G_IMPROVE: u32 = 17844;
    pub const G_HOW_OFTEN_WORDS: u32 = 17845;
    pub const G_the_line: u32 = 17846;
    pub const G_said_text: u32 = 17847;
    pub const G_guard_passes: u32 = 17848;
    pub const G_asks_how_often: u32 = 17849;
    pub const G_SANDING_JOB: u32 = 17850;
    pub const G_a_sanding_job: u32 = 17851;
    pub const G_SAID_LEADS: u32 = 17852;
    pub const G_said: u32 = 17853;
    pub const G__WRAPPED: u32 = 17854;
    pub const G__NOT_A_SUBJECT: u32 = 17855;
    pub const G__NOT_A_THING: u32 = 17856;
    pub const G_ASK_FRAME_IDS: u32 = 17857;
    pub const G_AS_A_KIND: u32 = 17858;
    pub const G_MIN_TYPO_LENGTH: u32 = 17859;
    pub const G_RING_AS_A_CALL: u32 = 17860;
    pub const G_ENDINGS: u32 = 17861;
    pub const G_MIN_FORM: u32 = 17862;
    pub const G_Entry: u32 = 17863;
    pub const G_PLACES_AFTER_BACK: u32 = 17864;
    pub const G_BACK_OF_THE_HOUSE: u32 = 17865;
    pub const G_THE_BACK_ITSELF: u32 = 17866;
    pub const G_APPLIANCE_NAMES: u32 = 17867;
    pub const G_the_appliance_swallows_the_name: u32 = 17868;
    pub const G_the_back_is_a_body_part: u32 = 17869;
    pub const G__avoid_words: u32 = 17870;
    pub const G_PEOPLE_MALE: u32 = 17871;
    pub const G_PEOPLE_FEMALE: u32 = 17872;
    pub const G_about_them: u32 = 17873;
    pub const G_WHERE_PHRASES: u32 = 17874;
    pub const G_PRICE_COMPARED: u32 = 17875;
    pub const G_asks_where: u32 = 17876;
    pub const G_WHERE_PART_WORDS: u32 = 17877;
    pub const G_asks_where_a_shop_answers: u32 = 17878;
    pub const G_THE_FAULT: u32 = 17879;
    pub const G__BOUNDED: u32 = 17880;
    pub const G__BOUNDED_KEEP: u32 = 17881;
    pub const G__bounded: u32 = 17882;
    pub const G_the_fault: u32 = 17883;
    pub const G_FOOD_SUBJECT: u32 = 17884;
    pub const G_HAS_GONE: u32 = 17885;
    pub const G_GONE_INTENSIFIER: u32 = 17886;
    pub const G_GONE_STATE: u32 = 17887;
    pub const G_STOPPED_WORKING: u32 = 17888;
    pub const G_a_thing_has_stopped: u32 = 17889;
    pub const G_the_thing_has_gone: u32 = 17890;
    pub const G_FOOD_NAMED: u32 = 17891;
    pub const G_SMELL_VERBS: u32 = 17892;
    pub const G__BAD_IS_A_STATE: u32 = 17893;
    pub const G_OFF_SAID_OF_FOOD: u32 = 17894;
    pub const G_A_GOOD_SMELL: u32 = 17895;
    pub const G_BEFORE_OFF: u32 = 17896;
    pub const G_OFF_STATE_ASKS: u32 = 17897;
    pub const G_food_has_gone_off: u32 = 17898;
    pub const G_JOB_GUARD: u32 = 17899;
    pub const G__BORROWING_IN_THE_LINE: u32 = 17900;
    pub const G__OFF_A_PERSON: u32 = 17901;
    pub const G_a_price_not_a_loan: u32 = 17902;
    pub const G__FLAT_YOU_LIVE_IN: u32 = 17903;
    pub const G__THE_HEAT_OF_AN_ARGUMENT: u32 = 17904;
    pub const G_not_the_heat_of_an_argument: u32 = 17905;
    pub const G__ORDER_OF_STEPS: u32 = 17906;
    pub const G_the_ask_is_the_order_of_steps: u32 = 17907;
    pub const G_not_the_ask_about_the_order: u32 = 17908;
    pub const G_not_the_flat_you_live_in: u32 = 17909;
    pub const G__A_BAKE_OR_A_PAN: u32 = 17910;
    pub const G__CAME_OUT_FLAT: u32 = 17911;
    pub const G__THE_GROUND_UNDERFOOT: u32 = 17912;
    pub const G_not_the_flat_of_something_made: u32 = 17913;
    pub const G__YEAR_OLD_FIGURE: u32 = 17914;
    pub const G__A_THING_SAID_IS: u32 = 17915;
    pub const G__A_THING_JUST_BEFORE: u32 = 17916;
    pub const G__A_THING_POINTED_AT: u32 = 17917;
    pub const G__PEOPLE_AGED: u32 = 17918;
    pub const G_the_years_are_a_things: u32 = 17919;
    pub const G__CHILD_WORDS: u32 = 17920;
    pub const G__CHILD_PHRASES: u32 = 17921;
    pub const G__A_YEARS_OLD: u32 = 17922;
    pub const G__the_age_is_a_childs: u32 = 17923;
    pub const G__key_says_years_old: u32 = 17924;
    pub const G__CHILDS_AGE_ROWS: u32 = 17925;
    pub const G__KEEPING_AN_EYE: u32 = 17926;
    pub const G_not_keeping_an_eye_on_it: u32 = 17927;
    pub const G_SHORT_OF_SLEEP: u32 = 17928;
    pub const G_NOT_TIRED_AFTER_ALL: u32 = 17929;
    pub const G_A_DEVICE_THAT_SLEEPS: u32 = 17930;
    pub const G__A_PERSON_WHO_SLEEPS: u32 = 17931;
    pub const G__SLEEPY_MARKS: u32 = 17932;
    pub const G__the_device_is_the_one_falling_asleep: u32 = 17933;
    pub const G_the_body_is_short_of_sleep: u32 = 17934;
    pub const G_not_a_sleepy_body: u32 = 17935;
    pub const G_all_of: u32 = 17936;
    pub const G__the_whole_line: u32 = 17937;
    pub const G_entry: u32 = 17938;
    pub const G_KINDS_WORDS: u32 = 17939;
    pub const G_KINDS_SHAPE: u32 = 17940;
    pub const G_KINDS_FOLLOW_UP_WORDS: u32 = 17941;
    pub const G_KINDS_ASKS_ME: u32 = 17942;
    pub const G_KINDS_ASKS_WITH_A_VERB: u32 = 17943;
    pub const G_KINDS_SAYS_HOW_IT_IS: u32 = 17944;
    pub const G_KINDS_NAMED_A_USE: u32 = 17945;
    pub const G_asks_the_kinds: u32 = 17946;
    pub const G_kinds_entries: u32 = 17947;
    pub const G__CONTRACTION: u32 = 17948;
    pub const G_IRREGULAR_PLURALS: u32 = 17949;
    pub const G__CURLY: u32 = 17950;
    pub const G__CURLY_ANY: u32 = 17951;
    pub const G__doubles_for_an_ending: u32 = 17952;
    pub const G__is_consonant: u32 = 17953;
    pub const G__forms: u32 = 17954;
    pub const G__FORMS_CACHE: u32 = 17955;
    pub const G__FORMS_CACHE_KEEP: u32 = 17956;
    pub const G__work_out_forms: u32 = 17957;
    pub const G_NOT_THE_STEM: u32 = 17958;
    pub const G_NOT_A_WORD_WITH_AN_S: u32 = 17959;
    pub const G_NOT_THE_STEM_WITH_E: u32 = 17960;
    pub const G_NOT_A_BASE: u32 = 17961;
    pub const G_NOT_THE_DOUBLED_STEM: u32 = 17962;
    pub const G__add: u32 = 17963;
    pub const G__CHAT_PHRASES: u32 = 17964;
    pub const G__CHAT_TAIL: u32 = 17965;
    pub const G__ABOUT_THE_CHAT: u32 = 17966;
    pub const G_about_the_chat: u32 = 17967;
    pub const G__bare_is_the_word: u32 = 17968;
    pub const G__FUNCTION_WORDS: u32 = 17969;
    pub const G__cvc: u32 = 17970;
    pub const G_tokens: u32 = 17971;
    pub const G__THROAT: u32 = 17972;
    pub const G__BRIDGES: u32 = 17973;
    pub const G__BRIDGE: u32 = 17974;
    pub const G__PUNCTUATION: u32 = 17975;
    pub const G__past_a_handoff: u32 = 17976;
    pub const G_CARER_FRAME: u32 = 17977;
    pub const G_AN_ILLNESS: u32 = 17978;
    pub const G__past_the_carer: u32 = 17979;
    pub const G_DEAD_AS_VERY_AFTER: u32 = 17980;
    pub const G__without_a_dead_that_only_means_very: u32 = 17981;
    pub const G__MARKS: u32 = 17982;
    pub const G_COOKING_AS_A_NAME: u32 = 17983;
    pub const G__without_a_cooking_that_is_a_name: u32 = 17984;
    pub const G_CHILD_BY_PLACE: u32 = 17985;
    pub const G_CHILD_PLACE_WORDS: u32 = 17986;
    pub const G_CHILD_SIZE_WORDS: u32 = 17987;
    pub const G_CHILD_AFTER_A_SIZE: u32 = 17988;
    pub const G_EVERYDAY_CHILD: u32 = 17989;
    pub const G_A_CHILD_WORD_BY_ITSELF: u32 = 17990;
    pub const G_A_CHILD_GETTING_OLDER: u32 = 17991;
    pub const G_A_TEEN: u32 = 17992;
    pub const G_NOT_A_CHILD_SAID: u32 = 17993;
    pub const G_TWO_OF_US: u32 = 17994;
    pub const G__with_the_animal_in_hand: u32 = 17995;
    pub const G__THE_PRONOUNS: u32 = 17996;
    pub const G__the_animal_rules_out_that_card: u32 = 17997;
    pub const G__with_the_child_by_place: u32 = 17998;
    pub const G__one_edit: u32 = 17999;
    pub const G__stem: u32 = 18000;
    pub const G__COMMON: u32 = 18001;
    pub const G__STEMS: u32 = 18002;
    pub const G__engine_reads: u32 = 18003;
    pub const G__typo_forms: u32 = 18004;
    pub const G_PLURAL_ONLY_PHRASES: u32 = 18005;
    pub const G__wanted: u32 = 18006;
    pub const G__WANTED_CACHE: u32 = 18007;
    pub const G__ARTICLE_WORDS: u32 = 18008;
    pub const G__MIN_BARE_WORDS: u32 = 18009;
    pub const G_BARE_WEIGHT: u32 = 18010;
    pub const G__wanted_bare: u32 = 18011;
    pub const G__ARTICLE_FORMS: u32 = 18012;
    pub const G__phrase_span_bare: u32 = 18013;
    pub const G__shape: u32 = 18014;
    pub const G__SHAPE_CACHE: u32 = 18015;
    pub const G__WHERE: u32 = 18016;
    pub const G__LINE_FORMS: u32 = 18017;
    pub const G__PHRASE_SPANS: u32 = 18018;
    pub const G__WANTING: u32 = 18019;
    pub const G__ASK_ABOUT_SOMEONE: u32 = 18020;
    pub const G__line_forms: u32 = 18021;
    pub const G__where: u32 = 18022;
    pub const G__phrase_span: u32 = 18023;
    pub const G__SAID_BETWEEN: u32 = 18024;
    pub const G__A_BREATH: u32 = 18025;
    pub const G__ASK_FRAME_FORMS: u32 = 18026;
    pub const G__ask_frame_forms: u32 = 18027;
    pub const G__phrase_span_between: u32 = 18028;
    pub const G__ONE_SPELLING: u32 = 18029;
    pub const G__ONE_SPELLING_EITHER_WAY: u32 = 18030;
    pub const G__short: u32 = 18031;
    pub const G__long: u32 = 18032;
    pub const G__the_same_words: u32 = 18033;
    pub const G__PHRASE_OTHER_SPELLINGS: u32 = 18034;
    pub const G__OTHER_SPELLINGS_KEEP: u32 = 18035;
    pub const G__work_out_the_same_words: u32 = 18036;
    pub const G__phrase_span_work: u32 = 18037;
    pub const G__phrase_span_spelling: u32 = 18038;
    pub const G__phrase_found: u32 = 18039;
    pub const G__PART_FORMS: u32 = 18040;
    pub const G__PART_FORMS_KEEP: u32 = 18041;
    pub const G__part_forms: u32 = 18042;
    pub const G__part_matches: u32 = 18043;
    pub const G__part_match: u32 = 18044;
    pub const G__part_score: u32 = 18045;
    pub const G__own_words: u32 = 18046;
    pub const G__misspelt_avoid: u32 = 18047;
    pub const G_WANTING: u32 = 18048;
    pub const G_WANT_FILLER: u32 = 18049;
    pub const G_WANT_KNOWING: u32 = 18050;
    pub const G_ASK_PEOPLE: u32 = 18051;
    pub const G_ASK_PERSON_PRONOUNS: u32 = 18052;
    pub const G_ASK_PERSON_POSSESSIVES: u32 = 18053;
    pub const G__about_someone_else: u32 = 18054;
    pub const G__said_about_someone: u32 = 18055;
    pub const G__ask_about_someone_only: u32 = 18056;
    pub const G__the_subject_it_avoids: u32 = 18057;
    pub const G__the_subject_the_line_leans_on: u32 = 18058;
    pub const G__the_ask_said: u32 = 18059;
    pub const G__wanting: u32 = 18060;
    pub const G__only_the_want: u32 = 18061;
    pub const G__key_on_the_want: u32 = 18062;
    pub const G_DENY_SAID_OF: u32 = 18063;
    pub const G_DENIERS: u32 = 18064;
    pub const G_STATES_AFTER: u32 = 18065;
    pub const G_DENY_BETWEEN: u32 = 18066;
    pub const G__denier_inside: u32 = 18067;
    pub const G__denied: u32 = 18068;
    pub const G__FRAME_MASK: u32 = 18069;
    pub const G_ASK_FRAME: u32 = 18070;
    pub const G_WHEN_WORDS: u32 = 18071;
    pub const G_A_LENGTH_WORD: u32 = 18072;
    pub const G_A_STAND_IN: u32 = 18073;
    pub const G_A_SAYS_NOTHING: u32 = 18074;
    pub const G__only_the_frame: u32 = 18075;
    pub const G__TAKE_OFF: u32 = 18076;
    pub const G__says_removal: u32 = 18077;
    pub const G_FRAME_WORDS: u32 = 18078;
    pub const G_FRAME_ENDS: u32 = 18079;
    pub const G_FRAME_PRONOUNS: u32 = 18080;
    pub const G__FRAME_PRONOUN_FORMS: u32 = 18081;
    pub const G__frame_pronoun_forms: u32 = 18082;
    pub const G__the_subjects_own_clause: u32 = 18083;
    pub const G__a_clause_about_the_thing: u32 = 18084;
    pub const G__frame_starts: u32 = 18085;
    pub const G__FRAME_STARTS: u32 = 18086;
    pub const G__frame_masked: u32 = 18087;
    pub const G__key_names: u32 = 18088;
    pub const G__unframed: u32 = 18089;
    pub const G_ASK_PHRASE_WORDS: u32 = 18090;
    pub const G__ASK_PHRASE_MASK: u32 = 18091;
    pub const G__without_ask_phrase: u32 = 18092;
    pub const G_REPORT_LEADS: u32 = 18093;
    pub const G_REPORT_PERSON: u32 = 18094;
    pub const G_REPORT_FILLER: u32 = 18095;
    pub const G_HAPPENING_AGAIN: u32 = 18096;
    pub const G__said_again: u32 = 18097;
    pub const G__bare_report: u32 = 18098;
    pub const G_EXPLAIN_LEADS: u32 = 18099;
    pub const G_EXPLAIN_FILLER: u32 = 18100;
    pub const G__asks_to_explain: u32 = 18101;
    pub const G__only_as_a_kind: u32 = 18102;
    pub const G__says_a_shape: u32 = 18103;
    pub const G_score: u32 = 18104;
    pub const G_PACK_DATE: u32 = 18105;
    pub const G_DAY_WORDS: u32 = 18106;
    pub const G_ASKS_FOR_THE_HANDS: u32 = 18107;
    pub const G_A_HAND_OR_EYE_DOES_IT: u32 = 18108;
    pub const G_ASKS_WHAT_IT_SAYS: u32 = 18109;
    pub const G_OWN_THING_ON_THEIR_SIDE: u32 = 18110;
    pub const G_THEIR_OWN_HANDS_THINGS: u32 = 18111;
    pub const G__under_their_own_hands: u32 = 18112;
    pub const G_A_HOUSE_WARMING_UP: u32 = 18113;
    pub const G_A_WEATHER_ASK: u32 = 18114;
    pub const G_A_WHAT_TO_WEAR: u32 = 18115;
    pub const G_KEPT_FOODS: u32 = 18116;
    pub const G_KEEPING_WORDS: u32 = 18117;
    pub const G_GOES_IN: u32 = 18118;
    pub const G_COUNTED_INTO_A_THING: u32 = 18119;
    pub const G_HOW_MANY_DAYS: u32 = 18120;
    pub const G_KEEPS_OR_STORES: u32 = 18121;
    pub const G_not_a_count_for_the_box_or_the_dish: u32 = 18122;
    pub const G_a_food_is_being_kept: u32 = 18123;
    pub const G_CONTAINERS: u32 = 18124;
    pub const G_only_a_container: u32 = 18125;
    pub const G_A_HOURS_ASK: u32 = 18126;
    pub const G_DISH_ASK: u32 = 18127;
    pub const G__KEEPING_VERB: u32 = 18128;
    pub const G__RESULT_VERB: u32 = 18129;
    pub const G__SPOILING: u32 = 18130;
    pub const G__ING_NOUNS: u32 = 18131;
    pub const G__KEEPING_KEY: u32 = 18132;
    pub const G__LIFE_KEY: u32 = 18133;
    pub const G__KEEPING_ROWS: u32 = 18134;
    pub const G__keeping_row: u32 = 18135;
    pub const G__gerund: u32 = 18136;
    pub const G__later_words: u32 = 18137;
    pub const G__RECURRING: u32 = 18138;
    pub const G__RECURRING_ANYWAY: u32 = 18139;
    pub const G__RECURRING_WITH: u32 = 18140;
    pub const G__keeps_failing_at: u32 = 18141;
    pub const G__keeps_failing: u32 = 18142;
    pub const G__SUBJECT_POINTS: u32 = 18143;
    pub const G__the_whole_subject: u32 = 18144;
    pub const G_MACHINE_SOUNDS: u32 = 18145;
    pub const G__rarity: u32 = 18146;
    pub const G__TAIL_ASK_WORDS: u32 = 18147;
    pub const G__the_tail_asks_about: u32 = 18148;
    pub const G__rank: u32 = 18149;
    pub const G__CACHE: u32 = 18150;
    pub const G__CACHE_KEEP: u32 = 18151;
    pub const G__key_words: u32 = 18152;
    pub const G__KEY_FORMS: u32 = 18153;
    pub const G__key_forms: u32 = 18154;
    pub const G__two_positions: u32 = 18155;
    pub const G__word_index: u32 = 18156;
    pub const G__INDEX: u32 = 18157;
    pub const G__reaching: u32 = 18158;
    pub const G__domain_rarity: u32 = 18159;
    pub const G__vocabulary: u32 = 18160;
    pub const G_NOT_THE_ADJECTIVE: u32 = 18161;
    pub const G__y_word_stems: u32 = 18162;
    pub const G__a_word_itself: u32 = 18163;
    pub const G__read_the_adjective: u32 = 18164;
    pub const G__A_PERSON: u32 = 18165;
    pub const G__NOT_A_THING_HAD: u32 = 18166;
    pub const G__read_a_thing_had: u32 = 18167;
    pub const G__read_typos: u32 = 18168;
    pub const G__FILLER: u32 = 18169;
    pub const G__without_possessive: u32 = 18170;
    pub const G_FEELING_ABOUT_A_THING: u32 = 18171;
    pub const G_FEELING_ABOUT: u32 = 18172;
    pub const G_FEELING_ENDS: u32 = 18173;
    pub const G_FEELING_NAMES_NOTHING: u32 = 18174;
    pub const G_FEELING_DOMAINS: u32 = 18175;
    pub const G_FEELING_FAULT_WORDS: u32 = 18176;
    pub const G__names_a_fault: u32 = 18177;
    pub const G_FEELING_SPEAKER: u32 = 18178;
    pub const G__speaker_is_feeling: u32 = 18179;
    pub const G_FEARED_THINGS: u32 = 18180;
    pub const G__names_a_feared_thing: u32 = 18181;
    pub const G__feeling_occasion: u32 = 18182;
    pub const G__WHERE_I_PUT: u32 = 18183;
    pub const G__WHERE_TO_KEEP: u32 = 18184;
    pub const G__KEPT_SOMEWHERE: u32 = 18185;
    pub const G__the_kept_rows: u32 = 18186;
    pub const G__HOLDS_MONEY: u32 = 18187;
    pub const G__a_price_judged_is_not_answered_here: u32 = 18188;
    pub const G__THE_THING_JUDGED: u32 = 18189;
    pub const G__POINTS_AT_IT: u32 = 18190;
    pub const G__the_thing_the_chat_is_on: u32 = 18191;
    pub const G__a_range_for_the_thing: u32 = 18192;
    pub const G_find: u32 = 18193;
    pub const G__A_PLACE_ON_THEM: u32 = 18194;
    pub const G__without_the_place: u32 = 18195;
    pub const G__NOT_GONE: u32 = 18196;
    pub const G__SUBJECT_LEAD: u32 = 18197;
    pub const G__POSSESSIVE: u32 = 18198;
    pub const G__a_thing_that_has_not_gone: u32 = 18199;
    pub const G__what_is_wrong_with_them: u32 = 18200;
    pub const G__OF_THE_RULE_OUT: u32 = 18201;
    pub const G__without_the_ruled_out: u32 = 18202;
    pub const G__THE_DEGREE_WORDS: u32 = 18203;
    pub const G__THE_HEAT_OF_THE_DAY: u32 = 18204;
    pub const G__the_degrees_are_a_temperature: u32 = 18205;
    pub const G__answers_a_qualification: u32 = 18206;
    pub const G__THE_WH_WORDS: u32 = 18207;
    pub const G__ASK_FRAME: u32 = 18208;
    pub const G__PLACES_PEOPLE_LIVE_IN: u32 = 18209;
    pub const G__COLD_WORDS: u32 = 18210;
    pub const G__BETWEEN_A_PLACE_AND_ITS_COLD: u32 = 18211;
    pub const G__HOW_A_PERSON_IS_COLD: u32 = 18212;
    pub const G__SAYS_OF_THEMSELVES: u32 = 18213;
    pub const G__the_person_says_they_are_cold: u32 = 18214;
    pub const G__the_place_the_line_says_is_cold: u32 = 18215;
    pub const G__answers_the_cold_of_a_person: u32 = 18216;
    pub const G__answers_the_cold_of_a_place: u32 = 18217;
    pub const G__the_card_for_the_place_first: u32 = 18218;
    pub const G__the_ask_reading: u32 = 18219;
    pub const G__the_ask_on_its_own: u32 = 18220;
    pub const G__the_best_entry: u32 = 18221;
    pub const G__DEFINITION_ASK: u32 = 18222;
    pub const G__DEFINITION_TAIL: u32 = 18223;
    pub const G__DEFINITION_POINTERS: u32 = 18224;
    pub const G__DEFINITION_TROUBLE: u32 = 18225;
    pub const G__DEFINITION_EMPTY: u32 = 18226;
    pub const G__the_thing_asked_about: u32 = 18227;
    pub const G__words_of: u32 = 18228;
    pub const G__asks_what_it_is_for: u32 = 18229;
    pub const G__DEFINING_VERBS: u32 = 18230;
    pub const G__BE_VERBS: u32 = 18231;
    pub const G__SUBJECT_AT_MOST: u32 = 18232;
    pub const G__DEFINITION_ARTICLES: u32 = 18233;
    pub const G__BEFORE_THE_THING: u32 = 18234;
    pub const G__a_number: u32 = 18235;
    pub const G__the_thing_in: u32 = 18236;
    pub const G__the_reply_defines: u32 = 18237;
    pub const G__the_key_names_the_thing: u32 = 18238;
    pub const G_NAME_ALONE_DOMAINS: u32 = 18239;
    pub const G_NOT_A_NAME_ALONE: u32 = 18240;
    pub const G_A_STATE_AS_A_NAME_END: u32 = 18241;
    pub const G_A_STATE_IN_THE_PHRASE: u32 = 18242;
    pub const G__said_as_a_report: u32 = 18243;
    pub const G__the_name_card: u32 = 18244;
    pub const G__the_name_alone: u32 = 18245;
    pub const G__declared_for: u32 = 18246;
    pub const G__defines: u32 = 18247;
    pub const G__named_things: u32 = 18248;
    pub const G_PLAN_WORDS: u32 = 18249;
    pub const G__plans_it: u32 = 18250;
    pub const G__names_one: u32 = 18251;
    pub const G_POINTS_BACK: u32 = 18252;
    pub const G_FOLLOW_ON_WORDS: u32 = 18253;
    pub const G__only_asking_about_it: u32 = 18254;
    pub const G_names_nothing_of_its_own: u32 = 18255;
    pub const G_leans_on_a_subject: u32 = 18256;
    pub const G__ROWS_CACHE: u32 = 18257;
    pub const G__ROWS_KEEP: u32 = 18258;
    pub const G_ASK_NAME_CAP: u32 = 18259;
    pub const G_ASK_PLAIN_CAP: u32 = 18260;
    pub const G__the_names_in_the_ask: u32 = 18261;
    pub const G__the_ask_in_order: u32 = 18262;
    pub const G_ASK_FRAME_WORDS: u32 = 18263;
    pub const G__two_clauses: u32 = 18264;
    pub const G__rows_key: u32 = 18265;
    pub const G__line_rows: u32 = 18266;
    pub const G__scanned_rows: u32 = 18267;
    pub const G__the_longest_run: u32 = 18268;
    pub const G__row_order: u32 = 18269;
    pub const G_PLAIN_MARGIN: u32 = 18270;
    pub const G__plainer: u32 = 18271;
    pub const G_SUBSTITUTE_WORDS: u32 = 18272;
    pub const G__the_subjects_own_row: u32 = 18273;
    pub const G__offers_a_substitute: u32 = 18274;
    pub const G_RETURNED_AFTER: u32 = 18275;
    pub const G_BODY_WORDS: u32 = 18276;
    pub const G_GENERAL_BODY: u32 = 18277;
    pub const G_SPECIFIC_PARTS: u32 = 18278;
    pub const G_PART_INSIDE: u32 = 18279;
    pub const G__inside: u32 = 18280;
    pub const G__CUT_BESIDE: u32 = 18281;
    pub const G__a_cut_of_meat: u32 = 18282;
    pub const G__body_parts: u32 = 18283;
    pub const G__key_body_parts: u32 = 18284;
    pub const G__a_part_the_line_does_not_have: u32 = 18285;
    pub const G__another_part: u32 = 18286;
    pub const G__STILL_GOOD_ASHERS: u32 = 18287;
    pub const G__KEEPING_WORDS: u32 = 18288;
    pub const G__KEEPING_ANSWER: u32 = 18289;
    pub const G__asks_if_it_is_still_good: u32 = 18290;
    pub const G__A_KEEP_AND_A_LENGTH: u32 = 18291;
    pub const G__a_keeping_row: u32 = 18292;
    pub const G__a_keeping_key: u32 = 18293;
    pub const G_COLOUR_WORDS: u32 = 18294;
    pub const G_A_COLOUR_USED: u32 = 18295;
    pub const G_ASKING_FIRST: u32 = 18296;
    pub const G_A_COLOUR_ASKED: u32 = 18297;
    pub const G_COLOUR_ASKED_WORDS: u32 = 18298;
    pub const G_WEARING: u32 = 18299;
    pub const G_OCCASION: u32 = 18300;
    pub const G_A_DRESS_CODE_AFTER: u32 = 18301;
    pub const G__a_dress_code: u32 = 18302;
    pub const G_AFTER_A_COLOUR_STANDS: u32 = 18303;
    pub const G_WORN_AFTER_A_COLOUR: u32 = 18304;
    pub const G__the_colour_is_the_whole_ask: u32 = 18305;
    pub const G_a_colour_is_worn: u32 = 18306;
    pub const G__the_words_without_a_colour: u32 = 18307;
    pub const G__BARE_IN_A_KEY: u32 = 18308;
    pub const G__the_key_words: u32 = 18309;
    pub const G_THE_SAME_OCCASION: u32 = 18310;
    pub const G__the_occasion_family: u32 = 18311;
    pub const G__the_occasion_words: u32 = 18312;
    pub const G__the_card_for_the_occasion_asked: u32 = 18313;
    pub const G__the_answer_the_colour_dragged_in: u32 = 18314;
    pub const G__best: u32 = 18315;
    pub const G_HOUSEHOLD_WORDS: u32 = 18316;
    pub const G__household_reading: u32 = 18317;
    pub const G__other_reading: u32 = 18318;
    pub const G_CONTEXT_WORDS: u32 = 18319;
    pub const G_SPECIFIC: u32 = 18320;
    pub const G__says_a_key_word: u32 = 18321;
    pub const G__touches: u32 = 18322;
    pub const G__parts_across: u32 = 18323;
    pub const G_key_words: u32 = 18324;
    pub const G_about: u32 = 18325;
    pub const G_WEIGHT_UNITS: u32 = 18326;
    pub const G_a_weight: u32 = 18327;
    pub const G_PERSON_PRONOUNS: u32 = 18328;
    pub const G__refers_to_the_person: u32 = 18329;
    pub const G_SPEAKER_ONLY: u32 = 18330;
    pub const G_HANDLING_WORDS: u32 = 18331;
    pub const G__says_how_the_speaker_handles_it: u32 = 18332;
    pub const G__following_on: u32 = 18333;
    pub const G__WEAR_ASK: u32 = 18334;
    pub const G_asks_what_to_wear: u32 = 18335;
    pub const G__topic_domains: u32 = 18336;
    pub const G__in_topic: u32 = 18337;
    pub const G_about_the_topic: u32 = 18338;
    pub const G_MISSING_WORDS: u32 = 18339;
    pub const G__is_a_person: u32 = 18340;
    pub const G__says_what_is_missing: u32 = 18341;
    pub const G__reaches: u32 = 18342;
    pub const G_names_its_own_subject: u32 = 18343;
    pub const G__wrapped_subject: u32 = 18344;
    pub const G__the_ask_it_wraps: u32 = 18345;
    pub const G_COMMON_WORD: u32 = 18346;
    pub const G_names_one_thing: u32 = 18347;
    pub const G__the_subject_alone: u32 = 18348;
    pub const G_GONE_OFF_SIGNS: u32 = 18349;
    pub const G_says_it_has_gone_off: u32 = 18350;
    pub const G_said_in_this_line: u32 = 18351;
}


/// Whether a phrase that fills a hole in a sentence names something.
///
/// Used where the phrase came out of the person's own line. A phrase of grammar alone ("ok to",
/// "not", "is it") fills no hole: the card says its plain answer instead of a broken sentence.
/// A number is not a thing either - "Cut 3 out for a fortnight" is the same salad.
pub fn names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::b(B::re_split, &[rt::k(K + 0 /* [^a-z0-9']+ */).clone(), rt::lower(&rt::str(&{ let o3 = v_phrase.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 1 /*  */).clone() } }))?], &[])?)? {
    let v_word = x2;
    if !rt::truthy(&v_word) { continue; }
    l1.push(v_word.clone());
    }
l1 });
    return Ok(V::Bool({ let mut r4 = false;
    'g4: for x5 in rt::iter(&v_words)? {
    let v_word = x5;
    if (!rt::contains(&rt::g(n::G_GRAMMAR_ONLY), &v_word)? && !rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { r4 = true; break 'g4; }
    }
r4 }));
}
static SIG_names_a_thing: rt::Sig = rt::Sig { name: "names_a_thing", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// True when the word at `at` is the line's own question word, not a thing in it.
pub fn _asking_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_at = a[1].clone();
    if !rt::contains(&rt::g(n::G_ASKING_MODALS), &rt::index(&v_typed, &v_at)?)? {
        return Ok(V::Bool(false));
    }
    if (rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_typed)?))? && rt::contains(&rt::g(n::G_ASKING_SUBJECTS), &rt::index(&v_typed, &rt::add(&v_at, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::gt(&v_at, &V::Int(0))? && rt::contains(&rt::g(n::G_ASKING_SUBJECTS), &rt::index(&v_typed, &rt::sub(&v_at, &V::Int(1))?)?)?)));
}
static SIG__asking_with: rt::Sig = rt::Sig { name: "_asking_with", params: &["typed", "at"], positional: 2, vararg: false, kwarg: false };

/// False when the holiday in the line is one they are paying for, not one they are owed.
pub fn saving_for_a_trip(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    v_line = { let o9 = rt::get(&{ let o11 = v_understood.clone(); if rt::truthy(&o11) { o11 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o9) { o9 } else { { let o6 = rt::get(&{ let o8 = v_understood.clone(); if rt::truthy(&o8) { o8 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o6) { o6 } else { rt::k(K + 1 /*  */).clone() } } } };
    if rt::truthy(&rt::method(&rt::g(n::G__AFFORD_THE_TRIP), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__SAVING_VERB), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G__SAVING_FOR_A_TRIP), "search", &[v_line.clone()], &[])?))));
}
static SIG_saving_for_a_trip: rt::Sig = rt::Sig { name: "saving_for_a_trip", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line as the readers read it, lowercased: what a reply callable checks its ask against.
pub fn the_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    v_understood = { let o13 = v_understood.clone(); if rt::truthy(&o13) { o13 } else { V::dict(rt::Dict::default()) } };
    return Ok(rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l14: Vec<V> = Vec::new();
    for x15 in rt::iter(rt::k(K + 5))? {
    let v_key = x15;
    l14.push(rt::str(&{ let o16 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o16) { o16 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l14 })?)?);
}
static SIG_the_line: rt::Sig = rt::Sig { name: "the_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line's own words as one string, from whichever reading has them.
///
/// A reading carries `words` and `norm` as *lists*. Joining one is right; taking a list as the
/// fallback for a string is not, and it failed quietly in a guard: `understood.get("words") or
/// understood.get("norm") or ""` handed a list to `finditer` on a line whose `words` were empty,
/// and the TypeError came out of the lookup, so the line lost its answer altogether - "What's
/// 15% of 80?" got "I don't know enough" while "what is 15% of 80" was fine. This is the one
/// place that reads those two keys as text, so a row cannot make that mistake again.
pub fn said_text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_key = V::Undef;
    let mut v_taken = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    'l18: for x17 in rt::iter(rt::k(K + 6))? {
        v_key = x17;
        v_taken = rt::get(&v_understood, &v_key)?;
        if (rt::isa(&v_taken, &[B::str]) && rt::truthy(&rt::strip(&v_taken)?)) {
            return Ok(v_taken.clone());
        }
        if (rt::isa(&v_taken, &[B::list, B::tuple]) && rt::truthy(&v_taken)) {
            return Ok(rt::join(rt::k(K + 4 /*   */), { let mut l19: Vec<V> = Vec::new();
            for x20 in rt::iter(&v_taken)? {
            let v_word = x20;
            l19.push(rt::str(&v_word));
            }
l19 })?);
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG_said_text: rt::Sig = rt::Sig { name: "said_text", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The entry's own test of the reading, run so that a broken one stands only itself down.
///
/// A guard is called from inside the matcher, once per row the line reaches, so an exception in
/// it used to take the whole lookup down and the line lost every answer it had, not just this
/// row's. A row that cannot read the line is a row that does not answer it.
pub fn guard_passes(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_guard = V::Undef;
    v_guard = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 7 /* guard */).clone(), V::None], &[])?;
    if rt::is_none(&v_guard) {
        return Ok(V::Bool(true));
    }
    let r21: Result<(), rt::Exc> = 't21: {
        return Ok(V::Bool(rt::truthy(&rt::tr!('t21, rt::call(&v_guard.clone(), &[v_reading.clone()], &[])))));
        Ok(())
    };
    if let Err(e21) = r21 {
        {
            return Ok(V::Bool(false));
        }
    }
    unreachable!();
}
static SIG_guard_passes: rt::Sig = rt::Sig { name: "guard_passes", params: &["item", "reading"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks the interval rather than the method.
///
/// Takes the reading (`memory["understood"]`) or the line already flattened by `the_line`.
pub fn asks_how_often(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::str]) { v_understood.clone() } else { self::the_line(&[v_understood.clone()])? };
    return Ok(V::Bool({ let mut r22 = false;
    'g22: for x23 in rt::iter(&rt::g(n::G_HOW_OFTEN_WORDS))? {
    let v_word = x23;
    if rt::contains(&v_said, &v_word)? { r22 = true; break 'g22; }
    }
r22 }));
}
static SIG_asks_how_often: rt::Sig = rt::Sig { name: "asks_how_often", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is about sanding something down, not about buying a bag of sand.
///
/// Takes the reading (`memory["understood"]`) or the line already flattened by `the_line`.
pub fn a_sanding_job(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::str]) { v_understood.clone() } else { self::the_line(&[v_understood.clone()])? };
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SANDING_JOB), "search", &[v_said.clone()], &[])?)));
}
static SIG_a_sanding_job: rt::Sig = rt::Sig { name: "a_sanding_job", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The phrases that make a one-word report of `words` reach an entry.
///
///     entry("blocked-nose", (("nose", "sinuses") + said("stuffy", "bunged up"), (...)),
///           "A blocked nose is swollen lining and mucus, so ...")
///
/// so "im stuffy" and "i am bunged up" reach the answer that "my nose is stuffy" already had.
pub fn said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_leads = a[0].clone();
    let mut v_words = a[1].clone();
    return Ok(V::tuple({ let mut l24: Vec<V> = Vec::new();
    for x25 in rt::iter(&v_words)? {
    let v_word = x25;
    for x26 in rt::iter(&v_leads)? {
    let v_lead = x26;
    l24.push({ let mut s27 = String::new(); rt::push_str(&mut s27, &v_lead); s27.push_str(" "); rt::push_str(&mut s27, &v_word); V::from(s27) });
    }
    }
l24 }));
}
static SIG_said: rt::Sig = rt::Sig { name: "said", params: &["leads"], positional: 0, vararg: true, kwarg: false };

pub fn Entry___init__(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    let mut v_id = a[1].clone();
    let mut v_key = a[2].clone();
    let mut v_reply = a[3].clone();
    let mut v_avoid = a[4].clone();
    let mut v_bias = a[5].clone();
    let mut v_ask = a[6].clone();
    let mut v_slips = a[7].clone();
    let mut v_fault = a[8].clone();
    let mut v_report = a[9].clone();
    let mut v_guard = a[10].clone();
    let mut v_shape = a[11].clone();
    let mut v_explain = a[12].clone();
    let mut v_lead = a[13].clone();
    let mut v_outcomes = a[14].clone();
    let w28 = v_id.clone();
    rt::setattr(&v_self, "id", w28)?;
    let w29 = rt::b(B::tuple, &[v_key.clone()], &[])?;
    rt::setattr(&v_self, "key", w29)?;
    let w30 = v_reply.clone();
    rt::setattr(&v_self, "reply", w30)?;
    let w31 = rt::b(B::tuple, &[v_avoid.clone()], &[])?;
    rt::setattr(&v_self, "avoid", w31)?;
    let w32 = v_bias.clone();
    rt::setattr(&v_self, "bias", w32)?;
    let w33 = rt::b(B::tuple, &[v_ask.clone()], &[])?;
    rt::setattr(&v_self, "ask", w33)?;
    let w34 = rt::b(B::tuple, &[v_slips.clone()], &[])?;
    rt::setattr(&v_self, "slips", w34)?;
    let w35 = rt::k(K + 1 /*  */).clone();
    rt::setattr(&v_self, "domain", w35)?;
    let w36 = v_fault.clone();
    rt::setattr(&v_self, "fault", w36)?;
    let w37 = v_report.clone();
    rt::setattr(&v_self, "report", w37)?;
    let w38 = v_guard.clone();
    rt::setattr(&v_self, "guard", w38)?;
    let w39 = rt::b(B::tuple, &[v_shape.clone()], &[])?;
    rt::setattr(&v_self, "shape", w39)?;
    let w40 = v_explain.clone();
    rt::setattr(&v_self, "explain", w40)?;
    let w41 = v_lead.clone();
    rt::setattr(&v_self, "lead", w41)?;
    let w42 = rt::b(B::tuple, &[v_outcomes.clone()], &[])?;
    rt::setattr(&v_self, "outcomes", w42)?;
    Ok(V::None)
}
static SIG_Entry___init__: rt::Sig = rt::Sig { name: "__init__", params: &["self", "id", "key", "reply", "avoid", "bias", "ask", "slips", "fault", "report", "guard", "shape", "explain", "lead", "outcomes"], positional: 15, vararg: false, kwarg: false };
fn Entry___init___defaults() -> R<Vec<V>> { Ok(vec![V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 8).clone(), V::Int(0), rt::k(K + 8).clone(), rt::k(K + 8).clone(), V::Bool(false), V::Bool(false), V::None, rt::k(K + 8).clone(), V::Bool(false), rt::k(K + 1 /*  */).clone(), rt::k(K + 8).clone()]) }

pub fn Entry___repr__(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    return Ok({ let mut s43 = String::new(); s43.push_str("<Entry "); rt::push_str(&mut s43, &rt::getattr(&v_self, "id")?); s43.push_str(">"); V::from(s43) });
}
static SIG_Entry___repr__: rt::Sig = rt::Sig { name: "__repr__", params: &["self"], positional: 1, vararg: false, kwarg: false };
fn Entry___repr___defaults() -> R<Vec<V>> { Ok(vec![]) }
static CLASS_Entry: rt::Class = rt::Class { name: "Entry", methods: &[("__init__", &SIG_Entry___init__, Entry___init__, Entry___init___defaults), ("__repr__", &SIG_Entry___repr__, Entry___repr__, Entry___repr___defaults)] };

/// True when a named appliance contains one of `names` in its own name.
///
/// "how much does a heat pump dryer cost" names the appliance `heat pump dryer`, which holds the
/// row's name `heat pump`: the dryer's price is the question. "how much does a plumber charge to
/// fit a dishwasher" names an appliance the row's names are not inside, so the plumber's price
/// keeps its line.
pub fn the_appliance_swallows_the_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_said = V::Undef;
    let mut v_appliance = V::Undef;
    v_parts = V::list({ let mut l44: Vec<V> = Vec::new();
    for x45 in rt::iter(rt::k(K + 9))? {
    let v_part = x45;
    l44.push(rt::str(&{ let o46 = rt::get(&{ let o48 = v_understood.clone(); if rt::truthy(&o48) { o48 } else { V::dict(rt::Dict::default()) } }, &v_part)?; if rt::truthy(&o46) { o46 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l44 });
    v_said = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::method(rt::k(K + 4 /*   */), "join", &[v_parts.clone()], &[])?)?)?, rt::k(K + 4 /*   */))?;
    v_names = V::list({ let mut l49: Vec<V> = Vec::new();
    for x50 in rt::iter(&{ let o51 = v_names.clone(); if rt::truthy(&o51) { o51 } else { rt::k(K + 8).clone() } })? {
    let v_name = x50;
    if !rt::truthy(&rt::strip(&rt::str(&{ let o52 = v_name.clone(); if rt::truthy(&o52) { o52 } else { rt::k(K + 1 /*  */).clone() } }))?) { continue; }
    l49.push(rt::lower(&rt::str(&v_name))?);
    }
l49 });
    if !rt::truthy(&v_names) {
        return Ok(V::Bool(false));
    }
    'l54: for x53 in rt::iter(&rt::g(n::G_APPLIANCE_NAMES))? {
        v_appliance = x53;
        if !rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 10 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_appliance.clone()], &[])?)?, rt::k(K + 11 /* (?![a-z0-9]) */))?, v_said.clone()], &[])?) {
            continue 'l54;
        }
        if { let mut r55 = false;
        'g55: for x56 in rt::iter(&v_names)? {
        let v_name = x56;
        if (rt::contains(&v_appliance, &v_name)? && rt::lt(&V::int(rt::len(&v_name)?), &V::int(rt::len(&v_appliance)?))?) { r55 = true; break 'g55; }
        }
r55 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_the_appliance_swallows_the_name: rt::Sig = rt::Sig { name: "the_appliance_swallows_the_name", params: &["understood", "names"], positional: 2, vararg: false, kwarg: false };

/// False when every "back" in the two lines is part of the house or the car.
///
/// "my back fence is rotten" then "the dog keeps digging under it" is a fence question, and the
/// manual-handling card is the wrong answer to it. A line that names the back itself - "my back
/// hurts", "the lower back", "a bad back" - keeps its answer whatever came before.
pub fn the_back_is_a_body_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_above = V::Undef;
    let mut v_both = V::Undef;
    v_said = rt::lower(&rt::str(&{ let o57 = rt::get(&{ let o59 = v_understood.clone(); if rt::truthy(&o59) { o59 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o57) { o57 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_above = rt::lower(&rt::str(&{ let o60 = rt::get(&{ let o62 = rt::get(&{ let o64 = v_understood.clone(); if rt::truthy(&o64) { o64 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 12 /* leans_on */))?; if rt::truthy(&o62) { o62 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o60) { o60 } else { rt::k(K + 1 /*  */).clone() } }))?;
    v_both = rt::add(&rt::add(&v_said, rt::k(K + 4 /*   */))?, &v_above)?;
    if !rt::truthy(&rt::method(&rt::g(n::G_BACK_OF_THE_HOUSE), "search", &[v_both.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_THE_BACK_ITSELF), "search", &[v_both.clone()], &[])?)));
}
static SIG_the_back_is_a_body_part: rt::Sig = rt::Sig { name: "the_back_is_a_body_part", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The avoid list as a flat tuple of words.
///
/// A module often shares these as a constant ("INFANT_RED_FLAGS"), and dropping that tuple into
/// avoid= instead of adding it made an entry whose words were a tuple, which no word of a line
/// can ever equal; the matcher only broke when it reached for the text of one. Flatten at the
/// door, so a shared constant works whether it is added or nested, and so nothing that is not a
/// word can reach the matcher.
pub fn _avoid_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_parts = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_part = V::Undef;
    v_flat = V::list(vec![]);
    'l66: for x65 in rt::iter(&v_parts)? {
        v_part = x65;
        if rt::isa(&v_part, &[B::str]) {
            let _ = rt::method(&v_flat, "extend", &[rt::method(&rt::g(n::G_MODAL_PHRASES), "get", &[v_part.clone(), V::tuple(vec![v_part.clone()])], &[])?], &[])?;
        } else {
            if rt::isa(&v_part, &[B::list, B::tuple, B::set, B::frozenset]) {
                let _ = rt::method(&v_flat, "extend", &[self::_avoid_words(&[v_part.clone()])?], &[])?;
            }
        }
    }
    return Ok(rt::b(B::tuple, &[v_flat.clone()], &[])?);
}
static SIG__avoid_words: rt::Sig = rt::Sig { name: "_avoid_words", params: &["parts"], positional: 1, vararg: false, kwarg: false };

/// An Entry reply that says he, she or they according to the line.
///
/// template uses {they} {them} {their} for the words and {has} {is} {likes} {loves} {self} for
/// the verb and reflexive forms, so the same sentences work for one person, for a man, for a
/// woman, and for a line that names nobody ("a present for someone into gardening" is "they").
/// The first letter is capitalised so a template can be written the way it reads.
pub fn about_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_template = a[0].clone();
    let mut v_male = a[1].clone();
    let mut v_female = a[2].clone();
    let mut v_reply = V::Undef;
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_female = v_female.clone(); let v_male = v_male.clone(); let v_template = v_template.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_they = V::Undef;
    let mut v_word = V::Undef;
    let mut v_plural = V::Undef;
    let mut v_fills = V::Undef;
    let mut v_out = V::Undef;
    let mut v_token = V::Undef;
    v_words = { let o67 = rt::get(&v_reading, rt::k(K + 13 /* words */))?; if rt::truthy(&o67) { o67 } else { rt::k(K + 8).clone() } };
    v_they = rt::k(K + 14 /* they */).clone();
    'l69: for x68 in rt::iter(&v_words)? {
        v_word = x68;
        if rt::contains(&v_male, &v_word)? {
            v_they = rt::k(K + 15 /* he */).clone();
            break 'l69;
        }
        if rt::contains(&v_female, &v_word)? {
            v_they = rt::k(K + 16 /* she */).clone();
            break 'l69;
        }
    }
    v_plural = V::Bool(rt::eq_str(&v_they, "they"));
    v_fills = V::tuple(vec![V::tuple(vec![rt::k(K + 17 /* {they} */).clone(), v_they.clone()]), V::tuple(vec![rt::k(K + 18 /* {them} */).clone(), if rt::truthy(&v_plural) { rt::k(K + 19 /* them */).clone() } else { if rt::eq_str(&v_they, "he") { rt::k(K + 20 /* him */).clone() } else { rt::k(K + 21 /* her */).clone() } }]), V::tuple(vec![rt::k(K + 22 /* {their} */).clone(), if rt::truthy(&v_plural) { rt::k(K + 23 /* their */).clone() } else { if rt::eq_str(&v_they, "he") { rt::k(K + 24 /* his */).clone() } else { rt::k(K + 21 /* her */).clone() } }]), V::tuple(vec![rt::k(K + 25 /* {self} */).clone(), if rt::truthy(&v_plural) { rt::k(K + 26 /* themselves */).clone() } else { if rt::eq_str(&v_they, "he") { rt::k(K + 27 /* himself */).clone() } else { rt::k(K + 28 /* herself */).clone() } }]), V::tuple(vec![rt::k(K + 29 /* {has} */).clone(), if rt::truthy(&v_plural) { rt::k(K + 30 /* have */).clone() } else { rt::k(K + 31 /* has */).clone() }]), V::tuple(vec![rt::k(K + 32 /* {is} */).clone(), if rt::truthy(&v_plural) { rt::k(K + 33 /* are */).clone() } else { rt::k(K + 34 /* is */).clone() }]), V::tuple(vec![rt::k(K + 35 /* {likes} */).clone(), if rt::truthy(&v_plural) { rt::k(K + 36 /* like */).clone() } else { rt::k(K + 37 /* likes */).clone() }]), V::tuple(vec![rt::k(K + 38 /* {loves} */).clone(), if rt::truthy(&v_plural) { rt::k(K + 39 /* love */).clone() } else { rt::k(K + 40 /* loves */).clone() }])]);
    v_out = v_template.clone();
    'l71: for x70 in rt::iter(&v_fills)? {
        let w72 = x70;
        let u72 = rt::unpack(&w72, 2)?;
        v_token = u72[0].clone();
        v_word = u72[1].clone();
        v_out = rt::method(&v_out, "replace", &[v_token.clone(), v_word.clone()], &[])?;
    }
    return Ok(rt::add(&rt::method(&rt::slice(&v_out, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_out, &V::Int(1), &V::None, &V::None)?)?);
}) };
    return Ok(v_reply.clone());
}
static SIG_about_them: rt::Sig = rt::Sig { name: "about_them", params: &["template", "male", "female"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks where to get something, which is a place and not a verdict.
///
/// "Where can i buy a cheap freezer" and "cheapest place to buy a tumble dryer" ask the same
/// question as "where can i buy a kettle", and the shopping domain's `where-to-buy-cheapest`
/// answers all three. The verdict rows never saw them: an appliance name and the bare word
/// "buy" are all those need, so a freezer was told it is worth it if you use it three times a
/// week, and a dryer the trade on dryers. A place is what the person asked for, so this is
/// what stands a verdict aside - the reading's own `where`, and the buying-place phrases for
/// the people who ask it without saying where.
pub fn asks_where(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    if rt::contains(&rt::b(B::tuple, &[{ let o73 = rt::get(&{ let o75 = v_understood.clone(); if rt::truthy(&o75) { o75 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 41 /* asks */))?; if rt::truthy(&o73) { o73 } else { rt::k(K + 8).clone() } }], &[])?, rt::k(K + 42 /* where */))? {
        return Ok(V::Bool(true));
    }
    v_words = { let o76 = rt::get(&{ let o78 = v_understood.clone(); if rt::truthy(&o78) { o78 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* words */))?; if rt::truthy(&o76) { o76 } else { rt::k(K + 8).clone() } };
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::join(rt::k(K + 4 /*   */), { let mut l79: Vec<V> = Vec::new();
    for x80 in rt::iter(&v_words)? {
    let v_word = x80;
    l79.push(rt::str(&v_word));
    }
l79 })?)?)?, rt::k(K + 4 /*   */))?;
    return Ok(V::Bool({ let mut r81 = false;
    'g81: for x82 in rt::iter(&rt::g(n::G_WHERE_PHRASES))? {
    let v_phrase = x82;
    if rt::contains(&v_text, &v_phrase)? { r81 = true; break 'g81; }
    }
r81 }));
}
static SIG_asks_where: rt::Sig = rt::Sig { name: "asks_where", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks where to get one of the things the price answer is written for.
///
/// This is the guard the verdict rows use, and it is the same test the buying row applies to
/// itself, so a verdict only steps aside when a better answer really takes the line. Asking where
/// is not enough on its own: standing a verdict aside for a thing the buying row does not name
/// left the person with a shrug, or with whatever unrelated row scored next ("where can i buy a
/// coffee machine" was told to compare the price per kilo).
///
/// A part is not the thing: "where can i buy a hoover filter" and "where do i get a new oven
/// element" are pieces, and advice about comparing models, warranties and ex-display stock is
/// written for the machine. The same goes for a bare follow-up: "where do i get one" three turns
/// into a fridge door seal is the seal, so what the reading resolved it to has to end in one of
/// these things - "tumble dryer" does, "fridge door" does not.
pub fn asks_where_a_shop_answers(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    let mut v_ref = V::Undef;
    if !rt::truthy(&self::asks_where(&[v_understood.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = V::list({ let mut l83: Vec<V> = Vec::new();
    for x84 in rt::iter(&{ let o85 = rt::get(&{ let o87 = v_understood.clone(); if rt::truthy(&o87) { o87 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* words */))?; if rt::truthy(&o85) { o85 } else { rt::k(K + 8).clone() } })? {
    let v_word = x84;
    l83.push(rt::lower(&rt::str(&v_word))?);
    }
l83 });
    if { let mut r88 = false;
    'g88: for x89 in rt::iter(&v_words)? {
    let v_word = x89;
    if rt::contains(&rt::g(n::G_WHERE_PART_WORDS), &v_word)? { r88 = true; break 'g88; }
    }
r88 } {
        return Ok(V::Bool(false));
    }
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?)?, rt::k(K + 4 /*   */))?;
    if { let mut r90 = false;
    'g90: for x91 in rt::iter(&rt::g(n::G_PRICE_COMPARED))? {
    let v_thing = x91;
    if rt::contains(&v_text, &v_thing)? { r90 = true; break 'g90; }
    }
r90 } {
        return Ok(V::Bool(true));
    }
    v_ref = rt::lower(&rt::strip(&rt::str(&{ let o92 = rt::get(&{ let o94 = rt::get(&{ let o96 = v_understood.clone(); if rt::truthy(&o96) { o96 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 43 /* ref */))?; if rt::truthy(&o94) { o94 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 44 /* it */))?; if rt::truthy(&o92) { o92 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    if !rt::truthy(&v_ref) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r97 = false;
    'g97: for x98 in rt::iter(&rt::g(n::G_PRICE_COMPARED))? {
    let v_thing = x98;
    if (rt::eq(&v_ref, &v_thing) || rt::truthy(&rt::method(&v_ref, "endswith", &[rt::add(rt::k(K + 4 /*   */), &v_thing)?], &[])?)) { r97 = true; break 'g97; }
    }
r97 }));
}
static SIG_asks_where_a_shop_answers: rt::Sig = rt::Sig { name: "asks_where_a_shop_answers", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The compiled pattern finding `name` as a whole word, worked out once for the phrase.
pub fn _bounded(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_name = a[0].clone();
    let mut v_got = V::Undef;
    v_got = rt::get(&rt::g(n::G__BOUNDED), &v_name)?;
    if !rt::is_none(&v_got) {
        return Ok(v_got.clone());
    }
    v_got = rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 10 /* (?<![a-z0-9]) */), &rt::b(B::re_escape, &[v_name.clone()], &[])?)?, rt::k(K + 11 /* (?![a-z0-9]) */))?], &[])?;
    if rt::ge(&V::int(rt::len(&rt::g(n::G__BOUNDED))?), &rt::g(n::G__BOUNDED_KEEP))? {
        let _ = rt::method(&rt::g(n::G__BOUNDED), "clear", &[], &[])?;
    }
    let w99 = v_got.clone();
    rt::set_index(&rt::g(n::G__BOUNDED), &v_name, w99)?;
    return Ok(v_got.clone());
}
static SIG__bounded: rt::Sig = rt::Sig { name: "_bounded", params: &["name"], positional: 1, vararg: false, kwarg: false };

/// An Entry reply that names the broken thing the person actually said.
///
/// template carries {fault}, which becomes the noun from `table` that the line names, so a
/// letter, a first check or a "who to call" answer can be about the person's own problem.
/// `when_unnamed` is used instead when the line names no thing at all ("the landlord is ignoring
/// me about repairs"). The generic words are deliberately not in the table: "repair", "fault" and
/// "everything" are longer than "damp" and "oven", so they would win on a line that names both,
/// and a letter about "the repairs" is the vagueness the person already had. Longest word first, and only the first fault named, because the
/// letter quotes one and the person adds the rest.
pub fn the_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_template = a[0].clone();
    let mut v_when_unnamed = a[1].clone();
    let mut v_table = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_reply = V::Undef;
    v_wanted = V::list({ let mut l100: Vec<V> = Vec::new();
    for x101 in rt::iter(&rt::b(B::sorted, &[v_table.clone()], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["pair"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_pair = a[0].clone();
    Ok(V::int(rt::len(&rt::index(&v_pair, &V::Int(0))?)?))
}) }), ("reverse", V::Bool(true))])?)? {
    let u102 = rt::unpack(&x101, 2)?;
    let v_word = u102[0].clone();
    let v_noun = u102[1].clone();
    l100.push(V::tuple(vec![rt::b(B::re_compile, &[rt::add(&rt::add(rt::k(K + 45 /* \\b */), &rt::b(B::re_escape, &[v_word.clone()], &[])?)?, rt::k(K + 45 /* \\b */))?], &[])?, v_noun.clone()]));
    }
l100 });
    v_reply = { static SIG: rt::Sig = rt::Sig { name: "reply", params: &["memory", "reading"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_template = v_template.clone(); let v_wanted = v_wanted.clone(); let v_when_unnamed = v_when_unnamed.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_memory = a[0].clone();
    let mut v_reading = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_noun = V::Undef;
    v_line = rt::lower(&rt::str(&{ let o104 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o104) { o104 } else { { let o103 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o103) { o103 } else { rt::k(K + 1 /*  */).clone() } } } }))?;
    'l106: for x105 in rt::iter(&v_wanted)? {
        let w107 = x105;
        let u107 = rt::unpack(&w107, 2)?;
        v_pattern = u107[0].clone();
        v_noun = u107[1].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_line.clone()], &[])?) {
            return Ok(rt::method(&v_template, "replace", &[rt::k(K + 46 /* {fault} */).clone(), v_noun.clone()], &[])?);
        }
    }
    return Ok(v_when_unnamed.clone());
}) };
    return Ok(v_reply.clone());
}
static SIG_the_fault: rt::Sig = rt::Sig { name: "the_fault", params: &["template", "when_unnamed", "table"], positional: 3, vararg: false, kwarg: false };

/// True when what stopped working is a thing in the line, not the person saying it.
///
/// For "my oven has stopped working, what do i do" and "the washing machine has packed in" the
/// subject is the machine, and the answer is the plug, the fuse and the door switch. For "i have
/// stopped working", "i gave up work" and "im retired and feel lost" there is no thing in the
/// line, so nothing is taken away from the rows about a person's own working life. A machine the
/// person only mentions in passing ("i lost my job and the oven has stopped working") is not the
/// subject and does not count, because the subject has to be one of the things named.
pub fn a_thing_has_stopped(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    let mut v_things = V::Undef;
    let mut v_subject = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_words = rt::join(rt::k(K + 4 /*   */), { let mut l109: Vec<V> = Vec::new();
    for x110 in rt::iter(&{ let o112 = rt::get(&v_reading, rt::k(K + 47 /* norm */))?; if rt::truthy(&o112) { o112 } else { { let o111 = rt::get(&v_reading, rt::k(K + 13 /* words */))?; if rt::truthy(&o111) { o111 } else { rt::k(K + 8).clone() } } } })? {
    let v_word = x110;
    l109.push(rt::str(&v_word));
    }
l109 })?;
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&{ let o115 = v_words.clone(); if rt::truthy(&o115) { o115 } else { rt::str(&{ let o114 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o114) { o114 } else { { let o113 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o113) { o113 } else { rt::k(K + 1 /*  */).clone() } } } }) } })?)?, rt::k(K + 4 /*   */))?;
    v_line = rt::method(&rt::method(&v_line, "replace", &[rt::k(K + 48 /*  |  */).clone(), rt::k(K + 4 /*   */).clone()], &[])?, "replace", &[rt::k(K + 49 /* | */).clone(), rt::k(K + 4 /*   */).clone()], &[])?;
    if !{ let mut r116 = false;
    'g116: for x117 in rt::iter(&rt::g(n::G_STOPPED_WORKING))? {
    let v_phrase = x117;
    if rt::contains(&v_line, &rt::rem(rt::k(K + 50 /*  %s  */), &v_phrase)?)? { r116 = true; break 'g116; }
    }
r116 } {
        return Ok(V::Bool(false));
    }
    v_things = V::list({ let mut l118: Vec<V> = Vec::new();
    for x119 in rt::iter(&{ let o120 = rt::get(&v_reading, rt::k(K + 51 /* entities */))?; if rt::truthy(&o120) { o120 } else { rt::k(K + 8).clone() } })? {
    let v_entity = x119;
    if !(rt::isa(&v_entity, &[B::dict]) && rt::eq_str(&rt::get(&v_entity, rt::k(K + 53 /* type */))?, "thing")) { continue; }
    l118.push(rt::lower(&rt::str(&{ let o121 = rt::get(&v_entity, rt::k(K + 2 /* text */))?; if rt::truthy(&o121) { o121 } else { rt::k(K + 1 /*  */).clone() } }))?);
    }
l118 });
    if !rt::truthy(&v_things) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::lower(&rt::str(&{ let o122 = rt::get(&v_reading, rt::k(K + 54 /* subject */))?; if rt::truthy(&o122) { o122 } else { rt::k(K + 1 /*  */).clone() } }))?;
    if !rt::truthy(&v_subject) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r123 = false;
    'g123: for x124 in rt::iter(&v_things)? {
    let v_thing = x124;
    if (rt::truthy(&v_thing) && (rt::contains(&v_subject, &v_thing)? || rt::contains(&v_thing, &v_subject)?)) { r123 = true; break 'g123; }
    }
r123 }));
}
static SIG_a_thing_has_stopped: rt::Sig = rt::Sig { name: "a_thing_has_stopped", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether "gone"/"went" is what the thing did, rather than the state it went into.
///
/// True for "my washing machine has gone and it is not a year old", "the seal on my fridge door
/// has gone" and "my kettle's gone"; false for "the telly has gone black", "the milk has gone
/// off", "the soup went cold" and "the picture has gone funny", which name what came after, and
/// false for "we went out and left the stew on the hob", which is nobody's fault.
pub fn the_thing_has_gone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_reading = V::Undef;
    let mut v_said = V::Undef;
    let mut v_line = V::Undef;
    let mut v_after_gone = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_words = V::Undef;
    v_reading = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_said = V::list({ let mut l126: Vec<V> = Vec::new();
    for x127 in rt::iter(&{ let o128 = rt::get(&v_reading, rt::k(K + 13 /* words */))?; if rt::truthy(&o128) { o128 } else { V::list(vec![]) } })? {
    let v_word = x127;
    l126.push(rt::lower(&rt::str(&v_word))?);
    }
l126 });
    v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[v_said.clone()], &[])?)?, rt::k(K + 4 /*   */))?;
    if !rt::truthy(&v_said) {
        v_line = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o130 = rt::get(&v_reading, rt::k(K + 3 /* clean */))?; if rt::truthy(&o130) { o130 } else { { let o129 = rt::get(&v_reading, rt::k(K + 2 /* text */))?; if rt::truthy(&o129) { o129 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    }
    v_after_gone = V::list({ let mut l131: Vec<V> = Vec::new();
    for x132 in rt::iter(&rt::method(&rt::g(n::G_HAS_GONE), "finditer", &[v_line.clone()], &[])?)? {
    let v_found = x132;
    l131.push(rt::method(&v_found, "group", &[V::Int(1)], &[])?);
    }
l131 });
    'l134: for x133 in rt::iter(&v_after_gone)? {
        v_tail = x133;
        v_words = V::list({ let mut l135: Vec<V> = Vec::new();
        for x136 in rt::iter(&rt::split(&v_tail)?)? {
        let v_word = x136;
        l135.push(rt::method(&v_word, "strip", &[rt::k(K + 55 /* '.,!? */).clone()], &[])?);
        }
l135 });
        v_words = V::list({ let mut l137: Vec<V> = Vec::new();
        for x138 in rt::iter(&v_words)? {
        let v_word = x138;
        if !rt::truthy(&v_word) { continue; }
        l137.push(v_word.clone());
        }
l137 });
        'l139: loop {
            if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_GONE_INTENSIFIER), &rt::index(&v_words, &V::Int(0))?)?) { break 'l139; }
            let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
        }
        if (!rt::truthy(&v_words) || !rt::contains(&rt::g(n::G_GONE_STATE), &rt::index(&v_words, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_the_thing_has_gone: rt::Sig = rt::Sig { name: "the_thing_has_gone", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says the food it names has gone off.
///
/// "my chicken smells a bit, can i cook it", "the milk has gone sour", "is my chicken still ok
/// to eat". The rows that are about something else - a smell in the room, what is in a food -
/// stand down on it, and `bot/knowledge/still_ok.py` answers.
pub fn food_has_gone_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    let mut v_said = V::Undef;
    let mut v_between = V::Undef;
    let mut v_after = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = rt::lower(&rt::str(&{ let o142 = rt::get(&v_understood, rt::k(K + 56 /* plain */))?; if rt::truthy(&o142) { o142 } else { { let o141 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o141) { o141 } else { { let o140 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o140) { o140 } else { rt::k(K + 1 /*  */).clone() } } } } } }))?;
    v_words = self::tokens(&[v_text.clone()])?;
    if (!rt::truthy(&v_words) || !{ let mut r143 = false;
    'g143: for x144 in rt::iter(&v_words)? {
    let v_word = x144;
    if rt::contains(&rt::g(n::G_FOOD_NAMED), &v_word)? { r143 = true; break 'g143; }
    }
r143 }) {
        return Ok(V::Bool(false));
    }
    'l146: for x145 in rt::iter(&rt::g(n::G_OFF_STATE_ASKS))? {
        v_phrase = x145;
        if rt::contains(&v_text, &v_phrase)? {
            return Ok(V::Bool(true));
        }
    }
    'l148: for x147 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w149 = x147;
        let u149 = rt::unpack(&w149, 2)?;
        v_pos = u149[0].clone();
        v_word = u149[1].clone();
        if !rt::contains(&rt::g(n::G_FOOD_NAMED), &v_word)? {
            continue 'l148;
        }
        v_at = rt::add(&v_pos, &V::Int(1))?;
        'l150: loop {
            if !(rt::lt(&v_at, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::g(n::G_BEFORE_OFF), &rt::index(&v_words, &v_at)?)?) { break 'l150; }
            let z151 = V::Int(1);
            rt::iadd(&mut v_at, &z151)?;
        }
        if rt::ge(&v_at, &V::int(rt::len(&v_words)?))? {
            continue 'l148;
        }
        v_said = rt::index(&v_words, &v_at)?;
        if rt::eq_str(&v_said, "bad") {
            v_between = rt::slice(&v_words, &rt::add(&v_pos, &V::Int(1))?, &rt::add(&v_at, &V::Int(1))?, &V::None)?;
            if !{ let mut r152 = false;
            'g152: for x153 in rt::iter(&v_between)? {
            let v_word = x153;
            if rt::contains(&rt::g(n::G__BAD_IS_A_STATE), &v_word)? { r152 = true; break 'g152; }
            }
r152 } {
                continue 'l148;
            }
        }
        if rt::contains(&rt::g(n::G_OFF_SAID_OF_FOOD), &v_said)? {
            return Ok(V::Bool(true));
        }
        if rt::contains(&rt::g(n::G_SMELL_VERBS), &v_said)? {
            v_after = rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(2))?, &V::None)?;
            if (!rt::truthy(&v_after) || !rt::contains(&rt::g(n::G_A_GOOD_SMELL), &rt::index(&v_after, &V::Int(0))?)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_food_has_gone_off: rt::Sig = rt::Sig { name: "food_has_gone_off", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a price row may answer: the line is a discount and not money off a person.
///
/// `guard=` on every entry that reads a price, so the whole lane agrees on the one rule instead
/// of each row fencing its own phrases. "should i borrow money off my mum", "can i get twenty
/// quid off my dad", "is it ok to borrow money off my parents" and the six other ways of saying
/// it are the borrowing rows' lines, and they fall through to those rows when this says no.
pub fn a_price_not_a_loan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_text = V::Undef;
    v_said = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_text = rt::str(&{ let o156 = rt::get(&v_said, rt::k(K + 2 /* text */))?; if rt::truthy(&o156) { o156 } else { { let o155 = rt::get(&v_said, rt::k(K + 3 /* clean */))?; if rt::truthy(&o155) { o155 } else { rt::k(K + 1 /*  */).clone() } } } });
    if !rt::truthy(&v_text) {
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l157: Vec<V> = Vec::new();
        for x158 in rt::iter(&{ let o159 = rt::get(&v_said, rt::k(K + 13 /* words */))?; if rt::truthy(&o159) { o159 } else { rt::k(K + 8).clone() } })? {
        let v_one = x158;
        l157.push(rt::str(&v_one));
        }
l157 })?;
    }
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(!(rt::truthy(&rt::method(&rt::g(n::G__BORROWING_IN_THE_LINE), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__OFF_A_PERSON), "search", &[v_text.clone()], &[])?))));
}
static SIG_a_price_not_a_loan: rt::Sig = rt::Sig { name: "a_price_not_a_loan", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line's "heated" is people or a row rather than a room or a night.
///
/// A guard for the rows that read a temperature, so the words stay in the knowledge base: the
/// reading of the line comes from the understanding engine, and this only asks whether the
/// word in this line is the warmth the row is about.
pub fn not_the_heat_of_an_argument(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o161 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o161) { o161 } else { { let o160 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o160) { o160 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[{ let o162 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o162) { o162 } else { rt::k(K + 8).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__THE_HEAT_OF_AN_ARGUMENT), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG_not_the_heat_of_an_argument: rt::Sig = rt::Sig { name: "not_the_heat_of_an_argument", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what to do first rather than whether to do a thing.
pub fn the_ask_is_the_order_of_steps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = { let o164 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o164) { o164 } else { { let o163 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o163) { o163 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[{ let o165 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o165) { o165 } else { rt::k(K + 8).clone() } }], &[])?;
    }
    return Ok(V::Bool((rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G__ORDER_OF_STEPS), "search", &[rt::str(&v_said)], &[])?))));
}
static SIG_the_ask_is_the_order_of_steps: rt::Sig = rt::Sig { name: "the_ask_is_the_order_of_steps", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// For a row that answers a decision: an ask for the order is not a decision.
pub fn not_the_ask_about_the_order(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::the_ask_is_the_order_of_steps(&[v_understood.clone()])?)));
}
static SIG_not_the_ask_about_the_order: rt::Sig = rt::Sig { name: "not_the_ask_about_the_order", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line's "flat" is the home, for a row that keys flat as a bake or a hair.
pub fn not_the_flat_you_live_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o167 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o167) { o167 } else { { let o166 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o166) { o166 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[{ let o168 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o168) { o168 } else { rt::k(K + 8).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__FLAT_YOU_LIVE_IN), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG_not_the_flat_you_live_in: rt::Sig = rt::Sig { name: "not_the_flat_you_live_in", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True unless the line's "flat" is how a thing somebody made turned out.
///
/// A guard for the row that reads flat as the ground: "the bread came out flat" is the loaf, and
/// the bake rows have their own answers for it.
pub fn not_the_flat_of_something_made(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o170 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o170) { o170 } else { { let o169 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o169) { o169 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[{ let o171 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o171) { o171 } else { rt::k(K + 8).clone() } }], &[])?;
    }
    v_said = rt::str(&v_said);
    if !rt::truthy(&rt::b(B::re_search, &[rt::k(K + 58 /* \\bflat\\b */).clone(), v_said.clone(), V::Int(2)], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_BAKE_OR_A_PAN), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__CAME_OUT_FLAT), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__THE_GROUND_UNDERFOOT), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_not_the_flat_of_something_made: rt::Sig = rt::Sig { name: "not_the_flat_of_something_made", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when every figure in years on the line belongs to a thing and not to a person.
pub fn the_years_are_a_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_figures = V::Undef;
    let mut v_found = V::Undef;
    let mut v_window = V::Undef;
    v_text = rt::k(K + 1 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_text = rt::str(&{ let o173 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o173) { o173 } else { { let o172 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o172) { o172 } else { rt::k(K + 1 /*  */).clone() } } } });
        if !rt::truthy(&v_text) {
            v_text = rt::join(rt::k(K + 4 /*   */), { let mut l174: Vec<V> = Vec::new();
            for x175 in rt::iter(&{ let o176 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o176) { o176 } else { rt::k(K + 8).clone() } })? {
            let v_word = x175;
            l174.push(rt::str(&v_word));
            }
l174 })?;
        }
    }
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_text)?)?], &[])?;
    if !rt::truthy(&v_text) {
        return Ok(V::Bool(false));
    }
    v_figures = rt::b(B::list, &[rt::method(&rt::g(n::G__YEAR_OLD_FIGURE), "finditer", &[v_text.clone()], &[])?], &[])?;
    if !rt::truthy(&v_figures) {
        return Ok(V::Bool(false));
    }
    'l178: for x177 in rt::iter(&v_figures)? {
        v_found = x177;
        v_window = rt::slice(&v_text, &rt::b(B::max, &[V::Int(0), rt::sub(&rt::method(&v_found, "start", &[], &[])?, &V::Int(60))?], &[])?, &rt::method(&v_found, "start", &[], &[])?, &V::None)?;
        if rt::truthy(&rt::method(&rt::g(n::G__PEOPLE_AGED), "search", &[v_window.clone()], &[])?) {
            return Ok(V::Bool(false));
        }
        if !(rt::truthy(&rt::method(&rt::g(n::G__A_THING_SAID_IS), "search", &[v_window.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_THING_JUST_BEFORE), "search", &[v_window.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_THING_POINTED_AT), "search", &[v_window.clone()], &[])?)) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG_the_years_are_a_things: rt::Sig = rt::Sig { name: "the_years_are_a_things", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when a row's own key says the figure in years belongs to a child.
///
/// Rows that answer a parent's line carry the child in their key - `bike-child-seat` has "child",
/// "kid", "son", "daughter", "toddler", "boy", "girl" beside "year old" - and those rows are the
/// ones that read the age of the person's own bike or handset as a child's. Rows that answer a
/// thing's own line, a fridge that is 12 years old and wants replacing, name a thing and no
/// person, so the same test leaves them alone.
pub fn _the_age_is_a_childs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_known = V::Undef;
    let mut v_words = V::Undef;
    let mut v_phrases = V::Undef;
    let mut v_stack = V::Undef;
    let mut v_part = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_a_person = V::Undef;
    let mut v_answer = V::Undef;
    v_known = rt::get(&rt::g(n::G__CHILDS_AGE_ROWS), &rt::getattr(&v_item, "id")?)?;
    if !rt::is_none(&v_known) {
        return Ok(v_known.clone());
    }
    let p179_0 = rt::b(B::set, &[], &[])?;
    let p179_1 = V::list(vec![]);
    v_words = p179_0;
    v_phrases = p179_1;
    v_stack = rt::b(B::list, &[{ let o180 = rt::getattr(&v_item, "key")?; if rt::truthy(&o180) { o180 } else { rt::k(K + 8).clone() } }], &[])?;
    'l181: loop {
        if !rt::truthy(&v_stack) { break 'l181; }
        v_part = rt::method(&v_stack, "pop", &[], &[])?;
        if rt::isa(&v_part, &[B::str]) {
            v_plain = rt::method(&rt::lower(&v_part)?, "replace", &[rt::k(K + 59 /* 's */).clone(), rt::k(K + 60 /* s */).clone()], &[])?;
            let _ = rt::method(&v_words, "update", &[rt::split(&v_plain)?], &[])?;
            let _ = rt::method(&v_phrases, "append", &[v_plain.clone()], &[])?;
        } else {
            if rt::isa(&v_part, &[B::tuple, B::list, B::frozenset, B::set]) {
                let _ = rt::method(&v_stack, "extend", &[v_part.clone()], &[])?;
            }
        }
    }
    v_a_person = V::Bool((rt::truthy(&rt::method(&rt::g(n::G__CHILD_WORDS), "intersection", &[v_words.clone()], &[])?) || { let mut r184 = false;
    'g184: for x185 in rt::iter(&v_phrases)? {
    let v_phrase = x185;
    if rt::contains(&rt::g(n::G__CHILD_PHRASES), &v_phrase)? { r184 = true; break 'g184; }
    }
r184 }));
    v_answer = { let o186 = v_a_person.clone(); if !rt::truthy(&o186) { o186 } else { self::_key_says_years_old(&[v_item.clone()])? } };
    let w187 = v_answer.clone();
    rt::set_index(&rt::g(n::G__CHILDS_AGE_ROWS), &rt::getattr(&v_item, "id")?, w187)?;
    return Ok(v_answer.clone());
}
static SIG__the_age_is_a_childs: rt::Sig = rt::Sig { name: "_the_age_is_a_childs", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when any string in the row's key holds a figure in years.
pub fn _key_says_years_old(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_stack = V::Undef;
    let mut v_part = V::Undef;
    v_stack = rt::b(B::list, &[{ let o188 = rt::getattr(&v_item, "key")?; if rt::truthy(&o188) { o188 } else { rt::k(K + 8).clone() } }], &[])?;
    'l189: loop {
        if !rt::truthy(&v_stack) { break 'l189; }
        v_part = rt::method(&v_stack, "pop", &[], &[])?;
        if rt::isa(&v_part, &[B::str]) {
            if rt::truthy(&rt::method(&rt::g(n::G__A_YEARS_OLD), "search", &[v_part.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        } else {
            if rt::isa(&v_part, &[B::tuple, B::list, B::frozenset, B::set]) {
                let _ = rt::method(&v_stack, "extend", &[v_part.clone()], &[])?;
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__key_says_years_old: rt::Sig = rt::Sig { name: "_key_says_years_old", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True unless the line's "eye" is the watching rather than the thing that hurts.
pub fn not_keeping_an_eye_on_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_said = { let o191 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o191) { o191 } else { { let o190 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o190) { o190 } else { rt::k(K + 1 /*  */).clone() } } } };
    if !rt::truthy(&v_said) {
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[{ let o192 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o192) { o192 } else { rt::k(K + 8).clone() } }], &[])?;
    }
    return Ok(V::Bool(!rt::truthy(&rt::method(&rt::g(n::G__KEEPING_AN_EYE), "search", &[rt::str(&v_said)], &[])?)));
}
static SIG_not_keeping_an_eye_on_it: rt::Sig = rt::Sig { name: "not_keeping_an_eye_on_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the words in front of a sleep shape name a device rather than the person.
pub fn _the_device_is_the_one_falling_asleep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_said = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_device = V::Undef;
    let mut v_person = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_bare = V::Undef;
    let q193 = V::Int(-1);
    v_device = q193.clone();
    v_person = q193.clone();
    'l195: for x194 in rt::iter(&rt::b(B::enumerate, &[rt::split(&rt::slice(&v_said, &V::None, &v_start, &V::None)?)?], &[])?)? {
        let w196 = x194;
        let u196 = rt::unpack(&w196, 2)?;
        v_index = u196[0].clone();
        v_word = u196[1].clone();
        v_bare = rt::lower(&rt::method(&v_word, "strip", &[rt::g(n::G__SLEEPY_MARKS)], &[])?)?;
        if rt::contains(&rt::g(n::G_A_DEVICE_THAT_SLEEPS), &v_bare)? {
            v_device = v_index.clone();
        } else {
            if rt::contains(&rt::g(n::G__A_PERSON_WHO_SLEEPS), &v_bare)? {
                v_person = v_index.clone();
            }
        }
    }
    return Ok(V::Bool((rt::ge(&v_device, &V::Int(0))? && rt::ge(&v_device, &v_person)?)));
}
static SIG__the_device_is_the_one_falling_asleep: rt::Sig = rt::Sig { name: "_the_device_is_the_one_falling_asleep", params: &["said", "start"], positional: 2, vararg: false, kwarg: false };

/// Whether the line says the person's body is short of sleep, in the words that say it.
pub fn the_body_is_short_of_sleep(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_shape = V::Undef;
    v_said = self::_the_whole_line(&[v_understood.clone()])?;
    if rt::truthy(&rt::method(&rt::g(n::G_NOT_TIRED_AFTER_ALL), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l198: for x197 in rt::iter(&rt::method(&rt::g(n::G_SHORT_OF_SLEEP), "finditer", &[v_said.clone()], &[])?)? {
        v_shape = x197;
        if !rt::truthy(&self::_the_device_is_the_one_falling_asleep(&[v_said.clone(), rt::method(&v_shape, "start", &[], &[])?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_the_body_is_short_of_sleep: rt::Sig = rt::Sig { name: "the_body_is_short_of_sleep", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// A `guard=` test: True unless the line is a body that is short of sleep.
///
/// For the rows that answer where somebody is sitting or what they are looking at. "i keep
/// nodding off at my desk" is not a chair problem and "my eyes keep closing at the screen" is not
/// eye strain, so those rows stand aside and the tired answer takes the turn.
pub fn not_a_sleepy_body(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool(!rt::truthy(&self::the_body_is_short_of_sleep(&[v_understood.clone()])?)));
}
static SIG_not_a_sleepy_body: rt::Sig = rt::Sig { name: "not_a_sleepy_body", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// One `guard=` test from several, true only when every one of them says the row may answer.
///
/// A row can have more than one thing to stand aside for - the chair row already keeps out of
/// place-shaped asks and now keeps out of a sleepy body too - and `entry()` takes one guard, so
/// they are combined here rather than by wrapping one in a lambda at the row.
pub fn all_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_guards = a[0].clone();
    let mut v_test = V::Undef;
    v_test = { static SIG: rt::Sig = rt::Sig { name: "test", params: &["understood"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_guards = v_guards.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    return Ok(V::Bool({ let mut r199 = true;
    'g199: for x200 in rt::iter(&v_guards)? {
    let v_guard = x200;
    if !rt::truthy(&v_guard) { continue; }
    if !rt::truthy(&rt::call(&v_guard.clone(), &[v_understood.clone()], &[])?) { r199 = false; break 'g199; }
    }
r199 }));
}) };
    return Ok(v_test.clone());
}
static SIG_all_of: rt::Sig = rt::Sig { name: "all_of", params: &[], positional: 0, vararg: true, kwarg: false };

/// The line as the person typed it, in one string, for a guard on the whole reading.
pub fn _the_whole_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::lower(&rt::str(&{ let o201 = v_understood.clone(); if rt::truthy(&o201) { o201 } else { rt::k(K + 1 /*  */).clone() } }))?);
    }
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l202: Vec<V> = Vec::new();
    for x203 in rt::iter(rt::k(K + 61))? {
    let v_key = x203;
    l202.push(rt::str(&{ let o204 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o204) { o204 } else { rt::k(K + 1 /*  */).clone() } }));
    }
l202 })?;
    if !rt::truthy(&rt::strip(&v_said)?) {
        v_said = rt::method(rt::k(K + 4 /*   */), "join", &[{ let o205 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o205) { o205 } else { rt::k(K + 8).clone() } }], &[])?;
    }
    return Ok(rt::lower(&v_said)?);
}
static SIG__the_whole_line: rt::Sig = rt::Sig { name: "_the_whole_line", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Build an Entry. key: words, phrases, or tuples of alternatives for one key.
///
/// bias: a nudge when two entries fit a line equally well, for the more specific one
/// (a named dish or ingredient beats a general technique). Use 1, rarely 2.
/// ask: optional words or phrases that must also appear, for an entry that is only
/// an answer when the line is actually asking (a factual "how many weeks in a year"
/// should not fire on "I'm away for three weeks in a year", let alone on a month
/// named in passing). Empty means the key alone is enough.
/// slips: key words that are misspellings of another key word, not words of their own.
/// A table of hard spellings has to hold "adress" next to "address", and if both count as
/// words then the slip repair around them sees two near-miss neighbours in two families and
/// gives up: "who do i tel about my new adress after moving" stopped reaching the address
/// entry and got the shrug. A slip still matches its own entry; it is only kept out of the
/// vocabulary that decides what is a word and what is a misspelling.
/// report: the complaint this answer is about can be *stated* as well as asked about, so a
/// line that is nothing but "i have <subject>", "ive got <subject>" or "i keep getting
/// <subject>" is a request for it. Opt in only on rows where naming the complaint is the
/// question (a symptom in your own body), never on a row whose subject is a thing somebody
/// might own or want: "i have a dog" is not a question about looking after one.
/// guard: optional `fn(understood) -> bool`; the entry answers only when it returns true.
/// Use it where the reading, not a word in the line, says the key means something else.
/// shape: callables given the line's words as one string, each True when the line holds a
/// figure of the kind this row is about ("4%" for a phone's charge). A shape that matches is
/// one signal - the same weight as a key word - so the row still needs its subject in the
/// line, and a row with no shape is read exactly as before.
/// lead: the sentence the row owes a line that wants one shape of answer, in the row's own words
/// ("Usually, yes", "About 20 minutes"). `bot/compose/lead.py` puts it in front when the line's
/// `wants` is the shape the sentence gives and the card does not already open with it; a card
/// that opens with the answer, and every other shape of line, is left exactly as it is. Use it
/// on a card that is written for the harder question and has the plain one to answer as well.
/// explain: the row answers a named thing, so a plain request to explain it is its question:
/// "what is sepsis", "tell me about gout", "explain shingles". The ask has to sit in front of
/// the subject with nothing but the ask's own words between ("what is the best way to clean a
/// sofa" is a request for a method, not for a sofa), and the subject counts as one signal the
/// way a stated complaint does.
pub fn entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_id = a[0].clone();
    let mut v_key = a[1].clone();
    let mut v_reply = a[2].clone();
    let mut v_avoid = a[3].clone();
    let mut v_bias = a[4].clone();
    let mut v_ask = a[5].clone();
    let mut v_slips = a[6].clone();
    let mut v_fault = a[7].clone();
    let mut v_report = a[8].clone();
    let mut v_guard = a[9].clone();
    let mut v_shape = a[10].clone();
    let mut v_explain = a[11].clone();
    let mut v_lead = a[12].clone();
    let mut v_outcomes = a[13].clone();
    return Ok(rt::call(&rt::g(n::G_Entry), &[v_id.clone(), v_key.clone(), v_reply.clone(), self::_avoid_words(&[v_avoid.clone()])?, v_bias.clone(), v_ask.clone(), v_slips.clone(), v_fault.clone(), v_report.clone(), v_guard.clone(), v_shape.clone(), v_explain.clone(), v_lead.clone(), v_outcomes.clone()], &[])?);
}
static SIG_entry: rt::Sig = rt::Sig { name: "entry", params: &["id", "key", "reply", "avoid", "bias", "ask", "slips", "fault", "report", "guard", "shape", "explain", "lead", "outcomes"], positional: 14, vararg: false, kwarg: false };

/// True when the line asks which families a thing comes in.
///
/// Two ways a line asks it, and both are the same shape:
///
/// - in its own words, with a kinds word and no use named ("what kinds of tea are there",
///   "the different types of potato", "what sort of apple is there");
/// - leaning on the kinds question before it, which carries no kinds word of its own ("and
///   rice", "what about apples"). The shape is kept in `memory["understood"]["wants"]` by
///   bot/modules/intent.py, so no phrase list has to guess at it here.
///
/// One reading, used two ways: a kinds row answers on it, and the table that answers the next step
/// of a meal stands down on it (the dish follow-up answered "what types of potato are there" with
/// a recipe, because the turn before it had named a food).
pub fn asks_the_kinds(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_says_it = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o207 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o207) { o207 } else { { let o206 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o206) { o206 } else { rt::k(K + 1 /*  */).clone() } } } });
    if (rt::truthy(&v_said) && rt::truthy(&rt::method(&rt::g(n::G_KINDS_ASKS_ME), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_said) && !rt::truthy(&rt::method(&rt::g(n::G_KINDS_NAMED_A_USE), "search", &[v_said.clone()], &[])?)) {
        v_words = rt::rem(rt::k(K + 50 /*  %s  */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&rt::method(&rt::method(&rt::method(&rt::lower(&v_said)?, "replace", &[rt::k(K + 62 /* [ */).clone(), rt::k(K + 4 /*   */).clone()], &[])?, "replace", &[rt::k(K + 63 /* ] */).clone(), rt::k(K + 4 /*   */).clone()], &[])?, "replace", &[rt::k(K + 64 /* , */).clone(), rt::k(K + 4 /*   */).clone()], &[])?, "replace", &[rt::k(K + 65 /* ' */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?], &[])?)?;
        v_lowered = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_said)?)?], &[])?;
        v_says_it = { let o210 = V::Bool(rt::eq_str(&rt::get(&v_understood, rt::k(K + 69 /* intent */))?, "news")); if rt::truthy(&o210) { o210 } else { { let o209 = V::Bool(!rt::eq_str(&rt::get(&v_understood, rt::k(K + 67 /* kind */))?, "question")); if !rt::truthy(&o209) { o209 } else { { let o208 = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_KINDS_ASKS_WITH_A_VERB), "search", &[v_lowered.clone()], &[])?)); if !rt::truthy(&o208) { o208 } else { rt::method(&rt::g(n::G_KINDS_SAYS_HOW_IT_IS), "search", &[v_lowered.clone()], &[])? } } } } } };
        if (!rt::truthy(&v_says_it) && { let mut r211 = false;
        'g211: for x212 in rt::iter(&rt::g(n::G_KINDS_WORDS))? {
        let v_kind = x212;
        if rt::contains(&v_words, &v_kind)? { r211 = true; break 'g211; }
        }
r211 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool((rt::eq(&rt::get(&v_understood, rt::k(K + 71 /* wants */))?, &rt::g(n::G_KINDS_SHAPE)) && !rt::truthy(&rt::method(&rt::g(n::G_KINDS_NAMED_A_USE), "search", &[v_said.clone()], &[])?) && !rt::truthy(&rt::sub(&rt::b(B::set, &[{ let o214 = rt::get(&v_understood, rt::k(K + 41 /* asks */))?; if rt::truthy(&o214) { o214 } else { rt::k(K + 8).clone() } }], &[])?, &rt::const_set(rt::k(K + 70), false))?))));
}
static SIG_asks_the_kinds: rt::Sig = rt::Sig { name: "asks_the_kinds", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Build the `what kinds of X are there` answers for one domain.
///
/// `rows` is data: (the line's subject words, the subject for the row's id, the answer). The
/// answer opens on the families, because that is what was asked. The shape is the guard, not a
/// word in the key, so a follow-up that carries the shape ("and rice") reaches the same row, and a
/// line that names a use ("what type of potato is best for mash") reaches the row that answers the
/// use instead.
pub fn kinds_entries(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rows = a[0].clone();
    let mut v_out = V::Undef;
    let mut v_subjects = V::Undef;
    let mut v_name = V::Undef;
    let mut v_answer = V::Undef;
    v_out = V::list(vec![]);
    'l216: for x215 in rt::iter(&v_rows)? {
        let w217 = x215;
        let u217 = rt::unpack(&w217, 3)?;
        v_subjects = u217[0].clone();
        v_name = u217[1].clone();
        v_answer = u217[2].clone();
        let _ = rt::method(&v_out, "append", &[self::entry(&[rt::rem(rt::k(K + 72 /* kinds-of-%s */), &v_name)?, V::tuple(vec![rt::g(n::G_KINDS_WORDS), v_subjects.clone()]), v_answer.clone(), rt::default(n::G_entry, 3), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_asks_the_kinds), rt::default(n::G_entry, 10), V::Bool(false), rt::default(n::G_entry, 12), rt::default(n::G_entry, 13)])?], &[])?;
        let _ = rt::method(&v_out, "append", &[self::entry(&[rt::rem(rt::k(K + 73 /* kinds-of-%s-told */), &v_name)?, V::tuple(vec![rt::g(n::G_KINDS_FOLLOW_UP_WORDS), v_subjects.clone()]), v_answer.clone(), rt::default(n::G_entry, 3), V::Int(2), rt::default(n::G_entry, 5), rt::default(n::G_entry, 6), V::Bool(false), V::Bool(false), rt::g(n::G_asks_the_kinds), rt::default(n::G_entry, 10), V::Bool(false), rt::default(n::G_entry, 12), rt::default(n::G_entry, 13)])?], &[])?;
    }
    return Ok(v_out.clone());
}
static SIG_kinds_entries: rt::Sig = rt::Sig { name: "kinds_entries", params: &["rows"], positional: 1, vararg: false, kwarg: false };

/// True when the final doubled consonant of a stem comes from the ending, not from the word.
///
/// "stopp" in "stopping" and "runn" in "running" are one letter short of the word, so the
/// doubled "p" and "n" go and "stop"/"run" can still meet a key. "hiss", "add" and "egg"
/// already are words: dropping a letter invents a different one - "hissing" was handing "his"
/// to every key that said hissing, so "my dad is tired of his job" reached the puncture
/// instructions, and "passed" handed "pas". A doubled "s" is always the word's own, and the
/// doubling an ending makes always sits on a consonant after a vowel ("stop", "run", "plan").
pub fn _doubles_for_an_ending(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stem = a[0].clone();
    if (rt::lt(&V::int(rt::len(&v_stem)?), &V::Int(4))? || !rt::eq(&rt::index(&v_stem, &V::Int(-1))?, &rt::index(&v_stem, &V::Int(-2))?) || rt::contains(rt::k(K + 74 /* aeiou */), &rt::index(&v_stem, &V::Int(-1))?)? || rt::eq_str(&rt::index(&v_stem, &V::Int(-1))?, "s")) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::index(&v_stem, &V::Int(-1))?, "l") {
        return Ok(V::Bool(true));
    }
    if !rt::contains(rt::k(K + 74 /* aeiou */), &rt::index(&v_stem, &V::Int(-3))?)? {
        return Ok(V::Bool(false));
    }
    return Ok(self::_is_consonant(&[v_stem.clone(), rt::sub(&V::int(rt::len(&v_stem)?), &V::Int(4))?])?);
}
static SIG__doubles_for_an_ending: rt::Sig = rt::Sig { name: "_doubles_for_an_ending", params: &["stem"], positional: 1, vararg: false, kwarg: false };

/// True for the letter at index, reading the "u" of "qu" as the consonant it sounds.
pub fn _is_consonant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_letter = V::Undef;
    if rt::lt(&v_index, &V::Int(0))? {
        return Ok(V::Bool(false));
    }
    v_letter = rt::index(&v_word, &v_index)?;
    if !rt::contains(rt::k(K + 74 /* aeiou */), &v_letter)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::eq_str(&v_letter, "u") && rt::gt(&v_index, &V::Int(0))? && rt::eq_str(&rt::index(&v_word, &rt::sub(&v_index, &V::Int(1))?)?, "q"))));
}
static SIG__is_consonant: rt::Sig = rt::Sig { name: "_is_consonant", params: &["word", "index"], positional: 2, vararg: false, kwarg: false };

/// The loose forms of a word, so eggs/egg and cooking/cook match each other.
///
/// Two rules keep a loose form honest. A stem has to keep at least MIN_FORM letters to count
/// (short stems are not words of their own: "weeing" strips to "we", and that one form made
/// the cat litter entry answer "we had to put our cat down"). And a form is only handed out
/// when the strip is a real ending of the word and the leftover is not a different word of its
/// own: "bites" is not "bit", "cares" is not "car", "biting" is not "bit". Those reached a key
/// word that has nothing to do with the line ("bit of a mad day" was answered as the
/// sibling-hitting entry), and the person's real word still matches its own key, which lists
/// the spelling it answers.
///
/// The result comes from a cache and is a frozenset. The matcher asks for the same key word
/// thousands of times a turn (once per entry that says it), and the forms of a word depend on
/// nothing but the word, so working them out again was most of what a reply cost. A frozenset
/// is returned because `find` writes the typo forms onto a line word with `|=`; on a cached set
/// that would edit the copy for the rest of the conversation, on a frozenset the same line makes
/// a new set.
pub fn _forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_got = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_frozen = V::Undef;
    v_got = rt::get(&rt::g(n::G__FORMS_CACHE), &v_word)?;
    if !rt::is_none(&v_got) {
        return Ok(v_got.clone());
    }
    v_forms = self::_work_out_forms(&[v_word.clone()])?;
    v_frozen = rt::b(B::frozenset, &[v_forms.clone()], &[])?;
    if rt::ge(&V::int(rt::len(&rt::g(n::G__FORMS_CACHE))?), &rt::g(n::G__FORMS_CACHE_KEEP))? {
        let _ = rt::method(&rt::g(n::G__FORMS_CACHE), "clear", &[], &[])?;
    }
    let w218 = v_frozen.clone();
    rt::set_index(&rt::g(n::G__FORMS_CACHE), &v_word, w218)?;
    return Ok(v_frozen.clone());
}
static SIG__forms: rt::Sig = rt::Sig { name: "_forms", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The forms of one word, worked out from the endings and the tables (see _forms).
pub fn _work_out_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms = V::Undef;
    let mut v_other = V::Undef;
    let mut v_stem = V::Undef;
    v_word = rt::method(&v_word, "translate", &[rt::g(n::G__CURLY)], &[])?;
    v_forms = rt::set(vec![v_word.clone()])?;
    v_other = rt::get(&rt::g(crate::understanding::lexicon::n::G_US_SPELLINGS), &v_word)?;
    if rt::truthy(&v_other) {
        let _ = rt::method(&v_forms, "add", &[v_other.clone()], &[])?;
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 78 /* ies */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))?) {
        let _ = rt::method(&v_forms, "add", &[rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 79 /* y */))?], &[])?;
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 79 /* y */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(rt::k(K + 74 /* aeiou */), &rt::index(&v_word, &V::Int(-2))?)?) {
        let _ = rt::method(&v_forms, "add", &[rt::add(&rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 78 /* ies */))?], &[])?;
    }
    if rt::contains(&rt::g(n::G_IRREGULAR_PLURALS), &v_word)? {
        let _ = rt::method(&v_forms, "add", &[rt::index(&rt::g(n::G_IRREGULAR_PLURALS), &v_word)?], &[])?;
        return Ok(v_forms.clone());
    }
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 59 /* 's */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && !rt::contains(&rt::g(n::G__CONTRACTION), &v_word)?) {
        let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
    } else {
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 80 /* s' */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))?) {
            let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?], &[])?;
            let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?], &[])?;
        }
    }
    if rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? {
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 60 /* s */).clone()], &[])?) && !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 81 /* ss */).clone()], &[])?) && !rt::contains(&rt::g(n::G_NOT_A_WORD_WITH_AN_S), &v_word)?) {
            let _ = self::_add(&[v_forms.clone(), rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?])?;
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 82 /* es */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && (rt::contains(rt::k(K + 83 /* sxzi */), &rt::index(&v_word, &V::Int(-3))?)? || rt::contains(rt::k(K + 84), &rt::slice(&v_word, &V::Int(-4), &V::Int(-2), &V::None)?)? || rt::eq_str(&rt::index(&v_word, &V::Int(-3))?, "o"))) {
            let _ = self::_add(&[v_forms.clone(), rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?])?;
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 86 /* ed */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
            if (rt::truthy(&self::_engine_reads(&[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?])?) && rt::truthy(&self::_engine_reads(&[rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?])?)) {
                let _ = self::_add(&[v_forms.clone(), rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?])?;
            } else {
                let _ = self::_add(&[v_forms.clone(), rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?])?;
            }
            if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))? && rt::truthy(&self::_doubles_for_an_ending(&[rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?])?)) {
                let _ = self::_add(&[v_forms.clone(), rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?])?;
            }
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 87 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(5))?) {
            v_stem = rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?;
            if !rt::contains(&rt::g(n::G_NOT_THE_STEM_WITH_E), &v_word)? {
                let _ = self::_add(&[v_forms.clone(), rt::add(&v_stem, rt::k(K + 88 /* e */))?])?;
            }
            if (!rt::contains(&rt::g(n::G_NOT_THE_STEM), &v_word)? && !rt::contains(&rt::g(n::G_NOT_A_BASE), &v_stem)? && (!rt::truthy(&self::_cvc(&[v_stem.clone()])?) || (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(2))? && rt::truthy(&rt::method(&v_stem, "endswith", &[rt::k(K + 79 /* y */).clone()], &[])?)) || rt::truthy(&self::_bare_is_the_word(&[v_stem.clone()])?))) {
                let _ = self::_add(&[v_forms.clone(), v_stem.clone()])?;
            }
            if (rt::truthy(&self::_doubles_for_an_ending(&[v_stem.clone()])?) && !rt::contains(&rt::g(n::G_NOT_THE_DOUBLED_STEM), &v_word)?) {
                let _ = self::_add(&[v_forms.clone(), rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?])?;
            }
        }
    }
    return Ok(v_forms.clone());
}
static SIG__work_out_forms: rt::Sig = rt::Sig { name: "_work_out_forms", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Keep a derived form only when it is long enough to be a word in its own right.
pub fn _add(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_form = a[1].clone();
    if rt::ge(&V::int(rt::len(&v_form)?), &rt::g(n::G_MIN_FORM))? {
        let _ = rt::method(&v_forms, "add", &[v_form.clone()], &[])?;
    }
    Ok(V::None)
}
static SIG__add: rt::Sig = rt::Sig { name: "_add", params: &["forms", "form"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about this conversation rather than about the world.
///
/// This runs on the words the person typed ("text"), not on the reading's words: a follow-up is
/// re-read with the memory's topic words added ("how did this chat start save car"), and those
/// are exactly what made a fact answer a question about the chat.
pub fn about_the_chat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_own_line = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__ABOUT_THE_CHAT), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[self::tokens(&[rt::str(&{ let o219 = v_own_line.clone(); if rt::truthy(&o219) { o219 } else { rt::k(K + 1 /*  */).clone() } })])?], &[])?], &[])?)));
}
static SIG_about_the_chat: rt::Sig = rt::Sig { name: "about_the_chat", params: &["own_line"], positional: 1, vararg: false, kwarg: false };

/// Whether a short consonant-vowel-consonant stem may stand for the word that was written.
///
/// "opening" -> "open" yes: the stem is a word the understanding engine reads and adding an
/// "e" to it makes a word nobody writes. "biting" -> "bit" no: both are words, and the person
/// meant "bite". "hating" -> "hat" no, for the same reason. A function word is never the base
/// of a longer word. When the engine cannot read the stem at all ("stares" -> "star") it is not
/// a base either, because nobody wrote it. The cost is that a word the engine does not know
/// loses that one reading; the entry that answers it lists the spelling, as a key always can.
pub fn _bare_is_the_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stem = a[0].clone();
    return Ok({ let o221 = self::_engine_reads(&[v_stem.clone()])?; if !rt::truthy(&o221) { o221 } else { { let o220 = V::Bool(!rt::truthy(&self::_engine_reads(&[rt::add(&v_stem, rt::k(K + 88 /* e */))?])?)); if !rt::truthy(&o220) { o220 } else { V::Bool(!rt::contains(&rt::g(n::G__FUNCTION_WORDS), &v_stem)?) } } } });
}
static SIG__bare_is_the_word: rt::Sig = rt::Sig { name: "_bare_is_the_word", params: &["stem"], positional: 1, vararg: false, kwarg: false };

/// Whether a short stem is consonant-vowel-consonant: "bit", "car", "hat", "hop".
///
/// A short word of that shape after stripping "-ing" is nearly always a different word of its
/// own ("bit" for "biting", "car" for "caring") rather than the base of the word that was
/// written, so it needs a second look before it is handed out. Longer stems are left alone:
/// "gardening" is "garden", and its last three letters being consonant-vowel-consonant says
/// nothing.
pub fn _cvc(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stem = a[0].clone();
    let mut v_vowels = V::Undef;
    if !{ let c222_0 = V::Int(3); let c222_1 = V::int(rt::len(&v_stem)?); rt::le(&c222_0, &c222_1)? && { let c222_2 = V::Int(4); rt::le(&c222_1, &c222_2)? } } {
        return Ok(V::Bool(false));
    }
    v_vowels = rt::k(K + 74 /* aeiou */).clone();
    return Ok(V::Bool((!rt::contains(&v_vowels, &rt::index(&v_stem, &V::Int(-1))?)? && rt::contains(&v_vowels, &rt::index(&v_stem, &V::Int(-2))?)? && !rt::contains(&v_vowels, &rt::index(&v_stem, &V::Int(-3))?)?)));
}
static SIG__cvc: rt::Sig = rt::Sig { name: "_cvc", params: &["stem"], positional: 1, vararg: false, kwarg: false };

/// The loose words of a line, lower case, for matching against keys.
pub fn tokens(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(rt::method(&rt::g(n::G_WORD), "findall", &[rt::lower(&rt::method(&v_text, "translate", &[rt::g(n::G__CURLY)], &[])?)?], &[])?);
}
static SIG_tokens: rt::Sig = rt::Sig { name: "tokens", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line after a hand-off at its front, or None when it does not open with one.
///
/// "one more thing about the boiler" and "quick question, how do i descale a kettle" announce a
/// question and then ask it. The announcement is not what the line is about: nothing in "one
/// more thing" should be matched against a key, or an entry keyed on "one" and "thing" answers a
/// line that was about the boiler. Only a hand-off that is followed by what it announces is
/// dropped, so a bare "one more thing" keeps every word it typed and is answered by whoever
/// reads the line itself (bot/compose/handoff.py).
pub fn _past_a_handoff(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_after = V::Undef;
    let mut v_punctuation = V::Undef;
    let mut v_bridge = V::Undef;
    v_text = rt::method(&rt::g(n::G__THROAT), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o223 = v_clean.clone(); if rt::truthy(&o223) { o223 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?], &[])?;
    'l225: for x224 in rt::iter(&rt::b(B::sorted, &[rt::g(crate::understanding::lexicon::n::G_HANDOFF_LEADS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_lead = x224;
        if !rt::truthy(&rt::method(&v_text, "startswith", &[v_lead.clone()], &[])?) {
            continue 'l225;
        }
        v_rest = rt::slice(&v_text, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?;
        v_after = V::None;
        v_punctuation = rt::method(&rt::g(n::G__PUNCTUATION), "match", &[v_rest.clone()], &[])?;
        if rt::truthy(&v_punctuation) {
            v_after = rt::slice(&v_rest, &rt::method(&v_punctuation, "end", &[], &[])?, &V::None, &V::None)?;
        } else {
            v_bridge = rt::method(&rt::g(n::G__BRIDGE), "match", &[v_rest.clone()], &[])?;
            if rt::truthy(&v_bridge) {
                v_after = rt::slice(&v_rest, &rt::method(&v_bridge, "end", &[], &[])?, &V::None, &V::None)?;
            }
        }
        if rt::is_none(&v_after) {
            continue 'l225;
        }
        v_bridge = rt::method(&rt::g(n::G__BRIDGE), "match", &[v_after.clone()], &[])?;
        if rt::truthy(&v_bridge) {
            v_after = rt::slice(&v_after, &rt::method(&v_bridge, "end", &[], &[])?, &V::None, &V::None)?;
        }
        return Ok({ let o226 = rt::method(&v_after, "strip", &[rt::k(K + 89 /*  ,.:;\t–— */).clone()], &[])?; if rt::truthy(&o226) { o226 } else { V::None } });
    }
    return Ok(V::None);
}
static SIG__past_a_handoff: rt::Sig = rt::Sig { name: "_past_a_handoff", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The thing wrong with the person they look after, or None when the line is not that shape.
///
/// "my daughter has head lice" is a question about head lice; whoever types it wants the comb and
/// the conditioner, not a word about how hard caring is. Only the words that name the child and
/// the having are dropped, so a line that also says what they want - "my son has chickenpox and
/// wont eat" - is read on its own remaining words like any other line. A state of somebody's life
/// is not an illness and is left to the reader that knows it (`AN_ILLNESS`).
pub fn _past_the_carer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    let mut v_left = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o227 = v_clean.clone(); if rt::truthy(&o227) { o227 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
    v_found = rt::method(&rt::g(n::G_CARER_FRAME), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    v_left = rt::method(&rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 90 /*  ,.:;\t */).clone()], &[])?;
    v_words = V::list({ let mut l228: Vec<V> = Vec::new();
    for x229 in rt::iter(&rt::split(&v_left)?)? {
    let v_word = x229;
    if !rt::truthy(&rt::method(&v_word, "strip", &[rt::g(n::G__MARKS)], &[])?) { continue; }
    l228.push(rt::method(&v_word, "strip", &[rt::g(n::G__MARKS)], &[])?);
    }
l228 });
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_AN_ILLNESS), "fullmatch", &[rt::index(&v_words, &V::Int(-1))?], &[])?) || (rt::le(&V::int(rt::len(&v_words)?), &V::Int(3))? && { let mut r230 = false;
    'g230: for x231 in rt::iter(&v_words)? {
    let v_word = x231;
    if rt::truthy(&rt::method(&rt::g(n::G_AN_ILLNESS), "fullmatch", &[v_word.clone()], &[])?) { r230 = true; break 'g230; }
    }
r230 })) {
        return Ok(v_left.clone());
    }
    return Ok(V::None);
}
static SIG__past_the_carer: rt::Sig = rt::Sig { name: "_past_the_carer", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line's words with a "dead" that describes the next word taken out.
pub fn _without_a_dead_that_only_means_very(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_following = V::Undef;
    v_kept = V::list(vec![]);
    'l233: for x232 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w234 = x232;
        let u234 = rt::unpack(&w234, 2)?;
        v_index = u234[0].clone();
        v_word = u234[1].clone();
        v_following = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() };
        if (rt::eq_str(&rt::lower(&rt::str(&v_word))?, "dead") && rt::contains(&rt::g(n::G_DEAD_AS_VERY_AFTER), &rt::method(&rt::lower(&rt::str(&v_following))?, "strip", &[rt::g(n::G__MARKS)], &[])?)?) {
            continue 'l233;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_kept.clone());
}
static SIG__without_a_dead_that_only_means_very: rt::Sig = rt::Sig { name: "_without_a_dead_that_only_means_very", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The line's words with a "cooking" that names a food taken out.
///
/// "Cooking oil" is the name of what is in the bottle, not a statement that something was
/// cooked. Read as the verb it made a shelf-life question into a cooked-food one: the
/// cooked-food table in bot/knowledge/cooking.py keys on "cook" and on a keeping word, so
/// "how do i store cooking oil" matched it twice and the oil's own keeping row lost the line,
/// while "how do i store olive oil" reached the right answer. The participle that says a food
/// was cooked is "cooked", which is not a word anyone wears in a name.
pub fn _without_a_cooking_that_is_a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_kept = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_following = V::Undef;
    v_kept = V::list(vec![]);
    'l236: for x235 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w237 = x235;
        let u237 = rt::unpack(&w237, 2)?;
        v_index = u237[0].clone();
        v_word = u237[1].clone();
        v_following = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)? } else { rt::k(K + 1 /*  */).clone() };
        if (rt::eq_str(&rt::lower(&rt::str(&v_word))?, "cooking") && rt::contains(&rt::g(n::G_COOKING_AS_A_NAME), &rt::method(&rt::lower(&rt::str(&v_following))?, "strip", &[rt::g(n::G__MARKS)], &[])?)?) {
            continue 'l236;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_kept.clone());
}
static SIG__without_a_cooking_that_is_a_name: rt::Sig = rt::Sig { name: "_without_a_cooking_that_is_a_name", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The line's words with the animal it only points at, named where the pronoun stands.
///
/// A follow-up after a turn about a pet is about that pet: "she's been drinking a lot more
/// water", "how much should he eat", "hes getting slow on walks". Nothing in those lines says
/// which animal, so every entry keyed on a cat or a dog missed them and the answer for a person's
/// own body took the turn - the daily figure for drinking water went to a cat, and a dog with a
/// sore ear got the ear card for a person. The understanding engine has already worked out what
/// the pronoun points at (`animal_in_hand`), so the animal goes where the pronoun stands: an
/// entry that matches spans of positions still reads the line as it was typed.
pub fn _with_the_animal_in_hand(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_animal = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_piece = V::Undef;
    let mut v_low = V::Undef;
    v_animal = { let o238 = rt::get(&{ let o240 = v_understood.clone(); if rt::truthy(&o240) { o240 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 93 /* animal_in_hand */))?; if rt::truthy(&o238) { o238 } else { rt::k(K + 1 /*  */).clone() } };
    if !rt::truthy(&v_animal) {
        return Ok(v_words.clone());
    }
    v_kept = V::list(vec![]);
    'l242: for x241 in rt::iter(&v_words)? {
        v_piece = x241;
        v_low = rt::index(&rt::method(&rt::method(&rt::lower(&rt::str(&v_piece))?, "strip", &[rt::g(n::G__MARKS)], &[])?, "split", &[rt::k(K + 65 /* ' */).clone()], &[])?, &V::Int(0))?;
        let _ = rt::method(&v_kept, "append", &[if rt::contains(&rt::g(n::G__THE_PRONOUNS), &v_low)? { v_animal.clone() } else { v_piece.clone() }], &[])?;
    }
    return Ok(if !rt::eq(&v_kept, &rt::b(B::list, &[v_words.clone()], &[])?) { v_kept.clone() } else { v_words.clone() });
}
static SIG__with_the_animal_in_hand: rt::Sig = rt::Sig { name: "_with_the_animal_in_hand", params: &["words", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the animal the line only points at is a word the card that took the turn avoids.
///
/// A card carries in its avoid list the words that make it the wrong answer - the figure for a
/// person's water says "cat", "dog", "puppy", "litter tray" - so a card whose avoid list holds
/// the animal is a card written for somebody else and reached only because the line says "she"
/// rather than "the cat".
pub fn _the_animal_rules_out_that_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_animal = V::Undef;
    let mut v_stood_down_for = V::Undef;
    v_animal = { let o243 = rt::get(&{ let o245 = v_understood.clone(); if rt::truthy(&o245) { o245 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 93 /* animal_in_hand */))?; if rt::truthy(&o243) { o243 } else { rt::k(K + 1 /*  */).clone() } };
    if !rt::truthy(&v_animal) {
        return Ok(V::Bool(false));
    }
    v_stood_down_for = V::set({ let mut t246 = rt::Set::default();
    for x247 in rt::iter(&{ let o248 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 94 /* avoid */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o248) { o248 } else { rt::k(K + 8).clone() } })? {
    let v_word = x247;
    let y246 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t246, y246)?;
    }
t246 });
    return Ok(V::Bool((rt::contains(&v_stood_down_for, &v_animal)? || rt::contains(&v_stood_down_for, &rt::add(&v_animal, rt::k(K + 60 /* s */))?)?)));
}
static SIG__the_animal_rules_out_that_card: rt::Sig = rt::Sig { name: "_the_animal_rules_out_that_card", params: &["item", "understood"], positional: 2, vararg: false, kwarg: false };

/// The line's words with the child it names by place or by an everyday word, when it does.
///
/// The added word goes at the end: an entry has already matched spans of positions into this
/// list (see `_frame_masked`), so nothing may move. A line that names an animal or a grown-up
/// is left exactly as it came, which is also what keeps "the little one" about a dog the dog's
/// question.
pub fn _with_the_child_by_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_clean = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_small = V::Undef;
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_skipping = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    let mut v_child_word = V::Undef;
    let mut v_after = V::Undef;
    v_line = rt::str(&{ let o249 = v_clean.clone(); if rt::truthy(&o249) { o249 } else { rt::k(K + 1 /*  */).clone() } });
    if (!rt::truthy(&rt::method(&rt::g(n::G_CHILD_BY_PLACE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_TWO_OF_US), "match", &[v_line.clone()], &[])?)) {
        return Ok(v_words.clone());
    }
    v_small = V::Bool(!rt::truthy(&rt::method(&rt::g(n::G_A_TEEN), "search", &[v_line.clone()], &[])?));
    v_said = V::set({ let mut t250 = rt::Set::default();
    for x251 in rt::iter(&v_words)? {
    let v_word = x251;
    let y250 = rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::g(n::G__MARKS)], &[])?;
    rt::set_put(&mut t250, y250)?;
    }
t250 });
    if rt::meets(&v_said, &rt::g(n::G_NOT_A_CHILD_SAID))? {
        return Ok(v_words.clone());
    }
    v_kept = V::list(vec![]);
    v_skipping = V::Int(0);
    if (rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_GETTING_OLDER), "search", &[v_line.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_CHILD_WORD_BY_ITSELF), "search", &[v_line.clone()], &[])?)) {
        return Ok(v_words.clone());
    }
    'l253: for x252 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w254 = x252;
        let u254 = rt::unpack(&w254, 2)?;
        v_at = u254[0].clone();
        v_word = u254[1].clone();
        v_low = rt::method(&rt::lower(&rt::str(&v_word))?, "strip", &[rt::g(n::G__MARKS)], &[])?;
        if (rt::truthy(&v_skipping) && (rt::eq_str(&v_low, "one") || !rt::truthy(&v_low))) {
            v_skipping = V::Int(0);
            continue 'l253;
        }
        v_skipping = V::Int(0);
        v_child_word = { let o256 = V::Bool(rt::contains(&rt::g(n::G_CHILD_PLACE_WORDS), &v_low)?); if rt::truthy(&o256) { o256 } else { { let o255 = v_small.clone(); if !rt::truthy(&o255) { o255 } else { V::Bool(rt::contains(&rt::g(n::G_EVERYDAY_CHILD), &v_low)?) } } } };
        if rt::contains(&rt::g(n::G_CHILD_SIZE_WORDS), &v_low)? {
            v_after = 'n257: {             for x258 in rt::iter(&rt::slice(&v_words, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)? {
            let v_word2 = x258;
            if !rt::truthy(&rt::method(&rt::lower(&rt::str(&v_word2))?, "strip", &[rt::g(n::G__MARKS)], &[])?) { continue; }
            break 'n257 rt::method(&rt::lower(&rt::str(&v_word2))?, "strip", &[rt::g(n::G__MARKS)], &[])?;
            }
rt::k(K + 1 /*  */).clone() };
            if (rt::contains(&rt::g(n::G_CHILD_PLACE_WORDS), &v_after)? || rt::contains(&rt::g(n::G_CHILD_AFTER_A_SIZE), &v_after)? || (rt::truthy(&v_small) && rt::contains(&rt::g(n::G_EVERYDAY_CHILD), &v_after)?)) {
                continue 'l253;
            }
        }
        if (rt::truthy(&v_child_word) || (rt::truthy(&v_small) && rt::contains(&rt::g(n::G_CHILD_AFTER_A_SIZE), &v_low)? && rt::truthy(&v_at) && rt::contains(&rt::g(n::G_CHILD_SIZE_WORDS), &rt::method(&rt::lower(&rt::str(&rt::index(&v_words, &rt::sub(&v_at, &V::Int(1))?)?))?, "strip", &[rt::g(n::G__MARKS)], &[])?)?)) {
            let _ = rt::method(&v_kept, "append", &[rt::k(K + 96 /* child */).clone()], &[])?;
            v_skipping = if rt::contains(rt::k(K + 97), &v_low)? { V::Int(1) } else { V::Int(0) };
            continue 'l253;
        }
        let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
    }
    return Ok(v_kept.clone());
}
static SIG__with_the_child_by_place: rt::Sig = rt::Sig { name: "_with_the_child_by_place", params: &["words", "clean"], positional: 2, vararg: false, kwarg: false };

/// True when the two words are one slip apart: a letter wrong, missing, extra, or two
/// neighbours swapped.
pub fn _one_edit(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_shorter = a[0].clone();
    let mut v_longer = a[1].clone();
    let mut v_i = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_tail = V::Undef;
    if rt::eq(&v_shorter, &v_longer) {
        return Ok(V::Bool(true));
    }
    if rt::gt(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_shorter)?), &V::int(rt::len(&v_longer)?))?], &[])?, &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    if rt::gt(&V::int(rt::len(&v_shorter)?), &V::int(rt::len(&v_longer)?))? {
        let p259_0 = v_longer.clone();
        let p259_1 = v_shorter.clone();
        v_shorter = p259_0;
        v_longer = p259_1;
    }
    v_i = V::Int(0);
    'l260: loop {
        if !(rt::lt(&v_i, &V::int(rt::len(&v_shorter)?))? && rt::eq(&rt::index(&v_shorter, &v_i)?, &rt::index(&v_longer, &v_i)?)) { break 'l260; }
        let z261 = V::Int(1);
        rt::iadd(&mut v_i, &z261)?;
    }
    if rt::lt(&V::int(rt::len(&v_shorter)?), &V::int(rt::len(&v_longer)?))? {
        return Ok(V::Bool(rt::eq(&rt::slice(&v_shorter, &v_i, &V::None, &V::None)?, &rt::slice(&v_longer, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)));
    }
    let p262_0 = rt::slice(&v_shorter, &v_i, &V::None, &V::None)?;
    let p262_1 = rt::slice(&v_longer, &v_i, &V::None, &V::None)?;
    v_rest = p262_0;
    v_tail = p262_1;
    if rt::eq(&rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?, &rt::slice(&v_tail, &V::Int(1), &V::None, &V::None)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(1))? && rt::eq(&rt::index(&v_rest, &V::Int(0))?, &rt::index(&v_tail, &V::Int(1))?) && rt::eq(&rt::index(&v_rest, &V::Int(1))?, &rt::index(&v_tail, &V::Int(0))?) && rt::eq(&rt::slice(&v_rest, &V::Int(2), &V::None, &V::None)?, &rt::slice(&v_tail, &V::Int(2), &V::None, &V::None)?))));
}
static SIG__one_edit: rt::Sig = rt::Sig { name: "_one_edit", params: &["shorter", "longer"], positional: 2, vararg: false, kwarg: false };

/// The word a form belongs to, so radiator/radiators and tomato/tomatoes are one.
pub fn _stem(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_ending = V::Undef;
    'l264: for x263 in rt::iter(&rt::g(n::G_ENDINGS))? {
        v_ending = x263;
        if (rt::truthy(&rt::method(&v_word, "endswith", &[v_ending.clone()], &[])?) && rt::ge(&rt::sub(&V::int(rt::len(&v_word)?), &V::int(rt::len(&v_ending)?))?, &V::Int(3))?) {
            return Ok(rt::slice(&v_word, &V::None, &rt::neg(&V::int(rt::len(&v_ending)?))?, &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__stem: rt::Sig = rt::Sig { name: "_stem", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the understanding engine already reads this word, as English or chat-speak.
///
/// Such a word is not a typo, however close a key word looks: "park" is one letter from
/// "pack", and it stays "park". The normaliser's own tables count too, so a chat form
/// ("whats") is left to it. The word's family counts as well: "charging" is a form of an
/// English word the engine knows a relative of ("charger"), so it is a word, not a slip
/// from "changing", and a phone charging overnight stays out of the leaves fact.
///
/// `lexicon.every_word()` is the rest of the reading's own vocabulary - the personal names, the
/// topic and kind words, the parts of the body - gathered from those tables instead of listed
/// again. The list this replaces was rebuilt one word at a time: "kate" was read as "kale",
/// "preston" as "presto", "unfit" as "unit", "hiya" as "hoya", each found on the deck after it
/// had already answered a line. A name bent into a key word is worse than a shrug, because the
/// answer is confident and about another question: "enid", "elsie" and "esther" were read as
/// "end", "else" and "either" ("my friend enid" got the after-a-breakup card), and "fella" and
/// "bloke" as "fell" and "broke", so a line about who takes the credit at work was answered by
/// the falls card for an elderly parent.
///
/// A colour is a word too, and the engine's own tables do not carry them: "white" is one letter
/// from "write", "grey" from "grow", "navy" from "naval", so wherever a row stays away from
/// the nearer word the colour stood the row down - "is white ok at a christening" scored nothing
/// at all because the christening card's own `avoid` holds "write", and a colour asked about a
/// service with a clothes answer got a shrug.
pub fn _engine_reads(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((rt::contains(&rt::g(n::G__COMMON), &v_word)? || rt::contains(&rt::g(n::G_COMMON_WORDS), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)? || rt::contains(&rt::g(n::G__STEMS), &self::_stem(&[v_word.clone()])?)? || rt::contains(&crate::understanding::lexicon::every_word(&[])?, &v_word)? || rt::contains(&rt::g(n::G_COLOUR_WORDS), &v_word)?)));
}
static SIG__engine_reads: rt::Sig = rt::Sig { name: "_engine_reads", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The forms of the key word a misspelt line word is one slip away from, or nothing when
/// the slip is ambiguous ("htis" could be two words, "lips" could be "lies" or "lids"), the
/// word is too short to be sure, or the engine already reads the word as it is.
///
/// Two key words of one family are one candidate, so a misspelt word still reaches an
/// entry keyed on both "radiator" and "radiators"; two different families are none, so a
/// slip that could be either of two meanings ("lips" for "lies" or "lids") says nothing.
pub fn _typo_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_vocabulary = a[1].clone();
    let mut v_close = V::Undef;
    let mut v_families = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_other = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &rt::g(n::G_MIN_TYPO_LENGTH))? || rt::truthy(&self::_engine_reads(&[v_word.clone()])?)) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_close = V::list({ let mut l265: Vec<V> = Vec::new();
    for x266 in rt::iter(&v_vocabulary)? {
    let v_other = x266;
    if !(rt::eq(&rt::slice(&v_other, &V::None, &V::Int(1), &V::None)?, &rt::slice(&v_word, &V::None, &V::Int(1), &V::None)?) && rt::le(&rt::b(B::abs, &[rt::sub(&V::int(rt::len(&v_other)?), &V::int(rt::len(&v_word)?))?], &[])?, &V::Int(1))? && rt::truthy(&self::_one_edit(&[v_word.clone(), v_other.clone()])?)) { continue; }
    l265.push(v_other.clone());
    }
l265 });
    v_families = V::set({ let mut t267 = rt::Set::default();
    for x268 in rt::iter(&v_close)? {
    let v_other = x268;
    let y267 = self::_stem(&[v_other.clone()])?;
    rt::set_put(&mut t267, y267)?;
    }
t267 });
    if !rt::eq(&V::int(rt::len(&v_families)?), &V::Int(1)) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    v_forms = rt::b(B::set, &[], &[])?;
    'l270: for x269 in rt::iter(&v_close)? {
        v_other = x269;
        let z271 = self::_forms(&[v_other.clone()])?;
        rt::ior(&mut v_forms, &z271)?;
    }
    return Ok(v_forms.clone());
}
static SIG__typo_forms: rt::Sig = rt::Sig { name: "_typo_forms", params: &["word", "vocabulary"], positional: 2, vararg: false, kwarg: false };

/// The forms of each word of a key phrase, worked out once for every entry that says it.
pub fn _wanted(a: &[V]) -> R {
    thread_local! { static ANSWERS: rt::Answers = rt::Answers::default(); }
    ANSWERS.with(|answers| answers.get(&a[0], || {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_got = V::Undef;
    v_got = rt::get(&rt::g(n::G__WANTED_CACHE), &v_phrase)?;
    if rt::is_none(&v_got) {
        if rt::contains(&rt::g(n::G_PLURAL_ONLY_PHRASES), &rt::lower(&v_phrase)?)? {
            v_got = V::tuple({ let mut l272: Vec<V> = Vec::new();
            for x273 in rt::iter(&rt::split(&rt::lower(&v_phrase)?)?)? {
            let v_word = x273;
            l272.push(rt::b(B::frozenset, &[V::tuple(vec![v_word.clone()])], &[])?);
            }
l272 });
        } else {
            v_got = V::tuple({ let mut l274: Vec<V> = Vec::new();
            for x275 in rt::iter(&rt::split(&rt::lower(&v_phrase)?)?)? {
            let v_word = x275;
            l274.push(self::_forms(&[v_word.clone()])?);
            }
l274 });
        }
        if rt::ge(&V::int(rt::len(&rt::g(n::G__WANTED_CACHE))?), &rt::g(n::G__FORMS_CACHE_KEEP))? {
            let _ = rt::method(&rt::g(n::G__WANTED_CACHE), "clear", &[], &[])?;
        }
        let w276 = v_got.clone();
        rt::set_index(&rt::g(n::G__WANTED_CACHE), &v_phrase, w276)?;
    }
    return Ok(v_got.clone());
    }))
}
static SIG__wanted: rt::Sig = rt::Sig { name: "_wanted", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The forms of the phrase's words with its articles left out, or None when it has none.
pub fn _wanted_bare(a: &[V]) -> R {
    thread_local! { static ANSWERS: rt::Answers = rt::Answers::default(); }
    ANSWERS.with(|answers| answers.get(&a[0], || {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_got = V::Undef;
    let mut v_words = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_bare = V::Undef;
    v_got = rt::method(&rt::g(n::G__WANTED_CACHE), "get", &[V::tuple(vec![rt::k(K + 98 /* bare */).clone(), v_phrase.clone()]), rt::k(K + 8).clone()], &[])?;
    if rt::truthy(&v_got) {
        return Ok(rt::index(&v_got, &V::Int(0))?);
    }
    v_words = rt::split(&rt::lower(&v_phrase)?)?;
    v_kept = V::list({ let mut l277: Vec<V> = Vec::new();
    for x278 in rt::iter(&v_words)? {
    let v_word = x278;
    if !!rt::contains(&rt::g(n::G__ARTICLE_WORDS), &v_word)? { continue; }
    l277.push(v_word.clone());
    }
l277 });
    v_bare = if (rt::ge(&V::int(rt::len(&v_kept)?), &rt::g(n::G__MIN_BARE_WORDS))? && rt::lt(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&v_words)?))?) { V::tuple({ let mut l279: Vec<V> = Vec::new();
    for x280 in rt::iter(&v_kept)? {
    let v_word = x280;
    l279.push(self::_forms(&[v_word.clone()])?);
    }
l279 }) } else { V::None };
    if rt::ge(&V::int(rt::len(&rt::g(n::G__WANTED_CACHE))?), &rt::g(n::G__FORMS_CACHE_KEEP))? {
        let _ = rt::method(&rt::g(n::G__WANTED_CACHE), "clear", &[], &[])?;
    }
    let w281 = V::tuple(vec![v_bare.clone()]);
    rt::set_index(&rt::g(n::G__WANTED_CACHE), &V::tuple(vec![rt::k(K + 98 /* bare */).clone(), v_phrase.clone()]), w281)?;
    return Ok(v_bare.clone());
    }))
}
static SIG__wanted_bare: rt::Sig = rt::Sig { name: "_wanted_bare", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The span an article-free phrase covers on the line, where the line may keep its articles.
///
/// The words of the phrase have to sit in the line in order, as they do for the phrase itself,
/// and an article of the line may sit between any two of them: "how do i look after battery on my
/// phone" is the same question as "how do i look after the battery on my phone". Nothing else is
/// skipped, so the phrase still says what it said.
pub fn _phrase_span_bare(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_wanted = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_n = V::Undef;
    let mut v_last = V::Undef;
    let mut v_start = V::Undef;
    let mut v_span = V::Undef;
    let mut v_here = V::Undef;
    let mut v_j = V::Undef;
    v_n = V::int(rt::len(&v_wanted)?);
    v_last = rt::sub(&V::int(rt::len(&v_forms)?), &V::Int(1))?;
    'l283: for x282 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_forms)?)], &[])?)? {
        v_start = x282;
        if !rt::meets(&rt::index(&v_forms, &v_start)?, &rt::index(&v_wanted, &V::Int(0))?)? {
            continue 'l283;
        }
        v_span = V::list(vec![v_start.clone()]);
        v_here = rt::add(&v_start, &V::Int(1))?;
        let mut else285 = true;
        'l285: for x284 in rt::iter(&rt::b(B::range, &[V::Int(1), v_n.clone()], &[])?)? {
            v_j = x284;
            'l286: loop {
                if !(rt::le(&v_here, &v_last)? && !rt::meets(&rt::index(&v_forms, &v_here)?, &rt::index(&v_wanted, &v_j)?)?) { break 'l286; }
                if !rt::meets(&rt::index(&v_forms, &v_here)?, &rt::g(n::G__ARTICLE_FORMS))? {
                    break 'l286;
                }
                let z287 = V::Int(1);
                rt::iadd(&mut v_here, &z287)?;
            }
            if (rt::gt(&v_here, &v_last)? || !rt::meets(&rt::index(&v_forms, &v_here)?, &rt::index(&v_wanted, &v_j)?)?) {
                else285 = false;
                break 'l285;
            }
            let _ = rt::method(&v_span, "append", &[v_here.clone()], &[])?;
            let z288 = V::Int(1);
            rt::iadd(&mut v_here, &z288)?;
        }
        if else285 {
            return Ok(rt::b(B::tuple, &[v_span.clone()], &[])?);
        }
    }
    return Ok(rt::k(K + 8).clone());
}
static SIG__phrase_span_bare: rt::Sig = rt::Sig { name: "_phrase_span_bare", params: &["forms", "wanted", "seen"], positional: 3, vararg: false, kwarg: false };

/// (the words of a key phrase, its weight), worked out once for every entry that says it.
///
/// _part_matches reads the words and the weight of every alternative of every key part it is
/// asked about, and a line asks thousands of times: a phrase is a module-level constant, so
/// its shape is worked out once instead of being lower-cased and split each time.
pub fn _shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_got = V::Undef;
    let mut v_words = V::Undef;
    v_got = rt::get(&rt::g(n::G__SHAPE_CACHE), &v_phrase)?;
    if rt::is_none(&v_got) {
        v_words = rt::b(B::tuple, &[rt::split(&rt::lower(&v_phrase)?)?], &[])?;
        v_got = V::tuple(vec![v_words.clone(), if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? { rt::g(n::G_PHRASE_WEIGHT) } else { rt::g(n::G_WORD_WEIGHT) }]);
        if rt::ge(&V::int(rt::len(&rt::g(n::G__SHAPE_CACHE))?), &rt::g(n::G__FORMS_CACHE_KEEP))? {
            let _ = rt::method(&rt::g(n::G__SHAPE_CACHE), "clear", &[], &[])?;
        }
        let w289 = v_got.clone();
        rt::set_index(&rt::g(n::G__SHAPE_CACHE), &v_phrase, w289)?;
    }
    return Ok(v_got.clone());
}
static SIG__shape: rt::Sig = rt::Sig { name: "_shape", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// Every form any word of the line has, worked out once for the line.
///
/// A key phrase whose words are not all here cannot be in the line, so the answer is no before
/// any of the positional work: the test is one set intersection per word, in C, and most of the
/// 8,900 key parts of the knowledge base are not about the line in front of them.
pub fn _line_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_seen = a[1].clone();
    let mut v_got = V::Undef;
    let mut v_every = V::Undef;
    let mut v_word_forms = V::Undef;
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, &rt::g(n::G__LINE_FORMS))?;
        if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_forms)) {
            return Ok(rt::index(&v_got, &V::Int(1))?);
        }
    }
    v_every = rt::b(B::set, &[], &[])?;
    'l291: for x290 in rt::iter(&v_forms)? {
        v_word_forms = x290;
        let z292 = v_word_forms.clone();
        rt::ior(&mut v_every, &z292)?;
    }
    v_every = rt::b(B::frozenset, &[v_every.clone()], &[])?;
    if !rt::is_none(&v_seen) {
        let w293 = V::tuple(vec![v_forms.clone(), v_every.clone()]);
        rt::set_index(&v_seen, &rt::g(n::G__LINE_FORMS), w293)?;
    }
    return Ok(v_every.clone());
}
static SIG__line_forms: rt::Sig = rt::Sig { name: "_line_forms", params: &["forms", "seen"], positional: 2, vararg: false, kwarg: false };

/// {form: the positions in the line that have it}, worked out once for the line.
///
/// Every entry the line reaches asks _phrase_span about its own key words, and each of those
/// answers is a question about the same line, so the line is read into this map once instead of
/// being walked again for every word of every key. `seen` is the line's memo (see _part_matches).
/// The second map is where each form first appears: a single key word only needs the earliest
/// position, and that is the question a line asks thousands of times.
pub fn _where(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_seen = a[1].clone();
    let mut v_got = V::Undef;
    let mut v_where = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word_forms = V::Undef;
    let mut v_form = V::Undef;
    let mut v_at = V::Undef;
    let mut v_firsts = V::Undef;
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, &rt::g(n::G__WHERE))?;
        if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_forms)) {
            return Ok(V::tuple(vec![rt::index(&v_got, &V::Int(1))?, rt::index(&v_got, &V::Int(2))?]));
        }
    }
    v_where = V::dict(rt::Dict::default());
    'l296: for x295 in rt::iter(&rt::b(B::enumerate, &[v_forms.clone()], &[])?)? {
        let w297 = x295;
        let u297 = rt::unpack(&w297, 2)?;
        v_index = u297[0].clone();
        v_word_forms = u297[1].clone();
        'l299: for x298 in rt::iter(&v_word_forms)? {
            v_form = x298;
            v_at = rt::get(&v_where, &v_form)?;
            if rt::is_none(&v_at) {
                let w300 = V::list(vec![v_index.clone()]);
                rt::set_index(&v_where, &v_form, w300)?;
            } else {
                let _ = rt::method(&v_at, "append", &[v_index.clone()], &[])?;
            }
        }
    }
    v_firsts = { let mut d301 = rt::Dict::default();
    for x302 in rt::iter(&rt::method(&v_where, "items", &[], &[])?)? {
    let u303 = rt::unpack(&x302, 2)?;
    let v_form = u303[0].clone();
    let v_at = u303[1].clone();
    let (a301, b301) = (v_form.clone(), rt::index(&v_at, &V::Int(0))?);
    rt::dict_put(&mut d301, a301, b301)?;
    }
V::dict(d301) };
    if !rt::is_none(&v_seen) {
        let w304 = V::tuple(vec![v_forms.clone(), v_where.clone(), v_firsts.clone()]);
        rt::set_index(&v_seen, &rt::g(n::G__WHERE), w304)?;
    }
    return Ok(V::tuple(vec![v_where.clone(), v_firsts.clone()]));
}
static SIG__where: rt::Sig = rt::Sig { name: "_where", params: &["forms", "seen"], positional: 2, vararg: false, kwarg: false };

/// The positions in the line this phrase covers, or () when it is not there.
///
/// One position for a single word, several for a phrase, so score() can tell a line
/// that mentions two different key words from one that repeats the same word twice.
///
/// The answer is kept on the line's memo by the phrase itself. The same words are key phrases
/// of many entries - "how long", "how do i", "without" - and every entry the line reaches asks
/// about its own copy, so the answer was worked out thousands of times a turn.
pub fn _phrase_span(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_spans = V::Undef;
    let mut v_got = V::Undef;
    let mut v_end = V::Undef;
    v_spans = V::None;
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, &rt::g(n::G__PHRASE_SPANS))?;
        if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_forms)) {
            v_spans = rt::index(&v_got, &V::Int(1))?;
        } else {
            v_spans = V::dict(rt::Dict::default());
            let w306 = V::tuple(vec![v_forms.clone(), v_spans.clone()]);
            rt::set_index(&v_seen, &rt::g(n::G__PHRASE_SPANS), w306)?;
        }
        if rt::contains(&v_spans, &v_phrase)? {
            return Ok(rt::index(&v_spans, &v_phrase)?);
        }
        v_end = self::_phrase_span_work(&[v_forms.clone(), v_phrase.clone(), v_seen.clone()])?;
        let w307 = v_end.clone();
        rt::set_index(&v_spans, &v_phrase, w307)?;
        return Ok(v_end.clone());
    }
    return Ok(self::_phrase_span_work(&[v_forms.clone(), v_phrase.clone(), V::None])?);
}
static SIG__phrase_span: rt::Sig = rt::Sig { name: "_phrase_span", params: &["forms", "phrase", "seen"], positional: 3, vararg: false, kwarg: false };

/// The forms of ASK_FRAME, worked out once.
pub fn _ask_frame_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    if rt::is_none(&rt::g(n::G__ASK_FRAME_FORMS)) {
        rt::gset(n::G__ASK_FRAME_FORMS, rt::method(&rt::b(B::frozenset, &[], &[])?, "union", &{ let mut i308: Vec<V> = Vec::new();
i308.extend(rt::collect(&rt::generator({ let mut l309: Vec<V> = Vec::new();
        for x310 in rt::iter(&rt::g(n::G_ASK_FRAME))? {
        let v_word = x310;
        l309.push(self::_forms(&[v_word.clone()])?);
        }
l309 }))?); i308 }, &[])?);
    }
    return Ok(rt::g(n::G__ASK_FRAME_FORMS));
}
static SIG__ask_frame_forms: rt::Sig = rt::Sig { name: "_ask_frame_forms", params: &[], positional: 0, vararg: false, kwarg: false };

/// The span of an avoid phrase where a breather may sit between its words, or ().
///
/// Two words at most may sit between any two words of the phrase, and each of them has to be a
/// breather: "my phone has just died" is the same line as "my phone died", and "the phone rang
/// and the cat died" is not.
///
/// A phrase that opens on an asking word keeps its words together. The phrase is a way of asking
/// there - "how do i", "how to", "what is", "is it" - and the asking words of two different
/// questions sit next to each other across a line that asks one of them for a price: "how much
/// to hire a breaker" has "how" and "to" with "much" between them, and every price row that
/// stands down on "how to" (the whole cost table does) then refused the line, so the commonest
/// way of asking what a hire costs had no answer at all. "my phone has just died" is what the
/// breathers are for, and no asking phrase needs one.
pub fn _phrase_span_between(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_key = V::Undef;
    let mut v_spans = V::Undef;
    let mut v_got = V::Undef;
    let v_walk = rt::cell(V::Undef);
    let mut v_answer = V::Undef;
    let mut v_start = V::Undef;
    if !rt::isa(&v_phrase, &[B::str]) {
        return Ok(rt::k(K + 8).clone());
    }
    v_wanted = self::_wanted(&[v_phrase.clone()])?;
    if !rt::truthy(&v_wanted) {
        return Ok(rt::k(K + 8).clone());
    }
    if rt::eq(&V::int(rt::len(&v_wanted)?), &V::Int(1)) {
        return Ok(rt::k(K + 8).clone());
    }
    if rt::meets(&rt::index(&v_wanted, &V::Int(0))?, &self::_ask_frame_forms(&[])?)? {
        return Ok(rt::k(K + 8).clone());
    }
    v_key = V::tuple(vec![rt::k(K + 99 /* between */).clone(), v_phrase.clone()]);
    v_spans = V::None;
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, &rt::g(n::G__PHRASE_SPANS))?;
        if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_forms)) {
            v_spans = rt::index(&v_got, &V::Int(1))?;
        } else {
            v_spans = V::dict(rt::Dict::default());
            let w312 = V::tuple(vec![v_forms.clone(), v_spans.clone()]);
            rt::set_index(&v_seen, &rt::g(n::G__PHRASE_SPANS), w312)?;
        }
        if rt::contains(&v_spans, &v_key)? {
            return Ok(rt::index(&v_spans, &v_key)?);
        }
    }
    v_walk.set({ static SIG: rt::Sig = rt::Sig { name: "walk", params: &["at", "next_word", "span"], positional: 3, vararg: false, kwarg: false }; let defaults = vec![]; let v_forms = v_forms.clone(); let v_walk = v_walk.clone(); let v_wanted = v_wanted.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_at = a[0].clone();
    let mut v_next_word = a[1].clone();
    let mut v_span = a[2].clone();
    let mut v_gaps = V::Undef;
    let mut v_got = V::Undef;
    if rt::eq(&v_next_word, &V::int(rt::len(&v_wanted)?)) {
        return Ok(rt::b(B::tuple, &[v_span.clone()], &[])?);
    }
    v_gaps = V::Int(0);
    'l313: loop {
        if !(rt::lt(&v_at, &V::int(rt::len(&v_forms)?))? && rt::le(&v_gaps, &rt::g(n::G__A_BREATH))?) { break 'l313; }
        if rt::meets(&rt::index(&v_forms, &v_at)?, &rt::index(&v_wanted, &v_next_word)?)? {
            v_got = rt::call(&rt::bound(&v_walk.get(), "walk")?, &[rt::add(&v_at, &V::Int(1))?, rt::add(&v_next_word, &V::Int(1))?, rt::add(&v_span, &V::list(vec![v_at.clone()]))?], &[])?;
            if rt::truthy(&v_got) {
                return Ok(v_got.clone());
            }
        }
        if !rt::meets(&rt::index(&v_forms, &v_at)?, &rt::g(n::G__SAID_BETWEEN))? {
            return Ok(rt::k(K + 8).clone());
        }
        let z314 = V::Int(1);
        rt::iadd(&mut v_gaps, &z314)?;
        let z315 = V::Int(1);
        rt::iadd(&mut v_at, &z315)?;
    }
    return Ok(rt::k(K + 8).clone());
}) });
    v_answer = rt::k(K + 8).clone();
    'l317: for x316 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_forms)?)], &[])?)? {
        v_start = x316;
        if rt::meets(&rt::index(&v_forms, &v_start)?, &rt::index(&v_wanted, &V::Int(0))?)? {
            v_answer = rt::call(&v_walk.get(), &[rt::add(&v_start, &V::Int(1))?, V::Int(1), V::list(vec![v_start.clone()])], &[])?;
            if rt::truthy(&v_answer) {
                break 'l317;
            }
        }
    }
    if !rt::is_none(&v_spans) {
        let w318 = v_answer.clone();
        rt::set_index(&v_spans, &v_key, w318)?;
    }
    return Ok(v_answer.clone());
}
static SIG__phrase_span_between: rt::Sig = rt::Sig { name: "_phrase_span_between", params: &["forms", "phrase", "seen"], positional: 3, vararg: false, kwarg: false };

/// The same phrase in the other spelling, or nothing when it has no contraction in it.
pub fn _the_same_words(a: &[V]) -> R {
    thread_local! { static ANSWERS: rt::Answers = rt::Answers::default(); }
    ANSWERS.with(|answers| answers.get(&a[0], || {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_got = V::Undef;
    v_got = rt::get(&rt::g(n::G__PHRASE_OTHER_SPELLINGS), &v_phrase)?;
    if rt::is_none(&v_got) {
        v_got = self::_work_out_the_same_words(&[v_phrase.clone()])?;
        if rt::ge(&V::int(rt::len(&rt::g(n::G__PHRASE_OTHER_SPELLINGS))?), &rt::g(n::G__OTHER_SPELLINGS_KEEP))? {
            let _ = rt::method(&rt::g(n::G__PHRASE_OTHER_SPELLINGS), "clear", &[], &[])?;
        }
        let w319 = v_got.clone();
        rt::set_index(&rt::g(n::G__PHRASE_OTHER_SPELLINGS), &v_phrase, w319)?;
    }
    return Ok(v_got.clone());
    }))
}
static SIG__the_same_words: rt::Sig = rt::Sig { name: "_the_same_words", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

pub fn _work_out_the_same_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_other = V::Undef;
    let mut v_joined = V::Undef;
    v_words = rt::split(&rt::lower(&v_phrase)?)?;
    if !rt::truthy(&v_words) {
        return Ok(rt::k(K + 8).clone());
    }
    v_out = V::list(vec![]);
    'l321: for x320 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w322 = x320;
        let u322 = rt::unpack(&w322, 2)?;
        v_i = u322[0].clone();
        v_word = u322[1].clone();
        'l324: for x323 in rt::iter(&rt::method(&rt::g(n::G__ONE_SPELLING_EITHER_WAY), "get", &[v_word.clone(), rt::k(K + 8).clone()], &[])?)? {
            v_other = x323;
            if rt::contains(&v_other, rt::k(K + 4 /*   */))? {
                let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&rt::add(&rt::slice(&v_words, &V::None, &v_i, &V::None)?, &rt::split(&v_other)?)?, &rt::slice(&v_words, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)?], &[])?], &[])?;
            } else {
                let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&rt::add(&rt::slice(&v_words, &V::None, &v_i, &V::None)?, &V::list(vec![v_other.clone()]))?, &rt::slice(&v_words, &rt::add(&v_i, &V::Int(1))?, &V::None, &V::None)?)?], &[])?], &[])?;
            }
        }
    }
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? {
        'l326: for x325 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?], &[])?)? {
            v_i = x325;
            v_joined = rt::add(&rt::add(&rt::index(&v_words, &v_i)?, rt::k(K + 4 /*   */))?, &rt::index(&v_words, &rt::add(&v_i, &V::Int(1))?)?)?;
            'l328: for x327 in rt::iter(&rt::method(&rt::g(n::G__ONE_SPELLING_EITHER_WAY), "get", &[v_joined.clone(), rt::k(K + 8).clone()], &[])?)? {
                v_other = x327;
                if !rt::contains(&v_other, rt::k(K + 4 /*   */))? {
                    let _ = rt::method(&v_out, "append", &[rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&rt::add(&rt::slice(&v_words, &V::None, &v_i, &V::None)?, &V::list(vec![v_other.clone()]))?, &rt::slice(&v_words, &rt::add(&v_i, &V::Int(2))?, &V::None, &V::None)?)?], &[])?], &[])?;
                }
            }
        }
    }
    return Ok(rt::b(B::tuple, &[v_out.clone()], &[])?);
}
static SIG__work_out_the_same_words: rt::Sig = rt::Sig { name: "_work_out_the_same_words", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The phrase's span on this line, with no phrase memo in front of it.
pub fn _phrase_span_work(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_end = V::Undef;
    let mut v_other = V::Undef;
    v_end = self::_phrase_span_spelling(&[v_forms.clone(), v_phrase.clone(), v_seen.clone()])?;
    if rt::truthy(&v_end) {
        return Ok(v_end.clone());
    }
    'l330: for x329 in rt::iter(&self::_the_same_words(&[v_phrase.clone()])?)? {
        v_other = x329;
        v_end = self::_phrase_span_spelling(&[v_forms.clone(), v_other.clone(), v_seen.clone()])?;
        if rt::truthy(&v_end) {
            return Ok(v_end.clone());
        }
    }
    return Ok(rt::k(K + 8).clone());
}
static SIG__phrase_span_work: rt::Sig = rt::Sig { name: "_phrase_span_work", params: &["forms", "phrase", "seen"], positional: 3, vararg: false, kwarg: false };

/// The span of this exact spelling of the phrase.
pub fn _phrase_span_spelling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_phrase = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_wanted = V::Undef;
    let mut v_n = V::Undef;
    let mut v_line = V::Undef;
    let mut v_word_forms = V::Undef;
    let mut v_i = V::Undef;
    let mut v_where = V::Undef;
    let mut v_firsts = V::Undef;
    let mut v_hits = V::Undef;
    let mut v_found = V::Undef;
    let mut v_form = V::Undef;
    let mut v_start = V::Undef;
    v_wanted = self::_wanted(&[v_phrase.clone()])?;
    if !rt::truthy(&v_wanted) {
        return Ok(rt::k(K + 8).clone());
    }
    v_n = V::int(rt::len(&v_wanted)?);
    if !rt::is_none(&v_seen) {
        v_line = self::_line_forms(&[v_forms.clone(), v_seen.clone()])?;
        'l332: for x331 in rt::iter(&v_wanted)? {
            v_word_forms = x331;
            if !rt::meets(&v_word_forms, &v_line)? {
                return Ok(rt::k(K + 8).clone());
            }
        }
    }
    if rt::is_none(&v_seen) {
        if rt::eq(&v_n, &V::Int(1)) {
            'l334: for x333 in rt::iter(&rt::b(B::enumerate, &[v_forms.clone()], &[])?)? {
                let w335 = x333;
                let u335 = rt::unpack(&w335, 2)?;
                v_i = u335[0].clone();
                v_word_forms = u335[1].clone();
                if rt::meets(&v_word_forms, &rt::index(&v_wanted, &V::Int(0))?)? {
                    return Ok(V::tuple(vec![v_i.clone()]));
                }
            }
            return Ok(rt::k(K + 8).clone());
        }
        'l337: for x336 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_forms)?), &v_n)?, &V::Int(1))?], &[])?)? {
            v_i = x336;
            if { let mut r338 = true;
            'g338: for x339 in rt::iter(&rt::b(B::range, &[v_n.clone()], &[])?)? {
            let v_j = x339;
            if !rt::meets(&rt::index(&v_forms, &rt::add(&v_i, &v_j)?)?, &rt::index(&v_wanted, &v_j)?)? { r338 = false; break 'g338; }
            }
r338 } {
                return Ok(rt::b(B::tuple, &[rt::b(B::range, &[v_i.clone(), rt::add(&v_i, &v_n)?], &[])?], &[])?);
            }
        }
        return Ok(rt::k(K + 8).clone());
    }
    let w340 = self::_where(&[v_forms.clone(), v_seen.clone()])?;
    let u340 = rt::unpack(&w340, 2)?;
    v_where = u340[0].clone();
    v_firsts = u340[1].clone();
    if rt::eq(&v_n, &V::Int(1)) {
        if !rt::truthy(&rt::method(&rt::index(&v_wanted, &V::Int(0))?, "isdisjoint", &[v_firsts.clone()], &[])?) {
            return Ok(V::tuple(vec![rt::b(B::min, &[rt::generator({ let mut l341: Vec<V> = Vec::new();
            for x342 in rt::iter(&rt::index(&v_wanted, &V::Int(0))?)? {
            let v_form = x342;
            if !rt::contains(&v_firsts, &v_form)? { continue; }
            l341.push(rt::index(&v_firsts, &v_form)?);
            }
l341 })], &[])?]));
        }
        return Ok(rt::k(K + 8).clone());
    }
    v_hits = V::list(vec![]);
    'l344: for x343 in rt::iter(&v_wanted)? {
        v_word_forms = x343;
        v_found = rt::b(B::set, &[], &[])?;
        'l346: for x345 in rt::iter(&v_word_forms)? {
            v_form = x345;
            let _ = rt::method(&v_found, "update", &[rt::method(&v_where, "get", &[v_form.clone(), rt::k(K + 8).clone()], &[])?], &[])?;
        }
        if !rt::truthy(&v_found) {
            return Ok(rt::k(K + 8).clone());
        }
        let _ = rt::method(&v_hits, "append", &[v_found.clone()], &[])?;
    }
    'l350: for x347 in rt::iter(&rt::b(B::sorted, &[rt::generator({ let mut l348: Vec<V> = Vec::new();
    for x349 in rt::iter(&rt::index(&v_hits, &V::Int(0))?)? {
    let v_i = x349;
    if !rt::le(&rt::add(&v_i, &v_n)?, &V::int(rt::len(&v_forms)?))? { continue; }
    l348.push(v_i.clone());
    }
l348 })], &[])?)? {
        v_start = x347;
        if { let mut r351 = true;
        'g351: for x352 in rt::iter(&rt::b(B::range, &[V::Int(1), v_n.clone()], &[])?)? {
        let v_j = x352;
        if !rt::contains(&rt::index(&v_hits, &v_j)?, &rt::add(&v_start, &v_j)?)? { r351 = false; break 'g351; }
        }
r351 } {
            return Ok(rt::b(B::tuple, &[rt::b(B::range, &[v_start.clone(), rt::add(&v_start, &v_n)?], &[])?], &[])?);
        }
    }
    return Ok(rt::k(K + 8).clone());
}
static SIG__phrase_span_spelling: rt::Sig = rt::Sig { name: "_phrase_span_spelling", params: &["forms", "phrase", "seen"], positional: 3, vararg: false, kwarg: false };

pub fn _phrase_found(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_phrase = a[1].clone();
    return Ok(V::Bool(rt::truthy(&self::_phrase_span(&[v_forms.clone(), v_phrase.clone(), V::None])?)));
}
static SIG__phrase_found: rt::Sig = rt::Sig { name: "_phrase_found", params: &["forms", "phrase"], positional: 2, vararg: false, kwarg: false };

/// Every form of every word any alternative of this part says, worked out once per part.
pub fn _part_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_got = V::Undef;
    let mut v_alternatives = V::Undef;
    let mut v_every = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_word_forms = V::Undef;
    v_got = rt::get(&rt::g(n::G__PART_FORMS), &rt::b(B::id, &[v_part.clone()], &[])?)?;
    if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_part)) {
        return Ok(rt::index(&v_got, &V::Int(1))?);
    }
    v_alternatives = if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) };
    v_every = V::None;
    'l354: for x353 in rt::iter(&v_alternatives)? {
        v_alternative = x353;
        if (!rt::isa(&v_alternative, &[B::str]) || !rt::truthy(&rt::strip(&v_alternative)?)) {
            continue 'l354;
        }
        'l356: for x355 in rt::iter(&self::_wanted(&[v_alternative.clone()])?)? {
            v_word_forms = x355;
            if rt::is_none(&v_every) {
                v_every = rt::b(B::set, &[], &[])?;
            }
            let z357 = v_word_forms.clone();
            rt::ior(&mut v_every, &z357)?;
        }
    }
    if rt::is_none(&v_every) {
        return Ok(if !rt::truthy(&v_alternatives) { V::None } else { rt::b(B::frozenset, &[], &[])? });
    }
    v_every = rt::b(B::frozenset, &[v_every.clone()], &[])?;
    if rt::ge(&V::int(rt::len(&rt::g(n::G__PART_FORMS))?), &rt::g(n::G__PART_FORMS_KEEP))? {
        let _ = rt::method(&rt::g(n::G__PART_FORMS), "clear", &[], &[])?;
    }
    let w358 = V::tuple(vec![v_part.clone(), v_every.clone()]);
    rt::set_index(&rt::g(n::G__PART_FORMS), &rt::b(B::id, &[v_part.clone()], &[])?, w358)?;
    return Ok(v_every.clone());
}
static SIG__part_forms: rt::Sig = rt::Sig { name: "_part_forms", params: &["part"], positional: 1, vararg: false, kwarg: false };

/// Every matching alternative of one key part: [(weight, its words, its span), ...].
///
/// `seen` is this line's memo, a dict from the part's id to the answer. score() asks a part
/// about the line and _rank() asks the same part again, and the answer does not depend on
/// anything else, so the second question is not asked. The part belongs to a module-level
/// entry, so it outlives the call and its id cannot be reused inside it.
pub fn _part_matches(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_got = V::Undef;
    let mut v_every = V::Undef;
    let mut v_alternatives = V::Undef;
    let mut v_found = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_span = V::Undef;
    let mut v_bare_hit = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_words = V::Undef;
    let mut v_weight = V::Undef;
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, &rt::b(B::id, &[v_part.clone()], &[])?)?;
        if !rt::is_none(&v_got) {
            return Ok(v_got.clone());
        }
    }
    v_every = self::_part_forms(&[v_part.clone()])?;
    if (!rt::is_none(&v_every) && !rt::meets(&v_every, &self::_line_forms(&[v_forms.clone(), v_seen.clone()])?)?) {
        if !rt::is_none(&v_seen) {
            let w359 = V::list(vec![]);
            rt::set_index(&v_seen, &rt::b(B::id, &[v_part.clone()], &[])?, w359)?;
        }
        return Ok(V::list(vec![]));
    }
    v_alternatives = if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) };
    v_found = V::list(vec![]);
    'l361: for x360 in rt::iter(&v_alternatives)? {
        v_alternative = x360;
        if (!rt::isa(&v_alternative, &[B::str]) || !rt::truthy(&rt::strip(&v_alternative)?)) {
            continue 'l361;
        }
        v_span = self::_phrase_span(&[v_forms.clone(), v_alternative.clone(), v_seen.clone()])?;
        v_bare_hit = V::Bool(false);
        if !rt::truthy(&v_span) {
            v_bare = self::_wanted_bare(&[v_alternative.clone()])?;
            if !rt::is_none(&v_bare) {
                v_span = self::_phrase_span_bare(&[v_forms.clone(), v_bare.clone(), v_seen.clone()])?;
                v_bare_hit = V::Bool(rt::truthy(&v_span));
            }
        }
        if rt::truthy(&v_span) {
            let w362 = self::_shape(&[v_alternative.clone()])?;
            let u362 = rt::unpack(&w362, 2)?;
            v_words = u362[0].clone();
            v_weight = u362[1].clone();
            if (rt::truthy(&v_bare_hit) && rt::gt(&v_weight, &rt::g(n::G_BARE_WEIGHT))?) {
                v_weight = rt::g(n::G_BARE_WEIGHT);
            }
            let _ = rt::method(&v_found, "append", &[V::tuple(vec![v_weight.clone(), v_words.clone(), v_span.clone()])], &[])?;
        }
    }
    let _ = rt::method(&v_found, "sort", &[], &[("key", { static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["hit"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_hit = a[0].clone();
    Ok(V::tuple(vec![rt::index(&v_hit, &V::Int(0))?, V::Bool(!rt::truthy(&self::_only_the_frame(&[rt::index(&v_hit, &V::Int(1))?])?))]))
}) }), ("reverse", V::Bool(true))])?;
    if !rt::is_none(&v_seen) {
        let w363 = v_found.clone();
        rt::set_index(&v_seen, &rt::b(B::id, &[v_part.clone()], &[])?, w363)?;
    }
    return Ok(v_found.clone());
}
static SIG__part_matches: rt::Sig = rt::Sig { name: "_part_matches", params: &["part", "forms", "seen"], positional: 3, vararg: false, kwarg: false };

/// The best matching alternative of one key part: (weight, its words, its span).
///
/// An alternative that says something new about the line beats one that reuses a word
/// already counted by another part, so ("rain", ("raining", "why")) scores on "why does
/// it rain" from the "why", not from a second reading of "rain".
pub fn _part_match(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_covered = a[2].clone();
    let mut v_seen = a[3].clone();
    let mut v_found = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_words = V::Undef;
    let mut v_span = V::Undef;
    v_found = self::_part_matches(&[v_part.clone(), v_forms.clone(), v_seen.clone()])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 100).clone());
    }
    'l365: for x364 in rt::iter(&v_found)? {
        let w366 = x364;
        let u366 = rt::unpack(&w366, 3)?;
        v_weight = u366[0].clone();
        v_words = u366[1].clone();
        v_span = u366[2].clone();
        if (!rt::truthy(&v_covered) || !rt::le(&rt::b(B::set, &[v_span.clone()], &[])?, &rt::b(B::set, &[v_covered.clone()], &[])?)?) {
            return Ok(V::tuple(vec![v_weight.clone(), v_words.clone(), v_span.clone()]));
        }
    }
    return Ok(rt::index(&v_found, &V::Int(0))?);
}
static SIG__part_match: rt::Sig = rt::Sig { name: "_part_match", params: &["part", "forms", "covered", "seen"], positional: 4, vararg: false, kwarg: false };

pub fn _part_score(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_seen = a[2].clone();
    return Ok(rt::index(&self::_part_match(&[v_part.clone(), v_forms.clone(), rt::default(n::G__part_match, 2), v_seen.clone()])?, &V::Int(0))?);
}
static SIG__part_score: rt::Sig = rt::Sig { name: "_part_score", params: &["part", "forms", "seen"], positional: 3, vararg: false, kwarg: false };

/// The single words this entry's own key already names, from its phrases as well.
///
/// "self employed" is one key phrase, and "employed" inside it is a word the entry has
/// already claimed: a row that keys it cannot then stay away from "employee" because the
/// line says "self employed". `_misspelt_avoid` uses this to tell a slip from a subject.
pub fn _own_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_key = V::Undef;
    let mut v_word = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l369: for x367 in rt::iter(&{ let o368 = rt::getattr(&v_item, "key")?; if rt::truthy(&o368) { o368 } else { rt::k(K + 8).clone() } })? {
        v_part = x367;
        if rt::isa(&v_part, &[B::str]) {
            v_part = V::tuple(vec![v_part.clone()]);
        }
        'l371: for x370 in rt::iter(&v_part)? {
            v_key = x370;
            if !rt::isa(&v_key, &[B::str]) {
                continue 'l371;
            }
            'l373: for x372 in rt::iter(&rt::split(&rt::lower(&rt::strip(&v_key)?)?)?)? {
                v_word = x372;
                if rt::ge(&V::int(rt::len(&v_word)?), &rt::g(n::G_MIN_TYPO_LENGTH))? {
                    let _ = rt::method(&v_words, "add", &[v_word.clone()], &[])?;
                }
            }
        }
    }
    return Ok(v_words.clone());
}
static SIG__own_words: rt::Sig = rt::Sig { name: "_own_words", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when a line word is one slip from a word this entry stays away from.
///
/// The forms of a repaired word already reach the avoid list, but a slip that two key
/// words could explain ("brest" is "breast" or "best") is never used to read a line, and
/// must still not be answered as the entry that disowns that word ("how long do i cook a
/// chiken brest" is not a whole-bird question).
///
/// A word the entry's own key names is not a slip, whatever the avoid list says: "self
/// employed" is in start-a-business's key, "employee" is in its avoid, and "employed" was
/// read as a slip of "employee", so "im thinking of going self employed" and "should i go
/// self employed" were both refused by the one row that answers them.
pub fn _misspelt_avoid(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_typed = a[1].clone();
    let mut v_own = a[2].clone();
    let mut v_word = V::Undef;
    let mut v_key = V::Undef;
    let mut v_typed_word = V::Undef;
    if rt::is_none(&v_own) {
        v_own = self::_own_words(&[v_item.clone()])?;
    }
    'l375: for x374 in rt::iter(&rt::getattr(&v_item, "avoid")?)? {
        v_word = x374;
        if !rt::isa(&v_word, &[B::str]) {
            continue 'l375;
        }
        v_key = rt::lower(&rt::strip(&v_word)?)?;
        if (rt::lt(&V::int(rt::len(&v_key)?), &rt::g(n::G_MIN_TYPO_LENGTH))? || rt::contains(&v_key, rt::k(K + 4 /*   */))?) {
            continue 'l375;
        }
        'l378: for x376 in rt::iter(&{ let o377 = v_typed.clone(); if rt::truthy(&o377) { o377 } else { rt::k(K + 8).clone() } })? {
            v_typed_word = x376;
            if rt::contains(&v_own, &v_typed_word)? {
                continue 'l378;
            }
            if rt::contains(&v_own, &v_typed_word)? {
                continue 'l378;
            }
            if (rt::ge(&V::int(rt::len(&v_typed_word)?), &rt::g(n::G_MIN_TYPO_LENGTH))? && !rt::truthy(&self::_engine_reads(&[v_typed_word.clone()])?) && rt::eq(&rt::slice(&v_typed_word, &V::None, &V::Int(1), &V::None)?, &rt::slice(&v_key, &V::None, &V::Int(1), &V::None)?) && rt::truthy(&self::_one_edit(&[v_typed_word.clone(), v_key.clone()])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__misspelt_avoid: rt::Sig = rt::Sig { name: "_misspelt_avoid", params: &["item", "typed", "own"], positional: 3, vararg: false, kwarg: false };

/// The ask phrase said about someone other than the speaker, or () when it cannot be.
pub fn _about_someone_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_out = V::Undef;
    let mut v_person = V::Undef;
    v_words = rt::split(&v_phrase)?;
    if !{ let mut r379 = false;
    'g379: for x380 in rt::iter(&v_words)? {
    let v_word = x380;
    if rt::contains(rt::k(K + 101), &rt::lower(&v_word)?)? { r379 = true; break 'g379; }
    }
r379 } {
        return Ok(rt::k(K + 8).clone());
    }
    v_out = V::list(vec![]);
    'l382: for x381 in rt::iter(&rt::g(n::G_ASK_PERSON_PRONOUNS))? {
        v_person = x381;
        let _ = rt::method(&v_out, "append", &[rt::join(rt::k(K + 4 /*   */), { let mut l383: Vec<V> = Vec::new();
        for x384 in rt::iter(&v_words)? {
        let v_word = x384;
        l383.push(if rt::contains(rt::k(K + 102), &rt::lower(&v_word)?)? { v_person.clone() } else { v_word.clone() });
        }
l383 })?], &[])?;
    }
    'l386: for x385 in rt::iter(&rt::g(n::G_ASK_PERSON_POSSESSIVES))? {
        v_person = x385;
        let _ = rt::method(&v_out, "append", &[rt::join(rt::k(K + 4 /*   */), { let mut l387: Vec<V> = Vec::new();
        for x388 in rt::iter(&v_words)? {
        let v_word = x388;
        l387.push(if rt::eq_str(&rt::lower(&v_word)?, "my") { v_person.clone() } else { v_word.clone() });
        }
l387 })?], &[])?;
    }
    return Ok(rt::b(B::tuple, &[v_out.clone()], &[])?);
}
static SIG__about_someone_else: rt::Sig = rt::Sig { name: "_about_someone_else", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// True when one of the entry's asks is said about a person other than the speaker.
pub fn _said_about_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_line = V::Undef;
    let mut v_part = V::Undef;
    let mut v_got = V::Undef;
    let mut v_said = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_variant = V::Undef;
    v_line = self::_line_forms(&[v_forms.clone(), v_seen.clone()])?;
    if !{ let mut r389 = false;
    'g389: for x390 in rt::iter(&rt::g(n::G_ASK_PEOPLE))? {
    let v_word = x390;
    if rt::contains(&v_line, &v_word)? { r389 = true; break 'g389; }
    }
r389 } {
        return Ok(V::Bool(false));
    }
    'l393: for x391 in rt::iter(&{ let o392 = v_ask.clone(); if rt::truthy(&o392) { o392 } else { rt::k(K + 8).clone() } })? {
        v_part = x391;
        if !rt::is_none(&v_seen) {
            v_got = rt::get(&v_seen, &V::tuple(vec![rt::g(n::G__ASK_ABOUT_SOMEONE), rt::b(B::id, &[v_part.clone()], &[])?]))?;
            if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_forms)) {
                if rt::truthy(&rt::index(&v_got, &V::Int(1))?) {
                    return Ok(V::Bool(true));
                }
                continue 'l393;
            }
        }
        v_said = V::Bool(false);
        'l395: for x394 in rt::iter(&if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() })? {
            v_phrase = x394;
            if !rt::isa(&v_phrase, &[B::str]) {
                continue 'l395;
            }
            'l397: for x396 in rt::iter(&self::_about_someone_else(&[v_phrase.clone()])?)? {
                v_variant = x396;
                if rt::truthy(&self::_phrase_span(&[v_forms.clone(), v_variant.clone(), v_seen.clone()])?) {
                    v_said = V::Bool(true);
                    break 'l397;
                }
            }
            if rt::truthy(&v_said) {
                break 'l395;
            }
        }
        if !rt::is_none(&v_seen) {
            let w398 = V::tuple(vec![v_forms.clone(), v_said.clone()]);
            rt::set_index(&v_seen, &V::tuple(vec![rt::g(n::G__ASK_ABOUT_SOMEONE), rt::b(B::id, &[v_part.clone()], &[])?]), w398)?;
        }
        if rt::truthy(&v_said) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_about_someone: rt::Sig = rt::Sig { name: "_said_about_someone", params: &["ask", "forms", "seen"], positional: 3, vararg: false, kwarg: false };

/// True when the entry's ask is met only by its somebody-else reading.
///
/// The line asked the row's question, and it asked it about a person rather than about the
/// speaker: no phrase of the ask is said as written.
pub fn _ask_about_someone_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_seen = a[2].clone();
    if !rt::truthy(&v_ask) {
        return Ok(V::Bool(false));
    }
    if { let mut r399 = false;
    'g399: for x400 in rt::iter(&v_ask)? {
    let v_part = x400;
    if rt::truthy(&self::_part_score(&[v_part.clone(), v_forms.clone(), v_seen.clone()])?) { r399 = true; break 'g399; }
    }
r399 } {
        return Ok(V::Bool(false));
    }
    return Ok(self::_said_about_someone(&[v_ask.clone(), v_forms.clone(), v_seen.clone()])?);
}
static SIG__ask_about_someone_only: rt::Sig = rt::Sig { name: "_ask_about_someone_only", params: &["ask", "forms", "seen"], positional: 3, vararg: false, kwarg: false };

/// True when the row asks about someone else on the very subject its own avoid list rules out.
///
/// "my mums got a chest infection" then "should she see a doctor": the ask is the see-somebody
/// row's, said about her instead of about the speaker, and that row's avoid list names a chest,
/// a cough, the flu and a mum - all words of the line this one leans on, so the row stands down
/// when the speaker asks it about themselves. Reached through the somebody-else reading the test
/// was never made, and two to six weeks was said of a chest infection.
///
/// The earlier line is read for the avoid list only when the ask is met through that reading and
/// not through a phrase of the entry's own, so a line the entry reaches as typed never turns on
/// this.
pub fn _the_subject_it_avoids(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_carried = a[2].clone();
    let mut v_seen = a[3].clone();
    let mut v_memo = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&v_carried) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&self::_ask_about_someone_only(&[rt::getattr(&v_item, "ask")?, v_forms.clone(), v_seen.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_memo = V::dict(rt::Dict::default());
    'l403: for x402 in rt::iter(&rt::getattr(&v_item, "avoid")?)? {
        v_word = x402;
        if (rt::isa(&v_word, &[B::str]) && rt::truthy(&rt::strip(&v_word)?) && rt::truthy(&self::_part_score(&[v_word.clone(), v_carried.clone(), v_memo.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_subject_it_avoids: rt::Sig = rt::Sig { name: "_the_subject_it_avoids", params: &["item", "forms", "carried", "seen"], positional: 4, vararg: false, kwarg: false };

/// The forms of the words the line leans on, or [] when it leans on nothing.
///
/// The person the earlier line is about is left out. "husband", "wife" and "mum" are in the
/// avoid list of nearly every card about a part of somebody else, because the speaker's own
/// part is what those cards hold, and asking about that somebody is the reading this test is
/// for - so a card would be ruled out for saying who the person was.
pub fn _the_subject_the_line_leans_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_leans = V::Undef;
    let mut v_words = V::Undef;
    v_leans = rt::get(&v_understood, rt::k(K + 12 /* leans_on */))?;
    if !rt::isa(&v_leans, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_words = if rt::isa(&rt::get(&v_leans, rt::k(K + 13 /* words */))?, &[B::list]) { rt::get(&v_leans, rt::k(K + 13 /* words */))? } else { V::list(vec![]) };
    return Ok(rt::slice(&V::list({ let mut l404: Vec<V> = Vec::new();
    for x405 in rt::iter(&v_words)? {
    let v_word = x405;
    if !(rt::isa(&v_word, &[B::str]) && !rt::contains(&rt::g(n::G_ASK_PEOPLE), &rt::lower(&rt::strip(&v_word)?)?)?) { continue; }
    l404.push(self::_forms(&[v_word.clone()])?);
    }
l404 }), &V::None, &rt::g(n::G_CONTEXT_WORDS), &V::None)?);
}
static SIG__the_subject_the_line_leans_on: rt::Sig = rt::Sig { name: "_the_subject_the_line_leans_on", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks what the entry's `ask` says, about the speaker or someone else.
pub fn _the_ask_said(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_ask = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_seen = a[2].clone();
    if !rt::truthy(&v_ask) {
        return Ok(V::Bool(true));
    }
    if { let mut r406 = false;
    'g406: for x407 in rt::iter(&v_ask)? {
    let v_part = x407;
    if rt::truthy(&self::_part_score(&[v_part.clone(), v_forms.clone(), v_seen.clone()])?) { r406 = true; break 'g406; }
    }
r406 } {
        return Ok(V::Bool(true));
    }
    return Ok(self::_said_about_someone(&[v_ask.clone(), v_forms.clone(), v_seen.clone()])?);
}
static SIG__the_ask_said: rt::Sig = rt::Sig { name: "_the_ask_said", params: &["ask", "forms", "seen"], positional: 3, vararg: false, kwarg: false };

/// True when the line asks for the thing as a want rather than as a question.
///
/// Read from the line, so the line's memo keeps it: this is asked once for every entry whose
/// ask the line did not say, and the answer does not depend on the entry.
pub fn _wanting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_seen = a[1].clone();
    let mut v_got = V::Undef;
    let mut v_answer = V::Undef;
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, &rt::g(n::G__WANTING))?;
        if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_forms)) {
            return Ok(rt::index(&v_got, &V::Int(1))?);
        }
    }
    if rt::gt(&self::_part_score(&[rt::g(n::G_WANT_KNOWING), v_forms.clone(), v_seen.clone()])?, &V::Int(0))? {
        v_answer = V::Bool(false);
    } else {
        v_answer = V::Bool(rt::gt(&self::_part_score(&[rt::g(n::G_WANTING), v_forms.clone(), v_seen.clone()])?, &V::Int(0))?);
    }
    if !rt::is_none(&v_seen) {
        let w408 = V::tuple(vec![v_forms.clone(), v_answer.clone()]);
        rt::set_index(&v_seen, &rt::g(n::G__WANTING), w408)?;
    }
    return Ok(v_answer.clone());
}
static SIG__wanting: rt::Sig = rt::Sig { name: "_wanting", params: &["forms", "seen"], positional: 2, vararg: false, kwarg: false };

/// True when the want rule, and not the entry's own ask, is why this entry reached the line.
///
/// The want rule is a reading of an entry the line names but does not ask about: "i want to make
/// a cake" names the cake and the making, so the recipe's ask ("how long", "how do i") does not
/// have to be said. It is not a licence for an entry whose own ask is about something the line
/// never mentions: "i want to lose weight" reached the cycling entry this way, because its key
/// holds "weight" and "lose" and only its ask ("bike", "cycle", "pedals") says it is about riding
/// a bike, so the line got the calories-in-an-hour answer instead of the losing-weight one. An
/// entry whose ask the line does say is a better fit than one let in by the want alone, so the
/// two are ranked apart.
pub fn _only_the_want(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_seen = a[2].clone();
    return Ok(if rt::truthy(&rt::getattr(&v_item, "ask")?) { V::Bool(!rt::truthy(&self::_the_ask_said(&[rt::getattr(&v_item, "ask")?, v_forms.clone(), v_seen.clone()])?)) } else { V::Bool(false) });
}
static SIG__only_the_want: rt::Sig = rt::Sig { name: "_only_the_want", params: &["item", "forms", "seen"], positional: 3, vararg: false, kwarg: false };

/// True when a key word this line matched is one of the want phrase's filler words.
pub fn _key_on_the_want(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    'l410: for x409 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x409;
        'l412: for x411 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x411;
            if !rt::isa(&v_alternative, &[B::str]) {
                continue 'l412;
            }
            if (rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&v_alternative)?)?], &[])?, &rt::g(n::G_WANT_FILLER))? && rt::truthy(&self::_part_score(&[v_alternative.clone(), v_forms.clone(), v_seen.clone()])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__key_on_the_want: rt::Sig = rt::Sig { name: "_key_on_the_want", params: &["item", "forms", "seen"], positional: 3, vararg: false, kwarg: false };

/// True when a denier between the subject and this word is inside the phrase that matched.
///
/// A key phrase can carry its own "not": "not getting any interviews" is what the entry asks
/// for, and "im not getting any interviews" is the same line with a subject in front of it.
/// Reading the key's own not as the speaker ruling the state out answered both of those with a
/// shrug, because the subject "im" made "getting" the state after it.
pub fn _denier_inside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_covered = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_index = a[2].clone();
    let mut v_back = V::Undef;
    let mut v_at = V::Undef;
    v_back = V::Int(2);
    'l413: loop {
        if !(rt::le(&v_back, &V::Int(4))? && rt::ge(&rt::sub(&v_index, &v_back)?, &V::Int(0))?) { break 'l413; }
        v_at = rt::sub(&v_index, &v_back)?;
        if !rt::contains(&v_covered, &v_at)? {
            return Ok(V::Bool(false));
        }
        if rt::meets(&rt::index(&v_forms, &v_at)?, &rt::g(n::G_DENIERS))? {
            return Ok(V::Bool(true));
        }
        let z414 = V::Int(1);
        rt::iadd(&mut v_back, &z414)?;
    }
    return Ok(V::Bool(false));
}
static SIG__denier_inside: rt::Sig = rt::Sig { name: "_denier_inside", params: &["covered", "forms", "index"], positional: 3, vararg: false, kwarg: false };

/// True when the speaker rules out the state a key word names.
pub fn _denied(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_covered = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_back = V::Undef;
    let mut v_before = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_between = V::Undef;
    'l416: for x415 in rt::iter(&v_covered)? {
        v_index = x415;
        if (rt::contains(&v_covered, &rt::sub(&v_index, &V::Int(1))?)? && rt::meets(&rt::index(&v_forms, &rt::sub(&v_index, &V::Int(1))?)?, &rt::g(n::G_DENIERS))?) {
            continue 'l416;
        }
        if rt::truthy(&self::_denier_inside(&[v_covered.clone(), v_forms.clone(), v_index.clone()])?) {
            continue 'l416;
        }
        v_back = V::Int(1);
        'l417: loop {
            if !(rt::le(&v_back, &V::Int(4))? && rt::ge(&rt::sub(&v_index, &v_back)?, &V::Int(0))?) { break 'l417; }
            v_before = rt::index(&v_forms, &rt::sub(&v_index, &v_back)?)?;
            if rt::meets(&v_before, &rt::g(n::G_DENIERS))? {
                v_subject = rt::sub(&rt::sub(&v_index, &v_back)?, &V::Int(1))?;
                if (rt::lt(&v_subject, &V::Int(0))? || !rt::meets(&rt::index(&v_forms, &v_subject)?, &rt::g(n::G_DENY_SAID_OF))?) {
                    break 'l417;
                }
                v_between = rt::slice(&v_forms, &rt::add(&rt::sub(&v_index, &v_back)?, &V::Int(1))?, &v_index, &V::None)?;
                if ({ let mut r418 = false;
                'g418: for x419 in rt::iter(&v_between)? {
                let v_word = x419;
                if rt::meets(&v_word, &rt::g(n::G_STATES_AFTER))? { r418 = true; break 'g418; }
                }
r418 } && { let mut r420 = true;
                'g420: for x421 in rt::iter(&v_between)? {
                let v_word = x421;
                if !rt::meets(&v_word, &rt::bit_or(&rt::g(n::G_STATES_AFTER), &rt::g(n::G_DENY_BETWEEN))?)? { r420 = false; break 'g420; }
                }
r420 }) {
                    return Ok(V::Bool(true));
                }
                break 'l417;
            }
            if (!rt::meets(&v_before, &rt::g(n::G_DENY_BETWEEN))? && !rt::meets(&v_before, &rt::g(n::G_STATES_AFTER))?) {
                break 'l417;
            }
            let z422 = V::Int(1);
            rt::iadd(&mut v_back, &z422)?;
        }
    }
    return Ok(V::Bool(false));
}
static SIG__denied: rt::Sig = rt::Sig { name: "_denied", params: &["forms", "covered"], positional: 2, vararg: false, kwarg: false };

/// True when every word of a matched key part is one the line is wrapped in, not about.
pub fn _only_the_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool((rt::truthy(&v_words) && { let mut r425 = true;
    'g425: for x426 in rt::iter(&v_words)? {
    let v_word = x426;
    if !rt::contains(&rt::g(n::G_ASK_FRAME), &v_word)? { r425 = false; break 'g425; }
    }
r425 })));
}
static SIG__only_the_frame: rt::Sig = rt::Sig { name: "_only_the_frame", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the line says something is to be taken off something else.
pub fn _says_removal(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_off = V::Undef;
    let mut v_out = V::Undef;
    let mut v_of = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if rt::is_none(&rt::g(n::G__TAKE_OFF)) {
        rt::gset(n::G__TAKE_OFF, V::tuple(vec![self::_forms(&[rt::k(K + 104 /* off */).clone()])?, self::_forms(&[rt::k(K + 105 /* out */).clone()])?, self::_forms(&[rt::k(K + 106 /* of */).clone()])?]));
    }
    let w427 = rt::g(n::G__TAKE_OFF);
    let u427 = rt::unpack(&w427, 3)?;
    v_off = u427[0].clone();
    v_out = u427[1].clone();
    v_of = u427[2].clone();
    'l429: for x428 in rt::iter(&rt::b(B::enumerate, &[v_forms.clone()], &[])?)? {
        let w430 = x428;
        let u430 = rt::unpack(&w430, 2)?;
        v_index = u430[0].clone();
        v_word = u430[1].clone();
        if !rt::truthy(&v_word) {
            continue 'l429;
        }
        if rt::meets(&v_word, &v_off)? {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&v_out) && rt::truthy(&v_of) && rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_forms)?))? && rt::meets(&v_word, &v_out)? && rt::meets(&rt::index(&v_forms, &rt::add(&v_index, &V::Int(1))?)?, &v_of)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_removal: rt::Sig = rt::Sig { name: "_says_removal", params: &["forms"], positional: 1, vararg: false, kwarg: false };

/// The forms of the pronouns above, worked out once.
pub fn _frame_pronoun_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_got = V::Undef;
    let mut v_word = V::Undef;
    if rt::is_none(&rt::g(n::G__FRAME_PRONOUN_FORMS)) {
        v_got = rt::b(B::frozenset, &[], &[])?;
        'l432: for x431 in rt::iter(&rt::g(n::G_FRAME_PRONOUNS))? {
            v_word = x431;
            let z433 = self::_forms(&[v_word.clone()])?;
            rt::ior(&mut v_got, &z433)?;
        }
        rt::gset(n::G__FRAME_PRONOUN_FORMS, v_got.clone());
    }
    return Ok(rt::g(n::G__FRAME_PRONOUN_FORMS));
}
static SIG__frame_pronoun_forms: rt::Sig = rt::Sig { name: "_frame_pronoun_forms", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the words at `here` say what the thing in hand does, not what is left out.
pub fn _the_subjects_own_clause(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_here = a[0].clone();
    let mut v_mine = V::Undef;
    if (!rt::truthy(&v_here) || !rt::truthy(&rt::index(&v_here, &V::Int(0))?)) {
        return Ok(V::Bool(false));
    }
    v_mine = self::_frame_pronoun_forms(&[])?;
    if rt::meets(&rt::index(&v_here, &V::Int(0))?, &v_mine)? {
        return Ok(V::Bool(true));
    }
    if !{ let mut r434 = false;
    'g434: for x435 in rt::iter(&rt::index(&v_here, &V::Int(0))?)? {
    let v_form = x435;
    if rt::truthy(&rt::method(&rt::str(&v_form), "endswith", &[rt::k(K + 87 /* ing */).clone()], &[])?) { r434 = true; break 'g434; }
    }
r434 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r436 = false;
    'g436: for x437 in rt::iter(&rt::slice(&v_here, &V::Int(1), &V::Int(3), &V::None)?)? {
    let v_word = x437;
    if (rt::truthy(&v_word) && rt::meets(&v_word, &v_mine)?) { r436 = true; break 'g436; }
    }
r436 }));
}
static SIG__the_subjects_own_clause: rt::Sig = rt::Sig { name: "_the_subjects_own_clause", params: &["here"], positional: 1, vararg: false, kwarg: false };

/// True when one of the line's frame clauses is about the thing in hand, not a thing left out.
///
/// "how do i roll out pastry without it cracking" has one; "how do i sleep without pills" and
/// "can i make pesto without pine nuts" have none, and nothing about them changes.
pub fn _a_clause_about_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_starts = V::Undef;
    let mut v__end_forms = V::Undef;
    let mut v_index = V::Undef;
    let mut v_here = V::Undef;
    let mut v_first_forms = V::Undef;
    let mut v_words = V::Undef;
    let mut v_span = V::Undef;
    let mut v_after = V::Undef;
    let w438 = self::_frame_starts(&[])?;
    let u438 = rt::unpack(&w438, 2)?;
    v_starts = u438[0].clone();
    v__end_forms = u438[1].clone();
    'l440: for x439 in rt::iter(&rt::b(B::enumerate, &[v_forms.clone()], &[])?)? {
        let w441 = x439;
        let u441 = rt::unpack(&w441, 2)?;
        v_index = u441[0].clone();
        v_here = u441[1].clone();
        if !rt::truthy(&v_here) {
            continue 'l440;
        }
        'l443: for x442 in rt::iter(&v_starts)? {
            let w444 = x442;
            let u444 = rt::unpack(&w444, 2)?;
            v_first_forms = u444[0].clone();
            v_words = u444[1].clone();
            if !rt::meets(&v_here, &v_first_forms)? {
                continue 'l443;
            }
            v_span = rt::slice(&v_forms, &v_index, &rt::add(&v_index, &V::int(rt::len(&v_words)?))?, &V::None)?;
            if (rt::eq(&V::int(rt::len(&v_span)?), &V::int(rt::len(&v_words)?)) && { let mut r445 = true;
            'g445: for x446 in rt::iter(&rt::b(B::zip, &[v_span.clone(), v_words.clone()], &[])?)? {
            let u447 = rt::unpack(&x446, 2)?;
            let v_word = u447[0].clone();
            let v_wanted = u447[1].clone();
            if !(rt::truthy(&v_word) && rt::meets(&v_word, &self::_forms(&[v_wanted.clone()])?)?) { r445 = false; break 'g445; }
            }
r445 }) {
                v_after = rt::add(&v_index, &V::int(rt::len(&v_words)?))?;
                if rt::truthy(&self::_the_subjects_own_clause(&[rt::slice(&v_forms, &v_after, &rt::add(&v_after, &V::Int(3))?, &V::None)?])?) {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_clause_about_the_thing: rt::Sig = rt::Sig { name: "_a_clause_about_the_thing", params: &["forms"], positional: 1, vararg: false, kwarg: false };

/// [(the first word's forms, the phrase, how many words it is)], worked out once.
pub fn _frame_starts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_starts = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_end_forms = V::Undef;
    let mut v_word = V::Undef;
    if rt::is_none(&rt::g(n::G__FRAME_STARTS)) {
        v_starts = V::list(vec![]);
        'l449: for x448 in rt::iter(&rt::g(n::G_FRAME_WORDS))? {
            v_phrase = x448;
            v_words = rt::split(&v_phrase)?;
            let _ = rt::method(&v_starts, "append", &[V::tuple(vec![self::_forms(&[rt::index(&v_words, &V::Int(0))?])?, rt::b(B::tuple, &[v_words.clone()], &[])?])], &[])?;
        }
        v_end_forms = rt::b(B::frozenset, &[], &[])?;
        'l451: for x450 in rt::iter(&rt::g(n::G_FRAME_ENDS))? {
            v_word = x450;
            let z452 = self::_forms(&[v_word.clone()])?;
            rt::ior(&mut v_end_forms, &z452)?;
        }
        rt::gset(n::G__FRAME_STARTS, V::tuple(vec![v_starts.clone(), v_end_forms.clone()]));
    }
    return Ok(rt::g(n::G__FRAME_STARTS));
}
static SIG__frame_starts: rt::Sig = rt::Sig { name: "_frame_starts", params: &[], positional: 0, vararg: false, kwarg: false };

/// The line with its frame clauses emptied, and the frame words it uses.
///
/// Positions stay in place - a span is a tuple of positions into this list, so emptying a
/// position rather than removing it keeps every span an entry has already matched valid.
pub fn _frame_masked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_starts = V::Undef;
    let mut v_end_forms = V::Undef;
    let mut v_found = V::Undef;
    let mut v_dead = V::Undef;
    let mut v_index = V::Undef;
    let mut v_here = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_first_forms = V::Undef;
    let mut v_words = V::Undef;
    let mut v_span = V::Undef;
    let w453 = self::_frame_starts(&[])?;
    let u453 = rt::unpack(&w453, 2)?;
    v_starts = u453[0].clone();
    v_end_forms = u453[1].clone();
    v_found = rt::b(B::set, &[], &[])?;
    v_dead = rt::b(B::set, &[], &[])?;
    v_index = V::Int(0);
    'l454: loop {
        if !rt::lt(&v_index, &V::int(rt::len(&v_forms)?))? { break 'l454; }
        v_here = rt::index(&v_forms, &v_index)?;
        v_hit = V::None;
        if rt::truthy(&v_here) {
            'l456: for x455 in rt::iter(&v_starts)? {
                let w457 = x455;
                let u457 = rt::unpack(&w457, 2)?;
                v_first_forms = u457[0].clone();
                v_words = u457[1].clone();
                if !rt::meets(&v_here, &v_first_forms)? {
                    continue 'l456;
                }
                v_span = rt::slice(&v_forms, &v_index, &rt::add(&v_index, &V::int(rt::len(&v_words)?))?, &V::None)?;
                if (rt::eq(&V::int(rt::len(&v_span)?), &V::int(rt::len(&v_words)?)) && { let mut r458 = true;
                'g458: for x459 in rt::iter(&rt::b(B::zip, &[v_span.clone(), v_words.clone()], &[])?)? {
                let u460 = rt::unpack(&x459, 2)?;
                let v_word = u460[0].clone();
                let v_wanted = u460[1].clone();
                if !(rt::truthy(&v_word) && rt::meets(&v_word, &self::_forms(&[v_wanted.clone()])?)?) { r458 = false; break 'g458; }
                }
r458 }) {
                    v_hit = rt::index(&v_words, &V::Int(0))?;
                    let z461 = rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?;
                    rt::iadd(&mut v_index, &z461)?;
                    break 'l456;
                }
            }
        }
        if rt::is_none(&v_hit) {
            let z462 = V::Int(1);
            rt::iadd(&mut v_index, &z462)?;
            continue 'l454;
        }
        let _ = rt::method(&v_found, "add", &[v_hit.clone()], &[])?;
        let z463 = V::Int(1);
        rt::iadd(&mut v_index, &z463)?;
        'l464: loop {
            if !rt::lt(&v_index, &V::int(rt::len(&v_forms)?))? { break 'l464; }
            if (rt::truthy(&rt::index(&v_forms, &v_index)?) && rt::meets(&rt::index(&v_forms, &v_index)?, &v_end_forms)?) {
                break 'l464;
            }
            let _ = rt::method(&v_dead, "add", &[v_index.clone()], &[])?;
            let z465 = V::Int(1);
            rt::iadd(&mut v_index, &z465)?;
        }
    }
    if !rt::truthy(&v_found) {
        return Ok(V::tuple(vec![v_forms.clone(), rt::b(B::frozenset, &[], &[])?]));
    }
    return Ok(V::tuple(vec![V::list({ let mut l466: Vec<V> = Vec::new();
    for x467 in rt::iter(&rt::b(B::enumerate, &[v_forms.clone()], &[])?)? {
    let u468 = rt::unpack(&x467, 2)?;
    let v_at = u468[0].clone();
    let v_word = u468[1].clone();
    l466.push(if rt::contains(&v_dead, &v_at)? { rt::b(B::frozenset, &[], &[])? } else { v_word.clone() });
    }
l466 }), rt::b(B::frozenset, &[v_found.clone()], &[])?]));
}
static SIG__frame_masked: rt::Sig = rt::Sig { name: "_frame_masked", params: &["forms"], positional: 1, vararg: false, kwarg: false };

/// True when this entry's key asks for the frame word itself.
pub fn _key_names(a: &[V]) -> R {
    crate::hot::key_names(&a[0], &a[1])
}
static SIG__key_names: rt::Sig = rt::Sig { name: "_key_names", params: &["frame_words", "item"], positional: 2, vararg: false, kwarg: false };

/// (the forms to read, the memo to read them with, the frame words the line uses).
///
/// An entry that names the frame keeps the whole line. The others read the masked line with a
/// memo of its own: the per-part memo is keyed by the part alone, so the same part asked about
/// two different readings of one line would answer the first reading twice.
pub fn _unframed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_seen = a[1].clone();
    let mut v_got = V::Undef;
    let mut v_masked = V::Undef;
    let mut v_frame_words = V::Undef;
    let mut v_memo = V::Undef;
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, &rt::g(n::G__FRAME_MASK))?;
        if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_forms)) {
            return Ok(V::tuple(vec![rt::index(&v_got, &V::Int(1))?, rt::index(&v_got, &V::Int(2))?, rt::index(&v_got, &V::Int(3))?]));
        }
    }
    let w469 = self::_frame_masked(&[v_forms.clone()])?;
    let u469 = rt::unpack(&w469, 2)?;
    v_masked = u469[0].clone();
    v_frame_words = u469[1].clone();
    v_memo = if rt::is(&v_masked, &v_forms) { v_seen.clone() } else { V::dict(rt::Dict::default()) };
    if !rt::is_none(&v_seen) {
        let w471 = V::tuple(vec![v_forms.clone(), v_masked.clone(), v_memo.clone(), v_frame_words.clone()]);
        rt::set_index(&v_seen, &rt::g(n::G__FRAME_MASK), w471)?;
    }
    return Ok(V::tuple(vec![v_masked.clone(), v_memo.clone(), v_frame_words.clone()]));
}
static SIG__unframed: rt::Sig = rt::Sig { name: "_unframed", params: &["forms", "seen"], positional: 2, vararg: false, kwarg: false };

/// (the forms to read an avoid word against, the memo to read them with).
///
/// The line with "best way", "best ways" or "how best" blanked, so a row that disowns "best"
/// or "way" is not stood down by the asking itself. A memo of its own, for the same reason
/// `_unframed` keeps one: the part memo is keyed by the part alone.
pub fn _without_ask_phrase(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_seen = a[1].clone();
    let mut v_span = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_got = V::Undef;
    let mut v_masked = V::Undef;
    let mut v_at = V::Undef;
    let mut v_memo = V::Undef;
    v_span = rt::k(K + 8).clone();
    'l473: for x472 in rt::iter(rt::k(K + 107))? {
        v_phrase = x472;
        v_span = self::_phrase_span(&[v_forms.clone(), v_phrase.clone(), v_seen.clone()])?;
        if rt::truthy(&v_span) {
            break 'l473;
        }
    }
    if !rt::truthy(&v_span) {
        return Ok(V::tuple(vec![v_forms.clone(), v_seen.clone()]));
    }
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, &rt::g(n::G__ASK_PHRASE_MASK))?;
        if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_forms)) {
            return Ok(V::tuple(vec![rt::index(&v_got, &V::Int(1))?, rt::index(&v_got, &V::Int(2))?]));
        }
    }
    v_masked = rt::b(B::list, &[v_forms.clone()], &[])?;
    'l475: for x474 in rt::iter(&v_span)? {
        v_at = x474;
        let w476 = rt::b(B::frozenset, &[], &[])?;
        rt::set_index(&v_masked, &v_at, w476)?;
    }
    v_masked = rt::b(B::tuple, &[v_masked.clone()], &[])?;
    v_memo = if !rt::is_none(&v_seen) { V::dict(rt::Dict::default()) } else { V::None };
    if !rt::is_none(&v_seen) {
        let w478 = V::tuple(vec![v_forms.clone(), v_masked.clone(), v_memo.clone()]);
        rt::set_index(&v_seen, &rt::g(n::G__ASK_PHRASE_MASK), w478)?;
    }
    return Ok(V::tuple(vec![v_masked.clone(), v_memo.clone()]));
}
static SIG__without_ask_phrase: rt::Sig = rt::Sig { name: "_without_ask_phrase", params: &["forms", "seen"], positional: 2, vararg: false, kwarg: false };

/// True when the words after the entry's subject are only the news that it has come back.
///
/// "hay fever again", "eczema is back" and "my asthma keeps coming back" state the complaint
/// and ask nothing, the same way "i have hay fever" does, and the order of the two is the only
/// difference: a report in front of the subject is `_bare_report`'s, and one behind it is this.
/// Only a row that has taken `report=True` asks this, so the list is the whole of the freedom
/// it gives: nothing in it can name a thing the line is asking about.
pub fn _said_again(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_covered = a[1].clone();
    let mut v_typed = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_group = V::Undef;
    let mut v_forms_of_word = V::Undef;
    let mut v_last = V::Undef;
    let mut v_after = V::Undef;
    if !rt::truthy(&v_covered) {
        return Ok(V::Bool(false));
    }
    if (rt::isa(&v_typed, &[B::list, B::tuple]) && rt::eq(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_forms)?))) {
        v_words = V::list({ let mut l479: Vec<V> = Vec::new();
        for x480 in rt::iter(&v_typed)? {
        let v_word = x480;
        l479.push(rt::lower(&rt::str(&v_word))?);
        }
l479 });
    } else {
        v_words = V::list(vec![]);
        'l482: for x481 in rt::iter(&v_forms)? {
            v_group = x481;
            v_forms_of_word = if rt::truthy(&v_group) { rt::b(B::sorted, &[rt::generator({ let mut l483: Vec<V> = Vec::new();
            for x484 in rt::iter(&v_group)? {
            let v_form = x484;
            l483.push(rt::lower(&rt::str(&v_form))?);
            }
l483 })], &[])? } else { V::list(vec![]) };
            let _ = rt::method(&v_words, "append", &[if rt::truthy(&v_forms_of_word) { rt::index(&v_forms_of_word, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() }], &[])?;
        }
    }
    v_last = rt::b(B::max, &[v_covered.clone()], &[])?;
    v_after = rt::slice(&v_words, &rt::add(&v_last, &V::Int(1))?, &V::None, &V::None)?;
    if !rt::truthy(&v_after) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r485 = true;
    'g485: for x486 in rt::iter(&v_after)? {
    let v_word = x486;
    if !(rt::contains(&rt::g(n::G_HAPPENING_AGAIN), &v_word)? || rt::contains(&rt::g(n::G_REPORT_FILLER), &v_word)?) { r485 = false; break 'g485; }
    }
r485 }));
}
static SIG__said_again: rt::Sig = rt::Sig { name: "_said_again", params: &["forms", "covered", "typed"], positional: 3, vararg: false, kwarg: false };

/// True when the line reports the entry's subject about themselves and asks nothing.
///
/// "i have tinnitus" and "ive got hay fever that keeps coming back" both start with the report
/// and then name the subject: what comes before the subject is only the report ("i", "have",
/// "got", "think"), so the person is telling you about themselves and the entry is the answer.
/// A line that puts anything else before the subject is asking or telling something else -
/// "do i have hayfever" carries its question word in front, "my hayfever is bad" names the
/// subject first - and keeps the two-position rule like every other line.
pub fn _bare_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_covered = a[1].clone();
    let mut v_typed = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_group = V::Undef;
    let mut v_forms_of_word = V::Undef;
    let mut v_first = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_person = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&v_covered) {
        return Ok(V::Bool(false));
    }
    if (rt::isa(&v_typed, &[B::list, B::tuple]) && rt::eq(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_forms)?))) {
        v_words = V::list({ let mut l487: Vec<V> = Vec::new();
        for x488 in rt::iter(&v_typed)? {
        let v_word = x488;
        l487.push(rt::lower(&rt::str(&v_word))?);
        }
l487 });
    } else {
        v_words = V::list(vec![]);
        'l490: for x489 in rt::iter(&v_forms)? {
            v_group = x489;
            v_forms_of_word = if rt::truthy(&v_group) { rt::b(B::sorted, &[rt::generator({ let mut l491: Vec<V> = Vec::new();
            for x492 in rt::iter(&v_group)? {
            let v_form = x492;
            l491.push(rt::lower(&rt::str(&v_form))?);
            }
l491 })], &[])? } else { V::list(vec![]) };
            let _ = rt::method(&v_words, "append", &[if rt::truthy(&v_forms_of_word) { rt::index(&v_forms_of_word, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() }], &[])?;
        }
    }
    v_first = rt::b(B::min, &[v_covered.clone()], &[])?;
    v_lead = V::Bool(false);
    v_person = V::Bool(false);
    'l494: for x493 in rt::iter(&rt::b(B::range, &[v_first.clone()], &[])?)? {
        v_index = x493;
        v_word = rt::index(&v_words, &v_index)?;
        if rt::contains(&rt::g(n::G_REPORT_LEADS), &v_word)? {
            v_lead = V::Bool(true);
            continue 'l494;
        }
        if rt::contains(&rt::g(n::G_REPORT_PERSON), &v_word)? {
            v_person = V::Bool(true);
            continue 'l494;
        }
        if rt::contains(&rt::g(n::G_REPORT_FILLER), &v_word)? {
            continue 'l494;
        }
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_person) && !rt::truthy(&v_lead)) {
        return Ok(V::Bool(false));
    }
    return Ok(v_lead.clone());
}
static SIG__bare_report: rt::Sig = rt::Sig { name: "_bare_report", params: &["forms", "covered", "typed"], positional: 3, vararg: false, kwarg: false };

/// True when the words in front of the entry's subject are a request to explain it.
///
/// The subject is `start`, the first word of the part of the key that was matched; everything
/// before it has to be one of the ask's own words. "what is sepsis" and "what are the symptoms
/// of shingles" pass; "what is the best way to clean a sofa" does not, because "best", "way",
/// "clean" are not words of a request to explain the sofa, and the row that names a sofa is not
/// the row the line wants.
pub fn _asks_to_explain(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_typed = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_group = V::Undef;
    let mut v_forms_of_word = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if (!rt::truthy(&v_start) || rt::gt(&v_start, &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    if (rt::isa(&v_typed, &[B::list, B::tuple]) && rt::eq(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_forms)?))) {
        v_words = V::list({ let mut l495: Vec<V> = Vec::new();
        for x496 in rt::iter(&v_typed)? {
        let v_word = x496;
        l495.push(rt::lower(&rt::str(&v_word))?);
        }
l495 });
    } else {
        v_words = V::list(vec![]);
        'l498: for x497 in rt::iter(&v_forms)? {
            v_group = x497;
            v_forms_of_word = if rt::truthy(&v_group) { rt::b(B::sorted, &[rt::generator({ let mut l499: Vec<V> = Vec::new();
            for x500 in rt::iter(&v_group)? {
            let v_form = x500;
            l499.push(rt::lower(&rt::str(&v_form))?);
            }
l499 })], &[])? } else { V::list(vec![]) };
            let _ = rt::method(&v_words, "append", &[if rt::truthy(&v_forms_of_word) { rt::index(&v_forms_of_word, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() }], &[])?;
        }
    }
    v_lead = V::Bool(false);
    'l502: for x501 in rt::iter(&rt::b(B::range, &[v_start.clone()], &[])?)? {
        v_index = x501;
        v_word = rt::index(&v_words, &v_index)?;
        if rt::contains(&rt::g(n::G_EXPLAIN_LEADS), &v_word)? {
            v_lead = V::Bool(true);
            continue 'l502;
        }
        if rt::contains(&rt::g(n::G_EXPLAIN_FILLER), &v_word)? {
            continue 'l502;
        }
        return Ok(V::Bool(false));
    }
    return Ok(v_lead.clone());
}
static SIG__asks_to_explain: rt::Sig = rt::Sig { name: "_asks_to_explain", params: &["forms", "start", "typed"], positional: 3, vararg: false, kwarg: false };

/// True when the entry's subject is only ever said as a description of something else.
///
/// "something light", "anything sweet" - the word is an adjective where it stands, and a row
/// that names it as the subject of its own has nothing to answer. The row that explains light
/// was the answer to "what should i watch tonight, something light" and to "whats on tonight,
/// something light".
///
/// A single word is the whole of the shape. The description is one word and the row reads that
/// one word as its subject; a key phrase of several words is a clause the row reads for itself,
/// and the pronoun in front of it is the subject of that clause, which names the thing the row
/// is about ("everything tastes of metal", "nothing wakes my baby").
///
/// A row whose subject is a qualifier it was built for keeps the line, and so does one whose
/// other words are the ask itself: "light" is the subject group of the light-dinner row, so
/// "something light for lunch" is exactly its question, and the mood row asks "something" of
/// its own. What tells the rows apart is whether anything beside the subject is a word this row
/// answers with: the definition rows have nothing but their own ask words there ("what"), the
/// others have "lunch", or the "something" their key names.
///
/// Read on the words the person typed, and on the forms otherwise, exactly as
/// `_asks_to_explain` does, so a reading built without `typed` still matches.
pub fn _only_as_a_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_span = a[1].clone();
    let mut v_covered = a[2].clone();
    let mut v_item = a[3].clone();
    let mut v_typed = a[4].clone();
    let mut v_start = V::Undef;
    let mut v_words = V::Undef;
    let mut v_group = V::Undef;
    let mut v_forms_of_word = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_word = V::Undef;
    let mut v_said = V::Undef;
    let mut v_index = V::Undef;
    if !rt::eq(&V::int(rt::len(&v_span)?), &V::Int(1)) {
        return Ok(V::Bool(false));
    }
    v_start = rt::b(B::min, &[v_span.clone()], &[])?;
    if rt::lt(&v_start, &V::Int(1))? {
        return Ok(V::Bool(false));
    }
    if (rt::isa(&v_typed, &[B::list, B::tuple]) && rt::eq(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_forms)?))) {
        v_words = V::list({ let mut l503: Vec<V> = Vec::new();
        for x504 in rt::iter(&v_typed)? {
        let v_word = x504;
        l503.push(rt::lower(&rt::str(&v_word))?);
        }
l503 });
    } else {
        v_words = V::list(vec![]);
        'l506: for x505 in rt::iter(&v_forms)? {
            v_group = x505;
            v_forms_of_word = if rt::truthy(&v_group) { rt::b(B::sorted, &[rt::generator({ let mut l507: Vec<V> = Vec::new();
            for x508 in rt::iter(&v_group)? {
            let v_form = x508;
            l507.push(rt::lower(&rt::str(&v_form))?);
            }
l507 })], &[])? } else { V::list(vec![]) };
            let _ = rt::method(&v_words, "append", &[if rt::truthy(&v_forms_of_word) { rt::index(&v_forms_of_word, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() }], &[])?;
        }
    }
    if rt::ge(&rt::sub(&v_start, &V::Int(1))?, &V::int(rt::len(&v_words)?))? {
        return Ok(V::Bool(false));
    }
    if !rt::contains(&rt::g(n::G_AS_A_KIND), &rt::index(&v_words, &rt::sub(&v_start, &V::Int(1))?)?)? {
        return Ok(V::Bool(false));
    }
    v_asked = rt::b(B::set, &[], &[])?;
    'l511: for x509 in rt::iter(&{ let o510 = rt::getattr(&v_item, "ask")?; if rt::truthy(&o510) { o510 } else { rt::k(K + 8).clone() } })? {
        v_part = x509;
        'l513: for x512 in rt::iter(&if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() })? {
            v_alternative = x512;
            'l515: for x514 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_alternative))?)?)? {
                v_word = x514;
                let _ = rt::method(&v_asked, "add", &[v_word.clone()], &[])?;
                let z516 = V::set({ let mut t517 = rt::Set::default();
                for x518 in rt::iter(&self::_forms(&[v_word.clone()])?)? {
                let v_form = x518;
                let y517 = rt::lower(&rt::str(&v_form))?;
                rt::set_put(&mut t517, y517)?;
                }
t517 });
                rt::ior(&mut v_asked, &z516)?;
            }
        }
    }
    v_said = rt::b(B::set, &[], &[])?;
    'l520: for x519 in rt::iter(&v_covered)? {
        v_index = x519;
        if (rt::contains(&v_span, &v_index)? || rt::ge(&v_index, &V::int(rt::len(&v_words)?))?) {
            continue 'l520;
        }
        let _ = rt::method(&v_said, "add", &[rt::index(&v_words, &v_index)?], &[])?;
    }
    let _ = rt::method(&v_said, "discard", &[rt::k(K + 1 /*  */).clone()], &[])?;
    return Ok(V::Bool({ let mut r521 = true;
    'g521: for x522 in rt::iter(&v_said)? {
    let v_word = x522;
    if !(rt::contains(&v_asked, &v_word)? || rt::contains(&rt::g(n::G_EXPLAIN_FILLER), &v_word)?) { r521 = false; break 'g521; }
    }
r521 }));
}
static SIG__only_as_a_kind: rt::Sig = rt::Sig { name: "_only_as_a_kind", params: &["forms", "span", "covered", "item", "typed"], positional: 5, vararg: false, kwarg: false };

/// True when the line, as the person typed it, holds a figure of the kind a row is about.
///
/// The shapes are given the line's own words joined by spaces ("its on 4% and the charger is at
/// work"), because a shape reads a figure rather than a word and the word forms of "4%" say
/// nothing: this is the one signal in the matcher that is not a key word, so it is handed the
/// line and answers for itself. Words are taken from `typed` when it lines up with the forms and
/// from the forms otherwise, exactly as `_bare_report` does, so a reading built without `typed`
/// still matches.
pub fn _says_a_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_shapes = a[0].clone();
    let mut v_typed = a[1].clone();
    let mut v_forms = a[2].clone();
    let mut v_words = V::Undef;
    let mut v_group = V::Undef;
    let mut v_forms_of_word = V::Undef;
    let mut v_line = V::Undef;
    let mut v_shape = V::Undef;
    if (rt::isa(&v_typed, &[B::list, B::tuple]) && rt::eq(&V::int(rt::len(&v_typed)?), &V::int(rt::len(&v_forms)?))) {
        v_words = V::list({ let mut l523: Vec<V> = Vec::new();
        for x524 in rt::iter(&v_typed)? {
        let v_word = x524;
        l523.push(rt::lower(&rt::str(&v_word))?);
        }
l523 });
    } else {
        v_words = V::list(vec![]);
        'l526: for x525 in rt::iter(&v_forms)? {
            v_group = x525;
            v_forms_of_word = if rt::truthy(&v_group) { rt::b(B::sorted, &[rt::generator({ let mut l527: Vec<V> = Vec::new();
            for x528 in rt::iter(&v_group)? {
            let v_form = x528;
            l527.push(rt::lower(&rt::str(&v_form))?);
            }
l527 })], &[])? } else { V::list(vec![]) };
            let _ = rt::method(&v_words, "append", &[if rt::truthy(&v_forms_of_word) { rt::index(&v_forms_of_word, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() }], &[])?;
        }
    }
    v_line = rt::join(rt::k(K + 4 /*   */), { let mut l529: Vec<V> = Vec::new();
    for x530 in rt::iter(&v_words)? {
    let v_word = x530;
    if !rt::truthy(&v_word) { continue; }
    l529.push(v_word.clone());
    }
l529 })?;
    if !rt::truthy(&v_line) {
        return Ok(V::Bool(false));
    }
    'l532: for x531 in rt::iter(&v_shapes)? {
        v_shape = x531;
        let r533: Result<(), rt::Exc> = 't533: {
            if rt::truthy(&rt::tr!('t533, rt::call(&v_shape.clone(), &[v_line.clone()], &[]))) {
                return Ok(V::Bool(true));
            }
            Ok(())
        };
        if let Err(e533) = r533 {
            {
                continue 'l532;
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_a_shape: rt::Sig = rt::Sig { name: "_says_a_shape", params: &["shapes", "typed", "forms"], positional: 3, vararg: false, kwarg: false };

/// The entry's score for a line, or 0 when it is not about the entry.
///
/// Two different words of the key have to be in the line. Without that, a part like
/// ("rain", ("raining", "why")) scores 4 from "it rained" alone, because raining and
/// rain are loose forms of the same word; one passing mention would then answer the
/// line. The same rule keeps "freeze" from a freezer fact out of a call that freezes.
///
/// The first part is the subject and it has to be said. An entry written as
/// (subject) x (what is said about it) x (how it is asked) can otherwise reach the
/// total from the last two parts alone: "im thinking of getting a bike to cycle to
/// work" brought "work" and "get" and was answered by the bank-holidays entry, and
/// "how do i unblock a slow kitchen sink without calling a plumber" reached the
/// cupboard clear-out on "kitchen" and "how do i". Both lines name a thing the entry
/// never mentions.
///
/// That only holds where the key is written that way. An entry whose key is a flat
/// list of phrasings - `water-in-ear` is "water in my ear", "water is stuck in my ear",
/// "swimmers ear", and twenty more, each a whole subject - has no first part to insist
/// on, and reading its first phrasing as the subject took "i have swimmers ear" off
/// its own answer: "Noted: you have swimmers ear." So the rule is applied to every key
/// that has a group in it, which is what (subject) x (about) x (ask) looks like.
///
/// A key that is only partly grouped still has a first part: `email-to-teacher` is
/// ('teacher', 'childs', 'school', ('email', 'write', 'message')), and with the rule
/// read off the first part alone it answered "how do i choose a school for my child"
/// on the bare word "school" - the school was named, the email never was. So the test
/// is whether any part is a group, not whether the first one is.
///
/// framed: the line is the subject inside an advice ask ("what should i do about the
/// condensation"), which spends its other words on the asking. Only for the entries in
/// ASK_FRAME_IDS, whose subject is one everyday noun, the ask around it is the second signal
/// and one word of the subject part is enough.
pub fn score(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_typed = a[2].clone();
    let mut v_seen = a[3].clone();
    let mut v_frame = a[4].clone();
    let mut v_framed = a[5].clone();
    let mut v_masked = V::Undef;
    let mut v_memo = V::Undef;
    let mut v_frame_words = V::Undef;
    let mut v_framed_one = V::Undef;
    let mut v_total = V::Undef;
    let mut v_covered = V::Undef;
    let mut v_first = V::Undef;
    let mut v_removal = V::Undef;
    let mut v_grouped = V::Undef;
    let mut v_index = V::Undef;
    let mut v_part = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_words = V::Undef;
    let mut v_span = V::Undef;
    let mut v_bare = V::Undef;
    let mut v__ = V::Undef;
    let mut v_spare = V::Undef;
    let mut v_shaped = V::Undef;
    let mut v_explained = V::Undef;
    let mut v_one_word = V::Undef;
    let mut v_parts_said = V::Undef;
    let mut v_ask_forms = V::Undef;
    let mut v_ask_seen = V::Undef;
    let mut v_word = V::Undef;
    let mut v_key = V::Undef;
    let mut v_failing_at = V::Undef;
    if !rt::truthy(&v_forms) {
        return Ok(V::Int(0));
    }
    if (rt::truthy(&v_typed) && rt::truthy(&self::_under_their_own_hands(&[v_item.clone(), v_typed.clone()])?)) {
        return Ok(V::Int(0));
    }
    let w534 = if rt::truthy(&v_frame) { self::_unframed(&[v_forms.clone(), v_seen.clone()])? } else { V::tuple(vec![v_forms.clone(), v_seen.clone(), rt::b(B::frozenset, &[], &[])?]) };
    let u534 = rt::unpack(&w534, 3)?;
    v_masked = u534[0].clone();
    v_memo = u534[1].clone();
    v_frame_words = u534[2].clone();
    if (rt::truthy(&v_frame_words) && !rt::truthy(&self::_key_names(&[v_frame_words.clone(), v_item.clone()])?)) {
        let p535_0 = v_masked.clone();
        let p535_1 = v_memo.clone();
        v_forms = p535_0;
        v_seen = p535_1;
    }
    v_framed_one = V::Bool((rt::truthy(&v_framed) && rt::truthy(&rt::getattr(&v_item, "key")?) && rt::contains(&rt::g(n::G_ASK_FRAME_IDS), &rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 108 /* id */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)? && rt::truthy(&self::_the_whole_subject(&[rt::index(&rt::getattr(&v_item, "key")?, &V::Int(0))?, v_forms.clone(), v_seen.clone()])?)));
    if (!rt::truthy(&rt::getattr(&v_item, "report")?) && !rt::truthy(&rt::getattr(&v_item, "explain")?) && !rt::truthy(&v_framed_one) && !rt::truthy(&rt::getattr(&v_item, "shape")?) && !rt::truthy(&self::_two_positions(&[v_forms.clone(), v_item.clone()])?)) {
        return Ok(V::Int(0));
    }
    if (rt::truthy(&rt::getattr(&v_item, "ask")?) && !rt::truthy(&self::_the_ask_said(&[rt::getattr(&v_item, "ask")?, v_forms.clone(), v_seen.clone()])?)) {
        if (!rt::truthy(&self::_wanting(&[v_forms.clone(), v_seen.clone()])?) || rt::truthy(&self::_key_on_the_want(&[v_item.clone(), v_forms.clone(), v_seen.clone()])?)) {
            return Ok(V::Int(0));
        }
    }
    v_total = V::Int(0);
    v_covered = V::list(vec![]);
    v_first = rt::k(K + 8).clone();
    v_removal = self::_says_removal(&[v_forms.clone()])?;
    v_grouped = V::Bool({ let mut r536 = false;
    'g536: for x537 in rt::iter(&{ let o538 = rt::getattr(&v_item, "key")?; if rt::truthy(&o538) { o538 } else { rt::k(K + 8).clone() } })? {
    let v_part = x537;
    if rt::isa(&v_part, &[B::tuple, B::list, B::frozenset, B::set]) { r536 = true; break 'g536; }
    }
r536 });
    'l540: for x539 in rt::iter(&rt::b(B::enumerate, &[rt::getattr(&v_item, "key")?], &[])?)? {
        let w541 = x539;
        let u541 = rt::unpack(&w541, 2)?;
        v_index = u541[0].clone();
        v_part = u541[1].clone();
        let w542 = self::_part_match(&[v_part.clone(), v_forms.clone(), v_covered.clone(), v_seen.clone()])?;
        let u542 = rt::unpack(&w542, 3)?;
        v_weight = u542[0].clone();
        v_words = u542[1].clone();
        v_span = u542[2].clone();
        if (rt::eq(&v_index, &V::Int(0)) && rt::truthy(&v_typed) && rt::eq(&V::int(rt::len(&v_span)?), &V::Int(1)) && rt::lt(&rt::index(&v_span, &V::Int(0))?, &V::int(rt::len(&v_typed)?))? && rt::truthy(&self::_asking_with(&[v_typed.clone(), rt::index(&v_span, &V::Int(0))?])?)) {
            v_bare = rt::b(B::list, &[v_forms.clone()], &[])?;
            let w543 = rt::b(B::frozenset, &[], &[])?;
            rt::set_index(&v_bare, &rt::index(&v_span, &V::Int(0))?, w543)?;
            let w544 = self::_part_match(&[v_part.clone(), v_bare.clone(), v_covered.clone(), V::None])?;
            let u544 = rt::unpack(&w544, 3)?;
            v_weight = u544[0].clone();
            v__ = u544[1].clone();
            v_span = u544[2].clone();
        } else {
            if (rt::truthy(&v_index) && rt::truthy(&v_removal) && rt::gt(&v_weight, &V::Int(1))? && rt::truthy(&self::_only_the_frame(&[v_words.clone()])?) && rt::lt(&V::int(rt::len(&v_first)?), &V::Int(2))?) {
                v_spare = V::list({ let mut l545: Vec<V> = Vec::new();
                for x546 in rt::iter(&self::_part_matches(&[v_part.clone(), v_forms.clone(), V::None])?)? {
                let v_hit = x546;
                if !!rt::truthy(&self::_only_the_frame(&[rt::index(&v_hit, &V::Int(1))?])?) { continue; }
                l545.push(v_hit.clone());
                }
l545 });
                if rt::truthy(&v_spare) {
                    let w547 = rt::index(&v_spare, &V::Int(0))?;
                    let u547 = rt::unpack(&w547, 3)?;
                    v_weight = u547[0].clone();
                    v_words = u547[1].clone();
                    v_span = u547[2].clone();
                } else {
                    v_weight = if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) { V::Int(1) } else { V::Int(0) };
                }
            }
        }
        let z548 = v_weight.clone();
        rt::iadd(&mut v_total, &z548)?;
        let _ = rt::method(&v_covered, "extend", &[v_span.clone()], &[])?;
        if rt::eq(&v_index, &V::Int(0)) {
            v_first = v_span.clone();
        }
    }
    if (rt::truthy(&v_grouped) && !rt::truthy(&v_first)) {
        return Ok(V::Int(0));
    }
    v_bare = { let o550 = V::Bool(rt::truthy(&rt::getattr(&v_item, "report")?)); if !rt::truthy(&o550) { o550 } else { { let o549 = self::_bare_report(&[v_forms.clone(), v_covered.clone(), v_typed.clone()])?; if rt::truthy(&o549) { o549 } else { self::_said_again(&[v_forms.clone(), v_covered.clone(), v_typed.clone()])? } } } };
    v_shaped = { let o552 = V::Bool(rt::truthy(&rt::getattr(&v_item, "shape")?)); if !rt::truthy(&o552) { o552 } else { { let o551 = V::Bool(rt::truthy(&v_first)); if !rt::truthy(&o551) { o551 } else { self::_says_a_shape(&[rt::getattr(&v_item, "shape")?, v_typed.clone(), v_forms.clone()])? } } } };
    v_explained = { let o554 = V::Bool(rt::truthy(&rt::getattr(&v_item, "explain")?)); if !rt::truthy(&o554) { o554 } else { { let o553 = V::Bool(rt::truthy(&v_first)); if !rt::truthy(&o553) { o553 } else { self::_asks_to_explain(&[v_forms.clone(), rt::b(B::min, &[v_first.clone()], &[])?, v_typed.clone()])? } } } };
    if (rt::truthy(&v_first) && !rt::truthy(&v_explained) && rt::truthy(&self::_only_as_a_kind(&[v_forms.clone(), v_first.clone(), v_covered.clone(), v_item.clone(), v_typed.clone()])?)) {
        return Ok(V::Int(0));
    }
    v_one_word = V::Bool(rt::lt(&V::int(rt::len(&rt::b(B::set, &[v_covered.clone()], &[])?)?), &V::Int(2))?);
    if (rt::truthy(&v_one_word) && !rt::truthy(&v_bare) && !rt::truthy(&v_explained)) {
        if (!rt::truthy(&v_framed_one) && !rt::truthy(&v_shaped)) {
            return Ok(V::Int(0));
        }
    }
    if (rt::truthy(&v_bare) || rt::truthy(&v_shaped) || rt::truthy(&v_explained)) {
        let z555 = rt::g(n::G_WORD_WEIGHT);
        rt::iadd(&mut v_total, &z555)?;
    }
    if rt::truthy(&self::_denied(&[v_forms.clone(), v_covered.clone()])?) {
        return Ok(V::Int(0));
    }
    if (!rt::truthy(&v_one_word) && rt::lt(&v_total, &rt::g(n::G_MIN_SCORE))?) {
        return Ok(V::Int(0));
    }
    v_parts_said = if rt::truthy(&v_typed) { self::_body_parts(&[v_typed.clone()])? } else { V::None };
    let q556 = V::None;
    v_ask_forms = q556.clone();
    v_ask_seen = q556.clone();
    'l558: for x557 in rt::iter(&rt::getattr(&v_item, "avoid")?)? {
        v_word = x557;
        v_key = if rt::isa(&v_word, &[B::str]) { rt::lower(&rt::strip(&v_word)?)? } else { rt::k(K + 1 /*  */).clone() };
        if rt::contains(&rt::g(n::G_ASK_PHRASE_WORDS), &v_key)? {
            if rt::is_none(&v_ask_forms) {
                let w559 = self::_without_ask_phrase(&[v_forms.clone(), v_seen.clone()])?;
                let u559 = rt::unpack(&w559, 2)?;
                v_ask_forms = u559[0].clone();
                v_ask_seen = u559[1].clone();
            }
            if rt::truthy(&self::_part_score(&[v_word.clone(), v_ask_forms.clone(), v_ask_seen.clone()])?) {
                return Ok(V::Int(0));
            }
        } else {
            if (rt::truthy(&self::_part_score(&[v_word.clone(), v_forms.clone(), v_seen.clone()])?) || rt::truthy(&self::_phrase_span_between(&[v_forms.clone(), v_word.clone(), v_seen.clone()])?)) {
                if !rt::truthy(&self::_a_part_the_line_does_not_have(&[v_word.clone(), v_parts_said.clone()])?) {
                    return Ok(V::Int(0));
                }
            }
        }
    }
    if (rt::truthy(&v_typed) && rt::truthy(&self::_misspelt_avoid(&[v_item.clone(), v_typed.clone(), V::None])?)) {
        return Ok(V::Int(0));
    }
    v_failing_at = self::_keeps_failing_at(&[v_forms.clone(), v_seen.clone()])?;
    if (!rt::is_none(&v_failing_at) && rt::truthy(&self::_keeping_row(&[v_item.clone()])?) && (!rt::truthy(&v_first) || !rt::eq(&rt::b(B::min, &[v_first.clone()], &[])?, &rt::add(&v_failing_at, &V::Int(1))?))) {
        return Ok(V::Int(0));
    }
    return Ok(v_total.clone());
}
static SIG_score: rt::Sig = rt::Sig { name: "score", params: &["item", "forms", "typed", "seen", "frame", "framed"], positional: 6, vararg: false, kwarg: false };

/// True when the line asks the bot to do something to a thing of the person's own.
///
/// Only the rows about that thing stand down, and only when the line is an ask to the bot with a
/// verb a hand or an eye would do: "can you fill in this form", "could you print my cv".
pub fn _under_their_own_hands(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_typed = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    v_line = rt::join(rt::k(K + 4 /*   */), { let mut l560: Vec<V> = Vec::new();
    for x561 in rt::iter(&v_typed)? {
    let v_word = x561;
    l560.push(rt::lower(&rt::str(&v_word))?);
    }
l560 })?;
    if (!rt::truthy(&rt::method(&rt::g(n::G_ASKS_FOR_THE_HANDS), "search", &[v_line.clone()], &[])?) || !rt::truthy(&rt::method(&rt::g(n::G_A_HAND_OR_EYE_DOES_IT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_ASKS_WHAT_IT_SAYS), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G_OWN_THING_ON_THEIR_SIDE), "search", &[v_line.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::b(B::set, &[], &[])?;
    'l564: for x562 in rt::iter(&{ let o563 = rt::getattr(&v_item, "key")?; if rt::truthy(&o563) { o563 } else { rt::k(K + 8).clone() } })? {
        v_part = x562;
        'l566: for x565 in rt::iter(&if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() })? {
            v_alternative = x565;
            let z567 = V::set({ let mut t568 = rt::Set::default();
            for x569 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_alternative))?)?)? {
            let v_piece = x569;
            let y568 = v_piece.clone();
            rt::set_put(&mut t568, y568)?;
            }
t568 });
            rt::ior(&mut v_said, &z567)?;
        }
    }
    return Ok(V::Bool(rt::meets(&v_said, &rt::g(n::G_THEIR_OWN_HANDS_THINGS))?));
}
static SIG__under_their_own_hands: rt::Sig = rt::Sig { name: "_under_their_own_hands", params: &["item", "typed"], positional: 2, vararg: false, kwarg: false };

/// False when a "how many" line counts into a dish or asks how long the food keeps.
pub fn not_a_count_for_the_box_or_the_dish(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(true));
    }
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o571 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o571) { o571 } else { { let o570 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o570) { o570 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    if (rt::truthy(&rt::method(&rt::g(n::G_GOES_IN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HOW_MANY_DAYS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_KEEPS_OR_STORES), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_COUNTED_INTO_A_THING), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_not_a_count_for_the_box_or_the_dish: rt::Sig = rt::Sig { name: "not_a_count_for_the_box_or_the_dish", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about keeping a food: it names a food and a keeping word.
///
/// A row about something else that shares a word with such a line answers the wrong half of it.
/// The container in "why does bread go mouldy in a plastic bag" is packaging, the bag in "why
/// does bread go mouldy faster in a bag" is where the loaf was kept, and the fridge in "is it
/// better to keep bread in the fridge" is where it is kept - so the garment rows, the carrier
/// bag charge and the which-carbohydrate-is-better row all stand down and the bread rows answer.
/// "My coat smells of curry" names no keeping word and no food, so nothing here touches it.
/// "How do i keep my gym bag smelling fresh" names a garment and a keeping word but no food.
pub fn a_food_is_being_kept(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_food = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::lower(&rt::str(&{ let o573 = rt::get(&v_understood, rt::k(K + 109 /* norm_text */))?; if rt::truthy(&o573) { o573 } else { { let o572 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o572) { o572 } else { rt::k(K + 1 /*  */).clone() } } } }))?)?, rt::k(K + 4 /*   */))?;
    if !{ let mut r574 = false;
    'g574: for x575 in rt::iter(&rt::g(n::G_KEEPING_WORDS))? {
    let v_word = x575;
    if rt::contains(&v_text, &v_word)? { r574 = true; break 'g574; }
    }
r574 } {
        return Ok(V::Bool(false));
    }
    v_words = { let o576 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o576) { o576 } else { rt::k(K + 8).clone() } };
    v_said = V::set({ let mut t577 = rt::Set::default();
    for x578 in rt::iter(&v_words)? {
    let v_word = x578;
    let y577 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t577, y577)?;
    }
t577 });
    'l580: for x579 in rt::iter(&rt::g(n::G_KEPT_FOODS))? {
        v_food = x579;
        if rt::contains(&v_food, rt::k(K + 4 /*   */))? {
            if rt::contains(&v_text, &v_food)? {
                return Ok(V::Bool(true));
            }
        } else {
            if (rt::contains(&v_said, &v_food)? || rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_food)?, rt::k(K + 4 /*   */))?)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_a_food_is_being_kept: rt::Sig = rt::Sig { name: "a_food_is_being_kept", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when every word of `names` the line says is a container a thing is kept in.
///
/// "Why does bread go mouldy in a plastic bag" says "bag" and nothing else of the garment table,
/// so the garment rows stand down for the loaf. "My gym bag smells musty" has no food in it, so
/// `a_food_is_being_kept` is already false and this is never asked. "My leather jacket smells of
/// cheese" says two words of that table and leather is not a container, so the jacket keeps its
/// answer.
pub fn only_a_container(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_names = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_found = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_text = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::join(rt::k(K + 4 /*   */), { let mut l581: Vec<V> = Vec::new();
    for x582 in rt::iter(&{ let o583 = rt::get(&v_understood, rt::k(K + 13 /* words */))?; if rt::truthy(&o583) { o583 } else { rt::k(K + 8).clone() } })? {
    let v_word = x582;
    l581.push(rt::lower(&rt::str(&v_word))?);
    }
l581 })?)?, rt::k(K + 4 /*   */))?;
    v_found = V::list({ let mut l584: Vec<V> = Vec::new();
    for x585 in rt::iter(&v_names)? {
    let v_one = x585;
    if !rt::contains(&v_text, &rt::add(&rt::add(rt::k(K + 4 /*   */), &v_one)?, rt::k(K + 4 /*   */))?)? { continue; }
    l584.push(v_one.clone());
    }
l584 });
    return Ok(V::Bool((rt::truthy(&v_found) && { let mut r588 = true;
    'g588: for x589 in rt::iter(&v_found)? {
    let v_one = x589;
    if !rt::contains(&rt::g(n::G_CONTAINERS), &v_one)? { r588 = false; break 'g588; }
    }
r588 })));
}
static SIG_only_a_container: rt::Sig = rt::Sig { name: "only_a_container", params: &["understood", "names"], positional: 2, vararg: false, kwarg: false };

/// True when this row answers a "how long does it keep" question.
pub fn _keeping_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_known = V::Undef;
    let mut v_keeps = V::Undef;
    let mut v_lives = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_shaped = V::Undef;
    v_known = rt::get(&rt::g(n::G__KEEPING_ROWS), &rt::b(B::id, &[v_item.clone()], &[])?)?;
    if rt::is_none(&v_known) {
        v_keeps = V::Bool(false);
        v_lives = V::Bool(false);
        'l591: for x590 in rt::iter(&rt::getattr(&v_item, "key")?)? {
            v_part = x590;
            'l593: for x592 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
                v_alternative = x592;
                if !rt::isa(&v_alternative, &[B::str]) {
                    continue 'l593;
                }
                v_shaped = rt::lower(&rt::strip(&v_alternative)?)?;
                if rt::contains(&rt::g(n::G__KEEPING_KEY), &v_shaped)? {
                    v_keeps = V::Bool(true);
                } else {
                    if rt::contains(&rt::g(n::G__LIFE_KEY), &v_shaped)? {
                        v_lives = V::Bool(true);
                    }
                }
            }
        }
        v_known = { let o594 = v_keeps.clone(); if !rt::truthy(&o594) { o594 } else { v_lives.clone() } };
        let w595 = v_known.clone();
        rt::set_index(&rt::g(n::G__KEEPING_ROWS), &rt::b(B::id, &[v_item.clone()], &[])?, w595)?;
    }
    return Ok(v_known.clone());
}
static SIG__keeping_row: rt::Sig = rt::Sig { name: "_keeping_row", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The -ing verb at this position of the line, or "" when the word is a thing.
pub fn _gerund(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_form = V::Undef;
    'l597: for x596 in rt::iter(&rt::index(&v_forms, &v_index)?)? {
        v_form = x596;
        if (rt::contains(&rt::g(n::G__ING_NOUNS), &v_form)? || rt::lt(&V::int(rt::len(&v_form)?), &V::Int(5))? || !rt::truthy(&rt::method(&v_form, "endswith", &[rt::k(K + 87 /* ing */).clone()], &[])?)) {
            continue 'l597;
        }
        return Ok(v_form.clone());
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__gerund: rt::Sig = rt::Sig { name: "_gerund", params: &["forms", "index"], positional: 2, vararg: false, kwarg: false };

/// The words after a position, for the state a "keeps going ..." line names.
pub fn _later_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_reach = a[2].clone();
    let mut v_seen = V::Undef;
    let mut v_step = V::Undef;
    v_seen = rt::b(B::set, &[], &[])?;
    'l599: for x598 in rt::iter(&rt::b(B::range, &[v_index.clone(), rt::b(B::min, &[rt::add(&v_index, &v_reach)?, V::int(rt::len(&v_forms)?)], &[])?], &[])?)? {
        v_step = x598;
        let z600 = rt::index(&v_forms, &v_step)?;
        rt::ior(&mut v_seen, &z600)?;
    }
    return Ok(v_seen.clone());
}
static SIG__later_words: rt::Sig = rt::Sig { name: "_later_words", params: &["forms", "index", "reach"], positional: 3, vararg: false, kwarg: false };

/// Where the "keeps" of a fault verb sits, or None when no "keeps" is one.
///
/// "i keep running to the loo" has the shape of "my bread keeps coming out flat" and is the
/// opposite case: the thing the row is about comes *after* the verb (what the person keeps
/// doing), so the verb is the person's own phrasing of a complaint and not the fault. The
/// caller compares this position with where the entry's subject matched.
pub fn _keeps_failing_at(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_seen = a[1].clone();
    let mut v_got = V::Undef;
    let mut v_failing = V::Undef;
    let mut v_index = V::Undef;
    let mut v_gerund = V::Undef;
    let mut v_result = V::Undef;
    if !rt::is_none(&v_seen) {
        v_got = rt::get(&v_seen, rt::k(K + 110 /* keeps-failing-at */))?;
        if !rt::is_none(&v_got) {
            return Ok(if rt::is(&v_got, &V::Bool(false)) { V::None } else { v_got.clone() });
        }
    }
    v_failing = V::None;
    'l602: for x601 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_forms)?), &V::Int(1))?], &[])?)? {
        v_index = x601;
        if !rt::meets(&rt::index(&v_forms, &v_index)?, &rt::g(n::G__KEEPING_VERB))? {
            continue 'l602;
        }
        v_gerund = self::_gerund(&[v_forms.clone(), rt::add(&v_index, &V::Int(1))?])?;
        if !rt::truthy(&v_gerund) {
            continue 'l602;
        }
        if rt::contains(&rt::g(n::G__RECURRING), &v_gerund)? {
            continue 'l602;
        }
        if (rt::contains(&rt::g(n::G__RECURRING_ANYWAY), &v_gerund)? && rt::meets(&self::_later_words(&[v_forms.clone(), rt::add(&v_index, &V::Int(1))?, V::Int(3)])?, &rt::g(n::G__RECURRING_WITH))?) {
            continue 'l602;
        }
        v_result = { let o604 = rt::bit_and(&self::_later_words(&[v_forms.clone(), rt::add(&v_index, &V::Int(1))?, V::Int(3)])?, &rt::b(B::frozenset, &[rt::k(K + 111).clone()], &[])?)?; if !rt::truthy(&o604) { o604 } else { { let o603 = rt::bit_and(&self::_later_words(&[v_forms.clone(), rt::add(&v_index, &V::Int(1))?, V::Int(3)])?, &rt::g(n::G__RESULT_VERB))?; if rt::truthy(&o603) { o603 } else { V::Bool(rt::contains(&rt::g(n::G__RESULT_VERB), &v_gerund)?) } } } };
        if (rt::truthy(&v_result) || !rt::meets(&rt::bit_or(&self::_later_words(&[v_forms.clone(), rt::add(&v_index, &V::Int(1))?, V::Int(3)])?, &rt::set(vec![v_gerund.clone()])?)?, &rt::g(n::G__SPOILING))?) {
            v_failing = v_index.clone();
            break 'l602;
        }
    }
    if !rt::is_none(&v_seen) {
        let w605 = if rt::is_none(&v_failing) { V::Bool(false) } else { v_failing.clone() };
        rt::set_index(&v_seen, rt::k(K + 110 /* keeps-failing-at */), w605)?;
    }
    return Ok(v_failing.clone());
}
static SIG__keeps_failing_at: rt::Sig = rt::Sig { name: "_keeps_failing_at", params: &["forms", "seen"], positional: 2, vararg: false, kwarg: false };

/// True when "keeps" is the fault verb, as in "my bread keeps coming out flat".
pub fn _keeps_failing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_seen = a[1].clone();
    return Ok(V::Bool(!rt::is_none(&self::_keeps_failing_at(&[v_forms.clone(), v_seen.clone()])?)));
}
static SIG__keeps_failing: rt::Sig = rt::Sig { name: "_keeps_failing", params: &["forms", "seen"], positional: 2, vararg: false, kwarg: false };

/// True when the entry's subject part matches every word the subject is made of.
///
/// "what should i do about the damp patch" is a patch, not condensation: the entry whose subject
/// part holds "damp" matches one word of it, and one word of a two-word subject is not what the
/// ask is about.
pub fn _the_whole_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_seen = a[2].clone();
    let mut v_span = V::Undef;
    let mut v__weight = V::Undef;
    let mut v__words = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_wanted = V::Undef;
    v_span = rt::b(B::set, &[], &[])?;
    'l607: for x606 in rt::iter(&self::_part_matches(&[v_part.clone(), v_forms.clone(), v_seen.clone()])?)? {
        let w608 = x606;
        let u608 = rt::unpack(&w608, 3)?;
        v__weight = u608[0].clone();
        v__words = u608[1].clone();
        v_hit = u608[2].clone();
        let _ = rt::method(&v_span, "update", &[v_hit.clone()], &[])?;
    }
    v_wanted = V::list({ let mut l609: Vec<V> = Vec::new();
    for x610 in rt::iter(&rt::b(B::enumerate, &[v_forms.clone()], &[])?)? {
    let u611 = rt::unpack(&x610, 2)?;
    let v_index = u611[0].clone();
    let v_word_forms = u611[1].clone();
    if !!rt::meets(&v_word_forms, &rt::g(n::G__SUBJECT_POINTS))? { continue; }
    l609.push(v_index.clone());
    }
l609 });
    return Ok(V::Bool((rt::truthy(&v_wanted) && { let mut r614 = true;
    'g614: for x615 in rt::iter(&v_wanted)? {
    let v_index = x615;
    if !rt::contains(&v_span, &v_index)? { r614 = false; break 'g614; }
    }
r614 })));
}
static SIG__the_whole_subject: rt::Sig = rt::Sig { name: "_the_whole_subject", params: &["part", "forms", "seen"], positional: 3, vararg: false, kwarg: false };

/// {key word: how many entries use it}, so rare words can count for more.
pub fn _rarity(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entries = a[0].clone();
    let mut v_counts = V::Undef;
    let mut v_item = V::Undef;
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_word = V::Undef;
    v_counts = V::dict(rt::Dict::default());
    'l618: for x617 in rt::iter(&v_entries)? {
        v_item = x617;
        v_words = rt::b(B::set, &[], &[])?;
        'l620: for x619 in rt::iter(&rt::getattr(&v_item, "key")?)? {
            v_part = x619;
            'l622: for x621 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
                v_alternative = x621;
                if rt::isa(&v_alternative, &[B::str]) {
                    let _ = rt::method(&v_words, "update", &[rt::split(&rt::lower(&v_alternative)?)?], &[])?;
                }
            }
        }
        'l624: for x623 in rt::iter(&v_words)? {
            v_word = x623;
            let w625 = rt::add(&rt::method(&v_counts, "get", &[v_word.clone(), V::Int(0)], &[])?, &V::Int(1))?;
            rt::set_index(&v_counts, &v_word, w625)?;
        }
    }
    return Ok(v_counts.clone());
}
static SIG__rarity: rt::Sig = rt::Sig { name: "_rarity", params: &["entries"], positional: 1, vararg: false, kwarg: false };

/// Where the line's last question starts, or -1 when it asks in one breath.
///
/// People put the reason first and the question last: "my nan is 80 next month and we want a
/// cake, what should i get her", "i have a christening sunday and it is meant to rain, what do i
/// wear". The words after that question word are what was asked.
pub fn _the_tail_asks_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_ask_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    if rt::is_none(&rt::g(n::G__TAIL_ASK_WORDS)) {
        rt::gset(n::G__TAIL_ASK_WORDS, rt::method(&rt::b(B::frozenset, &[], &[])?, "union", &{ let mut i626: Vec<V> = Vec::new();
i626.extend(rt::collect(&rt::generator({ let mut l627: Vec<V> = Vec::new();
        for x628 in rt::iter(rt::k(K + 112))? {
        let v_word = x628;
        l627.push(self::_forms(&[v_word.clone()])?);
        }
l627 }))?); i626 }, &[])?);
    }
    v_ask_words = rt::g(n::G__TAIL_ASK_WORDS);
    'l630: for x629 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_forms)?), &V::Int(1))?, V::Int(3), V::Int(-1)], &[])?)? {
        v_index = x629;
        v_word = rt::index(&v_forms, &v_index)?;
        if (rt::truthy(&v_word) && rt::meets(&v_word, &v_ask_words)?) {
            return Ok(v_index.clone());
        }
    }
    return Ok(V::Int(-1));
}
static SIG__the_tail_asks_about: rt::Sig = rt::Sig { name: "_the_tail_asks_about", params: &["forms"], positional: 1, vararg: false, kwarg: false };

/// Score plus specificity: a key word only a few entries use says more about the line.
///
/// A key part the line only reaches inside its last question, through the asking words alone
/// ("what","should" / "what","do","i","do"), is the asking of that question and not a thing the
/// row is about. The row that lists the asking was winning lines that put the reason first:
/// `babyfood-by-age` (key part "what should") took "my nan is 80 next month and we want a cake,
/// what should i get her" off `gift-mum`, and `telling-a-child-off` (key part "what do i do")
/// took "the boiler broke and the landlord is ignoring me, what do i do" off the landlord card.
/// The same part in the first clause is untouched, and so is any part that reaches a real word
/// of the question ("what should i bake", "what do i wear").
pub fn _rank(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_rarity = a[2].clone();
    let mut v_seen = a[3].clone();
    let mut v_tail_from = V::Undef;
    let mut v_matched = V::Undef;
    let mut v_said = V::Undef;
    let mut v_total = V::Undef;
    let mut v_says_what = V::Undef;
    let mut v_part = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_words = V::Undef;
    let mut v_span = V::Undef;
    v_tail_from = self::_the_tail_asks_about(&[v_forms.clone()])?;
    v_matched = V::list({ let mut l631: Vec<V> = Vec::new();
    for x632 in rt::iter(&rt::getattr(&v_item, "key")?)? {
    let v_part = x632;
    l631.push(self::_part_match(&[v_part.clone(), v_forms.clone(), rt::default(n::G__part_match, 2), v_seen.clone()])?);
    }
l631 });
    v_said = rt::b(B::sum, &[rt::generator({ let mut l633: Vec<V> = Vec::new();
    for x634 in rt::iter(&v_matched)? {
    let u635 = rt::unpack(&x634, 3)?;
    let v_weight = u635[0].clone();
    let v_words = u635[1].clone();
    let v_span = u635[2].clone();
    if !(rt::truthy(&v_weight) && !(rt::ge(&v_tail_from, &V::Int(0))? && rt::ge(&rt::b(B::min, &[v_span.clone()], &[])?, &v_tail_from)? && rt::truthy(&self::_only_the_frame(&[v_words.clone()])?))) { continue; }
    l633.push(v_weight.clone());
    }
l633 })], &[])?;
    v_total = V::Int(0);
    v_says_what = V::Bool(false);
    'l637: for x636 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x636;
        let w638 = self::_part_match(&[v_part.clone(), v_forms.clone(), rt::default(n::G__part_match, 2), v_seen.clone()])?;
        let u638 = rt::unpack(&w638, 3)?;
        v_weight = u638[0].clone();
        v_words = u638[1].clone();
        v_span = u638[2].clone();
        if (rt::truthy(&v_weight) && rt::gt(&v_said, &V::Int(2))? && rt::ge(&v_tail_from, &V::Int(0))? && rt::ge(&rt::b(B::min, &[v_span.clone()], &[])?, &v_tail_from)? && rt::truthy(&self::_only_the_frame(&[v_words.clone()])?)) {
            continue 'l637;
        }
        let z639 = rt::add(&v_weight, &rt::b(B::sum, &[rt::generator({ let mut l640: Vec<V> = Vec::new();
        for x641 in rt::iter(&v_words)? {
        let v_word = x641;
        if !rt::eq(&rt::method(&v_rarity, "get", &[v_word.clone(), V::Int(0)], &[])?, &V::Int(1)) { continue; }
        l640.push(V::Int(1));
        }
l640 })], &[])?)?;
        rt::iadd(&mut v_total, &z639)?;
        if { let mut r642 = false;
        'g642: for x643 in rt::iter(&v_words)? {
        let v_word = x643;
        if (!rt::contains(&rt::g(n::G_ASK_FRAME), &v_word)? && !rt::contains(&rt::g(n::G_WHEN_WORDS), &v_word)? && !rt::contains(&rt::g(n::G_A_LENGTH_WORD), &v_word)? && !rt::contains(&rt::g(n::G_A_STAND_IN), &v_word)?) { r642 = true; break 'g642; }
        }
r642 } {
            v_says_what = V::Bool(true);
        }
    }
    if !rt::truthy(&v_says_what) {
        return Ok(V::Int(1));
    }
    return Ok(rt::add(&v_total, &rt::getattr(&v_item, "bias")?)?);
}
static SIG__rank: rt::Sig = rt::Sig { name: "_rank", params: &["item", "forms", "rarity", "seen"], positional: 4, vararg: false, kwarg: false };

/// The words the entry's key asks for, as written in it ("roast chicken" gives two).
pub fn _key_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    v_words = rt::b(B::set, &[], &[])?;
    'l645: for x644 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x644;
        'l647: for x646 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x646;
            if rt::isa(&v_alternative, &[B::str]) {
                let _ = rt::method(&v_words, "update", &[rt::split(&rt::lower(&v_alternative)?)?], &[])?;
            }
        }
    }
    return Ok(v_words.clone());
}
static SIG__key_words: rt::Sig = rt::Sig { name: "_key_words", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// Every form of every word the entry's key asks for, worked out once for the entry.
///
/// Read by the two-position test in score(), which is asked about the same few thousand
/// entries on every line. The entry is kept beside its forms because the card is keyed by id:
/// an Entry a test built and let go must not be read as the one that took its id.
pub fn _key_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_got = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_word = V::Undef;
    v_got = rt::get(&rt::g(n::G__KEY_FORMS), &rt::b(B::id, &[v_item.clone()], &[])?)?;
    if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_item)) {
        return Ok(rt::index(&v_got, &V::Int(1))?);
    }
    v_forms = rt::b(B::set, &[], &[])?;
    'l649: for x648 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x648;
        'l651: for x650 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x650;
            if rt::isa(&v_alternative, &[B::str]) {
                'l653: for x652 in rt::iter(&rt::split(&rt::lower(&v_alternative)?)?)? {
                    v_word = x652;
                    let z654 = self::_forms(&[v_word.clone()])?;
                    rt::ior(&mut v_forms, &z654)?;
                }
            }
        }
    }
    v_forms = rt::b(B::frozenset, &[v_forms.clone()], &[])?;
    if rt::ge(&V::int(rt::len(&rt::g(n::G__KEY_FORMS))?), &rt::g(n::G__FORMS_CACHE_KEEP))? {
        let _ = rt::method(&rt::g(n::G__KEY_FORMS), "clear", &[], &[])?;
    }
    let w655 = V::tuple(vec![v_item.clone(), v_forms.clone()]);
    rt::set_index(&rt::g(n::G__KEY_FORMS), &rt::b(B::id, &[v_item.clone()], &[])?, w655)?;
    return Ok(v_forms.clone());
}
static SIG__key_forms: rt::Sig = rt::Sig { name: "_key_forms", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when the line can have a form of the entry's key in two different places.
///
/// score() answers 0 to an entry that covers fewer than two positions of the line, and an
/// entry with one of its key's words in the line covers one position at most. Reading the
/// line for the entry's forms is a handful of set tests, while the parts of its key are a few
/// dozen phrase questions, so the entries that can only score 0 are dropped here: on a random
/// deck turn that is 63% of the entries the line reaches. A phrase of the key needs its words
/// side by side, which this does not check, so what it finds is an upper bound: no entry it
/// drops could have covered two positions.
pub fn _two_positions(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_key = V::Undef;
    let mut v_found = V::Undef;
    let mut v_word_forms = V::Undef;
    v_key = self::_key_forms(&[v_item.clone()])?;
    v_found = V::Bool(false);
    'l657: for x656 in rt::iter(&v_forms)? {
        v_word_forms = x656;
        if !rt::truthy(&rt::method(&v_word_forms, "isdisjoint", &[v_key.clone()], &[])?) {
            if rt::truthy(&v_found) {
                return Ok(V::Bool(true));
            }
            v_found = V::Bool(true);
        }
    }
    return Ok(V::Bool(false));
}
static SIG__two_positions: rt::Sig = rt::Sig { name: "_two_positions", params: &["forms", "item"], positional: 2, vararg: false, kwarg: false };

/// {form: [positions of the entries that ask for it]}, so a line starts from its own words.
///
/// score() gives an entry 0 unless two different words of its key are in the line, so an entry
/// that shares no word with the line can never win it. The knowledge base is 2,500 entries and
/// a line has six words, so walking every entry a turn cost a reply about a second of processor
/// time; looking up the words the line does have cuts the scan to the entries that can answer it
/// at all. Positions keep the registry's order, which the tie-break in `_best` needs.
pub fn _word_index(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entries = a[0].clone();
    let mut v_cached = V::Undef;
    let mut v_index = V::Undef;
    let mut v_position = V::Undef;
    let mut v_item = V::Undef;
    let mut v_word = V::Undef;
    let mut v_form = V::Undef;
    let mut v_at = V::Undef;
    v_cached = rt::get(&rt::g(n::G__INDEX), &rt::b(B::id, &[v_entries.clone()], &[])?)?;
    if (!rt::is_none(&v_cached) && rt::is(&rt::index(&v_cached, &V::Int(0))?, &v_entries)) {
        return Ok(rt::index(&v_cached, &V::Int(1))?);
    }
    v_index = V::dict(rt::Dict::default());
    'l660: for x659 in rt::iter(&rt::b(B::enumerate, &[v_entries.clone()], &[])?)? {
        let w661 = x659;
        let u661 = rt::unpack(&w661, 2)?;
        v_position = u661[0].clone();
        v_item = u661[1].clone();
        'l663: for x662 in rt::iter(&self::_key_words(&[v_item.clone()])?)? {
            v_word = x662;
            'l665: for x664 in rt::iter(&self::_forms(&[v_word.clone()])?)? {
                v_form = x664;
                v_at = rt::get(&v_index, &v_form)?;
                if rt::is_none(&v_at) {
                    let w666 = V::list(vec![v_position.clone()]);
                    rt::set_index(&v_index, &v_form, w666)?;
                } else {
                    if !rt::eq(&rt::index(&v_at, &V::Int(-1))?, &v_position) {
                        let _ = rt::method(&v_at, "append", &[v_position.clone()], &[])?;
                    }
                }
            }
        }
    }
    'l667: loop {
        if !rt::ge(&V::int(rt::len(&rt::g(n::G__INDEX))?), &rt::g(n::G__CACHE_KEEP))? { break 'l667; }
        let _ = rt::method(&rt::g(n::G__INDEX), "pop", &[rt::b(B::next, &[rt::b(B::iter, &[rt::g(n::G__INDEX)], &[])?], &[])?], &[])?;
    }
    let w668 = V::tuple(vec![v_entries.clone(), v_index.clone()]);
    rt::set_index(&rt::g(n::G__INDEX), &rt::b(B::id, &[v_entries.clone()], &[])?, w668)?;
    return Ok(v_index.clone());
}
static SIG__word_index: rt::Sig = rt::Sig { name: "_word_index", params: &["entries"], positional: 1, vararg: false, kwarg: false };

/// The entries that share a word with the line, in the registry's order, or all of them.
///
/// A line of unknown words (a name, "ok then") reaches nothing, and the caller still has to see
/// every entry, so an empty answer is passed on as the whole list rather than as no candidates.
pub fn _reaching(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entries = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_word_forms = V::Undef;
    let mut v_form = V::Undef;
    let mut v_positions = V::Undef;
    v_index = self::_word_index(&[v_entries.clone()])?;
    v_hit = rt::b(B::set, &[], &[])?;
    'l670: for x669 in rt::iter(&v_forms)? {
        v_word_forms = x669;
        'l672: for x671 in rt::iter(&v_word_forms)? {
            v_form = x671;
            v_positions = rt::get(&v_index, &v_form)?;
            if rt::truthy(&v_positions) {
                let _ = rt::method(&v_hit, "update", &[v_positions.clone()], &[])?;
            }
        }
    }
    if !rt::truthy(&v_hit) {
        return Ok(v_entries.clone());
    }
    return Ok(V::list({ let mut l673: Vec<V> = Vec::new();
    for x674 in rt::iter(&rt::b(B::sorted, &[v_hit.clone()], &[])?)? {
    let v_position = x674;
    l673.push(rt::index(&v_entries, &v_position)?);
    }
l673 }));
}
static SIG__reaching: rt::Sig = rt::Sig { name: "_reaching", params: &["entries", "forms"], positional: 2, vararg: false, kwarg: false };

/// ({domain: {key word: how many of its entries use it}}, every key word once).
pub fn _domain_rarity(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entries = a[0].clone();
    let mut v_by_domain = V::Undef;
    let mut v_every = V::Undef;
    let mut v_owners = V::Undef;
    let mut v_item = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_counts = V::Undef;
    let mut v_words = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_word = V::Undef;
    let p675_0 = V::dict(rt::Dict::default());
    let p675_1 = V::dict(rt::Dict::default());
    v_by_domain = p675_0;
    v_every = p675_1;
    v_owners = V::dict(rt::Dict::default());
    'l680: for x679 in rt::iter(&v_entries)? {
        v_item = x679;
        v_domain = { let o681 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o681) { o681 } else { rt::k(K + 1 /*  */).clone() } };
        v_counts = rt::method(&v_by_domain, "setdefault", &[v_domain.clone(), V::dict(rt::Dict::default())], &[])?;
        v_words = rt::b(B::set, &[], &[])?;
        'l684: for x683 in rt::iter(&rt::getattr(&v_item, "key")?)? {
            v_part = x683;
            'l686: for x685 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
                v_alternative = x685;
                if rt::isa(&v_alternative, &[B::str]) {
                    let _ = rt::method(&v_words, "update", &[rt::split(&rt::lower(&v_alternative)?)?], &[])?;
                }
            }
        }
        'l688: for x687 in rt::iter(&v_words)? {
            v_word = x687;
            let w689 = rt::add(&rt::method(&v_counts, "get", &[v_word.clone(), V::Int(0)], &[])?, &V::Int(1))?;
            rt::set_index(&v_counts, &v_word, w689)?;
            let _ = rt::method(&rt::method(&v_owners, "setdefault", &[v_word.clone(), rt::b(B::set, &[], &[])?], &[])?, "add", &[{ let o690 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 108 /* id */).clone(), V::None], &[])?; if rt::truthy(&o690) { o690 } else { rt::b(B::id, &[v_item.clone()], &[])? } }], &[])?;
        }
    }
    'l692: for x691 in rt::iter(&v_owners)? {
        v_word = x691;
        if rt::le(&rt::index(&v_owners, &v_word)?, &rt::method(&rt::g(n::G_SLIPS), "get", &[v_word.clone(), rt::b(B::set, &[], &[])?], &[])?)? {
            continue 'l692;
        }
        let w693 = V::int(rt::len(&rt::index(&v_owners, &v_word)?)?);
        rt::set_index(&v_every, &v_word, w693)?;
    }
    return Ok(V::tuple(vec![v_by_domain.clone(), v_every.clone()]));
}
static SIG__domain_rarity: rt::Sig = rt::Sig { name: "_domain_rarity", params: &["entries"], positional: 1, vararg: false, kwarg: false };

/// Per-domain rarity, every key word, and the forms the knowledge base knows.
pub fn _vocabulary(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entries = a[0].clone();
    let mut v_cached = V::Undef;
    let mut v_by_domain = V::Undef;
    let mut v_every = V::Undef;
    let mut v_slips = V::Undef;
    let mut v_known = V::Undef;
    let mut v_word = V::Undef;
    v_cached = rt::get(&rt::g(n::G__CACHE), &rt::b(B::id, &[v_entries.clone()], &[])?)?;
    if (!rt::is_none(&v_cached) && rt::is(&rt::index(&v_cached, &V::Int(0))?, &v_entries)) {
        return Ok(V::tuple(vec![rt::index(&v_cached, &V::Int(1))?, rt::index(&v_cached, &V::Int(2))?, rt::index(&v_cached, &V::Int(3))?]));
    }
    let w694 = self::_domain_rarity(&[v_entries.clone()])?;
    let u694 = rt::unpack(&w694, 2)?;
    v_by_domain = u694[0].clone();
    v_every = u694[1].clone();
    v_slips = V::set({ let mut t695 = rt::Set::default();
    for x696 in rt::iter(&v_entries)? {
    let v_item = x696;
    for x697 in rt::iter(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 114 /* slips */).clone(), rt::k(K + 8).clone()], &[])?)? {
    let v_slip = x697;
    let y695 = rt::lower(&v_slip)?;
    rt::set_put(&mut t695, y695)?;
    }
    }
t695 });
    v_every = { let mut d698 = rt::Dict::default();
    for x699 in rt::iter(&rt::method(&v_every, "items", &[], &[])?)? {
    let u700 = rt::unpack(&x699, 2)?;
    let v_word = u700[0].clone();
    let v_count = u700[1].clone();
    if !!rt::contains(&v_slips, &rt::lower(&v_word)?)? { continue; }
    let (a698, b698) = (v_word.clone(), v_count.clone());
    rt::dict_put(&mut d698, a698, b698)?;
    }
V::dict(d698) };
    v_known = rt::b(B::set, &[], &[])?;
    'l702: for x701 in rt::iter(&v_every)? {
        v_word = x701;
        let z703 = self::_forms(&[v_word.clone()])?;
        rt::ior(&mut v_known, &z703)?;
    }
    if { let mut r704 = true;
    'g704: for x705 in rt::iter(&v_entries)? {
    let v_item = x705;
    if !rt::truthy(&rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?) { r704 = false; break 'g704; }
    }
r704 } {
        'l706: loop {
            if !rt::ge(&V::int(rt::len(&rt::g(n::G__CACHE))?), &rt::g(n::G__CACHE_KEEP))? { break 'l706; }
            let _ = rt::method(&rt::g(n::G__CACHE), "pop", &[rt::b(B::next, &[rt::b(B::iter, &[rt::g(n::G__CACHE)], &[])?], &[])?], &[])?;
        }
        let w707 = V::tuple(vec![v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_known.clone()]);
        rt::set_index(&rt::g(n::G__CACHE), &rt::b(B::id, &[v_entries.clone()], &[])?, w707)?;
    }
    return Ok(V::tuple(vec![v_by_domain.clone(), v_every.clone(), v_known.clone()]));
}
static SIG__vocabulary: rt::Sig = rt::Sig { name: "_vocabulary", params: &["entries"], positional: 1, vararg: false, kwarg: false };

/// The thing a "-y" word describes, as the word under the adjective.
///
/// "my tap is leaky" is the leak entry's line, "a creaky gate" the creak one's, "a scaly
/// kettle" the scale one's, "squeaky brakes" the squeak one's. The matcher only ever handed
/// these the plural-looking "leakies", so an adjective the person typed never met a key that
/// lists the noun or the verb behind it: "how do i fix a leaky tap" was answered while "the
/// garden gate is creaky", "my kettle is scaly" and "my car brakes are squeaky" all got "Got
/// it. Is there anything you'd like a hand with?".
///
/// English builds the adjective two ways - on the word itself (leak, smell, creak, rust) and on
/// an "e" the adjective drops (noise, grease, scale, taste) - so both are offered. Only those
/// two shapes: the doubled consonant of "muddy" or "runny" is not chased, because the short
/// word under it is as often a different one ("runny nose" is not a run, "sorry" is not sore).
/// A stem shorter than MIN_FORM, or one from a word whose stem is an everyday word of its own
/// (NOT_THE_ADJECTIVE), is not offered either.
pub fn _y_word_stems(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_stem = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(5))? || !rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 79 /* y */).clone()], &[])?) || rt::contains(rt::k(K + 115 /* aeiouy */), &rt::index(&v_word, &V::Int(-2))?)?) {
        return Ok(rt::k(K + 8).clone());
    }
    if rt::contains(&rt::g(n::G_NOT_THE_ADJECTIVE), &v_word)? {
        return Ok(rt::k(K + 8).clone());
    }
    v_stem = rt::slice(&v_word, &V::None, &V::Int(-1), &V::None)?;
    return Ok(V::tuple({ let mut l708: Vec<V> = Vec::new();
    for x709 in rt::iter(&V::tuple(vec![v_stem.clone(), rt::add(&v_stem, rt::k(K + 88 /* e */))?]))? {
    let v_form = x709;
    if !rt::ge(&V::int(rt::len(&v_form)?), &rt::g(n::G_MIN_FORM))? { continue; }
    l708.push(v_form.clone());
    }
l708 }));
}
static SIG__y_word_stems: rt::Sig = rt::Sig { name: "_y_word_stems", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the understanding engine holds this exact word, not only a relative of it.
pub fn _a_word_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((rt::contains(&rt::g(n::G__COMMON), &v_word)? || rt::contains(&rt::g(n::G_COMMON_WORDS), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_CHAT), &v_word)? || rt::contains(&rt::g(crate::understanding::lexicon::n::G_EXPAND), &v_word)?)));
}
static SIG__a_word_itself: rt::Sig = rt::Sig { name: "_a_word_itself", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Add the thing each "-y" line word describes, where the knowledge base asks for it.
///
/// Only a stem some entry already keys as a word counts, so the rule cannot reach anything the
/// knowledge base does not ask about. It is a second read of a line that reached no entry as
/// typed: the words are the same, and the row that keys the adjective itself has already had
/// its turn, so "my rice came out really sticky again" stays with the sticky rice row rather
/// than being pulled to a pan-sticking one by the "stick" inside it.
pub fn _read_the_adjective(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_vocabulary = a[2].clone();
    let mut v_gave = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_stem = V::Undef;
    v_gave = V::Bool(false);
    'l711: for x710 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w712 = x710;
        let u712 = rt::unpack(&w712, 2)?;
        v_index = u712[0].clone();
        v_word = u712[1].clone();
        if rt::truthy(&self::_a_word_itself(&[v_word.clone()])?) {
            continue 'l711;
        }
        'l714: for x713 in rt::iter(&self::_y_word_stems(&[v_word.clone()])?)? {
            v_stem = x713;
            if (rt::contains(&v_vocabulary, &v_stem)? && !rt::contains(&rt::index(&v_forms, &v_index)?, &v_stem)?) {
                let mut y715 = rt::index(&v_forms, &v_index)?;
                let z715 = rt::set(vec![v_stem.clone()])?;
                rt::ior(&mut y715, &z715)?;
                let w716 = y715;
                rt::set_index(&v_forms, &v_index, w716)?;
                v_gave = V::Bool(true);
            }
        }
    }
    return Ok(v_gave.clone());
}
static SIG__read_the_adjective: rt::Sig = rt::Sig { name: "_read_the_adjective", params: &["words", "forms", "vocabulary"], positional: 3, vararg: false, kwarg: false };

/// Add "have" to a "has" that says somebody has a thing, in place.
///
/// Only the possession sense: "my mum has a headache" and "my wife has got a bad back" read as
/// "have", and "he has to get two buses", "it has to be quick" and "my phone screen has a green
/// blotch" do not. Four words back is enough to find the person, because a relation is said
/// before the verb ("my mum", "my wife's brother") and nothing else in the line can be the thing
/// the line is about.
pub fn _read_a_thing_had(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_before = V::Undef;
    'l718: for x717 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w719 = x717;
        let u719 = rt::unpack(&w719, 2)?;
        v_index = u719[0].clone();
        v_word = u719[1].clone();
        if !rt::eq_str(&rt::lower(&rt::str(&v_word))?, "has") {
            continue 'l718;
        }
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::lower(&rt::str(&rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?))? } else { rt::k(K + 1 /*  */).clone() };
        if rt::contains(&rt::g(n::G__NOT_A_THING_HAD), &v_after)? {
            continue 'l718;
        }
        if (rt::eq_str(&v_after, "got") && rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_words)?))? && rt::eq_str(&rt::lower(&rt::str(&rt::index(&v_words, &rt::add(&v_index, &V::Int(2))?)?))?, "to")) {
            continue 'l718;
        }
        v_before = V::list({ let mut l720: Vec<V> = Vec::new();
        for x721 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_index, &V::Int(4))?], &[])?, &v_index, &V::None)?)? {
        let v_word = x721;
        l720.push(rt::lower(&rt::str(&v_word))?);
        }
l720 });
        if !{ let mut r722 = false;
        'g722: for x723 in rt::iter(&v_before)? {
        let v_word = x723;
        if rt::contains(&rt::g(n::G__A_PERSON), &v_word)? { r722 = true; break 'g722; }
        }
r722 } {
            continue 'l718;
        }
        let mut y724 = rt::index(&v_forms, &v_index)?;
        let z724 = self::_forms(&[rt::k(K + 30 /* have */).clone()])?;
        rt::ior(&mut y724, &z724)?;
        let w725 = y724;
        rt::set_index(&v_forms, &v_index, w725)?;
    }
    Ok(V::None)
}
static SIG__read_a_thing_had: rt::Sig = rt::Sig { name: "_read_a_thing_had", params: &["words", "forms"], positional: 2, vararg: false, kwarg: false };

/// Add the key word each misspelt line word is a single slip away from, in place.
///
/// Only a word that is not a word of its own is read as a slip. A key word the knowledge base
/// knows is left alone, and so is any ordinary English word, in any of its forms: "charging"
/// is a form of one, so a slip of "changing" cannot be invented out of it, and "write" and
/// "leave" are words themselves.
pub fn _read_typos(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_vocabulary = a[2].clone();
    let mut v_known = a[3].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    'l727: for x726 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w728 = x726;
        let u728 = rt::unpack(&w728, 2)?;
        v_index = u728[0].clone();
        v_word = u728[1].clone();
        if (rt::meets(&rt::index(&v_forms, &v_index)?, &v_known)? || rt::truthy(&self::_engine_reads(&[v_word.clone()])?)) {
            continue 'l727;
        }
        if rt::contains(&v_word, rt::k(K + 65 /* ' */))? {
            continue 'l727;
        }
        let mut y729 = rt::index(&v_forms, &v_index)?;
        let z729 = self::_typo_forms(&[v_word.clone(), v_vocabulary.clone()])?;
        rt::ior(&mut y729, &z729)?;
        let w730 = y729;
        rt::set_index(&v_forms, &v_index, w730)?;
    }
    Ok(V::None)
}
static SIG__read_typos: rt::Sig = rt::Sig { name: "_read_typos", params: &["words", "forms", "vocabulary", "known"], positional: 4, vararg: false, kwarg: false };

/// The word without a possessive on the end: "earth's" and "earths" are "earth".
pub fn _without_possessive(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_tail = V::Undef;
    'l732: for x731 in rt::iter(rt::k(K + 118))? {
        v_tail = x731;
        if rt::truthy(&rt::method(&v_word, "endswith", &[v_tail.clone()], &[])?) {
            return Ok(rt::slice(&v_word, &V::None, &V::Int(-2), &V::None)?);
        }
    }
    return Ok(v_word.clone());
}
static SIG__without_possessive: rt::Sig = rt::Sig { name: "_without_possessive", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing a feeling is about is a thing that is broken.
pub fn _names_a_fault(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_occasion = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FEELING_FAULT_WORDS), "intersection", &[rt::generator({ let mut l733: Vec<V> = Vec::new();
    for x734 in rt::iter(&v_occasion)? {
    let v_word = x734;
    l733.push(rt::lower(&rt::str(&v_word))?);
    }
l733 })], &[])?)));
}
static SIG__names_a_fault: rt::Sig = rt::Sig { name: "_names_a_fault", params: &["occasion"], positional: 1, vararg: false, kwarg: false };

/// Whether the speaker is the one with the feeling, not somebody the line is about.
pub fn _speaker_is_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    let mut v_back = V::Undef;
    v_low = V::list({ let mut l735: Vec<V> = Vec::new();
    for x736 in rt::iter(&v_words)? {
    let v_word = x736;
    l735.push(rt::lower(&rt::str(&v_word))?);
    }
l735 });
    'l738: for x737 in rt::iter(&rt::b(B::enumerate, &[v_low.clone()], &[])?)? {
        let w739 = x737;
        let u739 = rt::unpack(&w739, 2)?;
        v_pos = u739[0].clone();
        v_word = u739[1].clone();
        if (!rt::contains(&rt::g(n::G_FEELING_ABOUT_A_THING), &v_word)? && !(rt::eq_str(&v_word, "fed") && rt::eq(&rt::slice(&v_low, &rt::add(&v_pos, &V::Int(1))?, &rt::add(&v_pos, &V::Int(2))?, &V::None)?, &V::list(vec![rt::k(K + 120 /* up */).clone()])))) {
            continue 'l738;
        }
        'l741: for x740 in rt::iter(&rt::slice(&v_low, &rt::b(B::max, &[V::Int(0), rt::sub(&v_pos, &V::Int(6))?], &[])?, &v_pos, &V::None)?)? {
            v_back = x740;
            if rt::contains(&rt::g(n::G_FEELING_SPEAKER), &v_back)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__speaker_is_feeling: rt::Sig = rt::Sig { name: "_speaker_is_feeling", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Whether the thing a feeling is about is a thing people are afraid of as a class.
pub fn _names_a_feared_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_occasion = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_FEARED_THINGS), "intersection", &[rt::generator({ let mut l742: Vec<V> = Vec::new();
    for x743 in rt::iter(&v_occasion)? {
    let v_word = x743;
    l742.push(rt::lower(&rt::str(&v_word))?);
    }
l742 })], &[])?)));
}
static SIG__names_a_feared_thing: rt::Sig = rt::Sig { name: "_names_a_feared_thing", params: &["occasion"], positional: 1, vararg: false, kwarg: false };

/// The words naming the thing a feeling is about, or None.
///
/// "how do i stop feeling anxious about my exams" leaves the ask and the feeling itself, so the
/// anxiety card keeps the line.
pub fn _feeling_occasion(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    let mut v_at = V::Undef;
    let mut v_got = V::Undef;
    let mut v_word_after = V::Undef;
    v_low = V::list({ let mut l744: Vec<V> = Vec::new();
    for x745 in rt::iter(&v_words)? {
    let v_word = x745;
    l744.push(rt::lower(&rt::str(&v_word))?);
    }
l744 });
    'l747: for x746 in rt::iter(&rt::b(B::enumerate, &[v_low.clone()], &[])?)? {
        let w748 = x746;
        let u748 = rt::unpack(&w748, 2)?;
        v_pos = u748[0].clone();
        v_word = u748[1].clone();
        if (!rt::contains(&rt::g(n::G_FEELING_ABOUT_A_THING), &v_word)? && !(rt::eq_str(&v_word, "fed") && rt::eq(&rt::slice(&v_low, &rt::add(&v_pos, &V::Int(1))?, &rt::add(&v_pos, &V::Int(2))?, &V::None)?, &V::list(vec![rt::k(K + 120 /* up */).clone()])))) {
            continue 'l747;
        }
        v_at = rt::add(&v_pos, &V::Int(1))?;
        if (rt::lt(&v_at, &V::int(rt::len(&v_low)?))? && rt::contains(rt::k(K + 121), &rt::index(&v_low, &v_at)?)?) {
            let z749 = V::Int(1);
            rt::iadd(&mut v_at, &z749)?;
        }
        if (rt::ge(&v_at, &V::int(rt::len(&v_low)?))? || !rt::contains(&rt::g(n::G_FEELING_ABOUT), &rt::index(&v_low, &v_at)?)?) {
            continue 'l747;
        }
        v_got = V::list(vec![]);
        'l751: for x750 in rt::iter(&rt::slice(&v_low, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(6))?, &V::None)?)? {
            v_word_after = x750;
            if (rt::contains(&rt::g(n::G_FEELING_ENDS), &v_word_after)? || !rt::truthy(&rt::method(&v_word_after, "isalpha", &[], &[])?)) {
                break 'l751;
            }
            let _ = rt::method(&v_got, "append", &[v_word_after.clone()], &[])?;
        }
        if !rt::truthy(&V::list({ let mut l752: Vec<V> = Vec::new();
        for x753 in rt::iter(&v_got)? {
        let v_word = x753;
        if !!rt::contains(&rt::g(n::G_FEELING_NAMES_NOTHING), &v_word)? { continue; }
        l752.push(v_word.clone());
        }
l752 })) {
            continue 'l747;
        }
        return Ok(v_got.clone());
    }
    return Ok(V::None);
}
static SIG__feeling_occasion: rt::Sig = rt::Sig { name: "_feeling_occasion", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// Every row whose key names keeping a thing somewhere.
pub fn _the_kept_rows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let _ = rt::import_from(crate::knowledge::ID, "entries")?;
    return Ok(V::list({ let mut l754: Vec<V> = Vec::new();
    for x755 in rt::iter(&crate::knowledge::entries(&[])?)? {
    let v_item = x755;
    if !rt::truthy(&self::_key_names(&[rt::g(n::G__KEPT_SOMEWHERE), v_item.clone()])?) { continue; }
    l754.push(v_item.clone());
    }
l754 }));
}
static SIG__the_kept_rows: rt::Sig = rt::Sig { name: "_the_kept_rows", params: &[], positional: 0, vararg: false, kwarg: false };

/// True when the line judges a price and this entry's answer holds no price.
///
/// "is 4 pounds a lot for a chicken" reached the card for the minutes a four-pound bird takes in
/// the oven, because four pounds is also a weight, and "is £4 a lot for a pint of milk" reached
/// the card about what milk does for you. Neither says anything about money, and the question is
/// entirely about money.
pub fn _a_price_judged_is_not_answered_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_found = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_reply = V::Undef;
    let _ = rt::import_from(crate::knowledge::prices::ID, "a_price_is_judged")?;
    v_text = rt::str(&{ let o757 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o757) { o757 } else { { let o756 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o756) { o756 } else { rt::k(K + 1 /*  */).clone() } } } });
    if !rt::truthy(&crate::knowledge::prices::a_price_is_judged(&[v_text.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_reply = rt::b(B::getattr_, &[v_found.clone(), rt::k(K + 122 /* reply */).clone(), V::None], &[])?;
    if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) {
        let r758: Result<(), rt::Exc> = 't758: {
            v_reply = rt::tr!('t758, rt::call(&v_reply.clone(), &[V::dict(rt::Dict::default()), v_understood.clone()], &[]));
            Ok(())
        };
        if let Err(e758) = r758 {
            {
                return Ok(V::Bool(false));
            }
        }
    }
    if rt::is_none(&v_reply) {
        v_reply = rt::k(K + 1 /*  */).clone();
    }
    if rt::truthy(&rt::method(&rt::g(n::G__HOLDS_MONEY), "search", &[rt::str(&v_reply)], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::is_none(&self::_a_range_for_the_thing(&[v_text.clone(), v_understood.clone()])?)));
}
static SIG__a_price_judged_is_not_answered_here: rt::Sig = rt::Sig { name: "_a_price_judged_is_not_answered_here", params: &["understood", "found"], positional: 2, vararg: false, kwarg: false };

/// The thing the conversation is on, from the reading of the line (memory["understood"]).
pub fn _the_thing_the_chat_is_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_ref = V::Undef;
    let mut v_key = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_subject = V::Undef;
    v_understood = if rt::isa(&v_understood, &[B::dict]) { v_understood.clone() } else { V::dict(rt::Dict::default()) };
    v_ref = rt::get(&v_understood, rt::k(K + 43 /* ref */))?;
    if rt::isa(&v_ref, &[B::dict]) {
        'l762: for x761 in rt::iter(rt::k(K + 123))? {
            v_key = x761;
            v_thing = rt::get(&v_ref, &v_key)?;
            if (rt::truthy(&v_thing) && !rt::contains(&rt::g(n::G__POINTS_AT_IT), &rt::lower(&rt::str(&v_thing))?)?) {
                return Ok(rt::str(&v_thing));
            }
        }
    }
    v_subject = rt::get(&v_understood, rt::k(K + 54 /* subject */))?;
    if (rt::truthy(&v_subject) && !rt::contains(&rt::g(n::G__POINTS_AT_IT), &rt::lower(&rt::str(&v_subject))?)?) {
        return Ok(rt::str(&v_subject));
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_thing_the_chat_is_on: rt::Sig = rt::Sig { name: "_the_thing_the_chat_is_on", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The answer the base gives to "how much is <the thing>", when it holds a price.
pub fn _a_range_for_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_question = V::Undef;
    let mut v_entry = V::Undef;
    let mut v_reply = V::Undef;
    v_found = rt::method(&rt::g(n::G__THE_THING_JUDGED), "search", &[rt::method(&rt::strip(&rt::str(&{ let o763 = v_text.clone(); if rt::truthy(&o763) { o763 } else { rt::k(K + 1 /*  */).clone() } }))?, "rstrip", &[rt::k(K + 124 /* ?.! */).clone()], &[])?], &[])?;
    v_said = if rt::truthy(&v_found) { rt::strip(&rt::method(&v_found, "group", &[V::Int(2)], &[])?)? } else { rt::k(K + 1 /*  */).clone() };
    if (rt::contains(&rt::g(n::G__POINTS_AT_IT), &rt::lower(&v_said)?)? || !rt::truthy(&v_said)) {
        v_said = self::_the_thing_the_chat_is_on(&[v_understood.clone()])?;
    }
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_thing = if rt::truthy(&v_found) { rt::method(rt::k(K + 4 /*   */), "join", &[rt::add(&rt::split(&{ let o764 = rt::method(&v_found, "group", &[V::Int(1)], &[])?; if rt::truthy(&o764) { o764 } else { rt::k(K + 125 /* a  */).clone() } })?, &rt::split(&v_said)?)?], &[])? } else { rt::add(rt::k(K + 125 /* a  */), &v_said)? };
    'l766: for x765 in rt::iter(&V::tuple(vec![rt::rem(rt::k(K + 126 /* how much is %s */), &v_thing)?, rt::rem(rt::k(K + 127 /* how much does %s cost */), &v_thing)?]))? {
        v_question = x765;
        v_entry = self::find(&[{ let mut d767 = rt::Dict::default();
rt::dict_put(&mut d767, rt::k(K + 3 /* clean */).clone(), v_question.clone())?;
rt::dict_put(&mut d767, rt::k(K + 13 /* words */).clone(), rt::split(&v_question)?)?;
V::dict(d767) }, V::None, V::None, V::Bool(false)])?;
        v_reply = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 122 /* reply */).clone(), V::None], &[])?;
        if rt::truthy(&rt::b(B::callable, &[v_reply.clone()], &[])?) {
            let r768: Result<(), rt::Exc> = 't768: {
                v_reply = rt::tr!('t768, rt::call(&v_reply.clone(), &[V::dict(rt::Dict::default()), { let mut d770 = rt::Dict::default();
rt::tr!('t768, rt::dict_put(&mut d770, rt::k(K + 3 /* clean */).clone(), v_question.clone()));
rt::tr!('t768, rt::dict_put(&mut d770, rt::k(K + 13 /* words */).clone(), rt::tr!('t768, rt::split(&v_question))));
V::dict(d770) }], &[]));
                Ok(())
            };
            if let Err(e768) = r768 {
                {
                    continue 'l766;
                }
            }
        }
        if (rt::truthy(&v_reply) && rt::truthy(&rt::method(&rt::g(n::G__HOLDS_MONEY), "search", &[rt::str(&v_reply)], &[])?)) {
            return Ok(rt::str(&v_reply));
        }
    }
    return Ok(V::None);
}
static SIG__a_range_for_the_thing: rt::Sig = rt::Sig { name: "_a_range_for_the_thing", params: &["text", "understood"], positional: 2, vararg: false, kwarg: false };

/// The best Entry for this reading of a line, or None when nothing fits.
///
/// understood: memory["understood"], with "clean" and/or "words".
/// entries: an explicit list (tests); by default every domain in bot/knowledge.
/// reject: a callable given an Entry; when it says True the entry is passed over and the next
/// best is returned. An entry whose reply turns a line down ("how long do i cook it for" after
/// mince) should not eat the turn that a lower entry can still answer.
/// use_context: also search the line this one leans on, and only when the line alone reached
/// nothing. Off by default, because a line that finds its own entry must be answered from its
/// own words; the module that has read the conversation turns it on for a follow-up, which
/// names no subject of its own ("How long in the oven?", "And if I stuff it?"), so the words
/// the understanding engine hands on in `leans_on` are searched as well.
///
/// The line is read as it was typed first, and every entry either line can reach is kept. Only
/// when the typed line reaches nothing, and it is a line about somebody the person looks after,
/// is it read again as the ask about that thing: "my daughter has head lice" is a question about
/// head lice, and the comb is the answer - while a line that already has its card ("my baby is
/// teething" is the teething card) is answered by it exactly as before.
pub fn find(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_entries = a[1].clone();
    let mut v_reject = a[2].clone();
    let mut v_use_context = a[3].clone();
    let mut v_kept = V::Undef;
    let mut v_found = V::Undef;
    let mut v_again = V::Undef;
    if (!rt::is_none(&rt::g(n::G__DREAM)) && rt::truthy(&rt::method(&rt::g(n::G__DREAM), "told_as_a_dream", &[{ let o772 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o772) { o772 } else { { let o771 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o771) { o771 } else { rt::k(K + 1 /*  */).clone() } } } }], &[])?)) {
        return Ok(V::None);
    }
    if (rt::is_none(&v_entries) && rt::truthy(&rt::method(&rt::g(n::G__WHERE_I_PUT), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[self::tokens(&[{ let o774 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o774) { o774 } else { { let o773 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o773) { o773 } else { rt::k(K + 1 /*  */).clone() } } } }])?], &[])?], &[])?)) {
        return Ok(V::None);
    }
    if (rt::is_none(&v_entries) && rt::truthy(&rt::method(&rt::g(n::G__WHERE_TO_KEEP), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[self::tokens(&[{ let o776 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o776) { o776 } else { { let o775 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o775) { o775 } else { rt::k(K + 1 /*  */).clone() } } } }])?], &[])?], &[])?)) {
        v_kept = self::_the_best_entry(&[v_understood.clone(), self::_the_kept_rows(&[])?, v_reject.clone(), v_use_context.clone()])?;
        if !rt::is_none(&v_kept) {
            return Ok(v_kept.clone());
        }
    }
    v_found = self::_the_best_entry(&[v_understood.clone(), v_entries.clone(), v_reject.clone(), v_use_context.clone()])?;
    if (!rt::is_none(&v_found) && rt::truthy(&self::_a_price_judged_is_not_answered_here(&[v_understood.clone(), v_found.clone()])?)) {
        return Ok(V::None);
    }
    if !rt::is_none(&v_found) {
        return Ok(v_found.clone());
    }
    'l778: for x777 in rt::iter(&self::_what_is_wrong_with_them(&[v_understood.clone()])?)? {
        v_again = x777;
        v_found = self::_the_best_entry(&[v_again.clone(), v_entries.clone(), v_reject.clone(), v_use_context.clone()])?;
        if !rt::is_none(&v_found) {
            return Ok(v_found.clone());
        }
    }
    'l780: for x779 in rt::iter(&self::_a_thing_that_has_not_gone(&[v_understood.clone()])?)? {
        v_again = x779;
        v_found = self::_the_best_entry(&[v_again.clone(), v_entries.clone(), v_reject.clone(), v_use_context.clone()])?;
        if !rt::is_none(&v_found) {
            return Ok(v_found.clone());
        }
    }
    'l782: for x781 in rt::iter(&self::_without_the_place(&[v_understood.clone()])?)? {
        v_again = x781;
        v_found = self::_the_best_entry(&[v_again.clone(), v_entries.clone(), v_reject.clone(), v_use_context.clone()])?;
        if !rt::is_none(&v_found) {
            return Ok(v_found.clone());
        }
    }
    return Ok(V::None);
}
static SIG_find: rt::Sig = rt::Sig { name: "find", params: &["understood", "entries", "reject", "use_context"], positional: 4, vararg: false, kwarg: false };

/// The same reading with a part of the body the thing sits on taken out, or an empty list.
pub fn _without_the_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_left = V::Undef;
    let mut v_shaped = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_clean = { let o784 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o784) { o784 } else { { let o783 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o783) { o783 } else { rt::k(K + 1 /*  */).clone() } } } };
    v_said = rt::method(&rt::g(n::G__A_PLACE_ON_THEM), "search", &[v_clean.clone()], &[])?;
    if (!rt::truthy(&v_said) || !rt::contains(&rt::g(crate::understanding::lexicon::n::G_BODY_PARTS), &rt::lower(&rt::method(&v_said, "group", &[V::Int(1)], &[])?)?)?) {
        return Ok(V::list(vec![]));
    }
    v_left = rt::method(&rt::add(&rt::slice(&v_clean, &V::None, &rt::method(&v_said, "start", &[], &[])?, &V::None)?, &rt::slice(&v_clean, &rt::method(&v_said, "end", &[], &[])?, &V::None, &V::None)?)?, "strip", &[rt::k(K + 128 /*  ,.;:!? */).clone()], &[])?;
    if rt::lt(&V::int(rt::len(&rt::split(&v_left)?)?), &V::Int(2))? {
        return Ok(V::list(vec![]));
    }
    v_shaped = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w785 = v_left.clone();
    rt::set_index(&v_shaped, rt::k(K + 3 /* clean */), w785)?;
    let w786 = self::tokens(&[v_left.clone()])?;
    rt::set_index(&v_shaped, rt::k(K + 13 /* words */), w786)?;
    return Ok(V::list(vec![v_shaped.clone()]));
}
static SIG__without_the_place: rt::Sig = rt::Sig { name: "_without_the_place", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The same line read as the ask about the thing said not to have gone.
///
/// Only the report is reshaped: the words before "has not gone" are the thing. Two openers are
/// tried for the same reason `_what_is_wrong_with_them` tries two - a card is keyed on one ask
/// and not the other ("a rash that wont go away" finds the rash card, "how do i treat a rash"
/// finds it too, while a bare "the rash" is not an ask).
pub fn _a_thing_that_has_not_gone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_again = V::Undef;
    let mut v_said_so = V::Undef;
    let mut v_shaped = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_clean = { let o788 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o788) { o788 } else { { let o787 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o787) { o787 } else { rt::k(K + 1 /*  */).clone() } } } };
    v_said = rt::method(&rt::g(n::G__NOT_GONE), "search", &[v_clean.clone()], &[])?;
    if !rt::truthy(&v_said) {
        return Ok(V::list(vec![]));
    }
    v_thing = rt::method(&rt::g(n::G__SUBJECT_LEAD), "sub", &[rt::k(K + 1 /*  */).clone(), rt::method(&rt::slice(&v_clean, &V::None, &rt::method(&v_said, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 128 /*  ,.;:!? */).clone()], &[])?], &[])?;
    v_thing = rt::strip(&rt::method(&rt::g(n::G__POSSESSIVE), "sub", &[rt::k(K + 1 /*  */).clone(), v_thing.clone()], &[])?)?;
    if (!rt::truthy(&v_thing) || rt::gt(&V::int(rt::len(&rt::split(&v_thing)?)?), &V::Int(5))?) {
        return Ok(V::list(vec![]));
    }
    v_again = V::list(vec![]);
    'l790: for x789 in rt::iter(&V::tuple(vec![rt::rem(rt::k(K + 129 /* a %s that wont go away */), &v_thing)?, rt::rem(rt::k(K + 130 /* how do i treat %s */), &v_thing)?, rt::rem(rt::k(K + 131 /* %s still there */), &v_thing)?]))? {
        v_said_so = x789;
        v_shaped = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w791 = v_said_so.clone();
        rt::set_index(&v_shaped, rt::k(K + 3 /* clean */), w791)?;
        let w792 = self::tokens(&[v_said_so.clone()])?;
        rt::set_index(&v_shaped, rt::k(K + 13 /* words */), w792)?;
        let _ = rt::method(&v_again, "append", &[v_shaped.clone()], &[])?;
    }
    return Ok(v_again.clone());
}
static SIG__a_thing_that_has_not_gone: rt::Sig = rt::Sig { name: "_a_thing_that_has_not_gone", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The same reading with a carer's line read as the ask about the thing named, or it back.
///
/// "my daughter has head lice", "our baby's got conjunctivitis", "my son caught chickenpox": the
/// child and the having are the shape of the sentence, not what it is about, and no card is keyed
/// on them. A bare "head lice" is not an ask either, so the rest of the line is read as the ask
/// it is - "how do i deal with head lice" - and the words of that ask are ones every card ignores.
/// Two openers are tried, because a card that answers a condition is keyed on the condition and the
/// opener it expects is not the same everywhere ("how do i treat shingles" finds it, "how do i deal
/// with shingles" does not). A blunt "what do i do for <thing>" is not among them: it answered a
/// water infection with the dry-eye card.
pub fn _what_is_wrong_with_them(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_cared = V::Undef;
    let mut v_again = V::Undef;
    let mut v_opener = V::Undef;
    let mut v_said = V::Undef;
    let mut v_shaped = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::list(vec![]));
    }
    v_cared = self::_past_the_carer(&[{ let o794 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o794) { o794 } else { { let o793 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o793) { o793 } else { rt::k(K + 1 /*  */).clone() } } } }])?;
    if !rt::truthy(&v_cared) {
        return Ok(V::list(vec![]));
    }
    v_again = V::list(vec![]);
    'l796: for x795 in rt::iter(rt::k(K + 132))? {
        v_opener = x795;
        v_said = rt::add(&v_opener, &v_cared)?;
        v_shaped = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w797 = v_said.clone();
        rt::set_index(&v_shaped, rt::k(K + 3 /* clean */), w797)?;
        let w798 = self::tokens(&[v_said.clone()])?;
        rt::set_index(&v_shaped, rt::k(K + 13 /* words */), w798)?;
        let _ = rt::method(&v_again, "append", &[v_shaped.clone()], &[])?;
    }
    return Ok(v_again.clone());
}
static SIG__what_is_wrong_with_them: rt::Sig = rt::Sig { name: "_what_is_wrong_with_them", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The same reading with the words of the thing the line rules out taken out.
///
/// "for a holiday not a house" is read as "for a holiday": the house-left-empty card opens on
/// "house" and closes on "holiday", and the person had just said it was not a house. Only the
/// reading a card is chosen from loses the words; the line itself is untouched, so every other
/// module is still told what they said.
pub fn _without_the_ruled_out(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_gone = V::Undef;
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_left = V::Undef;
    let mut v_word = V::Undef;
    let mut v_key = V::Undef;
    let mut v_read = V::Undef;
    v_gone = V::list({ let mut l799: Vec<V> = Vec::new();
    for x800 in rt::iter(&{ let o801 = rt::get(&v_understood, rt::k(K + 133 /* ruled_out */))?; if rt::truthy(&o801) { o801 } else { V::list(vec![]) } })? {
    let v_word = x800;
    if !rt::truthy(&rt::strip(&rt::str(&v_word))?) { continue; }
    l799.push(rt::lower(&rt::strip(&rt::str(&v_word))?)?);
    }
l799 });
    if !rt::truthy(&v_gone) {
        return Ok(v_understood.clone());
    }
    v_clean = { let o802 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o802) { o802 } else { rt::k(K + 1 /*  */).clone() } };
    v_words = rt::get(&v_understood, rt::k(K + 13 /* words */))?;
    if (!rt::isa(&v_words, &[B::list]) || !rt::truthy(&v_words)) {
        v_words = self::tokens(&[v_clean.clone()])?;
    }
    v_wanted = rt::b(B::list, &[v_gone.clone()], &[])?;
    v_left = V::list(vec![]);
    'l804: for x803 in rt::iter(&v_words)? {
        v_word = x803;
        v_key = if rt::isa(&v_word, &[B::str]) { rt::lower(&v_word)? } else { rt::k(K + 1 /*  */).clone() };
        if (rt::truthy(&v_key) && rt::contains(&v_wanted, &v_key)?) {
            let _ = rt::method(&v_wanted, "remove", &[v_key.clone()], &[])?;
            continue 'l804;
        }
        let _ = rt::method(&v_left, "append", &[v_word.clone()], &[])?;
    }
    if !rt::truthy(&V::list({ let mut l805: Vec<V> = Vec::new();
    for x806 in rt::iter(&v_left)? {
    let v_word = x806;
    if !rt::is_none(&rt::get(&rt::g(n::G__OF_THE_RULE_OUT), &rt::lower(&rt::str(&v_word))?)?) { continue; }
    l805.push(v_word.clone());
    }
l805 })) {
        return Ok(v_understood.clone());
    }
    v_read = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w807 = v_left.clone();
    rt::set_index(&v_read, rt::k(K + 13 /* words */), w807)?;
    let w810 = rt::join(rt::k(K + 4 /*   */), { let mut l808: Vec<V> = Vec::new();
    for x809 in rt::iter(&v_left)? {
    let v_word = x809;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l808.push(v_word.clone());
    }
l808 })?;
    rt::set_index(&v_read, rt::k(K + 3 /* clean */), w810)?;
    return Ok(v_read.clone());
}
static SIG__without_the_ruled_out: rt::Sig = rt::Sig { name: "_without_the_ruled_out", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says how hot it is in degrees.
///
/// The reading keeps the numbers the line names with the words they were written with, so "35
/// degrees" is a measure of heat and "a 2:1 degree" is not. The same word, read from what sits in
/// front of it.
pub fn _the_degrees_are_a_temperature(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_numbers = V::Undef;
    let mut v_said = V::Undef;
    let mut v_number = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_numbers = rt::get(&v_understood, rt::k(K + 134 /* numbers */))?;
    if (!rt::isa(&v_numbers, &[B::list]) || !rt::truthy(&v_numbers)) {
        return Ok(V::Bool(false));
    }
    v_said = V::list(vec![]);
    'l812: for x811 in rt::iter(&v_numbers)? {
        v_number = x811;
        if rt::isa(&v_number, &[B::dict]) {
            let _ = rt::method(&v_said, "extend", &[rt::split(&rt::lower(&rt::str(&{ let o813 = rt::get(&v_number, rt::k(K + 2 /* text */))?; if rt::truthy(&o813) { o813 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
        }
    }
    v_words = rt::get(&v_understood, rt::k(K + 47 /* norm */))?;
    if rt::isa(&v_words, &[B::list]) {
        let _ = rt::method(&v_said, "extend", &[rt::generator({ let mut l814: Vec<V> = Vec::new();
        for x815 in rt::iter(&v_words)? {
        let v_word = x815;
        l814.push(rt::lower(&rt::str(&v_word))?);
        }
l814 })], &[])?;
    }
    'l817: for x816 in rt::iter(&v_said)? {
        v_word = x816;
        if rt::contains(&v_word, rt::k(K + 135 /* degree */))? {
            return Ok(V::Bool(true));
        }
        if { let mut r818 = false;
        'g818: for x819 in rt::iter(rt::k(K + 136))? {
        let v_sign = x819;
        if rt::contains(&v_word, &v_sign)? { r818 = true; break 'g818; }
        }
r818 } {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_degrees_are_a_temperature: rt::Sig = rt::Sig { name: "_the_degrees_are_a_temperature", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// Whether this card answers a degree you study for, which a 35-degree day is not.
pub fn _answers_a_qualification(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_key = V::Undef;
    v_key = self::_key_words(&[v_item.clone()])?;
    if !rt::meets(&v_key, &rt::g(n::G__THE_DEGREE_WORDS))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&v_key, &rt::sub(&rt::g(n::G__THE_HEAT_OF_THE_DAY), &rt::g(n::G__THE_DEGREE_WORDS))?)?));
}
static SIG__answers_a_qualification: rt::Sig = rt::Sig { name: "_answers_a_qualification", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// Whether the line says the person themselves is cold or shivering.
///
/// "the office is cold and i keep shivering" is about the office, and the shivering is the person
/// in it: both cards answer something the line asked, so the place does not take it from them.
pub fn _the_person_says_they_are_cold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    'l821: for x820 in rt::iter(&rt::b(B::enumerate, &[v_typed.clone()], &[])?)? {
        let w822 = x820;
        let u822 = rt::unpack(&w822, 2)?;
        v_at = u822[0].clone();
        v_word = u822[1].clone();
        if (!rt::contains(&rt::g(n::G__HOW_A_PERSON_IS_COLD), &v_word)? && !rt::contains(&rt::g(n::G__COLD_WORDS), &v_word)?) {
            continue 'l821;
        }
        'l824: for x823 in rt::iter(&rt::slice(&v_typed, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(4))?], &[])?, &v_at, &V::None)?)? {
            v_before = x823;
            if (rt::contains(&rt::g(n::G__SAYS_OF_THEMSELVES), &v_before)? || rt::contains(rt::k(K + 137), &v_before)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__the_person_says_they_are_cold: rt::Sig = rt::Sig { name: "_the_person_says_they_are_cold", params: &["typed"], positional: 1, vararg: false, kwarg: false };

/// The place the line predicates the cold of, or None.
///
/// "the flat is freezing and the heating is on, why is it so cold" is about the flat: the cold is
/// said of the place, so a card about a person who feels the cold is not the answer to it. Only a
/// cold said of the place counts, because "im always cold and my flat is freezing" says both.
pub fn _the_place_the_line_says_is_cold(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_next_word = V::Undef;
    'l826: for x825 in rt::iter(&rt::b(B::enumerate, &[v_typed.clone()], &[])?)? {
        let w827 = x825;
        let u827 = rt::unpack(&w827, 2)?;
        v_at = u827[0].clone();
        v_word = u827[1].clone();
        if !rt::contains(&rt::g(n::G__PLACES_PEOPLE_LIVE_IN), &v_word)? {
            continue 'l826;
        }
        'l829: for x828 in rt::iter(&rt::slice(&v_typed, &rt::add(&v_at, &V::Int(1))?, &rt::add(&v_at, &V::Int(4))?, &V::None)?)? {
            v_next_word = x828;
            if rt::contains(&rt::g(n::G__COLD_WORDS), &v_next_word)? {
                return Ok(v_word.clone());
            }
            if !rt::contains(&rt::g(n::G__BETWEEN_A_PLACE_AND_ITS_COLD), &v_next_word)? {
                break 'l829;
            }
        }
    }
    return Ok(V::None);
}
static SIG__the_place_the_line_says_is_cold: rt::Sig = rt::Sig { name: "_the_place_the_line_says_is_cold", params: &["typed"], positional: 1, vararg: false, kwarg: false };

/// Whether this card answers how cold a person feels rather than how cold a place is.
pub fn _answers_the_cold_of_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_key = V::Undef;
    if !rt::contains(&rt::g(n::G_FEELING_DOMAINS), &rt::getattr(&v_item, "domain")?)? {
        return Ok(V::Bool(false));
    }
    v_key = self::_key_words(&[v_item.clone()])?;
    if !rt::meets(&v_key, &rt::g(n::G__COLD_WORDS))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::is_none(&v_place) || !rt::contains(&v_key, &v_place)?)));
}
static SIG__answers_the_cold_of_a_person: rt::Sig = rt::Sig { name: "_answers_the_cold_of_a_person", params: &["item", "place"], positional: 2, vararg: false, kwarg: false };

/// Whether this card is about the place itself being cold, which is what the line asks.
pub fn _answers_the_cold_of_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_place = a[1].clone();
    let mut v_key = V::Undef;
    if rt::truthy(&self::_answers_the_cold_of_a_person(&[v_item.clone(), v_place.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_key = self::_key_words(&[v_item.clone()])?;
    return Ok(V::Bool((rt::contains(&v_key, &v_place)? && rt::meets(&v_key, &rt::g(n::G__COLD_WORDS))?)));
}
static SIG__answers_the_cold_of_a_place: rt::Sig = rt::Sig { name: "_answers_the_cold_of_a_place", params: &["item", "place"], positional: 2, vararg: false, kwarg: false };

/// The place's own card before a card about a person, when the line says the place is cold.
///
/// "the flat is freezing and the heating is on, why is it so cold" reached the card about lifting a
/// low mood - "flat" and "why" are its words - and the flat's own answer, warm the room you are
/// sitting in, ranks under it. A card for the place is only put first when one reached the line;
/// nothing is dropped, so a line that says only how cold the person is keeps its card.
pub fn _the_card_for_the_place_first(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_place = a[0].clone();
    let mut v_reached = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_row = V::Undef;
    if !rt::truthy(&v_reached) {
        return Ok(v_reached.clone());
    }
    'l831: for x830 in rt::iter(&rt::b(B::enumerate, &[v_reached.clone()], &[])?)? {
        let w832 = x830;
        let u832 = rt::unpack(&w832, 2)?;
        v_at = u832[0].clone();
        v_row = u832[1].clone();
        if (rt::truthy(&v_at) && rt::truthy(&self::_answers_the_cold_of_a_place(&[rt::index(&v_row, &V::Int(5))?, v_place.clone()])?)) {
            return Ok(rt::add(&rt::add(&V::list(vec![v_row.clone()]), &rt::slice(&v_reached, &V::None, &v_at, &V::None)?)?, &rt::slice(&v_reached, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?)?);
        }
    }
    return Ok(v_reached.clone());
}
static SIG__the_card_for_the_place_first: rt::Sig = rt::Sig { name: "_the_card_for_the_place_first", params: &["place", "reached"], positional: 2, vararg: false, kwarg: false };

/// The reading cut down to the ask clause: what the setting said does not come with it.
///
/// The ask is read from a copy of the line's reading, and a copy carries what the clause before
/// it said. "my mum is 80 next week and we want a cake, what should i bake" kept the 80 in it,
/// and after the Italy wedding line a ferry question kept the 35 degrees: a money card, a date
/// card and a degree card can each win on a figure the ask never had. So the copy holds the
/// ask's own words and only the numbers, the things and the subject written inside them.
pub fn _the_ask_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_ask = a[1].clone();
    let mut v_asked = V::Undef;
    let mut v_said = V::Undef;
    let mut v_numbers = V::Undef;
    let mut v_number = V::Undef;
    let mut v_written = V::Undef;
    let mut v_key = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_text = V::Undef;
    let mut v_subject = V::Undef;
    v_asked = rt::b(B::dict, &[v_understood.clone()], &[])?;
    v_said = V::set({ let mut t833 = rt::Set::default();
    for x834 in rt::iter(&v_ask)? {
    let v_word = x834;
    let y833 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t833, y833)?;
    }
t833 });
    let w835 = rt::method(rt::k(K + 4 /*   */), "join", &[v_ask.clone()], &[])?;
    rt::set_index(&v_asked, rt::k(K + 3 /* clean */), w835)?;
    let w836 = rt::b(B::list, &[v_ask.clone()], &[])?;
    rt::set_index(&v_asked, rt::k(K + 13 /* words */), w836)?;
    let w837 = rt::b(B::list, &[v_ask.clone()], &[])?;
    rt::set_index(&v_asked, rt::k(K + 47 /* norm */), w837)?;
    v_numbers = V::list(vec![]);
    'l840: for x838 in rt::iter(&{ let o839 = rt::get(&v_understood, rt::k(K + 134 /* numbers */))?; if rt::truthy(&o839) { o839 } else { rt::k(K + 8).clone() } })? {
        v_number = x838;
        if !rt::isa(&v_number, &[B::dict]) {
            continue 'l840;
        }
        v_written = rt::split(&rt::lower(&rt::str(&{ let o841 = rt::get(&v_number, rt::k(K + 2 /* text */))?; if rt::truthy(&o841) { o841 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
        if (rt::meets(&rt::b(B::set, &[v_written.clone()], &[])?, &v_said)? || rt::contains(&v_said, &rt::str(&rt::get(&v_number, rt::k(K + 138 /* value */))?))?) {
            let _ = rt::method(&v_numbers, "append", &[v_number.clone()], &[])?;
        }
    }
    let w842 = v_numbers.clone();
    rt::set_index(&v_asked, rt::k(K + 134 /* numbers */), w842)?;
    'l844: for x843 in rt::iter(rt::k(K + 139))? {
        v_key = x843;
        v_kept = V::list(vec![]);
        'l847: for x845 in rt::iter(&{ let o846 = rt::get(&v_understood, &v_key)?; if rt::truthy(&o846) { o846 } else { rt::k(K + 8).clone() } })? {
            v_thing = x845;
            v_text = if rt::isa(&v_thing, &[B::dict]) { rt::get(&v_thing, rt::k(K + 2 /* text */))? } else { v_thing.clone() };
            if (rt::isa(&v_text, &[B::str]) && rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&v_text)?)?], &[])?, &v_said)?) {
                let _ = rt::method(&v_kept, "append", &[v_thing.clone()], &[])?;
            }
        }
        if rt::contains(&v_understood, &v_key)? {
            let w848 = v_kept.clone();
            rt::set_index(&v_asked, &v_key, w848)?;
        }
    }
    v_subject = rt::get(&v_understood, rt::k(K + 54 /* subject */))?;
    let w849 = if (rt::isa(&v_subject, &[B::str]) && rt::contains(&v_said, &rt::lower(&v_subject)?)?) { v_subject.clone() } else { V::None };
    rt::set_index(&v_asked, rt::k(K + 54 /* subject */), w849)?;
    return Ok(v_asked.clone());
}
static SIG__the_ask_reading: rt::Sig = rt::Sig { name: "_the_ask_reading", params: &["understood", "ask"], positional: 2, vararg: false, kwarg: false };

/// The ask clause's words when the line says the setting first and asks second, or None.
///
/// "wedding in italy and 35 degrees, what do i wear", "my mum is 80 next week and we want a cake,
/// what should i bake", "playing five a side sunday, what should i eat before": the words before
/// the ask say where and when, and the ask is what the person wants answered. The understanding
/// engine has already cut the line at its clauses and hands the ask over in `focus`, so this is
/// the ask alone - and None when the line is one clause, or when its ask is the whole line.
pub fn _the_ask_on_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_focus = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_line = V::Undef;
    let mut v_tail = V::Undef;
    v_focus = rt::get(&v_understood, rt::k(K + 140 /* focus */))?;
    v_clauses = rt::get(&v_understood, rt::k(K + 141 /* clauses */))?;
    if (!rt::isa(&v_focus, &[B::list]) || !rt::isa(&v_clauses, &[B::list]) || rt::lt(&V::int(rt::len(&v_clauses)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    v_ask = V::list({ let mut l850: Vec<V> = Vec::new();
    for x851 in rt::iter(&v_focus)? {
    let v_word = x851;
    if !(rt::isa(&v_word, &[B::str]) && rt::truthy(&rt::strip(&v_word)?)) { continue; }
    l850.push(rt::str(&v_word));
    }
l850 });
    if rt::lt(&V::int(rt::len(&v_ask)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_whole = { let o852 = rt::get(&v_understood, rt::k(K + 47 /* norm */))?; if rt::truthy(&o852) { o852 } else { rt::get(&v_understood, rt::k(K + 13 /* words */))? } };
    if !rt::isa(&v_whole, &[B::list]) {
        return Ok(V::None);
    }
    v_line = V::list({ let mut l853: Vec<V> = Vec::new();
    for x854 in rt::iter(&v_whole)? {
    let v_word = x854;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l853.push(rt::lower(&rt::str(&v_word))?);
    }
l853 });
    v_tail = V::list({ let mut l855: Vec<V> = Vec::new();
    for x856 in rt::iter(&v_ask)? {
    let v_word = x856;
    l855.push(rt::lower(&v_word)?);
    }
l855 });
    if (rt::ge(&V::int(rt::len(&v_tail)?), &V::int(rt::len(&v_line)?))? || !rt::eq(&rt::slice(&v_line, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None, &V::None)?, &v_tail)) {
        return Ok(V::None);
    }
    if !rt::contains(&rt::g(n::G__THE_WH_WORDS), &rt::index(&v_tail, &V::Int(0))?)? {
        return Ok(V::None);
    }
    return Ok(v_ask.clone());
}
static SIG__the_ask_on_its_own: rt::Sig = rt::Sig { name: "_the_ask_on_its_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The best Entry for this reading of a line, or None when nothing fits.
pub fn _the_best_entry(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_entries = a[1].clone();
    let mut v_reject = a[2].clone();
    let mut v_use_context = a[3].clone();
    let mut v_clean = V::Undef;
    let mut v_words = V::Undef;
    let mut v_past = V::Undef;
    let mut v_left = V::Undef;
    let mut v_intensifier = V::Undef;
    let mut v_going = V::Undef;
    let mut v_word = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_key = V::Undef;
    let mut v_stem = V::Undef;
    let mut v_hit = V::Undef;
    let mut v_background = V::Undef;
    let mut v_drop = V::Undef;
    let mut v_occasion = V::Undef;
    let mut v_seen_in = V::Undef;
    let mut v_known_words = V::Undef;
    let mut v__ = V::Undef;
    let mut v_here = V::Undef;
    let mut v_gone = V::Undef;
    let mut v_kept_words = V::Undef;
    let mut v_original = V::Undef;
    let mut v_stripped = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_by_domain = V::Undef;
    let mut v_every = V::Undef;
    let mut v_known = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_wrapped = V::Undef;
    let mut v_whole = V::Undef;
    let mut v_item = V::Undef;
    let mut v_filler = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_ask = V::Undef;
    let mut v_asked_for = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_found = V::Undef;
    let mut v_described = V::Undef;
    let mut v_pointed = V::Undef;
    let mut v_better = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_understood = self::_without_the_ruled_out(&[v_understood.clone()])?;
    v_clean = { let o857 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o857) { o857 } else { rt::k(K + 1 /*  */).clone() } };
    v_words = rt::get(&v_understood, rt::k(K + 13 /* words */))?;
    if (!rt::isa(&v_words, &[B::list]) || { let mut r858 = false;
    'g858: for x859 in rt::iter(&rt::g(n::G__CURLY_ANY))? {
    let v_ch = x859;
    if rt::contains(&v_clean, &v_ch)? { r858 = true; break 'g858; }
    }
r858 }) {
        v_words = self::tokens(&[v_clean.clone()])?;
    }
    v_past = self::_past_a_handoff(&[v_clean.clone()])?;
    if rt::truthy(&v_past) {
        v_words = self::tokens(&[v_past.clone()])?;
    }
    v_left = rt::get(&v_understood, rt::k(K + 142 /* intensifier_left */))?;
    v_intensifier = if rt::is_none(&v_left) { rt::get(&v_understood, rt::k(K + 143 /* intensifier */))? } else { v_left.clone() };
    if (rt::isa(&v_intensifier, &[B::list]) && rt::truthy(&v_intensifier)) {
        v_going = V::dict(rt::Dict::default());
        'l862: for x861 in rt::iter(&v_intensifier)? {
            v_word = x861;
            if rt::isa(&v_word, &[B::str]) {
                let w863 = rt::add(&rt::method(&v_going, "get", &[rt::lower(&v_word)?, V::Int(0)], &[])?, &V::Int(1))?;
                rt::set_index(&v_going, &rt::lower(&v_word)?, w863)?;
            }
        }
        v_kept = V::list(vec![]);
        'l865: for x864 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
            v_word = x864;
            v_key = if rt::isa(&v_word, &[B::str]) { rt::lower(&v_word)? } else { rt::k(K + 1 /*  */).clone() };
            v_stem = self::_without_possessive(&[v_key.clone()])?;
            v_hit = if rt::truthy(&rt::get(&v_going, &v_key)?) { v_key.clone() } else { if rt::truthy(&rt::get(&v_going, &v_stem)?) { v_stem.clone() } else { rt::k(K + 1 /*  */).clone() } };
            if rt::truthy(&v_hit) {
                let mut y866 = rt::index(&v_going, &v_hit)?;
                let z866 = V::Int(1);
                rt::isub(&mut y866, &z866)?;
                let w867 = y866;
                rt::set_index(&v_going, &v_hit, w867)?;
                continue 'l865;
            }
            let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
        }
        v_words = rt::slice(&v_kept, &V::None, &V::None, &V::Int(-1))?;
    }
    v_background = rt::get(&v_understood, rt::k(K + 144 /* background */))?;
    if (rt::isa(&v_background, &[B::list]) && rt::truthy(&v_background) && !rt::truthy(&rt::get(&v_understood, rt::k(K + 145 /* topic_own */))?)) {
        v_drop = V::dict(rt::Dict::default());
        'l870: for x869 in rt::iter(&v_background)? {
            v_word = x869;
            if rt::isa(&v_word, &[B::str]) {
                let w871 = rt::add(&rt::method(&v_drop, "get", &[rt::lower(&v_word)?, V::Int(0)], &[])?, &V::Int(1))?;
                rt::set_index(&v_drop, &rt::lower(&v_word)?, w871)?;
            }
        }
        v_kept = V::list(vec![]);
        'l873: for x872 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
            v_word = x872;
            v_key = if rt::isa(&v_word, &[B::str]) { rt::lower(&v_word)? } else { rt::k(K + 1 /*  */).clone() };
            if rt::truthy(&rt::get(&v_drop, &v_key)?) {
                let mut y874 = rt::index(&v_drop, &v_key)?;
                let z874 = V::Int(1);
                rt::isub(&mut y874, &z874)?;
                let w875 = y874;
                rt::set_index(&v_drop, &v_key, w875)?;
                continue 'l873;
            }
            let _ = rt::method(&v_kept, "append", &[v_word.clone()], &[])?;
        }
        v_words = rt::slice(&v_kept, &V::None, &V::None, &V::Int(-1))?;
    }
    if rt::eq_str(&rt::get(&v_understood, rt::k(K + 67 /* kind */))?, "empty") {
        return Ok(V::None);
    }
    v_occasion = self::_feeling_occasion(&[v_words.clone()])?;
    if (rt::truthy(&v_occasion) && !rt::truthy(&rt::get(&v_understood, rt::k(K + 41 /* asks */))?) && !rt::eq_str(&rt::get(&v_understood, rt::k(K + 148 /* topic */))?, "pets") && !rt::truthy(&self::_names_a_fault(&[v_occasion.clone()])?) && !rt::truthy(&self::_speaker_is_feeling(&[v_words.clone()])?) && !rt::truthy(&self::_names_a_feared_thing(&[v_occasion.clone()])?)) {
        if rt::is_none(&v_entries) {
            let _ = rt::import_from(crate::knowledge::ID, "entries")?;
            v_entries = crate::knowledge::entries(&[])?;
        }
        let w876 = self::_vocabulary(&[v_entries.clone()])?;
        let u876 = rt::unpack(&w876, 3)?;
        v_seen_in = u876[0].clone();
        v_known_words = u876[1].clone();
        v__ = u876[2].clone();
        v_here = self::_best(&[v_understood.clone(), v_words.clone(), v_clean.clone(), V::list({ let mut l877: Vec<V> = Vec::new();
        for x878 in rt::iter(&v_words)? {
        let v_word = x878;
        l877.push(self::_forms(&[v_word.clone()])?);
        }
l877 }), V::list({ let mut l879: Vec<V> = Vec::new();
        for x880 in rt::iter(&v_words)? {
        let v_word = x880;
        if !rt::isa(&v_word, &[B::str]) { continue; }
        l879.push(rt::lower(&v_word)?);
        }
l879 }), v_entries.clone(), v_seen_in.clone(), v_known_words.clone(), v_reject.clone(), V::Bool(false)])?;
        if (rt::is_none(&v_here) || !rt::contains(&rt::g(n::G_FEELING_DOMAINS), &rt::getattr(&v_here, "domain")?)?) {
            v_gone = V::dict(rt::Dict::default());
            'l883: for x882 in rt::iter(&v_occasion)? {
                v_word = x882;
                let w884 = rt::add(&rt::method(&v_gone, "get", &[v_word.clone(), V::Int(0)], &[])?, &V::Int(1))?;
                rt::set_index(&v_gone, &v_word, w884)?;
            }
            v_kept_words = V::list(vec![]);
            'l886: for x885 in rt::iter(&rt::b(B::reversed, &[v_words.clone()], &[])?)? {
                v_word = x885;
                v_key = if rt::isa(&v_word, &[B::str]) { rt::lower(&v_word)? } else { rt::k(K + 1 /*  */).clone() };
                if rt::truthy(&rt::get(&v_gone, &v_key)?) {
                    let mut y887 = rt::index(&v_gone, &v_key)?;
                    let z887 = V::Int(1);
                    rt::isub(&mut y887, &z887)?;
                    let w888 = y887;
                    rt::set_index(&v_gone, &v_key, w888)?;
                    continue 'l886;
                }
                let _ = rt::method(&v_kept_words, "append", &[v_word.clone()], &[])?;
            }
            v_words = rt::slice(&v_kept_words, &V::None, &V::None, &V::Int(-1))?;
        }
    }
    v_original = v_words.clone();
    v_stripped = V::Bool(false);
    if rt::contains(&V::list({ let mut l889: Vec<V> = Vec::new();
    for x890 in rt::iter(&v_words)? {
    let v_word = x890;
    l889.push(rt::lower(&rt::str(&v_word))?);
    }
l889 }), rt::k(K + 91 /* dead */))? {
        v_words = self::_without_a_dead_that_only_means_very(&[v_words.clone()])?;
        v_stripped = V::Bool(!rt::eq(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_original)?)));
    }
    if rt::contains(&V::list({ let mut l891: Vec<V> = Vec::new();
    for x892 in rt::iter(&v_words)? {
    let v_word = x892;
    l891.push(rt::lower(&rt::str(&v_word))?);
    }
l891 }), rt::k(K + 92 /* cooking */))? {
        v_words = self::_without_a_cooking_that_is_a_name(&[v_words.clone()])?;
        v_stripped = { let o893 = v_stripped.clone(); if rt::truthy(&o893) { o893 } else { V::Bool(!rt::eq(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_original)?))) } };
    }
    v_words = self::_with_the_child_by_place(&[v_words.clone(), v_clean.clone()])?;
    if rt::truthy(&self::a_colour_is_worn(&[v_understood.clone()])?) {
        v_words = rt::add(&V::list({ let mut l894: Vec<V> = Vec::new();
        for x895 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let u896 = rt::unpack(&x895, 2)?;
        let v_index = u896[0].clone();
        let v_word = u896[1].clone();
        if !!(rt::isa(&v_word, &[B::str]) && rt::contains(&rt::g(n::G_COLOUR_ASKED_WORDS), &rt::lower(&v_word)?)? && !rt::truthy(&self::_a_dress_code(&[v_words.clone(), v_index.clone()])?)) { continue; }
        l894.push(v_word.clone());
        }
l894 }), &V::list(vec![rt::k(K + 149 /* wear */).clone()]))?;
    }
    v_forms = V::list({ let mut l897: Vec<V> = Vec::new();
    for x898 in rt::iter(&v_words)? {
    let v_w = x898;
    l897.push(self::_forms(&[v_w.clone()])?);
    }
l897 });
    if rt::is_none(&v_entries) {
        let _ = rt::import_from(crate::knowledge::ID, "entries")?;
        v_entries = crate::knowledge::entries(&[])?;
    }
    let w899 = self::_vocabulary(&[v_entries.clone()])?;
    let u899 = rt::unpack(&w899, 3)?;
    v_by_domain = u899[0].clone();
    v_every = u899[1].clone();
    v_known = u899[2].clone();
    v_typed = V::list({ let mut l900: Vec<V> = Vec::new();
    for x901 in rt::iter(&v_words)? {
    let v_word = x901;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l900.push(rt::lower(&v_word)?);
    }
l900 });
    if rt::truthy(&self::about_the_chat(&[{ let o902 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o902) { o902 } else { v_clean.clone() } }])?) {
        return Ok(V::None);
    }
    let _ = self::_read_typos(&[v_typed.clone(), v_forms.clone(), v_every.clone(), v_known.clone()])?;
    let _ = self::_read_a_thing_had(&[V::list({ let mut l903: Vec<V> = Vec::new();
    for x904 in rt::iter(&v_words)? {
    let v_word = x904;
    l903.push(rt::lower(&rt::str(&v_word))?);
    }
l903 }), v_forms.clone()])?;
    v_wrapped = self::_wrapped_subject(&[v_clean.clone(), rt::get(&v_understood, rt::k(K + 109 /* norm_text */))?])?;
    v_whole = self::_best(&[v_understood.clone(), v_words.clone(), v_clean.clone(), v_forms.clone(), v_typed.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), V::Bool(false)])?;
    v_whole = self::_the_answer_the_colour_dragged_in(&[v_whole.clone(), v_understood.clone(), v_words.clone(), v_clean.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone()])?;
    if rt::truthy(&self::a_colour_is_worn(&[v_understood.clone()])?) {
        v_whole = self::_the_card_for_the_occasion_asked(&[v_whole.clone(), v_understood.clone(), v_words.clone(), v_clean.clone(), v_forms.clone(), v_typed.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone()])?;
    }
    v_item = V::None;
    if rt::truthy(&v_wrapped) {
        v_item = self::_the_ask_it_wraps(&[v_understood.clone(), v_wrapped.clone(), v_whole.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone()])?;
    }
    if rt::is_none(&v_item) {
        v_item = v_whole.clone();
    }
    v_filler = rt::method(&rt::g(n::G__FILLER), "intersection", &[v_typed.clone()], &[])?;
    v_kept = if rt::truthy(&v_filler) { V::list({ let mut l905: Vec<V> = Vec::new();
    for x906 in rt::iter(&v_words)? {
    let v_word = x906;
    if !!rt::contains(&rt::g(n::G__FILLER), &rt::lower(&rt::str(&v_word))?)? { continue; }
    l905.push(v_word.clone());
    }
l905 }) } else { V::list(vec![]) };
    v_bare = V::None;
    if rt::truthy(&v_filler) {
        v_bare = rt::b(B::dict, &[v_understood.clone()], &[])?;
        let w909 = rt::join(rt::k(K + 4 /*   */), { let mut l907: Vec<V> = Vec::new();
        for x908 in rt::iter(&v_kept)? {
        let v_word = x908;
        l907.push(rt::str(&v_word));
        }
l907 })?;
        rt::set_index(&v_bare, rt::k(K + 3 /* clean */), w909)?;
    }
    if (rt::is_none(&v_item) && !rt::is_none(&v_bare)) {
        v_item = self::_best(&[v_bare.clone(), v_kept.clone(), rt::index(&v_bare, rt::k(K + 3 /* clean */))?, V::list({ let mut l910: Vec<V> = Vec::new();
        for x911 in rt::iter(&v_kept)? {
        let v_word = x911;
        l910.push(self::_forms(&[v_word.clone()])?);
        }
l910 }), V::list({ let mut l912: Vec<V> = Vec::new();
        for x913 in rt::iter(&v_kept)? {
        let v_word = x913;
        if !rt::isa(&v_word, &[B::str]) { continue; }
        l912.push(rt::lower(&v_word)?);
        }
l912 }), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), V::Bool(false)])?;
    }
    v_ask = self::_the_ask_on_its_own(&[v_understood.clone()])?;
    if rt::truthy(&v_ask) {
        v_asked_for = rt::sub(&V::set({ let mut t914 = rt::Set::default();
        for x915 in rt::iter(&v_ask)? {
        let v_word = x915;
        let y914 = rt::lower(&v_word)?;
        rt::set_put(&mut t914, y914)?;
        }
t914 }), &rt::g(n::G__ASK_FRAME))?;
        if (rt::is_none(&v_item) || !rt::meets(&v_asked_for, &self::_key_words(&[v_item.clone()])?)?) {
            v_asked = self::_the_ask_reading(&[v_understood.clone(), v_ask.clone()])?;
            v_found = self::_best(&[v_asked.clone(), v_ask.clone(), rt::index(&v_asked, rt::k(K + 3 /* clean */))?, V::list({ let mut l916: Vec<V> = Vec::new();
            for x917 in rt::iter(&v_ask)? {
            let v_word = x917;
            l916.push(self::_forms(&[v_word.clone()])?);
            }
l916 }), V::list({ let mut l918: Vec<V> = Vec::new();
            for x919 in rt::iter(&v_ask)? {
            let v_word = x919;
            l918.push(rt::lower(&v_word)?);
            }
l918 }), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), V::Bool(false)])?;
            if !rt::is_none(&v_found) {
                v_item = v_found.clone();
            }
        }
    }
    if (rt::is_none(&v_item) && rt::truthy(&v_stripped)) {
        v_item = self::_best(&[v_understood.clone(), v_original.clone(), v_clean.clone(), V::list({ let mut l920: Vec<V> = Vec::new();
        for x921 in rt::iter(&v_original)? {
        let v_word = x921;
        l920.push(self::_forms(&[v_word.clone()])?);
        }
l920 }), V::list({ let mut l922: Vec<V> = Vec::new();
        for x923 in rt::iter(&v_original)? {
        let v_word = x923;
        if !rt::isa(&v_word, &[B::str]) { continue; }
        l922.push(rt::lower(&v_word)?);
        }
l922 }), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), V::Bool(false)])?;
    }
    if rt::is_none(&v_item) {
        v_described = rt::b(B::list, &[v_forms.clone()], &[])?;
        if rt::truthy(&self::_read_the_adjective(&[v_typed.clone(), v_described.clone(), v_every.clone()])?) {
            v_item = self::_best(&[v_understood.clone(), v_words.clone(), v_clean.clone(), v_described.clone(), v_typed.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), V::Bool(false)])?;
        }
    }
    if (rt::is_none(&v_item) && rt::truthy(&v_use_context) && rt::truthy(&rt::get(&v_understood, rt::k(K + 12 /* leans_on */))?) && rt::truthy(&self::leans_on_a_subject(&[v_understood.clone()])?)) {
        v_item = self::_following_on(&[v_understood.clone(), v_entries.clone(), v_forms.clone(), v_typed.clone(), v_by_domain.clone(), v_every.clone(), v_known.clone(), v_reject.clone()])?;
        if (rt::is_none(&v_item) && !rt::is_none(&v_bare)) {
            v_item = self::_following_on(&[v_understood.clone(), v_entries.clone(), V::list({ let mut l924: Vec<V> = Vec::new();
            for x925 in rt::iter(&v_kept)? {
            let v_word = x925;
            l924.push(self::_forms(&[v_word.clone()])?);
            }
l924 }), V::list({ let mut l926: Vec<V> = Vec::new();
            for x927 in rt::iter(&v_kept)? {
            let v_word = x927;
            if !rt::isa(&v_word, &[B::str]) { continue; }
            l926.push(rt::lower(&v_word)?);
            }
l926 }), v_by_domain.clone(), v_every.clone(), v_known.clone(), v_reject.clone()])?;
        }
        if (!rt::is_none(&v_item) && rt::truthy(&v_wrapped) && !rt::truthy(&self::about(&[v_item.clone(), v_wrapped.clone()])?)) {
            v_item = V::None;
        }
    }
    if (!rt::is_none(&v_item) && rt::truthy(&self::_the_animal_rules_out_that_card(&[v_item.clone(), v_understood.clone()])?)) {
        v_pointed = self::_with_the_animal_in_hand(&[v_words.clone(), v_understood.clone()])?;
        if !rt::is(&v_pointed, &v_words) {
            v_better = self::_best(&[v_understood.clone(), v_pointed.clone(), v_clean.clone(), V::list({ let mut l928: Vec<V> = Vec::new();
            for x929 in rt::iter(&v_pointed)? {
            let v_word = x929;
            l928.push(self::_forms(&[v_word.clone()])?);
            }
l928 }), V::list({ let mut l930: Vec<V> = Vec::new();
            for x931 in rt::iter(&v_pointed)? {
            let v_word = x931;
            if !rt::isa(&v_word, &[B::str]) { continue; }
            l930.push(rt::lower(&v_word)?);
            }
l930 }), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), V::Bool(false)])?;
            if !rt::is_none(&v_better) {
                v_item = v_better.clone();
            }
        }
    }
    if rt::is_none(&v_item) {
        v_item = self::_defines(&[v_understood.clone(), v_forms.clone(), v_typed.clone(), v_entries.clone(), v_reject.clone()])?;
    }
    if rt::is_none(&v_item) {
        v_item = self::_the_name_alone(&[self::_the_name_card(&[V::list({ let mut l932: Vec<V> = Vec::new();
        for x933 in rt::iter(&v_words)? {
        let v_word = x933;
        l932.push(rt::lower(&rt::str(&v_word))?);
        }
l932 }), v_entries.clone(), v_reject.clone(), self::_topic_domains(&[v_understood.clone(), v_entries.clone()])?])?, v_entries.clone(), v_reject.clone(), self::_topic_domains(&[v_understood.clone(), v_entries.clone()])?, v_understood.clone(), v_words.clone(), v_use_context.clone()])?;
    }
    return Ok(v_item.clone());
}
static SIG__the_best_entry: rt::Sig = rt::Sig { name: "_the_best_entry", params: &["understood", "entries", "reject", "use_context"], positional: 4, vararg: false, kwarg: false };

/// The thing a definition line asks about, as its words, or () when it is not one.
pub fn _the_thing_asked_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_opening = V::Undef;
    let mut v_raw = V::Undef;
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    if (!rt::isa(&v_clean, &[B::str]) || !rt::truthy(&rt::strip(&v_clean)?)) {
        return Ok(rt::k(K + 8).clone());
    }
    v_found = rt::method(&rt::g(n::G__DEFINITION_ASK), "match", &[rt::lower(&rt::strip(&v_clean)?)?], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(rt::k(K + 8).clone());
    }
    v_thing = 'n934: {     for x935 in rt::iter(&rt::method(&v_found, "groups", &[], &[])?)? {
    let v_part = x935;
    if !rt::truthy(&v_part) { continue; }
    break 'n934 v_part.clone();
    }
rt::k(K + 1 /*  */).clone() };
    v_opening = rt::method(&rt::index(&{ let o936 = rt::split(&v_thing)?; if rt::truthy(&o936) { o936 } else { V::list(vec![rt::k(K + 1 /*  */).clone()]) } }, &V::Int(0))?, "strip", &[rt::k(K + 150 /* '\"- */).clone()], &[])?;
    if rt::contains(&rt::g(n::G__DEFINITION_POINTERS), &v_opening)? {
        return Ok(rt::k(K + 8).clone());
    }
    v_raw = rt::method(&rt::lower(&v_thing)?, "replace", &[rt::k(K + 151 /* ’ */).clone(), rt::k(K + 65 /* ' */).clone()], &[])?;
    if ({ let mut r937 = false;
    'g937: for x938 in rt::iter(&self::_words_of(&[v_raw.clone()])?)? {
    let v_word = x938;
    if rt::contains(&rt::g(n::G__DEFINITION_TROUBLE), &v_word)? { r937 = true; break 'g937; }
    }
r937 } || { let mut r939 = false;
    'g939: for x940 in rt::iter(rt::k(K + 152))? {
    let v_phrase = x940;
    if rt::contains(&rt::rem(rt::k(K + 50 /*  %s  */), &v_raw)?, &v_phrase)? { r939 = true; break 'g939; }
    }
r939 }) {
        return Ok(rt::k(K + 8).clone());
    }
    v_words = V::list(vec![]);
    'l942: for x941 in rt::iter(&rt::split(&rt::method(&v_thing, "replace", &[rt::k(K + 151 /* ’ */).clone(), rt::k(K + 65 /* ' */).clone()], &[])?)?)? {
        v_word = x941;
        v_word = rt::method(&v_word, "strip", &[rt::k(K + 150 /* '\"- */).clone()], &[])?;
        if (!rt::truthy(&v_word) || rt::contains(&rt::g(n::G__DEFINITION_EMPTY), &v_word)? || rt::contains(&rt::g(n::G__DEFINITION_TAIL), &v_word)?) {
            continue 'l942;
        }
        if (rt::lt(&V::int(rt::len(&v_word)?), &V::Int(2))? && !rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?)) {
            continue 'l942;
        }
        let _ = rt::method(&v_words, "append", &[v_word.clone()], &[])?;
    }
    'l943: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G__DEFINITION_TAIL), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l943; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    return Ok(rt::b(B::tuple, &[rt::slice(&v_words, &V::None, &V::Int(3), &V::None)?], &[])?);
}
static SIG__the_thing_asked_about: rt::Sig = rt::Sig { name: "_the_thing_asked_about", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The words of a phrase, lowercased and stripped of punctuation.
pub fn _words_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    return Ok(V::list({ let mut l944: Vec<V> = Vec::new();
    for x945 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x945;
    if !rt::truthy(&rt::method(&v_word, "strip", &[rt::k(K + 153 /* '\"-?!.,;: */).clone()], &[])?) { continue; }
    l944.push(rt::method(&v_word, "strip", &[rt::k(K + 153 /* '\"-?!.,;: */).clone()], &[])?);
    }
l944 }));
}
static SIG__words_of: rt::Sig = rt::Sig { name: "_words_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the definition line asks what the thing is for, not what it is.
///
/// "what is a semicolon for" is answered by what the thing does ("Use a semicolon to join two
/// full sentences"), and "what is a warranty" by what the thing is ("A warranty is a bonus on
/// top of your rights"). The two shapes are not interchangeable: a use is not a definition, and
/// a definition is not an answer to what something is for.
pub fn _asks_what_it_is_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    if !rt::isa(&v_clean, &[B::str]) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 154).clone(), rt::lower(&rt::strip(&v_clean)?)?], &[])?)));
}
static SIG__asks_what_it_is_for: rt::Sig = rt::Sig { name: "_asks_what_it_is_for", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// True for a word with a digit in it ("4pm", "2nd", "500ml").
pub fn _a_number(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool({ let mut r946 = false;
    'g946: for x947 in rt::iter(&v_word)? {
    let v_char = x947;
    if rt::truthy(&rt::method(&v_char, "isdigit", &[], &[])?) { r946 = true; break 'g946; }
    }
r946 }));
}
static SIG__a_number: rt::Sig = rt::Sig { name: "_a_number", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// Where the whole thing is said as one phrase in the sentence, or None.
pub fn _the_thing_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_sentence = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_start = V::Undef;
    let mut v_run = V::Undef;
    v_words = V::list({ let mut l948: Vec<V> = Vec::new();
    for x949 in rt::iter(&self::tokens(&[v_sentence.clone()])?)? {
    let v_word = x949;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l948.push(rt::lower(&v_word)?);
    }
l948 });
    v_wanted = V::list({ let mut l950: Vec<V> = Vec::new();
    for x951 in rt::iter(&v_thing)? {
    let v_word = x951;
    l950.push(self::_forms(&[v_word.clone()])?);
    }
l950 });
    'l953: for x952 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_wanted)?))?, &V::Int(1))?], &[])?)? {
        v_start = x952;
        v_run = rt::slice(&v_words, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_wanted)?))?, &V::None)?;
        if { let mut r954 = true;
        'g954: for x955 in rt::iter(&rt::b(B::zip, &[v_run.clone(), v_wanted.clone()], &[])?)? {
        let u956 = rt::unpack(&x955, 2)?;
        let v_word = u956[0].clone();
        let v_want = u956[1].clone();
        if !rt::meets(&self::_forms(&[v_word.clone()])?, &v_want)? { r954 = false; break 'g954; }
        }
r954 } {
            return Ok(V::tuple(vec![v_start.clone(), v_words.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__the_thing_in: rt::Sig = rt::Sig { name: "_the_thing_in", params: &["sentence", "thing"], positional: 2, vararg: false, kwarg: false };

/// True when the reply's opening sentence defines the thing, so a definition ask is answered.
///
/// Every word of the thing has to be said as one phrase: the row that answers an abnormal smear
/// result says "An abnormal smear means some cells looked a little different", which names half
/// of "smear test" and answers a different question, and the shower row says "the wet air stays
/// in the room" about a wet room.
/// Then the phrase has to be doing the defining - what it is ("A warranty is a bonus on top of
/// your rights") or, when the person asked what it is for, what it does ("Use a semicolon to
/// join two full sentences"). A row that merely mentions the thing while answering something
/// else stays out: "Who owns a boundary fence is in the deeds" is about a fence.
pub fn _the_reply_defines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_reply = a[0].clone();
    let mut v_thing = a[1].clone();
    let mut v_purpose = a[2].clone();
    let mut v_opening = V::Undef;
    let mut v_found = V::Undef;
    let mut v_start = V::Undef;
    let mut v_words = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    if (!rt::isa(&v_reply, &[B::str]) || !rt::truthy(&rt::strip(&v_reply)?)) {
        return Ok(V::Bool(false));
    }
    v_opening = rt::index(&rt::b(B::re_split, &[rt::k(K + 155 /* (?<=[.!?])\\s */).clone(), rt::strip(&v_reply)?], &[("maxsplit", V::Int(1))])?, &V::Int(0))?;
    v_found = self::_the_thing_in(&[v_opening.clone(), v_thing.clone()])?;
    if rt::is_none(&v_found) {
        return Ok(V::Bool(false));
    }
    if rt::gt(&rt::index(&v_found, &V::Int(0))?, &rt::g(n::G__SUBJECT_AT_MOST))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&v_purpose) {
        return Ok(V::Bool(true));
    }
    let w957 = v_found.clone();
    let u957 = rt::unpack(&w957, 2)?;
    v_start = u957[0].clone();
    v_words = u957[1].clone();
    if (rt::truthy(&v_start) && !rt::contains(&rt::g(n::G__DEFINITION_ARTICLES), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    v_before = rt::slice(&v_words, &V::None, &v_start, &V::None)?;
    if { let mut r958 = false;
    'g958: for x959 in rt::iter(&v_before)? {
    let v_word = x959;
    if rt::contains(&rt::g(n::G__BE_VERBS), &v_word)? { r958 = true; break 'g958; }
    }
r958 } {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_before) && (rt::contains(&rt::g(n::G__BEFORE_THE_THING), &rt::index(&v_before, &V::Int(-1))?)? || rt::truthy(&self::_a_number(&[rt::index(&v_before, &V::Int(-1))?])?))) {
        return Ok(V::Bool(false));
    }
    v_after = rt::slice(&v_words, &rt::add(&v_start, &V::int(rt::len(&v_thing)?))?, &rt::add(&rt::add(&v_start, &V::int(rt::len(&v_thing)?))?, &V::Int(1))?, &V::None)?;
    return Ok(V::Bool((rt::truthy(&v_after) && rt::contains(&rt::g(n::G__DEFINING_VERBS), &rt::index(&v_after, &V::Int(0))?)?)));
}
static SIG__the_reply_defines: rt::Sig = rt::Sig { name: "_the_reply_defines", params: &["reply", "thing", "purpose"], positional: 3, vararg: false, kwarg: false };

/// True when one phrase of the entry's key is the thing itself, word for word.
///
/// "what is a food bank" is the row keyed on "food bank", and the words are read the way every
/// other match is read, so "will" reaches "wills" and "boundary" reaches "boundaries". A key
/// that only holds the words inside a longer phrase is about that longer phrase - "boundary
/// fence" is not a definition of a boundary, "sports wash" is not a sports bra - so the phrase
/// has to be as long as the thing.
pub fn _the_key_names_the_thing(a: &[V]) -> R {
    crate::hot::the_key_names_the_thing(&a[0], &a[1])
}
static SIG__the_key_names_the_thing: rt::Sig = rt::Sig { name: "_the_key_names_the_thing", params: &["item", "thing"], positional: 2, vararg: false, kwarg: false };

/// The entry the same name gets inside a sentence, when the line is only a name, or None.
///
/// A card is written for a thing being raised ("i have a nappy rash", "ive got an ear
/// infection"), so the bare words of the name reach several cards at once and the nearest one
/// is not the one the knowledge base would answer the same person with. Read the name as the
/// report it is and let the ordinary search pick: the bare "head ache" opened the migraine
/// card, while "i have a head ache" gets the ordinary-headache card, which every longer line
/// about a headache already gets.
pub fn _said_as_a_report(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_entries = a[2].clone();
    let mut v_reject = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_second = V::Undef;
    let mut v_key = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::None);
    }
    v_said = rt::add(rt::k(K + 156 /* i have a  */), &rt::join(rt::k(K + 4 /*   */), { let mut l960: Vec<V> = Vec::new();
    for x961 in rt::iter(&v_words)? {
    let v_word = x961;
    l960.push(rt::str(&v_word));
    }
l960 })?)?;
    v_second = rt::b(B::dict, &[v_understood.clone()], &[])?;
    let w962 = v_said.clone();
    rt::set_index(&v_second, rt::k(K + 3 /* clean */), w962)?;
    let w965 = rt::add(&V::list(vec![rt::k(K + 157 /* i */).clone(), rt::k(K + 30 /* have */).clone(), rt::k(K + 158 /* a */).clone()]), &V::list({ let mut l963: Vec<V> = Vec::new();
    for x964 in rt::iter(&v_words)? {
    let v_word = x964;
    l963.push(rt::str(&v_word));
    }
l963 }))?;
    rt::set_index(&v_second, rt::k(K + 13 /* words */), w965)?;
    'l967: for x966 in rt::iter(rt::k(K + 159))? {
        v_key = x966;
        let _ = rt::method(&v_second, "pop", &[v_key.clone(), V::None], &[])?;
    }
    return Ok(self::_the_best_entry(&[v_second.clone(), v_entries.clone(), v_reject.clone(), V::Bool(false)])?);
}
static SIG__said_as_a_report: rt::Sig = rt::Sig { name: "_said_as_a_report", params: &["understood", "words", "entries", "reject"], positional: 4, vararg: false, kwarg: false };

/// The entry that is *named* the line, or None.
///
/// The entry's own name is the first alternative of the first part of its key, and only that
/// counts: a card lists many ways of saying its subject, and most of them are meant to be
/// reached with a second signal, not on their own. "ear infection" and "head ache" are
/// alternatives of the swimmer's-ear and migraine cards, and those cards are the right answer
/// to a sentence that says the rest; opened on the name alone they answered a question nobody
/// asked. The card called "nappy rash" is the card for nappy rash.
///
/// A one-word name is not enough either: "money", "sofa" and "boiler" are the objects of a
/// conversation as often as they are a subject to open, and a person answering the bot own
/// question meant the pizza, not the pizza card.
pub fn _the_name_card(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_entries = a[1].clone();
    let mut v_reject = a[2].clone();
    let mut v_allowed = a[3].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_item = V::Undef;
    let mut v_key = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternatives = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v__names_itself = V::Undef;
    v_said = rt::b(B::set, &[v_typed.clone()], &[])?;
    v_found = V::list(vec![]);
    'l969: for x968 in rt::iter(&v_entries)? {
        v_item = x968;
        if !rt::contains(&rt::g(n::G_NAME_ALONE_DOMAINS), &rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), V::None], &[])?)? {
            continue 'l969;
        }
        if (!rt::is_none(&v_reject) && rt::truthy(&rt::call(&v_reject.clone(), &[v_item.clone()], &[])?)) {
            continue 'l969;
        }
        if (!rt::is_none(&v_allowed) && !rt::contains(&v_allowed, &rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), V::None], &[])?)?) {
            continue 'l969;
        }
        v_key = { let o970 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 160 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o970) { o970 } else { rt::k(K + 8).clone() } };
        if !rt::truthy(&v_key) {
            continue 'l969;
        }
        v_part = rt::index(&v_key, &V::Int(0))?;
        v_alternatives = if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) };
        if (!rt::truthy(&v_alternatives) || !rt::isa(&rt::index(&v_alternatives, &V::Int(0))?, &[B::str])) {
            continue 'l969;
        }
        v_phrase = rt::b(B::set, &[rt::split(&rt::lower(&rt::index(&v_alternatives, &V::Int(0))?)?)?], &[])?;
        if (rt::ge(&V::int(rt::len(&v_phrase)?), &V::Int(2))? && rt::eq(&v_phrase, &v_said)) {
            let _ = rt::method(&v_found, "append", &[v_item.clone()], &[])?;
        }
    }
    if !rt::truthy(&v_found) {
        return Ok(V::None);
    }
    if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) {
        return Ok(rt::index(&v_found, &V::Int(0))?);
    }
    v__names_itself = { static SIG: rt::Sig = rt::Sig { name: "_names_itself", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_reply = V::Undef;
    v_name = if rt::truthy(&rt::getattr(&v_item, "key")?) { rt::index(&rt::index(&rt::getattr(&v_item, "key")?, &V::Int(0))?, &V::Int(0))? } else { rt::k(K + 1 /*  */).clone() };
    v_reply = rt::slice(&rt::lower(&{ let o971 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 122 /* reply */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o971) { o971 } else { rt::k(K + 1 /*  */).clone() } })?, &V::None, &V::Int(140), &V::None)?;
    return Ok(if (rt::isa(&v_name, &[B::str]) && rt::contains(&v_reply, &rt::lower(&v_name)?)?) { V::Int(0) } else { V::Int(1) });
}) };
    return Ok(rt::b(B::min, &[v_found.clone()], &[("key", v__names_itself.clone())])?);
}
static SIG__the_name_card: rt::Sig = rt::Sig { name: "_the_name_card", params: &["typed", "entries", "reject", "allowed"], positional: 4, vararg: false, kwarg: false };

/// The card a line that is only the name of a thing gets, or None.
///
/// `named` is that name's own card - the one whose own name the line spells out. The checks
/// here are the ones a name has to pass before it is a name and not a sentence, and they are
/// the reading's own: a state in the phrase ("gone numb"), a clause ending ("school closed"),
/// a name that is one word, and a card from an area the line is not read as being about.
pub fn _the_name_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_named = a[0].clone();
    let mut v_entries = a[1].clone();
    let mut v_reject = a[2].clone();
    let mut v_allowed = a[3].clone();
    let mut v_understood = a[4].clone();
    let mut v_words = a[5].clone();
    let mut v_use_context = a[6].clone();
    let mut v_typed = V::Undef;
    let mut v_said = V::Undef;
    v_typed = V::list({ let mut l972: Vec<V> = Vec::new();
    for x973 in rt::iter(&{ let o974 = v_words.clone(); if rt::truthy(&o974) { o974 } else { rt::k(K + 8).clone() } })? {
    let v_word = x973;
    l972.push(rt::lower(&rt::str(&v_word))?);
    }
l972 });
    if !{ let c975_0 = V::Int(2); let c975_1 = V::int(rt::len(&v_typed)?); rt::le(&c975_0, &c975_1)? && { let c975_2 = V::Int(4); rt::le(&c975_1, &c975_2)? } } {
        return Ok(V::None);
    }
    if { let mut r976 = false;
    'g976: for x977 in rt::iter(&v_typed)? {
    let v_word = x977;
    if rt::contains(&rt::g(n::G_NOT_A_NAME_ALONE), &v_word)? { r976 = true; break 'g976; }
    }
r976 } {
        return Ok(V::None);
    }
    if { let mut r978 = false;
    'g978: for x979 in rt::iter(&v_typed)? {
    let v_word = x979;
    if rt::contains(&rt::g(n::G_A_STATE_IN_THE_PHRASE), &v_word)? { r978 = true; break 'g978; }
    }
r978 } {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(n::G_A_STATE_AS_A_NAME_END), &rt::index(&v_typed, &V::Int(-1))?)? {
        return Ok(V::None);
    }
    if rt::is_none(&v_named) {
        return Ok(V::None);
    }
    if !rt::truthy(&v_allowed) {
        return Ok(V::None);
    }
    if !rt::is_none(&v_understood) {
        v_allowed = self::_declared_for(&[v_allowed.clone(), v_understood.clone()])?;
    }
    if !rt::contains(&v_allowed, &rt::b(B::getattr_, &[v_named.clone(), rt::k(K + 113 /* domain */).clone(), V::None], &[])?)? {
        return Ok(V::None);
    }
    v_said = rt::b(B::set, &[v_typed.clone()], &[])?;
    if !rt::eq(&V::int(rt::len(&v_said)?), &V::int(rt::len(&v_typed)?)) {
        return Ok(V::None);
    }
    return Ok(v_named.clone());
}
static SIG__the_name_alone: rt::Sig = rt::Sig { name: "_the_name_alone", params: &["named", "entries", "reject", "allowed", "understood", "words", "use_context"], positional: 7, vararg: false, kwarg: false };

/// The domains in `allowed` that declare one of the topics the line is about.
///
/// `_topic_domains` keeps a domain that declares nothing, because for a search a domain with no
/// opinion should not be ruled out. A card answering a bare name is a stronger claim than that,
/// so the domain has to say the topic is its own.
pub fn _declared_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_allowed = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_judged = V::Undef;
    let mut v_topics = V::Undef;
    let mut v_found = V::Undef;
    let _ = rt::import_from(crate::knowledge::ID, "by_topic")?;
    v_judged = crate::knowledge::by_topic(&[V::None])?;
    v_topics = V::list(vec![]);
    if rt::isa(&v_understood, &[B::dict]) {
        v_found = rt::get(&v_understood, rt::k(K + 161 /* topics */))?;
        v_topics = if rt::isa(&v_found, &[B::list, B::tuple]) { rt::b(B::list, &[v_found.clone()], &[])? } else { V::list(vec![]) };
        let _ = rt::method(&v_topics, "append", &[rt::get(&v_understood, rt::k(K + 148 /* topic */))?], &[])?;
    }
    v_topics = V::list({ let mut l980: Vec<V> = Vec::new();
    for x981 in rt::iter(&v_topics)? {
    let v_topic = x981;
    if !(rt::isa(&v_topic, &[B::str]) && rt::truthy(&v_topic)) { continue; }
    l980.push(v_topic.clone());
    }
l980 });
    if !rt::truthy(&v_topics) {
        return Ok(rt::b(B::set, &[], &[])?);
    }
    return Ok(V::set({ let mut t982 = rt::Set::default();
    for x983 in rt::iter(&v_allowed)? {
    let v_name = x983;
    if !{ let mut r984 = false;
    'g984: for x985 in rt::iter(&v_topics)? {
    let v_topic = x985;
    if rt::contains(&{ let o986 = rt::get(&v_judged, &v_name)?; if rt::truthy(&o986) { o986 } else { rt::k(K + 8).clone() } }, &v_topic)? { r984 = true; break 'g984; }
    }
r984 } { continue; }
    let y982 = v_name.clone();
    rt::set_put(&mut t982, y982)?;
    }
t982 }));
}
static SIG__declared_for: rt::Sig = rt::Sig { name: "_declared_for", params: &["allowed", "understood"], positional: 2, vararg: false, kwarg: false };

/// The best entry that defines the thing a definition line asks about, or None.
///
/// Read only when every other reader gave up, so a line with an answer of its own is untouched.
/// The entry has to name the thing in its key and in the first sentence of its reply, and its
/// fences still hold: a "what is a wet room" line that also says the room smells is a damp
/// question and keeps the damp row.
pub fn _defines(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_typed = a[2].clone();
    let mut v_entries = a[3].clone();
    let mut v_reject = a[4].clone();
    let mut v_clean = V::Undef;
    let mut v_said = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_purpose = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_rank = V::Undef;
    let mut v_item = V::Undef;
    let mut v_rank = V::Undef;
    v_clean = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 3 /* clean */))? } else { rt::k(K + 1 /*  */).clone() };
    v_said = { let o988 = v_clean.clone(); if rt::truthy(&o988) { o988 } else { { let o987 = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 2 /* text */))? } else { rt::k(K + 1 /*  */).clone() }; if rt::truthy(&o987) { o987 } else { rt::k(K + 1 /*  */).clone() } } } };
    v_thing = self::_the_thing_asked_about(&[v_said.clone()])?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    v_purpose = self::_asks_what_it_is_for(&[v_said.clone()])?;
    v_best = V::None;
    v_best_rank = V::None;
    'l990: for x989 in rt::iter(&v_entries)? {
        v_item = x989;
        if (!rt::is_none(&v_reject) && rt::truthy(&rt::call(&v_reject.clone(), &[v_item.clone()], &[])?)) {
            continue 'l990;
        }
        if !rt::truthy(&self::guard_passes(&[v_item.clone(), v_understood.clone()])?) {
            continue 'l990;
        }
        if !rt::truthy(&self::_the_key_names_the_thing(&[v_item.clone(), v_thing.clone()])?) {
            continue 'l990;
        }
        if !rt::truthy(&self::_the_reply_defines(&[rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 122 /* reply */).clone(), rt::k(K + 1 /*  */).clone()], &[])?, v_thing.clone(), v_purpose.clone()])?) {
            continue 'l990;
        }
        if { let mut r991 = false;
        'g991: for x992 in rt::iter(&rt::getattr(&v_item, "avoid")?)? {
        let v_word = x992;
        if rt::truthy(&self::_part_score(&[v_word.clone(), v_forms.clone(), V::None])?) { r991 = true; break 'g991; }
        }
r991 } {
            continue 'l990;
        }
        v_rank = rt::neg(&V::int(rt::len(&self::_key_forms(&[v_item.clone()])?)?))?;
        if (rt::is_none(&v_best_rank) || rt::gt(&v_rank, &v_best_rank)?) {
            let p993_0 = v_item.clone();
            let p993_1 = v_rank.clone();
            v_best = p993_0;
            v_best_rank = p993_1;
        }
    }
    return Ok(v_best.clone());
}
static SIG__defines: rt::Sig = rt::Sig { name: "_defines", params: &["understood", "forms", "typed", "entries", "reject"], positional: 5, vararg: false, kwarg: false };

/// The names the line gives, which a question is about before it is about its ask words.
pub fn _named_things(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_entities = V::Undef;
    let mut v_entity = V::Undef;
    let mut v_name = V::Undef;
    v_found = V::list(vec![]);
    v_entities = if rt::isa(&v_understood, &[B::dict]) { rt::get(&v_understood, rt::k(K + 51 /* entities */))? } else { V::None };
    'l995: for x994 in rt::iter(&if rt::isa(&v_entities, &[B::list]) { v_entities.clone() } else { rt::k(K + 8).clone() })? {
        v_entity = x994;
        if (!rt::isa(&v_entity, &[B::dict]) || !rt::contains(rt::k(K + 162), &rt::get(&v_entity, rt::k(K + 53 /* type */))?)?) {
            continue 'l995;
        }
        v_name = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&{ let o996 = rt::get(&v_entity, rt::k(K + 2 /* text */))?; if rt::truthy(&o996) { o996 } else { rt::k(K + 1 /*  */).clone() } }))?)?], &[])?;
        if rt::gt(&V::int(rt::len(&v_name)?), &V::Int(2))? {
            let _ = rt::method(&v_found, "append", &[v_name.clone()], &[])?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__named_things: rt::Sig = rt::Sig { name: "_named_things", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks to plan something and the entry's key is the planning word.
///
/// "help me plan a trip to Paris" and "i want to plan a weekend in Amsterdam" name a place,
/// but the question is the plan, not the place: the city guide names Paris or Amsterdam and
/// would take the line on the named-thing tie-break. A key that itself says "plan" is the
/// answer to a line that says plan, so it comes before the name.
pub fn _plans_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    if !{ let mut r997 = false;
    'g997: for x998 in rt::iter(&rt::g(n::G_PLAN_WORDS))? {
    let v_word = x998;
    if rt::truthy(&self::_part_score(&[v_word.clone(), v_forms.clone(), V::None])?) { r997 = true; break 'g997; }
    }
r997 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r999 = false;
    'g999: for x1000 in rt::iter(&rt::g(n::G_PLAN_WORDS))? {
    let v_word = x1000;
    if rt::contains(&self::_key_words(&[v_item.clone()])?, &v_word)? { r999 = true; break 'g999; }
    }
r999 }));
}
static SIG__plans_it: rt::Sig = rt::Sig { name: "_plans_it", params: &["item", "forms"], positional: 2, vararg: false, kwarg: false };

/// True when the entry's own key names one of the things the line names.
pub fn _names_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_named = a[1].clone();
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    let mut v_text = V::Undef;
    let mut v_name = V::Undef;
    'l1003: for x1001 in rt::iter(&{ let o1002 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 160 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1002) { o1002 } else { rt::k(K + 8).clone() } })? {
        v_part = x1001;
        'l1005: for x1004 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x1004;
            v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&rt::str(&v_alternative))?)?], &[])?;
            'l1007: for x1006 in rt::iter(&v_named)? {
                v_name = x1006;
                if rt::truthy(&rt::method(&self::_bounded(&[rt::str(&v_name)])?, "search", &[v_text.clone()], &[])?) {
                    return Ok(V::Bool(true));
                }
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_one: rt::Sig = rt::Sig { name: "_names_one", params: &["item", "named"], positional: 2, vararg: false, kwarg: false };

/// True when the line names nothing the line before it had not already named.
///
/// Only the content words count: what the line adds of its own is the subject, and a line that
/// adds none of its own is asking about the line before it. "what about a large one" adds
/// "large", so it is not this - the earlier card answers it only when the two lines complete a
/// key between them, as they do for a chicken.
pub fn _only_asking_about_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_leans = a[1].clone();
    let mut v_earlier = V::Undef;
    let mut v_now = V::Undef;
    let mut v_word = V::Undef;
    v_earlier = rt::b(B::set, &[self::tokens(&[rt::str(&{ let o1011 = rt::get(&{ let o1013 = v_leans.clone(); if rt::truthy(&o1013) { o1013 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1011) { o1011 } else { { let o1008 = rt::get(&{ let o1010 = v_leans.clone(); if rt::truthy(&o1010) { o1010 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 2 /* text */))?; if rt::truthy(&o1008) { o1008 } else { rt::k(K + 1 /*  */).clone() } } } })])?], &[])?;
    let _ = rt::method(&v_earlier, "update", &[rt::generator({ let mut l1014: Vec<V> = Vec::new();
    for x1015 in rt::iter(&{ let o1016 = rt::get(&{ let o1018 = v_leans.clone(); if rt::truthy(&o1018) { o1018 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 13 /* words */))?; if rt::truthy(&o1016) { o1016 } else { rt::k(K + 8).clone() } })? {
    let v_word = x1015;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1014.push(rt::lower(&rt::str(&v_word))?);
    }
l1014 })], &[])?;
    v_now = self::tokens(&[rt::str(&{ let o1020 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1020) { o1020 } else { { let o1019 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1019) { o1019 } else { rt::k(K + 1 /*  */).clone() } } } })])?;
    if !rt::truthy(&v_now) {
        return Ok(V::Bool(false));
    }
    'l1022: for x1021 in rt::iter(&v_now)? {
        v_word = x1021;
        if (rt::contains(&v_earlier, &v_word)? || rt::contains(&rt::g(n::G_GRAMMAR_ONLY), &v_word)? || rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)?) {
            continue 'l1022;
        }
        if (rt::contains(&rt::g(n::G_FOLLOW_ON_WORDS), &v_word)? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) {
            continue 'l1022;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__only_asking_about_it: rt::Sig = rt::Sig { name: "_only_asking_about_it", params: &["understood", "leans"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about the subject of the line before it and adds no subject.
///
/// "will it survive", "is that bad" and "what happens now" carry an ask and nothing else, so
/// the only subject they can be about is the one the last answer was about. A line that adds a
/// content word of its own ("what about a large one") is not this: the word it adds is what it
/// is asking about.
pub fn names_nothing_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_leans = V::Undef;
    v_leans = rt::get(&v_understood, rt::k(K + 12 /* leans_on */))?;
    if !rt::isa(&v_leans, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    return Ok(self::_only_asking_about_it(&[v_understood.clone(), v_leans.clone()])?);
}
static SIG_names_nothing_of_its_own: rt::Sig = rt::Sig { name: "names_nothing_of_its_own", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line leans on the subject before it, rather than saying something itself.
///
/// A question left out its subject on purpose ("how long in the oven?"), and a line that
/// points back at the thing ("is that bad", "its 3 years old") is about it. A statement that
/// names its own subject is not: "i have a cat" then "i work nights" was answered with the
/// cats-at-night entry, because the carried subject was searched together with the line's own
/// words - "cat" plus "nights" reached an entry neither of them was about, and the person had
/// only said what their job was. Nothing else about the night shift was ever said, so the reply
/// answered a subject they had not raised.
pub fn leans_on_a_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    if rt::eq_str(&rt::str(&{ let o1023 = rt::get(&v_understood, rt::k(K + 67 /* kind */))?; if rt::truthy(&o1023) { o1023 } else { rt::k(K + 1 /*  */).clone() } }), "question") {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&self::_says_how_the_speaker_handles_it(&[v_understood.clone()])?) {
        return Ok(V::Bool(true));
    }
    v_line = self::tokens(&[rt::str(&{ let o1025 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1025) { o1025 } else { { let o1024 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1024) { o1024 } else { rt::k(K + 1 /*  */).clone() } } } })])?;
    return Ok(V::Bool({ let mut r1026 = false;
    'g1026: for x1027 in rt::iter(&v_line)? {
    let v_word = x1027;
    if rt::contains(&rt::g(n::G_POINTS_BACK), &v_word)? { r1026 = true; break 'g1026; }
    }
r1026 }));
}
static SIG_leans_on_a_subject: rt::Sig = rt::Sig { name: "leans_on_a_subject", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The words of the question half that the knowledge base treats as a name for something.
///
/// People put the situation first and the question last: "i start a new job monday and the
/// commute is an hour, should i get a railcard". The situation half is thick with subject words
/// and the question half is thin, so the card for the commute (a house move, a season ticket)
/// outscored the card for the railcard that was actually being decided. Nothing in the scan
/// knew which half a matched word came from.
///
/// `focus` is the question half, which the reading already hands over. Only the content words
/// of it count, and only the ones a card keys on as a name: the ask's own words ("what",
/// "should", "get") are the vocabulary of asking and every card in the base keys on some of
/// them, so counting those would put the whole base on the ask.
///
/// Only a line split into a situation and a question of its own is read this way (see
/// `_two_clauses`); a line that states one thing and asks nothing keeps the reading it had.
pub fn _the_names_in_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_every = a[1].clone();
    let mut v_split = V::Undef;
    let mut v_focus = V::Undef;
    let mut v_names = V::Undef;
    let mut v_word = V::Undef;
    let mut v_low = V::Undef;
    let mut v_plain = V::Undef;
    v_split = self::_two_clauses(&[v_understood.clone()])?;
    if !rt::truthy(&v_split) {
        return Ok(rt::k(K + 8).clone());
    }
    v_focus = v_split.clone();
    v_names = V::list(vec![]);
    'l1029: for x1028 in rt::iter(&v_focus)? {
        v_word = x1028;
        if !rt::isa(&v_word, &[B::str]) {
            continue 'l1029;
        }
        v_low = rt::lower(&v_word)?;
        if (rt::lt(&V::int(rt::len(&v_low)?), &V::Int(3))? || rt::contains(&rt::g(n::G__NOT_A_SUBJECT), &v_low)? || rt::contains(&rt::g(n::G_ASK_FRAME_WORDS), &v_low)?) {
            continue 'l1029;
        }
        if (rt::gt(&rt::method(&v_every, "get", &[v_low.clone(), V::Int(0)], &[])?, &rt::g(n::G_ASK_NAME_CAP))? || rt::contains(&v_names, &v_low)?) {
            continue 'l1029;
        }
        let _ = rt::method(&v_names, "append", &[v_low.clone()], &[])?;
    }
    v_plain = V::Bool(!rt::contains(&{ let o1030 = rt::get(&v_understood, rt::k(K + 41 /* asks */))?; if rt::truthy(&o1030) { o1030 } else { rt::k(K + 8).clone() } }, rt::k(K + 163 /* yesno */))?);
    if (!rt::truthy(&v_names) && rt::truthy(&v_plain)) {
        'l1032: for x1031 in rt::iter(&v_focus)? {
            v_word = x1031;
            if !rt::isa(&v_word, &[B::str]) {
                continue 'l1032;
            }
            v_low = rt::lower(&v_word)?;
            if (rt::lt(&V::int(rt::len(&v_low)?), &V::Int(3))? || rt::contains(&rt::g(n::G__NOT_A_SUBJECT), &v_low)? || rt::contains(&rt::g(n::G_ASK_FRAME_WORDS), &v_low)?) {
                continue 'l1032;
            }
            if (rt::gt(&rt::method(&v_every, "get", &[v_low.clone(), V::Int(0)], &[])?, &rt::g(n::G_ASK_PLAIN_CAP))? || rt::contains(&v_names, &v_low)?) {
                continue 'l1032;
            }
            let _ = rt::method(&v_names, "append", &[v_low.clone()], &[])?;
        }
    }
    return Ok(rt::b(B::tuple, &[v_names.clone()], &[])?);
}
static SIG__the_names_in_the_ask: rt::Sig = rt::Sig { name: "_the_names_in_the_ask", params: &["understood", "every"], positional: 2, vararg: false, kwarg: false };

/// The words of the question half, in the order the person said them, or ().
///
/// The names `_the_names_in_the_ask` hands back are single words, and a card that keys a phrase
/// of two words is not reached by one of them alone: "how do i get more vitamin c" offered
/// "vitamin" and the expired-medicines row, which keys on "vitamins", took the line off the row
/// that keys on "vitamin c". Read as the words in order, the phrase a card keys on can be found
/// for what it is (see `_the_longest_run`).
pub fn _the_ask_in_order(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    v_said = self::_two_clauses(&[v_understood.clone()])?;
    if !rt::truthy(&v_said) {
        return Ok(rt::k(K + 8).clone());
    }
    return Ok(V::tuple({ let mut l1033: Vec<V> = Vec::new();
    for x1034 in rt::iter(&v_said)? {
    let v_word = x1034;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1033.push(v_word.clone());
    }
l1033 }));
}
static SIG__the_ask_in_order: rt::Sig = rt::Sig { name: "_the_ask_in_order", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// (the words of the question half, the loose forms said before it), or None.
///
/// Only a line that puts the situation first and asks after it is read this way: the ask has to
/// be there at all (`asks`), and it has to be a clause of its own, so that the words beside it
/// are the situation and not the same sentence. A line that states one thing and asks nothing
/// ("my nose wont stop running and i keep sneezing") has no question half to prefer, and reading
/// its whole line as one put the training-injury card - which keys on "running" - in front of
/// the runny nose.
///
/// Compared as loose forms, so "stop" and "stopped" are the same word here. A word of the ask
/// that the line says only earlier on means the reading is not split, and the rule stands down.
pub fn _two_clauses(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_focus = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_last = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_longest = V::Undef;
    let mut v_word = V::Undef;
    let mut v_form = V::Undef;
    if (!rt::isa(&v_understood, &[B::dict]) || !rt::truthy(&rt::get(&v_understood, rt::k(K + 41 /* asks */))?)) {
        return Ok(V::None);
    }
    v_focus = rt::get(&v_understood, rt::k(K + 140 /* focus */))?;
    v_clauses = V::list({ let mut l1035: Vec<V> = Vec::new();
    for x1036 in rt::iter(&{ let o1037 = rt::get(&v_understood, rt::k(K + 141 /* clauses */))?; if rt::truthy(&o1037) { o1037 } else { rt::k(K + 8).clone() } })? {
    let v_clause = x1036;
    if !(rt::isa(&v_clause, &[B::list, B::tuple]) && !rt::eq(&v_clause, &V::list(vec![rt::k(K + 2 /* text */).clone()]))) { continue; }
    l1035.push(v_clause.clone());
    }
l1035 });
    if (!rt::isa(&v_focus, &[B::list, B::tuple]) || !rt::truthy(&v_focus) || rt::lt(&V::int(rt::len(&v_clauses)?), &V::Int(2))?) {
        return Ok(V::None);
    }
    v_last = V::set({ let mut t1038 = rt::Set::default();
    for x1039 in rt::iter(&{ let o1040 = rt::index(&v_clauses, &V::Int(-1))?; if rt::truthy(&o1040) { o1040 } else { rt::k(K + 8).clone() } })? {
    let v_word = x1039;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    let y1038 = self::_forms(&[rt::str(&v_word)])?;
    rt::set_put(&mut t1038, y1038)?;
    }
t1038 });
    v_earlier = V::set({ let mut t1041 = rt::Set::default();
    for x1042 in rt::iter(&rt::slice(&v_clauses, &V::None, &V::Int(-1), &V::None)?)? {
    let v_clause = x1042;
    for x1043 in rt::iter(&{ let o1044 = v_clause.clone(); if rt::truthy(&o1044) { o1044 } else { rt::k(K + 8).clone() } })? {
    let v_word = x1043;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    let y1041 = self::_forms(&[rt::str(&v_word)])?;
    rt::set_put(&mut t1041, y1041)?;
    }
    }
t1041 });
    v_longest = rt::b(B::max, &[rt::generator({ let mut l1045: Vec<V> = Vec::new();
    for x1046 in rt::iter(&rt::slice(&v_clauses, &V::None, &V::Int(-1), &V::None)?)? {
    let v_clause = x1046;
    l1045.push(V::int(rt::len(&V::list({ let mut l1047: Vec<V> = Vec::new();
    for x1048 in rt::iter(&{ let o1049 = v_clause.clone(); if rt::truthy(&o1049) { o1049 } else { rt::k(K + 8).clone() } })? {
    let v_word = x1048;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1047.push(v_word.clone());
    }
l1047 }))?));
    }
l1045 })], &[("default", V::Int(0))])?;
    if (!rt::truthy(&v_last) || !rt::truthy(&v_earlier) || rt::lt(&v_longest, &V::Int(4))?) {
        return Ok(V::None);
    }
    'l1051: for x1050 in rt::iter(&v_focus)? {
        v_word = x1050;
        if !rt::isa(&v_word, &[B::str]) {
            continue 'l1051;
        }
        v_form = self::_forms(&[v_word.clone()])?;
        if (rt::contains(&v_last, &v_form)? || !rt::contains(&v_earlier, &v_form)?) {
            continue 'l1051;
        }
        return Ok(V::None);
    }
    return Ok(V::tuple({ let mut l1052: Vec<V> = Vec::new();
    for x1053 in rt::iter(&v_focus)? {
    let v_word = x1053;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1052.push(v_word.clone());
    }
l1052 }));
}
static SIG__two_clauses: rt::Sig = rt::Sig { name: "_two_clauses", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The reading of the line a scan answers, or None when it cannot be written down.
pub fn _rows_key(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_typed = a[1].clone();
    let mut v_named = a[2].clone();
    let mut v_frame = a[3].clone();
    let mut v_framed = a[4].clone();
    let mut v_asked = a[5].clone();
    let mut v_ask_said = a[6].clone();
    let r1054: Result<(), rt::Exc> = 't1054: {
        return Ok(V::tuple(vec![V::tuple({ let mut l1055: Vec<V> = Vec::new();
        for x1056 in rt::tr!('t1054, rt::iter(&v_forms)) {
        let v_group = x1056;
        l1055.push(rt::tr!('t1054, rt::b(B::tuple, &[rt::tr!('t1054, rt::b(B::sorted, &[rt::generator({ let mut l1057: Vec<V> = Vec::new();
        for x1058 in rt::tr!('t1054, rt::iter(&v_group)) {
        let v_form = x1058;
        l1057.push(rt::str(&v_form));
        }
l1057 })], &[]))], &[])));
        }
l1055 }), V::tuple({ let mut l1059: Vec<V> = Vec::new();
        for x1060 in rt::tr!('t1054, rt::iter(&{ let o1061 = v_typed.clone(); if rt::truthy(&o1061) { o1061 } else { rt::k(K + 8).clone() } })) {
        let v_word = x1060;
        l1059.push(rt::str(&v_word));
        }
l1059 }), V::tuple({ let mut l1062: Vec<V> = Vec::new();
        for x1063 in rt::tr!('t1054, rt::iter(&{ let o1064 = v_named.clone(); if rt::truthy(&o1064) { o1064 } else { rt::k(K + 8).clone() } })) {
        let v_one = x1063;
        l1062.push(rt::str(&v_one));
        }
l1062 }), V::Bool(rt::truthy(&v_frame)), V::Bool(rt::truthy(&v_framed)), V::tuple({ let mut l1065: Vec<V> = Vec::new();
        for x1066 in rt::tr!('t1054, rt::iter(&{ let o1067 = v_asked.clone(); if rt::truthy(&o1067) { o1067 } else { rt::k(K + 8).clone() } })) {
        let v_word = x1066;
        l1065.push(rt::str(&v_word));
        }
l1065 }), V::tuple({ let mut l1068: Vec<V> = Vec::new();
        for x1069 in rt::tr!('t1054, rt::iter(&{ let o1070 = v_ask_said.clone(); if rt::truthy(&o1070) { o1070 } else { rt::k(K + 8).clone() } })) {
        let v_word = x1069;
        l1068.push(rt::str(&v_word));
        }
l1068 })]));
        Ok(())
    };
    if let Err(e1054) = r1054 {
        if e1054.is(&[rt::Kind::TypeError]) {
            return Ok(V::None);
        } else
        {
        return Err(e1054);
        }
    }
    unreachable!();
}
static SIG__rows_key: rt::Sig = rt::Sig { name: "_rows_key", params: &["forms", "typed", "named", "frame", "framed", "asked", "ask_said"], positional: 7, vararg: false, kwarg: false };

/// [(asked, rank, plans it, names the thing named, key parts, entry, on the ask)] reached.
///
/// `stands_down` is a test of the whole reading, not of the entry's own key words, so the entry
/// it passes over is left out of what this call returns and not out of what the line reaches:
/// the scan is kept as it is and the rows are filtered on the way out.
///
/// framed: the line is the subject inside an advice ask, which spends its other words on the
/// asking (see `score`). It changes what an entry scores, so it is part of the memo key.
///
/// ask_names: the names the question half holds (see `_the_names_in_the_ask`). They are a
/// column of the row, so they are part of the memo key too.
///
/// ask_said: the question half's words in the order they were said, which is how a card that
/// keys a phrase of two of them is reached (see `_the_longest_run`). Also part of the key.
pub fn _line_rows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_typed = a[1].clone();
    let mut v_entries = a[2].clone();
    let mut v_by_domain = a[3].clone();
    let mut v_every = a[4].clone();
    let mut v_named = a[5].clone();
    let mut v_frame = a[6].clone();
    let mut v_stands_down = a[7].clone();
    let mut v_framed = a[8].clone();
    let mut v_ask_names = a[9].clone();
    let mut v_ask_said = a[10].clone();
    let mut v_key = V::Undef;
    let mut v_ranked_items = V::Undef;
    let mut v_got = V::Undef;
    v_key = self::_rows_key(&[v_forms.clone(), v_typed.clone(), v_named.clone(), v_frame.clone(), v_framed.clone(), v_ask_names.clone(), v_ask_said.clone()])?;
    v_ranked_items = V::None;
    if !rt::is_none(&v_key) {
        v_got = rt::get(&rt::g(n::G__ROWS_CACHE), &V::tuple(vec![rt::b(B::id, &[v_entries.clone()], &[])?, v_key.clone()]))?;
        if (!rt::is_none(&v_got) && rt::is(&rt::index(&v_got, &V::Int(0))?, &v_entries)) {
            v_ranked_items = rt::index(&v_got, &V::Int(1))?;
        }
    }
    if rt::is_none(&v_ranked_items) {
        v_ranked_items = self::_scanned_rows(&[v_forms.clone(), v_typed.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_named.clone(), v_frame.clone(), v_framed.clone(), v_ask_names.clone(), v_ask_said.clone()])?;
        if !rt::is_none(&v_key) {
            if rt::ge(&V::int(rt::len(&rt::g(n::G__ROWS_CACHE))?), &rt::g(n::G__ROWS_KEEP))? {
                let _ = rt::method(&rt::g(n::G__ROWS_CACHE), "pop", &[rt::b(B::next, &[rt::b(B::iter, &[rt::g(n::G__ROWS_CACHE)], &[])?], &[])?], &[])?;
            }
            let w1071 = V::tuple(vec![v_entries.clone(), v_ranked_items.clone()]);
            rt::set_index(&rt::g(n::G__ROWS_CACHE), &V::tuple(vec![rt::b(B::id, &[v_entries.clone()], &[])?, v_key.clone()]), w1071)?;
        }
    }
    if rt::is_none(&v_stands_down) {
        return Ok(rt::b(B::list, &[v_ranked_items.clone()], &[])?);
    }
    return Ok(V::list({ let mut l1072: Vec<V> = Vec::new();
    for x1073 in rt::iter(&v_ranked_items)? {
    let v_row = x1073;
    if !!rt::truthy(&rt::call(&v_stands_down.clone(), &[rt::index(&v_row, &V::Int(5))?], &[])?) { continue; }
    l1072.push(v_row.clone());
    }
l1072 }));
}
static SIG__line_rows: rt::Sig = rt::Sig { name: "_line_rows", params: &["forms", "typed", "entries", "by_domain", "every", "named", "frame", "stands_down", "framed", "ask_names", "ask_said"], positional: 11, vararg: false, kwarg: false };

/// Every entry the line reaches, scored: the work one reading of one line costs.
pub fn _scanned_rows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_typed = a[1].clone();
    let mut v_entries = a[2].clone();
    let mut v_by_domain = a[3].clone();
    let mut v_every = a[4].clone();
    let mut v_named = a[5].clone();
    let mut v_frame = a[6].clone();
    let mut v_framed = a[7].clone();
    let mut v_ask_names = a[8].clone();
    let mut v_ask_said = a[9].clone();
    let mut v_ranked_items = V::Undef;
    let mut v_ask_forms = V::Undef;
    let mut v_ask_line = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_asked_seen = V::Undef;
    let mut v_item = V::Undef;
    let mut v_value = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_ranked = V::Undef;
    let mut v_asked = V::Undef;
    let mut v_run = V::Undef;
    let mut v_longest = V::Undef;
    v_ranked_items = V::list(vec![]);
    v_ask_forms = V::list({ let mut l1074: Vec<V> = Vec::new();
    for x1075 in rt::iter(&v_ask_names)? {
    let v_word = x1075;
    l1074.push(self::_forms(&[v_word.clone()])?);
    }
l1074 });
    v_ask_line = V::list({ let mut l1076: Vec<V> = Vec::new();
    for x1077 in rt::iter(&v_ask_said)? {
    let v_word = x1077;
    l1076.push(self::_forms(&[v_word.clone()])?);
    }
l1076 });
    v_seen = V::dict(rt::Dict::default());
    v_asked_seen = V::dict(rt::Dict::default());
    'l1081: for x1080 in rt::iter(&self::_reaching(&[v_entries.clone(), v_forms.clone()])?)? {
        v_item = x1080;
        v_value = self::score(&[v_item.clone(), v_forms.clone(), v_typed.clone(), v_seen.clone(), v_frame.clone(), v_framed.clone()])?;
        if !rt::truthy(&v_value) {
            continue 'l1081;
        }
        v_domain = { let o1082 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o1082) { o1082 } else { rt::k(K + 1 /*  */).clone() } };
        v_ranked = self::_rank(&[v_item.clone(), v_forms.clone(), { let o1083 = rt::get(&v_by_domain, &v_domain)?; if rt::truthy(&o1083) { o1083 } else { v_every.clone() } }, v_seen.clone()])?;
        v_asked = if rt::truthy(&self::_only_the_want(&[v_item.clone(), v_forms.clone(), v_seen.clone()])?) { V::Int(0) } else { V::Int(1) };
        v_run = self::_the_longest_run(&[v_item.clone(), v_ask_line.clone(), v_ask_forms.clone(), v_asked_seen.clone()])?;
        let _ = rt::method(&v_ranked_items, "append", &[V::tuple(vec![v_asked.clone(), v_ranked.clone(), self::_plans_it(&[v_item.clone(), v_forms.clone()])?, self::_names_one(&[v_item.clone(), v_named.clone()])?, V::int(rt::len(&rt::getattr(&v_item, "key")?)?), v_item.clone(), v_run.clone()])], &[])?;
    }
    v_longest = rt::b(B::max, &[rt::generator({ let mut l1084: Vec<V> = Vec::new();
    for x1085 in rt::iter(&v_ranked_items)? {
    let v_row = x1085;
    l1084.push(rt::index(&v_row, &V::Int(6))?);
    }
l1084 })], &[("default", V::Int(0))])?;
    if rt::truthy(&v_longest) {
        v_ranked_items = V::list({ let mut l1086: Vec<V> = Vec::new();
        for x1087 in rt::iter(&v_ranked_items)? {
        let v_row = x1087;
        l1086.push(rt::add(&rt::slice(&v_row, &V::None, &V::Int(6), &V::None)?, &V::tuple(vec![if rt::eq(&rt::index(&v_row, &V::Int(6))?, &v_longest) { V::Int(1) } else { V::Int(0) }]))?);
        }
l1086 });
    }
    return Ok(v_ranked_items.clone());
}
static SIG__scanned_rows: rt::Sig = rt::Sig { name: "_scanned_rows", params: &["forms", "typed", "entries", "by_domain", "every", "named", "frame", "framed", "ask_names", "ask_said"], positional: 10, vararg: false, kwarg: false };

/// How many words of the question half one key part of this entry accounts for, or 0.
///
/// A name of the question half has to be in what matched: the ask's own words ("what", "get",
/// "should") are the vocabulary of asking and a card that keys one of them is not on the ask.
/// Past that, the length of the run is the whole reading, because a card that keys a phrase of
/// two words of the ask is more about it than one that keys a single word of it.
///
/// The memo of matches is the caller's and holds no entry yet: `seen` in the scan is keyed by
/// id(part) alone, so reusing it would hand back the matches found in the whole line, which is
/// every part that reached the line at all.
pub fn _the_longest_run(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_ask_line = a[1].clone();
    let mut v_name_forms = a[2].clone();
    let mut v_asked_seen = a[3].clone();
    let mut v_wanted = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_best = V::Undef;
    let mut v_part = V::Undef;
    let mut v_weight = V::Undef;
    let mut v_words = V::Undef;
    let mut v_span = V::Undef;
    v_wanted = rt::b(B::set, &[], &[])?;
    'l1089: for x1088 in rt::iter(&v_name_forms)? {
        v_forms = x1088;
        let z1090 = v_forms.clone();
        rt::ior(&mut v_wanted, &z1090)?;
    }
    v_best = V::Int(0);
    'l1093: for x1091 in rt::iter(&{ let o1092 = rt::getattr(&v_item, "key")?; if rt::truthy(&o1092) { o1092 } else { rt::k(K + 8).clone() } })? {
        v_part = x1091;
        'l1095: for x1094 in rt::iter(&self::_part_matches(&[v_part.clone(), v_ask_line.clone(), v_asked_seen.clone()])?)? {
            let w1096 = x1094;
            let u1096 = rt::unpack(&w1096, 3)?;
            v_weight = u1096[0].clone();
            v_words = u1096[1].clone();
            v_span = u1096[2].clone();
            if (!rt::truthy(&v_weight) || rt::le(&V::int(rt::len(&v_span)?), &v_best)?) {
                continue 'l1095;
            }
            if !{ let mut r1097 = false;
            'g1097: for x1098 in rt::iter(&v_words)? {
            let v_word = x1098;
            if rt::meets(&self::_forms(&[rt::str(&v_word)])?, &v_wanted)? { r1097 = true; break 'g1097; }
            }
r1097 } {
                continue 'l1095;
            }
            v_best = V::int(rt::len(&v_span)?);
        }
    }
    return Ok(v_best.clone());
}
static SIG__the_longest_run: rt::Sig = rt::Sig { name: "_the_longest_run", params: &["item", "ask_line", "name_forms", "asked_seen"], positional: 4, vararg: false, kwarg: false };

/// The order two entries compete in: asked, on the ask, score, plan, the named thing, parts.
pub fn _row_order(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_row = a[0].clone();
    return Ok(V::tuple(vec![rt::index(&v_row, &V::Int(0))?, rt::index(&v_row, &V::Int(6))?, rt::index(&v_row, &V::Int(1))?, rt::index(&v_row, &V::Int(2))?, rt::index(&v_row, &V::Int(3))?, rt::index(&v_row, &V::Int(4))?]));
}
static SIG__row_order: rt::Sig = rt::Sig { name: "_row_order", params: &["row"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line reaches a clearly better entry than the line without its clause.
///
/// A margin, not a straight comparison: reading the left-out thing as the subject beats the
/// rest of the line by one rank point in plenty of lines where it is wrong ("how do i stop my
/// baby crying without picking him up" reaches the skin-picking entry that way), and the entry
/// that wins here has to win by more than that to be believed.
pub fn _plainer(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_plain = a[0].clone();
    let mut v_framed = a[1].clone();
    let mut v_margin = a[2].clone();
    let mut v_better = V::Undef;
    let mut v_other = V::Undef;
    v_better = rt::b(B::max, &[rt::generator({ let mut l1099: Vec<V> = Vec::new();
    for x1100 in rt::iter(&v_plain)? {
    let v_row = x1100;
    l1099.push(rt::slice(&v_row, &V::None, &V::Int(2), &V::None)?);
    }
l1099 })], &[])?;
    v_other = rt::b(B::max, &[rt::generator({ let mut l1101: Vec<V> = Vec::new();
    for x1102 in rt::iter(&v_framed)? {
    let v_row = x1102;
    l1101.push(rt::slice(&v_row, &V::None, &V::Int(2), &V::None)?);
    }
l1101 })], &[])?;
    return Ok(V::Bool((rt::gt(&rt::index(&v_better, &V::Int(0))?, &rt::index(&v_other, &V::Int(0))?)? || rt::ge(&rt::index(&v_better, &V::Int(1))?, &rt::add(&rt::index(&v_other, &V::Int(1))?, &v_margin)?)?)));
}
static SIG__plainer: rt::Sig = rt::Sig { name: "_plainer", params: &["plain", "framed", "margin"], positional: 3, vararg: false, kwarg: false };

/// True when the whole line's fault row is the answer, not a card about a different question.
///
/// The whole line beats the line with its "without" clause emptied by one rank point on plenty
/// of lines where reading the clause as the subject is wrong, which is what the margin in
/// `_plainer` is for. A clause that names a fault of the thing in hand is the question, so the
/// whole line may win by that one point, but only where the rest of the line has no answer of
/// its own. Two things have to hold.
///
/// The row the whole line reaches is in the same domain as a row the rest of the line reaches:
/// a clause that buys a row from another domain has changed the subject, not answered the line
/// ("how do i say sorry without it sounding fake" is an apology, not a phishing warning).
///
/// And the row the rest of the line reaches is a stand-in list rather than an answer: an entry
/// whose key is what to use instead of something is not the how-to the person asked for, so the
/// fault card beside it is better. "how do i fry eggs without them sticking" reached the egg
/// swap ("one egg becomes 60g of yoghurt") and wanted the pan.
///
///     how do i fry eggs without them sticking   -> egg swap (a stand-in list) / fix-sticking
///     how do i cook salmon without it sticking  -> the salmon method: the answer, not a card
///     how do i paint a door without it dripping -> the door how-to: not a ceiling stain card
///     how do i iron a shirt without it shining  -> the shirt how-to, not the scorch card
///
/// Measured on the deck's "without it" lines: the salmon, door, shirt and puppy lines keep the
/// how-to they had, and the egg line gets the pan.
pub fn _the_subjects_own_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_forms = a[0].clone();
    let mut v_item = a[1].clone();
    let mut v_rows = a[2].clone();
    let mut v_domain = V::Undef;
    v_domain = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), V::None], &[])?;
    if (!rt::truthy(&v_domain) || !rt::truthy(&self::_a_clause_about_the_thing(&[v_forms.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if !{ let mut r1103 = false;
    'g1103: for x1104 in rt::iter(&v_rows)? {
    let v_row = x1104;
    if rt::eq(&rt::b(B::getattr_, &[rt::index(&v_row, &V::Int(5))?, rt::k(K + 113 /* domain */).clone(), V::None], &[])?, &v_domain) { r1103 = true; break 'g1103; }
    }
r1103 } {
        return Ok(V::Bool(false));
    }
    return Ok(self::_offers_a_substitute(&[rt::index(&rt::b(B::max, &[v_rows.clone()], &[("key", rt::g(n::G__row_order))])?, &V::Int(5))?])?);
}
static SIG__the_subjects_own_row: rt::Sig = rt::Sig { name: "_the_subjects_own_row", params: &["forms", "item", "rows"], positional: 3, vararg: false, kwarg: false };

/// True when this entry exists to say what can stand in for something else.
pub fn _offers_a_substitute(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    'l1106: for x1105 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x1105;
        'l1108: for x1107 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x1107;
            if (rt::isa(&v_alternative, &[B::str]) && rt::meets(&rt::b(B::set, &[rt::split(&rt::lower(&v_alternative)?)?], &[])?, &rt::g(n::G_SUBSTITUTE_WORDS))?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__offers_a_substitute: rt::Sig = rt::Sig { name: "_offers_a_substitute", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when this part is the other one, or a part of it.
pub fn _inside(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_other = a[1].clone();
    let mut v_seen = V::Undef;
    v_seen = V::Int(0);
    'l1109: loop {
        if !(rt::truthy(&v_part) && rt::lt(&v_seen, &V::Int(4))?) { break 'l1109; }
        if rt::meets(&self::_forms(&[v_part.clone()])?, &self::_forms(&[v_other.clone()])?)? {
            return Ok(V::Bool(true));
        }
        v_part = rt::method(&rt::g(n::G_PART_INSIDE), "get", &[v_part.clone(), rt::k(K + 1 /*  */).clone()], &[])?;
        let z1110 = V::Int(1);
        rt::iadd(&mut v_seen, &z1110)?;
    }
    return Ok(V::Bool(false));
}
static SIG__inside: rt::Sig = rt::Sig { name: "_inside", params: &["part", "other"], positional: 2, vararg: false, kwarg: false };

/// True when the body word at `index` sits beside a cut of meat, so it names the cut.
pub fn _a_cut_of_meat(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_near = V::Undef;
    v_near = V::list({ let mut l1111: Vec<V> = Vec::new();
    for x1112 in rt::iter(&V::tuple(vec![rt::sub(&v_index, &V::Int(2))?, rt::sub(&v_index, &V::Int(1))?, rt::add(&v_index, &V::Int(1))?, rt::add(&v_index, &V::Int(2))?]))? {
    let v_at = x1112;
    if !{ let c1113_0 = V::Int(0); let c1113_1 = v_at.clone(); rt::le(&c1113_0, &c1113_1)? && { let c1113_2 = V::int(rt::len(&v_words)?); rt::lt(&c1113_1, &c1113_2)? } } { continue; }
    l1111.push(rt::lower(&rt::str(&rt::index(&v_words, &v_at)?))?);
    }
l1111 });
    return Ok(V::Bool({ let mut r1114 = false;
    'g1114: for x1115 in rt::iter(&v_near)? {
    let v_word = x1115;
    if rt::contains(&rt::g(n::G__CUT_BESIDE), &v_word)? { r1114 = true; break 'g1114; }
    }
r1114 }));
}
static SIG__a_cut_of_meat: rt::Sig = rt::Sig { name: "_a_cut_of_meat", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// The body parts the line names, without a "back" that only says the thing returned.
pub fn _body_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_parts = rt::b(B::set, &[], &[])?;
    'l1118: for x1116 in rt::iter(&rt::b(B::enumerate, &[{ let o1117 = v_words.clone(); if rt::truthy(&o1117) { o1117 } else { rt::k(K + 8).clone() } }], &[])?)? {
        let w1119 = x1116;
        let u1119 = rt::unpack(&w1119, 2)?;
        v_index = u1119[0].clone();
        v_word = u1119[1].clone();
        v_word = rt::lower(&rt::str(&v_word))?;
        if !rt::contains(&rt::g(n::G_BODY_WORDS), &v_word)? {
            continue 'l1118;
        }
        if (rt::eq_str(&v_word, "back") && rt::truthy(&v_index) && rt::contains(&rt::g(n::G_RETURNED_AFTER), &rt::lower(&rt::str(&rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)?))?)?) {
            continue 'l1118;
        }
        if rt::contains(&rt::g(n::G_GENERAL_BODY), &v_word)? {
            continue 'l1118;
        }
        if rt::truthy(&self::_a_cut_of_meat(&[v_words.clone(), v_index.clone()])?) {
            continue 'l1118;
        }
        let _ = rt::method(&v_parts, "add", &[v_word.clone()], &[])?;
    }
    return Ok(v_parts.clone());
}
static SIG__body_parts: rt::Sig = rt::Sig { name: "_body_parts", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The body parts this entry's key is written on.
///
/// Read with the same eye as the line: a key that says "keeps coming back" names no part, and
/// the entry that answers a rash which returns is still the answer to ``the rash on my knee
/// keeps coming back``.
pub fn _key_body_parts(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_parts = V::Undef;
    let mut v_part = V::Undef;
    let mut v_alternative = V::Undef;
    v_parts = rt::b(B::set, &[], &[])?;
    'l1122: for x1120 in rt::iter(&{ let o1121 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 160 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1121) { o1121 } else { rt::k(K + 8).clone() } })? {
        v_part = x1120;
        'l1124: for x1123 in rt::iter(&if rt::isa(&v_part, &[B::tuple]) { v_part.clone() } else { V::tuple(vec![v_part.clone()]) })? {
            v_alternative = x1123;
            if rt::isa(&v_alternative, &[B::str]) {
                let z1125 = self::_body_parts(&[rt::split(&rt::lower(&v_alternative)?)?])?;
                rt::ior(&mut v_parts, &z1125)?;
            }
        }
    }
    return Ok(v_parts.clone());
}
static SIG__key_body_parts: rt::Sig = rt::Sig { name: "_key_body_parts", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// Whether this fence word names a body part the line says as something other than a part.
///
/// Only a single word that is a part can: a fence written on a phrase ("a mole on my back", "bad
/// back") says what it means, and is left alone. The word is only asked here after it was found
/// in the line, so it is in the line - the question is whether it is the part.
pub fn _a_part_the_line_does_not_have(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_parts_said = a[1].clone();
    let mut v_key = V::Undef;
    v_key = if rt::isa(&v_word, &[B::str]) { rt::lower(&rt::strip(&rt::str(&v_word))?)? } else { rt::k(K + 1 /*  */).clone() };
    if (!rt::truthy(&v_key) || rt::contains(&v_key, rt::k(K + 4 /*   */))? || !rt::contains(&rt::g(n::G_BODY_WORDS), &v_key)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&{ let o1126 = v_parts_said.clone(); if rt::truthy(&o1126) { o1126 } else { rt::k(K + 8).clone() } }, &v_key)?));
}
static SIG__a_part_the_line_does_not_have: rt::Sig = rt::Sig { name: "_a_part_the_line_does_not_have", params: &["word", "parts_said"], positional: 2, vararg: false, kwarg: false };

/// True when the entry is keyed on a body part the line does not have.
///
/// A line that names one part is about that part: an entry keyed on a different one answers a
/// question nobody asked, however well its other words fit ("pain" is in most of them). Only
/// entries whose key names a part are held to it, so a row about a return ("keeps coming
/// back") or a place is untouched, and a line that names no part at all is untouched too - the
/// filter narrows what a body word may reach, and never widens it.
///
/// A key that names many parts is not about one of them: `rash` lists the arm, the leg, the
/// chest and the back because a rash can be on any of them, and holding it to those words took
/// "the rash on my knee keeps coming back" off its own answer. Only a key written on one part,
/// or a part and its other name (`sore-knee` is "knee" and "kneecap"), says what the entry is
/// about. The words are compared by their loose forms, because the line says "my knees ache"
/// and the key says "knee".
pub fn _another_part(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_line_parts = a[1].clone();
    let mut v_parts = V::Undef;
    let mut v_said = V::Undef;
    if !rt::truthy(&v_line_parts) {
        return Ok(V::Bool(false));
    }
    v_parts = self::_key_body_parts(&[v_item.clone()])?;
    if (!rt::truthy(&v_parts) || rt::gt(&V::int(rt::len(&v_parts)?), &rt::g(n::G_SPECIFIC_PARTS))?) {
        return Ok(V::Bool(false));
    }
    v_said = rt::b(B::list, &[v_line_parts.clone()], &[])?;
    return Ok(V::Bool(!{ let mut r1127 = false;
    'g1127: for x1128 in rt::iter(&v_parts)? {
    let v_part = x1128;
    for x1129 in rt::iter(&v_said)? {
    let v_other = x1129;
    if rt::truthy(&self::_inside(&[v_other.clone(), v_part.clone()])?) { r1127 = true; break 'g1127; }
    }
    }
r1127 }));
}
static SIG__another_part: rt::Sig = rt::Sig { name: "_another_part", params: &["item", "line_parts"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks whether a thing is still fit to eat, drink or use.
pub fn _asks_if_it_is_still_good(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    if !rt::truthy(&v_typed) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__STILL_GOOD_ASHERS), "intersection", &[rt::generator({ let mut l1130: Vec<V> = Vec::new();
    for x1131 in rt::iter(&v_typed)? {
    let v_word = x1131;
    l1130.push(rt::lower(&rt::str(&v_word))?);
    }
l1130 })], &[])?)));
}
static SIG__asks_if_it_is_still_good: rt::Sig = rt::Sig { name: "_asks_if_it_is_still_good", params: &["typed"], positional: 1, vararg: false, kwarg: false };

/// True when the entry answers how long a thing keeps, where to keep it, or if it is fit.
pub fn _a_keeping_row(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_reply = V::Undef;
    v_reply = { let o1132 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 122 /* reply */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o1132) { o1132 } else { rt::k(K + 1 /*  */).clone() } };
    if !rt::isa(&v_reply, &[B::str]) {
        return Ok(self::_a_keeping_key(&[v_item.clone()])?);
    }
    if !rt::truthy(&v_reply) {
        return Ok(V::Bool(false));
    }
    v_reply = rt::add(&rt::add(rt::k(K + 4 /*   */), &rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::lower(&v_reply)?)?], &[])?)?, rt::k(K + 4 /*   */))?;
    return Ok(V::Bool(({ let mut r1133 = false;
    'g1133: for x1134 in rt::iter(&rt::g(n::G__KEEPING_ANSWER))? {
    let v_phrase = x1134;
    if rt::contains(&v_reply, &v_phrase)? { r1133 = true; break 'g1133; }
    }
r1133 } || rt::truthy(&rt::method(&rt::g(n::G__A_KEEP_AND_A_LENGTH), "search", &[v_reply.clone()], &[])?))));
}
static SIG__a_keeping_row: rt::Sig = rt::Sig { name: "_a_keeping_row", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// The key-word test, used only for a row whose reply is built at the turn.
pub fn _a_keeping_key(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_words = V::Undef;
    let v_collect = rt::cell(V::Undef);
    v_words = rt::b(B::set, &[], &[])?;
    v_collect.set({ static SIG: rt::Sig = rt::Sig { name: "collect", params: &["part"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_collect = v_collect.clone(); let v_words = v_words.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_part = a[0].clone();
    let mut v_inner = V::Undef;
    if rt::isa(&v_part, &[B::str]) {
        let _ = rt::method(&v_words, "update", &[rt::split(&rt::lower(&v_part)?)?], &[])?;
    } else {
        if rt::isa(&v_part, &[B::tuple, B::list, B::frozenset, B::set]) {
            'l1136: for x1135 in rt::iter(&v_part)? {
                v_inner = x1135;
                let _ = rt::call(&rt::bound(&v_collect.get(), "collect")?, &[v_inner.clone()], &[])?;
            }
        }
    }
    Ok(V::None)
}) });
    let _ = rt::call(&v_collect.get(), &[{ let o1137 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 160 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1137) { o1137 } else { rt::k(K + 8).clone() } }], &[])?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__KEEPING_WORDS), "intersection", &[v_words.clone()], &[])?)));
}
static SIG__a_keeping_key: rt::Sig = rt::Sig { name: "_a_keeping_key", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when the colour at *index* is the first word of a dress code ("black tie").
pub fn _a_dress_code(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    return Ok(V::Bool((rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? && rt::contains(rt::k(K + 165), &rt::index(&v_words, &v_index)?)? && rt::contains(&rt::g(n::G_A_DRESS_CODE_AFTER), &rt::lower(&rt::str(&rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?))?)?)));
}
static SIG__a_dress_code: rt::Sig = rt::Sig { name: "_a_dress_code", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the colour at *index* is the subject, not the adjective of a thing.
///
/// Read from the word after it: a verdict carries the ask on the colour ("is white ok"), a
/// function word hands the ask on to what comes later ("should i wear white to a wedding"), and
/// something worn or another colour makes the colour an adjective of clothes ("a white shirt",
/// "black and white"). Any other noun takes the colour with it ("a white cake", "a black dog"),
/// and then the line is not a question about what to wear.
pub fn _the_colour_is_the_whole_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_after = V::Undef;
    let mut v_word = V::Undef;
    if rt::ge(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_words)?))? {
        return Ok(V::Bool(true));
    }
    v_after = rt::add(&v_index, &V::Int(1))?;
    if (rt::eq(&V::int(rt::len(&rt::str(&rt::index(&v_words, &v_after)?))?), &V::Int(1)) && rt::lt(&rt::add(&v_after, &V::Int(1))?, &V::int(rt::len(&v_words)?))?) {
        let z1138 = V::Int(1);
        rt::iadd(&mut v_after, &z1138)?;
    }
    v_word = rt::method(&rt::lower(&rt::str(&rt::index(&v_words, &v_after)?))?, "strip", &[rt::k(K + 166 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone()], &[])?;
    if !rt::truthy(&v_word) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::contains(&rt::g(n::G_AFTER_A_COLOUR_STANDS), &v_word)? || rt::contains(&rt::g(n::G_WORN_AFTER_A_COLOUR), &v_word)? || rt::contains(&rt::g(n::G_COLOUR_WORDS), &v_word)?)));
}
static SIG__the_colour_is_the_whole_ask: rt::Sig = rt::Sig { name: "_the_colour_is_the_whole_ask", params: &["words", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks about a colour of something worn, so it asks what to put on.
///
/// Read from the line as typed, like `asks_what_to_wear`, and it takes either the line as a
/// string or the reading: the reading's own words carry the conversation's topic along with
/// them, and a carried topic is what made a colour question about the garden.
pub fn a_colour_is_worn(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    let mut v_typing = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_first = V::Undef;
    if rt::isa(&v_understood, &[B::str]) {
        v_understood = { let mut d1139 = rt::Dict::default();
rt::dict_put(&mut d1139, rt::k(K + 2 /* text */).clone(), v_understood.clone())?;
V::dict(d1139) };
    }
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_said = rt::str(&{ let o1141 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1141) { o1141 } else { { let o1140 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1140) { o1140 } else { rt::k(K + 1 /*  */).clone() } } } });
    if !rt::truthy(&v_said) {
        v_words = rt::get(&v_understood, rt::k(K + 13 /* words */))?;
        v_said = if rt::isa(&v_words, &[B::list, B::tuple]) { rt::join(rt::k(K + 4 /*   */), { let mut l1142: Vec<V> = Vec::new();
        for x1143 in rt::iter(&v_words)? {
        let v_word = x1143;
        l1142.push(rt::str(&v_word));
        }
l1142 })? } else { rt::k(K + 1 /*  */).clone() };
    }
    v_typing = self::tokens(&[v_said.clone()])?;
    v_typed = rt::b(B::set, &[v_typing.clone()], &[])?;
    if !rt::meets(&v_typed, &rt::g(n::G_COLOUR_ASKED_WORDS))? {
        return Ok(V::Bool(false));
    }
    if !{ let mut r1144 = false;
    'g1144: for x1145 in rt::iter(&rt::b(B::enumerate, &[v_typing.clone()], &[])?)? {
    let u1146 = rt::unpack(&x1145, 2)?;
    let v_index = u1146[0].clone();
    let v_word = u1146[1].clone();
    if (rt::contains(&rt::g(n::G_COLOUR_ASKED_WORDS), &v_word)? && !rt::truthy(&self::_a_dress_code(&[v_typing.clone(), v_index.clone()])?) && rt::truthy(&self::_the_colour_is_the_whole_ask(&[v_typing.clone(), v_index.clone()])?)) { r1144 = true; break 'g1144; }
    }
r1144 } {
        return Ok(V::Bool(false));
    }
    if !(rt::meets(&rt::g(n::G_WEARING), &v_typed)? || rt::truthy(&rt::method(&rt::g(n::G_OCCASION), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[v_typing.clone()], &[])?], &[])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&rt::get(&v_understood, rt::k(K + 67 /* kind */))?, "question") || rt::contains(&v_said, rt::k(K + 167 /* ? */))?) {
        return Ok(V::Bool(true));
    }
    v_first = 'n1147: {     for x1148 in rt::iter(&self::tokens(&[v_said.clone()])?)? {
    let v_word = x1148;
    if !!rt::eq_str(&v_word, "so") { continue; }
    break 'n1147 v_word.clone();
    }
rt::k(K + 1 /*  */).clone() };
    return Ok(V::Bool((rt::contains(&rt::g(n::G_ASKING_FIRST), &v_first)? || rt::truthy(&rt::method(&rt::g(n::G_A_COLOUR_ASKED), "search", &[v_said.clone()], &[])?))));
}
static SIG_a_colour_is_worn: rt::Sig = rt::Sig { name: "a_colour_is_worn", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The line's words with a colour it used as a colour taken out, or None when it used none.
pub fn _the_words_without_a_colour(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_kept = V::Undef;
    v_said = V::set({ let mut t1149 = rt::Set::default();
    for x1150 in rt::iter(&rt::method(&rt::g(n::G_A_COLOUR_USED), "finditer", &[rt::str(&{ let o1151 = v_clean.clone(); if rt::truthy(&o1151) { o1151 } else { rt::k(K + 1 /*  */).clone() } })], &[])?)? {
    let v_match = x1150;
    let y1149 = rt::lower(&rt::method(&v_match, "group", &[rt::k(K + 169 /* colour */).clone()], &[])?)?;
    rt::set_put(&mut t1149, y1149)?;
    }
t1149 });
    let z1152 = rt::g(n::G_COLOUR_WORDS);
    rt::iand(&mut v_said, &z1152)?;
    if !rt::truthy(&v_said) {
        return Ok(V::None);
    }
    v_kept = V::list({ let mut l1153: Vec<V> = Vec::new();
    for x1154 in rt::iter(&v_words)? {
    let v_word = x1154;
    if !!rt::contains(&v_said, &rt::lower(&rt::str(&v_word))?)? { continue; }
    l1153.push(v_word.clone());
    }
l1153 });
    if (!rt::truthy(&v_kept) || rt::eq(&V::int(rt::len(&v_kept)?), &V::int(rt::len(&v_words)?))) {
        return Ok(V::None);
    }
    return Ok(v_kept.clone());
}
static SIG__the_words_without_a_colour: rt::Sig = rt::Sig { name: "_the_words_without_a_colour", params: &["clean", "words"], positional: 2, vararg: false, kwarg: false };

/// Every word an entry is keyed on, flattened, so a line word can be looked for in it.
pub fn _the_key_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_entry = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_part = V::Undef;
    let mut v_one = V::Undef;
    v_said = rt::b(B::set, &[], &[])?;
    'l1157: for x1155 in rt::iter(&{ let o1156 = rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 160 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1156) { o1156 } else { rt::k(K + 8).clone() } })? {
        v_part = x1155;
        if rt::isa(&v_part, &[B::str]) {
            let _ = rt::method(&v_said, "update", &[rt::split(&rt::lower(&v_part)?)?], &[])?;
        } else {
            'l1159: for x1158 in rt::iter(&v_part)? {
                v_one = x1158;
                let _ = rt::method(&v_said, "update", &[rt::split(&rt::lower(&rt::str(&v_one))?)?], &[])?;
            }
        }
    }
    return Ok(v_said.clone());
}
static SIG__the_key_words: rt::Sig = rt::Sig { name: "_the_key_words", params: &["entry"], positional: 1, vararg: false, kwarg: false };

/// The family a matched occasion belongs to, or "" when it has no clothes card of its own.
pub fn _the_occasion_family(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_phrase = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_family = V::Undef;
    let mut v_members = V::Undef;
    v_word = rt::strip(&rt::lower(&rt::str(&{ let o1160 = v_phrase.clone(); if rt::truthy(&o1160) { o1160 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    'l1162: for x1161 in rt::iter(&rt::method(&rt::g(n::G_THE_SAME_OCCASION), "items", &[], &[])?)? {
        let w1163 = x1161;
        let u1163 = rt::unpack(&w1163, 2)?;
        v_family = u1163[0].clone();
        v_members = u1163[1].clone();
        if (rt::contains(&v_members, &v_word)? || rt::truthy(&rt::method(&v_word, "startswith", &[v_family.clone()], &[])?)) {
            return Ok(v_family.clone());
        }
    }
    return Ok(rt::k(K + 1 /*  */).clone());
}
static SIG__the_occasion_family: rt::Sig = rt::Sig { name: "_the_occasion_family", params: &["phrase"], positional: 1, vararg: false, kwarg: false };

/// The words an entry may be keyed on, for the occasion this line names itself.
///
/// Read from the line as typed: an occasion carried over from an earlier turn is not what the
/// person named this time, and a card for it would answer a question they did not ask.
pub fn _the_occasion_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_typed = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_family = V::Undef;
    v_said = rt::join(rt::k(K + 4 /*   */), { let mut l1164: Vec<V> = Vec::new();
    for x1165 in rt::iter(&v_typed)? {
    let v_word = x1165;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1164.push(rt::str(&v_word));
    }
l1164 })?;
    v_found = rt::b(B::set, &[], &[])?;
    'l1167: for x1166 in rt::iter(&rt::method(&rt::g(n::G_OCCASION), "finditer", &[v_said.clone()], &[])?)? {
        v_match = x1166;
        v_family = self::_the_occasion_family(&[rt::method(&v_match, "group", &[V::Int(0)], &[])?])?;
        if rt::truthy(&v_family) {
            let z1168 = rt::index(&rt::g(n::G_THE_SAME_OCCASION), &v_family)?;
            rt::ior(&mut v_found, &z1168)?;
        }
    }
    return Ok(v_found.clone());
}
static SIG__the_occasion_words: rt::Sig = rt::Sig { name: "_the_occasion_words", params: &["typed"], positional: 1, vararg: false, kwarg: false };

/// The clothes card for the occasion the line names, when it is not the card reached.
///
/// Only a colour asked about what to wear gets here (see `a_colour_is_worn`), and only a clothes
/// entry that is keyed on the occasion can take the turn: the line still has to reach it, so a
/// row that does not fit is no answer and the line keeps the one it had.
pub fn _the_card_for_the_occasion_asked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = a[2].clone();
    let mut v_clean = a[3].clone();
    let mut v_forms = a[4].clone();
    let mut v_typed = a[5].clone();
    let mut v_entries = a[6].clone();
    let mut v_by_domain = a[7].clone();
    let mut v_every = a[8].clone();
    let mut v_reject = a[9].clone();
    let mut v_asked = V::Undef;
    let mut v_for_this = V::Undef;
    let mut v_again = V::Undef;
    v_asked = self::_the_occasion_words(&[v_typed.clone()])?;
    if !rt::truthy(&v_asked) {
        return Ok(v_found.clone());
    }
    if (!rt::is_none(&v_found) && rt::meets(&self::_the_key_words(&[v_found.clone()])?, &v_asked)?) {
        return Ok(v_found.clone());
    }
    v_for_this = V::list({ let mut l1169: Vec<V> = Vec::new();
    for x1170 in rt::iter(&v_entries)? {
    let v_entry = x1170;
    if !(rt::eq_str(&rt::str(&rt::b(B::getattr_, &[v_entry.clone(), rt::k(K + 113 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?), "clothing") && rt::meets(&self::_the_key_words(&[v_entry.clone()])?, &v_asked)?) { continue; }
    l1169.push(v_entry.clone());
    }
l1169 });
    if !rt::truthy(&v_for_this) {
        return Ok(v_found.clone());
    }
    v_again = self::_best(&[v_understood.clone(), v_words.clone(), v_clean.clone(), v_forms.clone(), v_typed.clone(), v_for_this.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), V::Bool(false)])?;
    return Ok(if !rt::is_none(&v_again) { v_again.clone() } else { v_found.clone() });
}
static SIG__the_card_for_the_occasion_asked: rt::Sig = rt::Sig { name: "_the_card_for_the_occasion_asked", params: &["found", "understood", "words", "clean", "forms", "typed", "entries", "by_domain", "every", "reject"], positional: 10, vararg: false, kwarg: false };

/// The entry the line reaches once a colour it used as a colour is left out, else `found`.
///
/// A colour word is not one of the line's subject words, so the answer that needs it is an answer
/// about something else: the line is read once more without it, and that entry answers the line
/// when it reaches one. Only an entry that has nothing else of the line in it is given up - an
/// entry keyed on the colour and on another word the line says is about that word ("the leaves
/// have gone brown" is the leaves entry, keyed on both) - and when the second read reaches
/// nothing the line keeps the answer it had, so a colour the knowledge base does answer is not
/// taken away from a person who asked about it.
pub fn _the_answer_the_colour_dragged_in(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_found = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_words = a[2].clone();
    let mut v_clean = a[3].clone();
    let mut v_entries = a[4].clone();
    let mut v_by_domain = a[5].clone();
    let mut v_every = a[6].clone();
    let mut v_reject = a[7].clone();
    let mut v_kept = V::Undef;
    let mut v_others = V::Undef;
    let mut v_again = V::Undef;
    v_kept = self::_the_words_without_a_colour(&[v_clean.clone(), v_words.clone()])?;
    if (rt::is_none(&v_kept) || rt::is_none(&v_found)) {
        return Ok(v_found.clone());
    }
    v_others = rt::sub(&V::set({ let mut t1171 = rt::Set::default();
    for x1172 in rt::iter(&v_kept)? {
    let v_word = x1172;
    let y1171 = rt::lower(&rt::str(&v_word))?;
    rt::set_put(&mut t1171, y1171)?;
    }
t1171 }), &rt::g(n::G__BARE_IN_A_KEY))?;
    if rt::meets(&v_others, &self::_the_key_words(&[v_found.clone()])?)? {
        return Ok(v_found.clone());
    }
    v_again = self::_best(&[v_understood.clone(), v_kept.clone(), rt::join(rt::k(K + 4 /*   */), { let mut l1173: Vec<V> = Vec::new();
    for x1174 in rt::iter(&v_kept)? {
    let v_word = x1174;
    l1173.push(rt::str(&v_word));
    }
l1173 })?, V::list({ let mut l1175: Vec<V> = Vec::new();
    for x1176 in rt::iter(&v_kept)? {
    let v_word = x1176;
    l1175.push(self::_forms(&[v_word.clone()])?);
    }
l1175 }), V::list({ let mut l1177: Vec<V> = Vec::new();
    for x1178 in rt::iter(&v_kept)? {
    let v_word = x1178;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1177.push(rt::lower(&v_word)?);
    }
l1177 }), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), V::Bool(false)])?;
    return Ok(if !rt::is_none(&v_again) { v_again.clone() } else { v_found.clone() });
}
static SIG__the_answer_the_colour_dragged_in: rt::Sig = rt::Sig { name: "_the_answer_the_colour_dragged_in", params: &["found", "understood", "words", "clean", "entries", "by_domain", "every", "reject"], positional: 8, vararg: false, kwarg: false };

/// The highest-ranked entry the line as typed reaches, or the one another reading reaches.
///
/// framed: the line is the subject inside an advice ask, which spends its other words on the
/// asking. Only the entries in ASK_FRAME_IDS read it that way (see `score`).
pub fn _best(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_forms = a[3].clone();
    let mut v_typed = a[4].clone();
    let mut v_entries = a[5].clone();
    let mut v_by_domain = a[6].clone();
    let mut v_every = a[7].clone();
    let mut v_reject = a[8].clone();
    let mut v_framed = a[9].clone();
    let mut v_line_parts = V::Undef;
    let mut v_kept = V::Undef;
    let mut v_keeping_question = V::Undef;
    let mut v_ask_names = V::Undef;
    let mut v_ask_said = V::Undef;
    let mut v_degrees_are_heat = V::Undef;
    let mut v_aged_a_thing = V::Undef;
    let mut v_cold_place = V::Undef;
    let mut v_rank = V::Undef;
    let mut v_ranked_items = V::Undef;
    let mut v_plain = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_ask_thing = V::Undef;
    let mut v_scene = V::Undef;
    let mut v_scene_only = V::Undef;
    let mut v_turned_down = V::Undef;
    let mut v_whole_line_first = V::Undef;
    let mut v__asked = V::Undef;
    let mut v__ranked = V::Undef;
    let mut v__plans = V::Undef;
    let mut v__named = V::Undef;
    let mut v__keys = V::Undef;
    let mut v_item = V::Undef;
    let mut v__on_ask = V::Undef;
    let mut v_says_ask = V::Undef;
    let mut v_says_scene = V::Undef;
    v_line_parts = self::_body_parts(&[v_words.clone()])?;
    v_kept = rt::get(&v_understood, rt::k(K + 171 /* kept */))?;
    v_keeping_question = { let o1179 = V::Bool(rt::truthy(&v_kept)); if !rt::truthy(&o1179) { o1179 } else { self::_asks_if_it_is_still_good(&[v_typed.clone()])? } };
    v_ask_names = self::_the_names_in_the_ask(&[v_understood.clone(), v_every.clone()])?;
    v_ask_said = self::_the_ask_in_order(&[v_understood.clone()])?;
    v_degrees_are_heat = self::_the_degrees_are_a_temperature(&[v_understood.clone()])?;
    v_aged_a_thing = self::the_years_are_a_things(&[v_understood.clone()])?;
    v_cold_place = V::None;
    if (!rt::truthy(&self::_speaker_is_feeling(&[v_typed.clone()])?) && !rt::truthy(&self::_the_person_says_they_are_cold(&[v_typed.clone()])?)) {
        v_cold_place = self::_the_place_the_line_says_is_cold(&[v_typed.clone()])?;
    }
    v_rank = { static SIG: rt::Sig = rt::Sig { name: "rank", params: &["reading", "filter_keeping"], positional: 2, vararg: false, kwarg: false }; let defaults = vec![]; let v_aged_a_thing = v_aged_a_thing.clone(); let v_ask_names = v_ask_names.clone(); let v_ask_said = v_ask_said.clone(); let v_by_domain = v_by_domain.clone(); let v_degrees_are_heat = v_degrees_are_heat.clone(); let v_entries = v_entries.clone(); let v_every = v_every.clone(); let v_forms = v_forms.clone(); let v_framed = v_framed.clone(); let v_line_parts = v_line_parts.clone(); let v_typed = v_typed.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_reading = a[0].clone();
    let mut v_filter_keeping = a[1].clone();
    let mut v_stands_down = V::Undef;
    let mut v_named = V::Undef;
    let mut v_reached = V::Undef;
    let mut v_plain_rows = V::Undef;
    v_stands_down = { static SIG: rt::Sig = rt::Sig { name: "stands_down", params: &["item"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; let v_aged_a_thing = v_aged_a_thing.clone(); let v_degrees_are_heat = v_degrees_are_heat.clone(); let v_filter_keeping = v_filter_keeping.clone(); let v_line_parts = v_line_parts.clone(); let v_reading = v_reading.clone();
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    if !rt::truthy(&self::guard_passes(&[v_item.clone(), v_reading.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_degrees_are_heat) && rt::truthy(&self::_answers_a_qualification(&[v_item.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_aged_a_thing) && rt::truthy(&self::_the_age_is_a_childs(&[v_item.clone()])?)) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_filter_keeping) && !rt::truthy(&self::_a_keeping_row(&[v_item.clone()])?)) {
        return Ok(V::Bool(true));
    }
    return Ok(self::_another_part(&[v_item.clone(), v_line_parts.clone()])?);
}) };
    v_named = self::_named_things(&[v_reading.clone()])?;
    v_reached = self::_line_rows(&[v_forms.clone(), v_typed.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_named.clone(), V::Bool(true), v_stands_down.clone(), v_framed.clone(), v_ask_names.clone(), v_ask_said.clone()])?;
    v_plain_rows = V::None;
    if rt::truthy(&rt::index(&self::_frame_masked(&[v_forms.clone()])?, &V::Int(1))?) {
        v_plain_rows = self::_line_rows(&[v_forms.clone(), v_typed.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_named.clone(), V::Bool(false), v_stands_down.clone(), v_framed.clone(), v_ask_names.clone(), v_ask_said.clone()])?;
        if rt::truthy(&v_plain_rows) {
            let _ = rt::method(&v_plain_rows, "sort", &[], &[("key", rt::g(n::G__row_order)), ("reverse", V::Bool(true))])?;
            if (!rt::truthy(&v_reached) || rt::truthy(&self::_plainer(&[v_plain_rows.clone(), v_reached.clone(), rt::default(n::G__plainer, 2)])?) || rt::truthy(&self::_offers_a_substitute(&[rt::index(&rt::index(&v_plain_rows, &V::Int(0))?, &V::Int(5))?])?) || rt::truthy(&self::_the_subjects_own_row(&[v_forms.clone(), rt::index(&rt::index(&v_plain_rows, &V::Int(0))?, &V::Int(5))?, v_reached.clone()])?)) {
                v_reached = v_plain_rows.clone();
            }
        }
    }
    return Ok(V::tuple(vec![v_reached.clone(), v_plain_rows.clone()]));
}) };
    let w1180 = rt::call(&v_rank.clone(), &[v_understood.clone(), v_keeping_question.clone()], &[])?;
    let u1180 = rt::unpack(&w1180, 2)?;
    v_ranked_items = u1180[0].clone();
    v_plain = u1180[1].clone();
    if (!rt::truthy(&v_ranked_items) && rt::truthy(&v_keeping_question)) {
        let w1184 = rt::call(&v_rank.clone(), &[{ let mut d1181 = rt::Dict::default();
        for x1182 in rt::iter(&rt::method(&v_understood, "items", &[], &[])?)? {
        let u1183 = rt::unpack(&x1182, 2)?;
        let v_k = u1183[0].clone();
        let v_v = u1183[1].clone();
        if !!rt::eq_str(&v_k, "kept") { continue; }
        let (a1181, b1181) = (v_k.clone(), v_v.clone());
        rt::dict_put(&mut d1181, a1181, b1181)?;
        }
V::dict(d1181) }, V::Bool(false)], &[])?;
        let u1184 = rt::unpack(&w1184, 2)?;
        v_ranked_items = u1184[0].clone();
        v_plain = u1184[1].clone();
    }
    if !rt::truthy(&v_ranked_items) {
        return Ok(self::_other_reading(&[v_understood.clone(), v_words.clone(), v_clean.clone(), v_entries.clone(), v_reject.clone()])?);
    }
    v_ranked_items = V::list({ let mut l1185: Vec<V> = Vec::new();
    for x1186 in rt::iter(&v_ranked_items)? {
    let v_row = x1186;
    if !rt::gt(&rt::index(&v_row, &V::Int(1))?, &V::Int(1))? { continue; }
    l1185.push(v_row.clone());
    }
l1185 });
    if !rt::truthy(&v_ranked_items) {
        return Ok(self::_other_reading(&[v_understood.clone(), v_words.clone(), v_clean.clone(), v_entries.clone(), v_reject.clone()])?);
    }
    let _ = rt::method(&v_ranked_items, "sort", &[], &[("key", rt::g(n::G__row_order)), ("reverse", V::Bool(true))])?;
    if !rt::is_none(&v_cold_place) {
        v_ranked_items = self::_the_card_for_the_place_first(&[v_cold_place.clone(), v_ranked_items.clone()])?;
    }
    v_carried = self::_the_subject_the_line_leans_on(&[v_understood.clone()])?;
    v_ask_thing = rt::get(&v_understood, rt::k(K + 172 /* ask_subject */))?;
    v_scene = rt::get(&v_understood, rt::k(K + 173 /* setting */))?;
    v_scene_only = V::Bool((rt::isa(&v_ask_thing, &[B::str]) && rt::isa(&v_scene, &[B::str]) && !rt::eq(&v_ask_thing, &v_scene) && !rt::truthy(&self::_says_what_is_missing(&[v_understood.clone()])?) && rt::eq(&self::_is_a_person(&[v_understood.clone(), v_ask_thing.clone()])?, &self::_is_a_person(&[v_understood.clone(), v_scene.clone()])?)));
    v_turned_down = rt::b(B::set, &[], &[])?;
    'l1188: for x1187 in rt::iter(rt::k(K + 174))? {
        v_whole_line_first = x1187;
        'l1190: for x1189 in rt::iter(&v_ranked_items)? {
            let w1191 = x1189;
            let u1191 = rt::unpack(&w1191, 7)?;
            v__asked = u1191[0].clone();
            v__ranked = u1191[1].clone();
            v__plans = u1191[2].clone();
            v__named = u1191[3].clone();
            v__keys = u1191[4].clone();
            v_item = u1191[5].clone();
            v__on_ask = u1191[6].clone();
            if (!rt::is_none(&v_reject) && rt::truthy(&rt::call(&v_reject.clone(), &[v_item.clone()], &[])?)) {
                let _ = rt::method(&v_turned_down, "add", &[rt::getattr(&v_item, "id")?], &[])?;
                continue 'l1190;
            }
            if rt::truthy(&self::_the_subject_it_avoids(&[v_item.clone(), v_forms.clone(), v_carried.clone(), V::None])?) {
                continue 'l1190;
            }
            if !rt::truthy(&v_scene_only) {
                return Ok(v_item.clone());
            }
            v_says_ask = self::about(&[v_item.clone(), v_ask_thing.clone()])?;
            v_says_scene = self::about(&[v_item.clone(), v_scene.clone()])?;
            if (rt::truthy(&v_says_scene) && !rt::truthy(&v_says_ask)) {
                continue 'l1190;
            }
            if (rt::truthy(&v_says_scene) && rt::truthy(&v_whole_line_first)) {
                continue 'l1190;
            }
            return Ok(v_item.clone());
        }
        let _ = rt::method(&v_turned_down, "clear", &[], &[])?;
    }
    if !rt::is_none(&v_plain) {
        'l1193: for x1192 in rt::iter(&v_plain)? {
            let w1194 = x1192;
            let u1194 = rt::unpack(&w1194, 7)?;
            v__asked = u1194[0].clone();
            v__ranked = u1194[1].clone();
            v__plans = u1194[2].clone();
            v__named = u1194[3].clone();
            v__keys = u1194[4].clone();
            v_item = u1194[5].clone();
            v__on_ask = u1194[6].clone();
            if rt::contains(&v_turned_down, &rt::getattr(&v_item, "id")?)? {
                continue 'l1193;
            }
            if (!rt::is_none(&v_reject) && rt::truthy(&rt::call(&v_reject.clone(), &[v_item.clone()], &[])?)) {
                continue 'l1193;
            }
            if rt::truthy(&self::_the_subject_it_avoids(&[v_item.clone(), v_forms.clone(), v_carried.clone(), V::None])?) {
                continue 'l1193;
            }
            return Ok(v_item.clone());
        }
    }
    return Ok(self::_other_reading(&[v_understood.clone(), v_words.clone(), v_clean.clone(), v_entries.clone(), v_reject.clone()])?);
}
static SIG__best: rt::Sig = rt::Sig { name: "_best", params: &["understood", "words", "clean", "forms", "typed", "entries", "by_domain", "every", "reject", "framed"], positional: 10, vararg: false, kwarg: false };

/// The same words said for one person, or None when the line says "we" nowhere.
pub fn _household_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_shifted = V::Undef;
    v_shifted = V::list({ let mut l1195: Vec<V> = Vec::new();
    for x1196 in rt::iter(&v_words)? {
    let v_word = x1196;
    l1195.push(rt::method(&rt::g(n::G_HOUSEHOLD_WORDS), "get", &[rt::lower(&rt::str(&v_word))?, v_word.clone()], &[])?);
    }
l1195 });
    return Ok(if !rt::eq(&v_shifted, &rt::b(B::list, &[v_words.clone()], &[])?) { v_shifted.clone() } else { V::None });
}
static SIG__household_reading: rt::Sig = rt::Sig { name: "_household_reading", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The same line read another way, when the line as typed reached nothing that answers.
///
/// Two readings sit beside the words a line was typed as. `plain` is the line with the words
/// that are near a key word repaired in place ("wot shud i get me mum 4 xmas", "my scrambeld
/// eggs come out rubbrey"); the understanding layer's `norm` is the line with its chat forms
/// and missing apostrophes put right, which reaches a key a repair cannot ("what shood i cook
/// tonight" carries no `what should i cook`). Both are tried only after the line as typed has
/// found nothing, or found only entries that turned it down, so an answer that stands today
/// cannot change.
///
/// A third reading is the line said for one person instead of a household, which is what the
/// keys are written in (`_household_reading`). It comes last, after the two repairs, because a
/// line that has a word to fix needs the fix more.
pub fn _other_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_clean = a[2].clone();
    let mut v_entries = a[3].clone();
    let mut v_reject = a[4].clone();
    let mut v_plain = V::Undef;
    let mut v_again = V::Undef;
    let mut v_found = V::Undef;
    let mut v_tidied = V::Undef;
    let mut v_typed = V::Undef;
    let mut v_shifted = V::Undef;
    v_plain = rt::get(&v_understood, rt::k(K + 56 /* plain */))?;
    if (rt::isa(&v_plain, &[B::str]) && rt::truthy(&v_plain) && !rt::eq(&v_plain, &v_clean)) {
        v_again = { let mut d1197 = rt::Dict::default();
        for x1198 in rt::iter(&rt::method(&v_understood, "items", &[], &[])?)? {
        let u1199 = rt::unpack(&x1198, 2)?;
        let v_key = u1199[0].clone();
        let v_value = u1199[1].clone();
        if !!rt::eq_str(&v_key, "plain") { continue; }
        let (a1197, b1197) = (v_key.clone(), v_value.clone());
        rt::dict_put(&mut d1197, a1197, b1197)?;
        }
V::dict(d1197) };
        let w1200 = v_plain.clone();
        rt::set_index(&v_again, rt::k(K + 3 /* clean */), w1200)?;
        let w1203 = V::list({ let mut l1201: Vec<V> = Vec::new();
        for x1202 in rt::iter(&self::_words_of(&[v_plain.clone()])?)? {
        let v_word = x1202;
        l1201.push(rt::lower(&v_word)?);
        }
l1201 });
        rt::set_index(&v_again, rt::k(K + 13 /* words */), w1203)?;
        v_found = self::find(&[v_again.clone(), v_entries.clone(), v_reject.clone(), V::Bool(false)])?;
        if !rt::is_none(&v_found) {
            return Ok(v_found.clone());
        }
    }
    v_tidied = V::list({ let mut l1204: Vec<V> = Vec::new();
    for x1205 in rt::iter(&{ let o1206 = rt::get(&v_understood, rt::k(K + 47 /* norm */))?; if rt::truthy(&o1206) { o1206 } else { V::list(vec![]) } })? {
    let v_word = x1205;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1204.push(v_word.clone());
    }
l1204 });
    v_typed = V::list({ let mut l1207: Vec<V> = Vec::new();
    for x1208 in rt::iter(&v_words)? {
    let v_word = x1208;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1207.push(rt::lower(&v_word)?);
    }
l1207 });
    if (rt::truthy(&v_tidied) && !rt::eq(&v_tidied, &v_typed) && rt::truthy(&rt::get(&v_understood, rt::k(K + 47 /* norm */))?)) {
        v_again = { let mut d1209 = rt::Dict::default();
        for x1210 in rt::iter(&rt::method(&v_understood, "items", &[], &[])?)? {
        let u1211 = rt::unpack(&x1210, 2)?;
        let v_key = u1211[0].clone();
        let v_value = u1211[1].clone();
        if !!rt::eq_str(&v_key, "plain") { continue; }
        let (a1209, b1209) = (v_key.clone(), v_value.clone());
        rt::dict_put(&mut d1209, a1209, b1209)?;
        }
V::dict(d1209) };
        let w1212 = rt::method(rt::k(K + 4 /*   */), "join", &[v_tidied.clone()], &[])?;
        rt::set_index(&v_again, rt::k(K + 3 /* clean */), w1212)?;
        let w1213 = v_tidied.clone();
        rt::set_index(&v_again, rt::k(K + 13 /* words */), w1213)?;
        let w1214 = V::list(vec![]);
        rt::set_index(&v_again, rt::k(K + 47 /* norm */), w1214)?;
        return Ok(self::find(&[v_again.clone(), v_entries.clone(), v_reject.clone(), V::Bool(false)])?);
    }
    v_shifted = self::_household_reading(&[V::list({ let mut l1215: Vec<V> = Vec::new();
    for x1216 in rt::iter(&v_words)? {
    let v_word = x1216;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1215.push(v_word.clone());
    }
l1215 })])?;
    if rt::truthy(&v_shifted) {
        v_again = { let mut d1217 = rt::Dict::default();
        for x1218 in rt::iter(&rt::method(&v_understood, "items", &[], &[])?)? {
        let u1219 = rt::unpack(&x1218, 2)?;
        let v_key = u1219[0].clone();
        let v_value = u1219[1].clone();
        if !!rt::contains(rt::k(K + 175), &v_key)? { continue; }
        let (a1217, b1217) = (v_key.clone(), v_value.clone());
        rt::dict_put(&mut d1217, a1217, b1217)?;
        }
V::dict(d1217) };
        let w1220 = rt::method(rt::k(K + 4 /*   */), "join", &[v_shifted.clone()], &[])?;
        rt::set_index(&v_again, rt::k(K + 3 /* clean */), w1220)?;
        let w1221 = v_shifted.clone();
        rt::set_index(&v_again, rt::k(K + 13 /* words */), w1221)?;
        return Ok(self::find(&[v_again.clone(), v_entries.clone(), v_reject.clone(), V::Bool(false)])?);
    }
    return Ok(V::None);
}
static SIG__other_reading: rt::Sig = rt::Sig { name: "_other_reading", params: &["understood", "words", "clean", "entries", "reject"], positional: 5, vararg: false, kwarg: false };

/// True when the line itself names one specific key word of the entry.
///
/// This is narrower than `_touches()`: a phrase that only meets the entry as a phrase
/// ("getting on" in "he is getting on a bit") is not the line naming what the entry is
/// about, while "bites" in "she says it hurts when she bites" is. The distinction is what
/// keeps a comment about a dog's age from taking the dog-introduction answer, while a
/// follow-up about the biting itself still gets the biting answer.
pub fn _says_a_key_word(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_rarity = a[2].clone();
    let mut v_part = V::Undef;
    let mut v__ = V::Undef;
    let mut v_words = V::Undef;
    if rt::is_none(&v_rarity) {
        v_rarity = V::dict(rt::Dict::default());
    }
    'l1224: for x1223 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x1223;
        'l1226: for x1225 in rt::iter(&self::_part_matches(&[v_part.clone(), v_forms.clone(), V::None])?)? {
            let w1227 = x1225;
            let u1227 = rt::unpack(&w1227, 3)?;
            v__ = u1227[0].clone();
            v_words = u1227[1].clone();
            v__ = u1227[2].clone();
            if !rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) {
                continue 'l1226;
            }
            if ({ let mut r1228 = false;
            'g1228: for x1229 in rt::iter(&rt::index(&v_words, &V::Int(0))?)? {
            let v_ch = x1229;
            if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r1228 = true; break 'g1228; }
            }
r1228 } || rt::le(&rt::method(&v_rarity, "get", &[rt::index(&v_words, &V::Int(0))?, V::Int(0)], &[])?, &rt::g(n::G_SPECIFIC))?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_a_key_word: rt::Sig = rt::Sig { name: "_says_a_key_word", params: &["item", "forms", "rarity"], positional: 3, vararg: false, kwarg: false };

/// True when the entry is reached from the line itself by a phrase or a rare word.
///
/// A carried word that the entry half-matches is not enough: "do I need a cable for that"
/// after moving phone photos to a laptop shares only "need" with the laptop-buying entry,
/// and "need" is in a dozen keys, so the entry is about something else.
pub fn _touches(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_rarity = a[2].clone();
    let mut v_part = V::Undef;
    let mut v__ = V::Undef;
    let mut v_words = V::Undef;
    if rt::is_none(&v_rarity) {
        v_rarity = V::dict(rt::Dict::default());
    }
    'l1232: for x1231 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x1231;
        'l1234: for x1233 in rt::iter(&self::_part_matches(&[v_part.clone(), v_forms.clone(), V::None])?)? {
            let w1235 = x1233;
            let u1235 = rt::unpack(&w1235, 3)?;
            v__ = u1235[0].clone();
            v_words = u1235[1].clone();
            v__ = u1235[2].clone();
            if (rt::truthy(&v_words) && { let mut r1236 = true;
            'g1236: for x1237 in rt::iter(&v_words)? {
            let v_word = x1237;
            if !rt::contains(&rt::g(n::G_A_SAYS_NOTHING), &v_word)? { r1236 = false; break 'g1236; }
            }
r1236 }) {
                continue 'l1234;
            }
            if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? || { let mut r1238 = false;
            'g1238: for x1239 in rt::iter(&rt::index(&v_words, &V::Int(0))?)? {
            let v_ch = x1239;
            if rt::truthy(&rt::method(&v_ch, "isdigit", &[], &[])?) { r1238 = true; break 'g1238; }
            }
r1238 } || rt::le(&rt::method(&v_rarity, "get", &[rt::index(&v_words, &V::Int(0))?, V::Int(0)], &[])?, &rt::g(n::G_SPECIFIC))?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__touches: rt::Sig = rt::Sig { name: "_touches", params: &["item", "forms", "rarity"], positional: 3, vararg: false, kwarg: false };

/// True when the two lines between them complete the entry's key, one part from each.
///
/// A key written as (the thing) x (what is asked about it) is specific as a pair, and the two
/// halves can arrive a turn apart: "its a garden party" then "what do i wear as a man in his
/// 50s" is the party-outfit card, the occasion in the line above and the asking in this one.
/// The own words alone touch that key only through "wear" and "what", which a hundred keys
/// share, so the entry looked like the earlier line's business rather than the person's. It is
/// the earlier line's business *and* this one's: different parts, one from each line.
pub fn _parts_across(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_carried_forms = a[1].clone();
    let mut v_forms = a[2].clone();
    let mut v_own = V::Undef;
    let mut v_above = V::Undef;
    let mut v_index = V::Undef;
    let mut v_part = V::Undef;
    let p1240_0 = rt::b(B::set, &[], &[])?;
    let p1240_1 = rt::b(B::set, &[], &[])?;
    v_own = p1240_0;
    v_above = p1240_1;
    'l1243: for x1241 in rt::iter(&rt::b(B::enumerate, &[{ let o1242 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 160 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1242) { o1242 } else { rt::k(K + 8).clone() } }], &[])?)? {
        let w1244 = x1241;
        let u1244 = rt::unpack(&w1244, 2)?;
        v_index = u1244[0].clone();
        v_part = u1244[1].clone();
        if rt::truthy(&self::_part_matches(&[v_part.clone(), v_forms.clone(), V::None])?) {
            let _ = rt::method(&v_own, "add", &[v_index.clone()], &[])?;
        }
        if rt::truthy(&self::_part_matches(&[v_part.clone(), v_carried_forms.clone(), V::None])?) {
            let _ = rt::method(&v_above, "add", &[v_index.clone()], &[])?;
        }
    }
    return Ok(V::Bool((rt::truthy(&rt::sub(&v_own, &v_above)?) && rt::truthy(&rt::sub(&v_above, &v_own)?))));
}
static SIG__parts_across: rt::Sig = rt::Sig { name: "_parts_across", params: &["item", "carried_forms", "forms"], positional: 3, vararg: false, kwarg: false };

/// Every word the entry says it is about, singular ("cats" and "cat" count as one).
pub fn key_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_part = V::Undef;
    let mut v_options = V::Undef;
    let mut v_option = V::Undef;
    let mut v_word = V::Undef;
    v_found = rt::b(B::set, &[], &[])?;
    'l1247: for x1245 in rt::iter(&{ let o1246 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 160 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1246) { o1246 } else { rt::k(K + 8).clone() } })? {
        v_part = x1245;
        v_options = if rt::isa(&v_part, &[B::str]) { V::tuple(vec![v_part.clone()]) } else { v_part.clone() };
        'l1249: for x1248 in rt::iter(&v_options)? {
            v_option = x1248;
            'l1251: for x1250 in rt::iter(&rt::split(&rt::lower(&rt::str(&v_option))?)?)? {
                v_word = x1250;
                let _ = rt::method(&v_found, "add", &[{ let o1252 = rt::method(&v_word, "rstrip", &[rt::k(K + 60 /* s */).clone()], &[])?; if rt::truthy(&o1252) { o1252 } else { v_word.clone() } }], &[])?;
            }
        }
    }
    return Ok(v_found.clone());
}
static SIG_key_words: rt::Sig = rt::Sig { name: "key_words", params: &["item"], positional: 1, vararg: false, kwarg: false };

/// True when the entry is about the thing, not about a neighbour: a stew is not a steak.
pub fn about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_head = V::Undef;
    v_head = rt::index(&{ let o1253 = rt::split(&rt::str(&{ let o1254 = v_subject.clone(); if rt::truthy(&o1254) { o1254 } else { rt::k(K + 1 /*  */).clone() } }))?; if rt::truthy(&o1253) { o1253 } else { V::list(vec![rt::k(K + 1 /*  */).clone()]) } }, &V::Int(-1))?;
    v_head = { let o1255 = rt::method(&v_head, "rstrip", &[rt::k(K + 60 /* s */).clone()], &[])?; if rt::truthy(&o1255) { o1255 } else { v_head.clone() } };
    return Ok(V::Bool((rt::truthy(&v_head) && rt::contains(&self::key_words(&[v_item.clone()])?, &v_head)?)));
}
static SIG_about: rt::Sig = rt::Sig { name: "about", params: &["item", "subject"], positional: 2, vararg: false, kwarg: false };

/// True when the line gives a weight in kilos, grams or pounds.
///
/// A figure with a unit of mass is what makes a line a kitchen line rather than a question
/// about the thing the noun also names: "how long does a 5kg turkey take" is a bird for the
/// oven, and it was two full days in Istanbul; "how long does a 5kg chicken take" was the
/// lifespan of a pet. A card that answers a country, or how long an animal lives, is not
/// asked with a weight in it, so it stands down and the cooking row gets the line.
pub fn a_weight(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_number = V::Undef;
    'l1260: for x1256 in rt::iter(&{ let o1257 = rt::get(&{ let o1259 = v_understood.clone(); if rt::truthy(&o1259) { o1259 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 134 /* numbers */))?; if rt::truthy(&o1257) { o1257 } else { rt::k(K + 8).clone() } })? {
        v_number = x1256;
        if (rt::isa(&v_number, &[B::dict]) && rt::contains(&rt::g(n::G_WEIGHT_UNITS), &rt::lower(&rt::str(&{ let o1261 = rt::get(&v_number, rt::k(K + 176 /* unit */))?; if rt::truthy(&o1261) { o1261 } else { rt::k(K + 1 /*  */).clone() } }))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_a_weight: rt::Sig = rt::Sig { name: "a_weight", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line itself speaks of the person: "he is getting on a bit".
pub fn _refers_to_the_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::get(&v_understood, rt::k(K + 47 /* norm */))?;
    if !rt::isa(&v_words, &[B::list]) {
        v_words = rt::split(&rt::lower(&rt::str(&{ let o1262 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1262) { o1262 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    }
    return Ok(V::Bool({ let mut r1263 = false;
    'g1263: for x1264 in rt::iter(&v_words)? {
    let v_word = x1264;
    if rt::contains(&rt::g(n::G_PERSON_PRONOUNS), &v_word)? { r1263 = true; break 'g1263; }
    }
r1263 }));
}
static SIG__refers_to_the_person: rt::Sig = rt::Sig { name: "_refers_to_the_person", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the speaker saying how they handle the thing before it.
///
/// "my boss keeps dumping work on me last minute" then "i never say no" is the saying-no
/// question, and the line on its own names the behaviour and not the situation: the words it
/// has are what the speaker does, and the situation was the line before. A statement that
/// names a subject of its own ("i work nights") is not this, so the cats-at-night trap does
/// not come back: nothing in it is about handling anything.
pub fn _says_how_the_speaker_handles_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_keys = V::Undef;
    v_line = self::tokens(&[rt::str(&{ let o1266 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1266) { o1266 } else { { let o1265 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1265) { o1265 } else { rt::k(K + 1 /*  */).clone() } } } })])?;
    if (!rt::truthy(&v_line) || !rt::contains(&rt::g(n::G_SPEAKER_ONLY), &rt::index(&v_line, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    v_keys = V::list({ let mut l1267: Vec<V> = Vec::new();
    for x1268 in rt::iter(&{ let o1269 = rt::get(&v_understood, rt::k(K + 177 /* keywords */))?; if rt::truthy(&o1269) { o1269 } else { V::list(vec![]) } })? {
    let v_word = x1268;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1267.push(v_word.clone());
    }
l1267 });
    if !rt::truthy(&v_keys) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r1270 = true;
    'g1270: for x1271 in rt::iter(&v_keys)? {
    let v_word = x1271;
    if !rt::contains(&rt::g(n::G_HANDLING_WORDS), &v_word)? { r1270 = false; break 'g1270; }
    }
r1270 }));
}
static SIG__says_how_the_speaker_handles_it: rt::Sig = rt::Sig { name: "_says_how_the_speaker_handles_it", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The entry a follow-up reaches with the subject of the line it leans on, or None.
///
/// `reject` is honoured here too: the caller's veto is what stops an entry that declines the
/// line from being offered again, so a search that ignored it would loop for ever.
pub fn _following_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_entries = a[1].clone();
    let mut v_forms = a[2].clone();
    let mut v_typed = a[3].clone();
    let mut v_by_domain = a[4].clone();
    let mut v_every = a[5].clone();
    let mut v_known = a[6].clone();
    let mut v_reject = a[7].clone();
    let mut v_leans = V::Undef;
    let mut v_words = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_carried_forms = V::Undef;
    let mut v_together = V::Undef;
    let mut v_together_typed = V::Undef;
    let mut v_allowed = V::Undef;
    let mut v_best = V::Undef;
    let mut v_best_score = V::Undef;
    let mut v_best_domain = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_leans_subject = V::Undef;
    let mut v_named_subject = V::Undef;
    let mut v_item = V::Undef;
    let mut v_domain = V::Undef;
    let mut v_ranked = V::Undef;
    let mut v_back = V::Undef;
    let mut v_said = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_named = V::Undef;
    let mut v_head = V::Undef;
    let mut v_other = V::Undef;
    let mut v_word = V::Undef;
    v_leans = rt::get(&v_understood, rt::k(K + 12 /* leans_on */))?;
    if !rt::isa(&v_leans, &[B::dict]) {
        return Ok(V::None);
    }
    v_words = if rt::isa(&rt::get(&v_leans, rt::k(K + 13 /* words */))?, &[B::list]) { rt::get(&v_leans, rt::k(K + 13 /* words */))? } else { V::list(vec![]) };
    v_carried = rt::slice(&V::list({ let mut l1272: Vec<V> = Vec::new();
    for x1273 in rt::iter(&v_words)? {
    let v_word = x1273;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1272.push(v_word.clone());
    }
l1272 }), &V::None, &rt::g(n::G_CONTEXT_WORDS), &V::None)?;
    if !rt::truthy(&v_carried) {
        return Ok(V::None);
    }
    v_carried_forms = V::list({ let mut l1274: Vec<V> = Vec::new();
    for x1275 in rt::iter(&v_carried)? {
    let v_word = x1275;
    l1274.push(self::_forms(&[v_word.clone()])?);
    }
l1274 });
    let _ = self::_read_typos(&[v_carried.clone(), v_carried_forms.clone(), v_every.clone(), v_known.clone()])?;
    v_together = rt::add(&v_carried_forms, &v_forms)?;
    v_together_typed = rt::add(&v_carried, &v_typed)?;
    v_allowed = self::_topic_domains(&[v_understood.clone(), v_entries.clone()])?;
    let p1276_0 = V::None;
    let p1276_1 = V::Int(0);
    let p1276_2 = rt::k(K + 1 /*  */).clone();
    v_best = p1276_0;
    v_best_score = p1276_1;
    v_best_domain = p1276_2;
    v_seen = V::dict(rt::Dict::default());
    v_leans_subject = rt::get(&v_leans, rt::k(K + 54 /* subject */))?;
    v_named_subject = if rt::isa(&v_leans_subject, &[B::str]) { v_leans_subject.clone() } else { rt::k(K + 1 /*  */).clone() };
    'l1279: for x1278 in rt::iter(&self::_reaching(&[v_entries.clone(), v_together.clone()])?)? {
        v_item = x1278;
        v_domain = { let o1280 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o1280) { o1280 } else { rt::k(K + 1 /*  */).clone() } };
        if (!rt::is_none(&v_allowed) && !rt::contains(&v_allowed, &v_domain)?) {
            continue 'l1279;
        }
        if !rt::truthy(&self::score(&[v_item.clone(), v_together.clone(), v_together_typed.clone(), v_seen.clone(), V::Bool(true), V::Bool(false)])?) {
            continue 'l1279;
        }
        if (!rt::is_none(&v_reject) && rt::truthy(&rt::call(&v_reject.clone(), &[v_item.clone()], &[])?)) {
            continue 'l1279;
        }
        if !rt::truthy(&self::guard_passes(&[v_item.clone(), v_understood.clone()])?) {
            continue 'l1279;
        }
        v_ranked = self::_rank(&[v_item.clone(), v_together.clone(), { let o1281 = rt::get(&v_by_domain, &v_domain)?; if rt::truthy(&o1281) { o1281 } else { v_every.clone() } }, v_seen.clone()])?;
        if (rt::truthy(&v_ranked) && rt::truthy(&v_named_subject) && rt::truthy(&self::about(&[v_item.clone(), v_named_subject.clone()])?)) {
            let z1282 = V::Int(100);
            rt::iadd(&mut v_ranked, &z1282)?;
        }
        if rt::gt(&v_ranked, &v_best_score)? {
            let p1283_0 = v_item.clone();
            let p1283_1 = v_ranked.clone();
            let p1283_2 = v_domain.clone();
            v_best = p1283_0;
            v_best_score = p1283_1;
            v_best_domain = p1283_2;
        }
    }
    if rt::truthy(&self::_only_asking_about_it(&[v_understood.clone(), v_leans.clone()])?) {
        v_back = self::_the_best_entry(&[v_leans.clone(), v_entries.clone(), v_reject.clone(), V::Bool(false)])?;
        if (!rt::is_none(&v_back) && !(!rt::is_none(&v_best) && !rt::is(&v_best, &v_back) && rt::truthy(&self::_parts_across(&[v_best.clone(), v_carried_forms.clone(), v_forms.clone()])?))) {
            let p1284_0 = v_back.clone();
            let p1284_1 = { let o1285 = rt::b(B::getattr_, &[v_back.clone(), rt::k(K + 113 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o1285) { o1285 } else { rt::k(K + 1 /*  */).clone() } };
            v_best = p1284_0;
            v_best_domain = p1284_1;
        }
    }
    if (!rt::is_none(&v_best) && !rt::truthy(&self::_touches(&[v_best.clone(), v_forms.clone(), { let o1286 = rt::get(&v_by_domain, &v_best_domain)?; if rt::truthy(&o1286) { o1286 } else { v_every.clone() } }])?)) {
        if (!rt::truthy(&self::_parts_across(&[v_best.clone(), v_carried_forms.clone(), v_forms.clone()])?) && !rt::truthy(&self::_only_asking_about_it(&[v_understood.clone(), v_leans.clone()])?)) {
            return Ok(V::None);
        }
    }
    v_said = { let o1288 = V::Bool(!rt::is_none(&v_best)); if !rt::truthy(&o1288) { o1288 } else { self::_says_a_key_word(&[v_best.clone(), v_forms.clone(), { let o1287 = rt::get(&v_by_domain, &v_best_domain)?; if rt::truthy(&o1287) { o1287 } else { v_every.clone() } }])? } };
    if (!rt::is_none(&v_best) && !rt::truthy(&self::_reaches(&[v_best.clone(), v_carried_forms.clone()])?)) {
        return Ok(V::None);
    }
    v_subject = rt::get(&v_leans, rt::k(K + 54 /* subject */))?;
    v_named = V::Bool((rt::isa(&v_subject, &[B::str]) && rt::truthy(&v_subject)));
    if (!rt::is_none(&v_best) && rt::truthy(&v_named) && !rt::truthy(&self::about(&[v_best.clone(), v_subject.clone()])?)) {
        return Ok(V::None);
    }
    if (!rt::is_none(&v_best) && rt::truthy(&v_named) && rt::eq_str(&rt::get(&v_leans, rt::k(K + 179 /* subject_type */))?, "person") && !rt::contains(rt::k(K + 180), &rt::get(&v_understood, rt::k(K + 67 /* kind */))?)? && rt::truthy(&self::_refers_to_the_person(&[v_understood.clone()])?) && !rt::truthy(&v_said)) {
        v_head = rt::b(B::set, &[self::_forms(&[rt::index(&rt::split(&rt::str(&v_subject))?, &V::Int(-1))?])?], &[])?;
        v_other = V::list({ let mut l1289: Vec<V> = Vec::new();
        for x1290 in rt::iter(&v_carried_forms)? {
        let v_forms = x1290;
        if !!rt::meets(&v_forms, &v_head)? { continue; }
        l1289.push(v_forms.clone());
        }
l1289 });
        v_words = rt::b(B::set, &[], &[])?;
        'l1292: for x1291 in rt::iter(&self::key_words(&[v_best.clone()])?)? {
            v_word = x1291;
            let z1293 = self::_forms(&[v_word.clone()])?;
            rt::ior(&mut v_words, &z1293)?;
        }
        if (rt::truthy(&v_other) && !rt::truthy(&self::_reaches(&[v_best.clone(), v_other.clone()])?) && !{ let mut r1294 = false;
        'g1294: for x1295 in rt::iter(&v_other)? {
        let v_forms = x1295;
        if rt::meets(&v_forms, &v_words)? { r1294 = true; break 'g1294; }
        }
r1294 }) {
            return Ok(V::None);
        }
    }
    if (!rt::is_none(&v_best) && !rt::truthy(&v_named)) {
        if !rt::truthy(&self::_touches(&[v_best.clone(), v_carried_forms.clone(), { let o1296 = rt::get(&v_by_domain, &v_best_domain)?; if rt::truthy(&o1296) { o1296 } else { v_every.clone() } }])?) {
            return Ok(V::None);
        }
    }
    if (!rt::is_none(&v_best) && !rt::truthy(&self::_in_topic(&[v_best.clone(), v_understood.clone()])?)) {
        return Ok(V::None);
    }
    return Ok(v_best.clone());
}
static SIG__following_on: rt::Sig = rt::Sig { name: "_following_on", params: &["understood", "entries", "forms", "typed", "by_domain", "every", "known", "reject"], positional: 8, vararg: false, kwarg: false };

/// True when the line asks what to put on, so the answer is a clothes one.
///
/// Read from the line as typed: the reading's own words carry the topic along with it, and the
/// carried words are what made the conversation about the garden rather than about the party.
pub fn asks_what_to_wear(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_words = V::Undef;
    v_said = rt::k(K + 1 /*  */).clone();
    if rt::isa(&v_understood, &[B::dict]) {
        v_said = rt::str(&{ let o1298 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1298) { o1298 } else { { let o1297 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1297) { o1297 } else { rt::k(K + 1 /*  */).clone() } } } });
        if !rt::truthy(&v_said) {
            v_words = rt::get(&v_understood, rt::k(K + 13 /* words */))?;
            v_said = if rt::isa(&v_words, &[B::list, B::tuple]) { rt::join(rt::k(K + 4 /*   */), { let mut l1299: Vec<V> = Vec::new();
            for x1300 in rt::iter(&v_words)? {
            let v_word = x1300;
            l1299.push(rt::str(&v_word));
            }
l1299 })? } else { rt::k(K + 1 /*  */).clone() };
        }
    }
    return Ok({ let o1301 = V::Bool(rt::truthy(&rt::method(&rt::g(n::G__WEAR_ASK), "search", &[rt::method(rt::k(K + 4 /*   */), "join", &[self::tokens(&[v_said.clone()])?], &[])?], &[])?)); if rt::truthy(&o1301) { o1301 } else { self::a_colour_is_worn(&[v_understood.clone()])? } });
}
static SIG_asks_what_to_wear: rt::Sig = rt::Sig { name: "asks_what_to_wear", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// The knowledge domains that answer a topic the line is about, or None for all of them.
///
/// A follow-up borrows the earlier line's words, so it can otherwise land in a domain the
/// conversation never touched: "what can i take for it" and "how long before i should see a
/// doctor" reach the entry for asking for time off, because that entry lists "doctor" too.
/// Understanding already knows what the conversation is about, so a fact from a domain that
/// answers none of those topics is not the same conversation's fact.
///
/// None means "no opinion": the line names no topic, or every domain declares nothing, and
/// then every entry is a candidate. Working it out before the search also keeps a follow-up
/// from scoring a thousand entries in domains the conversation never touched.
pub fn _topic_domains(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_entries = a[1].clone();
    let mut v_topics = V::Undef;
    let mut v_found = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_judged = V::Undef;
    let mut v_allowed = V::Undef;
    v_topics = V::list(vec![]);
    if rt::isa(&v_understood, &[B::dict]) {
        v_found = rt::get(&v_understood, rt::k(K + 161 /* topics */))?;
        v_topics = if rt::isa(&v_found, &[B::list, B::tuple]) { rt::b(B::list, &[v_found.clone()], &[])? } else { V::list(vec![]) };
        let _ = rt::method(&v_topics, "append", &[rt::get(&v_understood, rt::k(K + 148 /* topic */))?], &[])?;
        v_leans = rt::get(&v_understood, rt::k(K + 12 /* leans_on */))?;
        if rt::isa(&v_leans, &[B::dict]) {
            let _ = rt::method(&v_topics, "append", &[rt::get(&v_leans, rt::k(K + 148 /* topic */))?], &[])?;
        }
    }
    v_topics = V::list({ let mut l1302: Vec<V> = Vec::new();
    for x1303 in rt::iter(&v_topics)? {
    let v_topic = x1303;
    if !(rt::isa(&v_topic, &[B::str]) && rt::truthy(&v_topic)) { continue; }
    l1302.push(v_topic.clone());
    }
l1302 });
    if !rt::truthy(&v_topics) {
        return Ok(V::None);
    }
    let _ = rt::import_from(crate::knowledge::ID, "by_topic")?;
    v_judged = crate::knowledge::by_topic(&[V::None])?;
    v_allowed = V::set({ let mut t1304 = rt::Set::default();
    for x1305 in rt::iter(&rt::method(&v_judged, "items", &[], &[])?)? {
    let u1306 = rt::unpack(&x1305, 2)?;
    let v_name = u1306[0].clone();
    let v_answered = u1306[1].clone();
    if !(!rt::truthy(&v_answered) || { let mut r1307 = false;
    'g1307: for x1308 in rt::iter(&v_topics)? {
    let v_topic = x1308;
    if rt::contains(&v_answered, &v_topic)? { r1307 = true; break 'g1307; }
    }
r1307 }) { continue; }
    let y1304 = v_name.clone();
    rt::set_put(&mut t1304, y1304)?;
    }
t1304 });
    if !rt::is_none(&v_entries) {
        let z1309 = V::set({ let mut t1310 = rt::Set::default();
        for x1311 in rt::iter(&v_entries)? {
        let v_item = x1311;
        let y1310 = { let o1312 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o1312) { o1312 } else { rt::k(K + 1 /*  */).clone() } };
        rt::set_put(&mut t1310, y1310)?;
        }
t1310 });
        rt::iand(&mut v_allowed, &z1309)?;
    }
    if (rt::truthy(&v_allowed) && rt::truthy(&self::asks_what_to_wear(&[v_understood.clone()])?)) {
        let _ = rt::method(&v_allowed, "add", &[rt::k(K + 170 /* clothing */).clone()], &[])?;
    }
    return Ok(if rt::truthy(&v_allowed) { v_allowed.clone() } else { V::None });
}
static SIG__topic_domains: rt::Sig = rt::Sig { name: "_topic_domains", params: &["understood", "entries"], positional: 2, vararg: false, kwarg: false };

/// Whether `item`'s own domain is one that answers lines about a topic of the line.
pub fn _in_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_allowed = V::Undef;
    v_allowed = self::_topic_domains(&[v_understood.clone(), V::None])?;
    if rt::is_none(&v_allowed) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&v_allowed, &{ let o1313 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 113 /* domain */).clone(), rt::k(K + 1 /*  */).clone()], &[])?; if rt::truthy(&o1313) { o1313 } else { rt::k(K + 1 /*  */).clone() } })?));
}
static SIG__in_topic: rt::Sig = rt::Sig { name: "_in_topic", params: &["item", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the entry's domain answers a topic this reading is about.
///
/// The same test a follow-up makes before it takes a fact: a bare ask ("what can i do") leans
/// on the words of the line before it, and one of those words sits in other domains too, so
/// "my kids wont listen to me" and then "what can i do" reached the music entry off the word
/// "listen". A fact from a part of the knowledge base the conversation never touched is not
/// the same conversation's fact.
pub fn about_the_topic(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_understood = a[1].clone();
    return Ok(self::_in_topic(&[v_item.clone(), v_understood.clone()])?);
}
static SIG_about_the_topic: rt::Sig = rt::Sig { name: "about_the_topic", params: &["item", "understood"], positional: 2, vararg: false, kwarg: false };

/// True when the line named this word as a person rather than as a thing.
pub fn _is_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_word = a[1].clone();
    let mut v_ent = V::Undef;
    'l1318: for x1314 in rt::iter(&{ let o1315 = rt::get(&{ let o1317 = v_understood.clone(); if rt::truthy(&o1317) { o1317 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 51 /* entities */))?; if rt::truthy(&o1315) { o1315 } else { rt::k(K + 8).clone() } })? {
        v_ent = x1314;
        if (rt::isa(&v_ent, &[B::dict]) && rt::eq(&rt::lower(&rt::str(&rt::method(&v_ent, "get", &[rt::k(K + 2 /* text */).clone(), rt::k(K + 1 /*  */).clone()], &[])?))?, &rt::lower(&rt::str(&v_word))?)) {
            return Ok(V::Bool(rt::eq_str(&rt::get(&v_ent, rt::k(K + 53 /* type */))?, "person")));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__is_a_person: rt::Sig = rt::Sig { name: "_is_a_person", params: &["understood", "word"], positional: 2, vararg: false, kwarg: false };

/// True when the half of the line before the ask says something is not there.
///
/// A clause in front of the question is usually a scene, and the ask is about the thing after
/// it. But a clause that says a thing is missing is a condition on the ask, not a scene: "i
/// havent got a blender, can i still make soup" asks how to make soup without one, so the card
/// keyed on the blender is the answer and the thing the ask names is not what to answer about.
pub fn _says_what_is_missing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_focus = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_text = V::Undef;
    v_focus = rt::b(B::list, &[{ let o1319 = rt::get(&{ let o1321 = v_understood.clone(); if rt::truthy(&o1321) { o1321 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 140 /* focus */))?; if rt::truthy(&o1319) { o1319 } else { rt::k(K + 8).clone() } }], &[])?;
    'l1326: for x1322 in rt::iter(&{ let o1323 = rt::get(&{ let o1325 = v_understood.clone(); if rt::truthy(&o1325) { o1325 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 141 /* clauses */))?; if rt::truthy(&o1323) { o1323 } else { rt::k(K + 8).clone() } })? {
        v_clause = x1322;
        if rt::eq(&rt::b(B::list, &[v_clause.clone()], &[])?, &v_focus) {
            continue 'l1326;
        }
        v_text = rt::join(rt::k(K + 4 /*   */), { let mut l1327: Vec<V> = Vec::new();
        for x1328 in rt::iter(&v_clause)? {
        let v_word = x1328;
        if !rt::isa(&v_word, &[B::str]) { continue; }
        l1327.push(rt::str(&v_word));
        }
l1327 })?;
        if rt::truthy(&rt::method(&rt::g(n::G_MISSING_WORDS), "search", &[v_text.clone()], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__says_what_is_missing: rt::Sig = rt::Sig { name: "_says_what_is_missing", params: &["understood"], positional: 1, vararg: false, kwarg: false };

/// True when the entry matches at least one word of the line searched for it.
///
/// The earlier line has to be the reason the entry is on the table. When it is not, the words
/// carried over are a wish rather than a subject, and the entry answers something the person
/// did not say: "it clicks once and then nothing" after "my van wont start" reached the
/// brake-pedal entry, which shares no word with the van at all.
pub fn _reaches(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_forms = a[1].clone();
    let mut v_part = V::Undef;
    'l1330: for x1329 in rt::iter(&rt::getattr(&v_item, "key")?)? {
        v_part = x1329;
        if rt::truthy(&self::_part_matches(&[v_part.clone(), v_forms.clone(), V::None])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__reaches: rt::Sig = rt::Sig { name: "_reaches", params: &["item", "forms"], positional: 2, vararg: false, kwarg: false };

/// True when the entry's own subject is one this line names for itself.
///
/// The first key part of an entry is its subject (the rest are the ask, the property or the
/// setting), so this asks the one question a topic test cannot: does the line say the thing the
/// entry is about? "why do we get allergies" says "allergies", which is the subject of the
/// allergy entry, whatever the rest of the conversation is on. A domain test on its own cannot
/// see that, because an entry lives in the domain that was written for it, and the domain that
/// explains allergies is not the one a chat about a pet is in.
pub fn names_its_own_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_item = a[0].clone();
    let mut v_understood = a[1].clone();
    let mut v_clean = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_key = V::Undef;
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(V::Bool(false));
    }
    v_clean = { let o1332 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1332) { o1332 } else { { let o1331 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1331) { o1331 } else { rt::k(K + 1 /*  */).clone() } } } };
    v_forms = V::list({ let mut l1333: Vec<V> = Vec::new();
    for x1334 in rt::iter(&self::tokens(&[rt::str(&v_clean)])?)? {
    let v_word = x1334;
    l1333.push(self::_forms(&[v_word.clone()])?);
    }
l1333 });
    v_key = { let o1335 = rt::b(B::getattr_, &[v_item.clone(), rt::k(K + 160 /* key */).clone(), rt::k(K + 8).clone()], &[])?; if rt::truthy(&o1335) { o1335 } else { rt::k(K + 8).clone() } };
    return Ok(V::Bool((rt::truthy(&v_forms) && rt::truthy(&v_key) && rt::truthy(&self::_part_matches(&[rt::index(&v_key, &V::Int(0))?, v_forms.clone(), V::None])?))));
}
static SIG_names_its_own_subject: rt::Sig = rt::Sig { name: "names_its_own_subject", params: &["item", "understood"], positional: 2, vararg: false, kwarg: false };

/// The subject an advice ask wraps, or None when the line is not one.
///
/// The wrapper is looked for in the line as typed and again in its ordinary words, because
/// "any tips 4 a hangover" only says "for" once the chat-speak is undone.
pub fn _wrapped_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_norm_text = a[1].clone();
    let mut v_plain = V::Undef;
    let mut v_text = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_subject = V::Undef;
    v_plain = rt::join(rt::k(K + 4 /*   */), { let mut l1336: Vec<V> = Vec::new();
    for x1337 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[{ let o1338 = v_clean.clone(); if rt::truthy(&o1338) { o1338 } else { rt::k(K + 1 /*  */).clone() } }], &[])?)? {
    let v_word = x1337;
    if !!rt::contains(&rt::g(n::G__FILLER), &v_word)? { continue; }
    l1336.push(v_word.clone());
    }
l1336 })?;
    'l1340: for x1339 in rt::iter(&V::tuple(vec![v_clean.clone(), v_norm_text.clone(), v_plain.clone()]))? {
        v_text = x1339;
        v_text = rt::method(rt::k(K + 4 /*   */), "join", &[rt::split(&rt::method(&{ let o1341 = v_text.clone(); if rt::truthy(&o1341) { o1341 } else { rt::k(K + 1 /*  */).clone() } }, "replace", &[rt::k(K + 48 /*  |  */).clone(), rt::k(K + 4 /*   */).clone()], &[])?)?], &[])?;
        if !rt::truthy(&v_text) {
            continue 'l1340;
        }
        'l1343: for x1342 in rt::iter(&rt::g(n::G__WRAPPED))? {
            v_pattern = x1342;
            v_found = rt::method(&v_pattern, "match", &[v_text.clone()], &[])?;
            if !rt::truthy(&v_found) {
                continue 'l1343;
            }
            v_subject = rt::method(&rt::method(&v_found, "group", &[rt::k(K + 54 /* subject */).clone()], &[])?, "strip", &[rt::k(K + 181 /*  .,!?;: */).clone()], &[])?;
            if rt::contains(&rt::g(n::G__NOT_A_THING), &rt::lower(&v_subject)?)? {
                return Ok(V::None);
            }
            if !{ let mut r1344 = false;
            'g1344: for x1345 in rt::iter(&rt::method(&rt::g(n::G_WORD), "findall", &[v_subject.clone()], &[])?)? {
            let v_word = x1345;
            if !rt::contains(&rt::g(n::G__NOT_A_SUBJECT), &v_word)? { r1344 = true; break 'g1344; }
            }
r1344 } {
                return Ok(V::None);
            }
            return Ok(v_subject.clone());
        }
    }
    return Ok(V::None);
}
static SIG__wrapped_subject: rt::Sig = rt::Sig { name: "_wrapped_subject", params: &["clean", "norm_text"], positional: 2, vararg: false, kwarg: false };

/// The entry the subject inside an advice ask names, or None.
///
/// The subject read on its own is what the line is about, so it answers when it can: "what
/// should i do about slugs" was the tablespoons card, because "slug" is also how a cook says a
/// small splash. When the subject on its own reaches nothing, the reading adds nothing and the
/// line keeps whatever the whole of it found ("my hay fever is awful this week, what actually
/// works" is a line whose subject is not a thing to look up, and its answer stands).
pub fn _the_ask_it_wraps(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_subject = a[1].clone();
    let mut v_whole = a[2].clone();
    let mut v_entries = a[3].clone();
    let mut v_by_domain = a[4].clone();
    let mut v_every = a[5].clone();
    let mut v_reject = a[6].clone();
    let mut v_words = V::Undef;
    let mut v_alone = V::Undef;
    let mut v_again = V::Undef;
    let mut v_found = V::Undef;
    if !rt::truthy(&v_subject) {
        return Ok(V::None);
    }
    v_words = V::list({ let mut l1346: Vec<V> = Vec::new();
    for x1347 in rt::iter(&self::tokens(&[v_subject.clone()])?)? {
    let v_word = x1347;
    if !!rt::contains(&rt::g(n::G__SUBJECT_POINTS), &v_word)? { continue; }
    l1346.push(v_word.clone());
    }
l1346 });
    if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(1)) {
        v_alone = self::_the_subject_alone(&[rt::method(rt::k(K + 4 /*   */), "join", &[v_words.clone()], &[])?, v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone()])?;
        if !rt::is_none(&v_alone) {
            if (!rt::is_none(&v_whole) && rt::contains(&rt::g(n::G_ASK_FRAME_IDS), &rt::b(B::getattr_, &[v_whole.clone(), rt::k(K + 108 /* id */).clone(), rt::k(K + 1 /*  */).clone()], &[])?)?) {
                return Ok(V::None);
            }
            return Ok(v_alone.clone());
        }
    }
    if !rt::is_none(&v_whole) {
        return Ok(V::None);
    }
    v_again = { let mut d1348 = rt::Dict::default();
    for x1349 in rt::iter(&rt::method(&v_understood, "items", &[], &[])?)? {
    let u1350 = rt::unpack(&x1349, 2)?;
    let v_key = u1350[0].clone();
    let v_value = u1350[1].clone();
    if !!rt::contains(rt::k(K + 182), &v_key)? { continue; }
    let (a1348, b1348) = (v_key.clone(), v_value.clone());
    rt::dict_put(&mut d1348, a1348, b1348)?;
    }
V::dict(d1348) };
    let w1351 = v_subject.clone();
    rt::set_index(&v_again, rt::k(K + 3 /* clean */), w1351)?;
    let w1354 = V::list({ let mut l1352: Vec<V> = Vec::new();
    for x1353 in rt::iter(&self::_words_of(&[v_subject.clone()])?)? {
    let v_word = x1353;
    l1352.push(rt::lower(&v_word)?);
    }
l1352 });
    rt::set_index(&v_again, rt::k(K + 13 /* words */), w1354)?;
    v_found = self::find(&[v_again.clone(), v_entries.clone(), v_reject.clone(), V::Bool(false)])?;
    if !rt::is_none(&v_found) {
        return Ok(v_found.clone());
    }
    return Ok(self::_the_subject_alone(&[v_subject.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone()])?);
}
static SIG__the_ask_it_wraps: rt::Sig = rt::Sig { name: "_the_ask_it_wraps", params: &["understood", "subject", "whole", "entries", "by_domain", "every", "reject"], positional: 7, vararg: false, kwarg: false };

/// True when the words of a subject name one thing rather than a dozen.
///
/// A word a dozen entries use is a word about other things as well: "kettle" is a scaled one, a
/// broken one and the price of one, and "what can i do about my kettle" asks about whichever it
/// is, so the ask around it says nothing and the line is read by its words alone. A word one or
/// two entries use - slugs, limescale, snoring - names that thing, so being asked about it is
/// the second signal the one word cannot give.
pub fn names_one_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_every = a[1].clone();
    let mut v_word = V::Undef;
    let mut v_counts = V::Undef;
    'l1356: for x1355 in rt::iter(&v_words)? {
        v_word = x1355;
        v_counts = V::list({ let mut l1357: Vec<V> = Vec::new();
        for x1358 in rt::iter(&self::_forms(&[v_word.clone()])?)? {
        let v_form = x1358;
        l1357.push({ let o1359 = rt::get(&v_every, &v_form)?; if rt::truthy(&o1359) { o1359 } else { V::Int(0) } });
        }
l1357 });
        if (!rt::truthy(&v_counts) || rt::gt(&rt::b(B::max, &[v_counts.clone()], &[])?, &rt::g(n::G_COMMON_WORD))?) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool(true));
}
static SIG_names_one_thing: rt::Sig = rt::Sig { name: "names_one_thing", params: &["words", "every"], positional: 2, vararg: false, kwarg: false };

/// The entry a one-noun subject inside an advice ask reaches, or None.
///
/// The subject is read with the ask around it kept as a signal, which is what `framed` means:
/// "what should i do about the condensation" names one thing and asks about it, so the entry
/// that owns that thing answers, while every entry not listed in ASK_FRAME_IDS is still read by
/// the ordinary two-word rule. A subject with more words than that is read like any other line
/// and finds its answer without this.
pub fn _the_subject_alone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_subject = a[0].clone();
    let mut v_entries = a[1].clone();
    let mut v_by_domain = a[2].clone();
    let mut v_every = a[3].clone();
    let mut v_reject = a[4].clone();
    let mut v_words = V::Undef;
    let mut v_forms = V::Undef;
    let mut v_typed = V::Undef;
    v_words = self::tokens(&[v_subject.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::None);
    }
    v_forms = V::list({ let mut l1360: Vec<V> = Vec::new();
    for x1361 in rt::iter(&v_words)? {
    let v_word = x1361;
    l1360.push(self::_forms(&[v_word.clone()])?);
    }
l1360 });
    v_typed = V::list({ let mut l1362: Vec<V> = Vec::new();
    for x1363 in rt::iter(&v_words)? {
    let v_word = x1363;
    if !rt::isa(&v_word, &[B::str]) { continue; }
    l1362.push(rt::lower(&v_word)?);
    }
l1362 });
    return Ok(self::_best(&[{ let mut d1364 = rt::Dict::default();
rt::dict_put(&mut d1364, rt::k(K + 3 /* clean */).clone(), v_subject.clone())?;
rt::dict_put(&mut d1364, rt::k(K + 13 /* words */).clone(), V::None)?;
rt::dict_put(&mut d1364, rt::k(K + 67 /* kind */).clone(), rt::k(K + 66 /* question */).clone())?;
V::dict(d1364) }, v_words.clone(), v_subject.clone(), v_forms.clone(), v_typed.clone(), v_entries.clone(), v_by_domain.clone(), v_every.clone(), v_reject.clone(), self::names_one_thing(&[V::list({ let mut l1365: Vec<V> = Vec::new();
    for x1366 in rt::iter(&v_words)? {
    let v_word = x1366;
    if !!rt::contains(&rt::g(n::G__SUBJECT_POINTS), &v_word)? { continue; }
    l1365.push(v_word.clone());
    }
l1365 }), v_every.clone()])?])?);
}
static SIG__the_subject_alone: rt::Sig = rt::Sig { name: "_the_subject_alone", params: &["subject", "entries", "by_domain", "every", "reject"], positional: 5, vararg: false, kwarg: false };

/// True when the line says the food has gone off, or asks whether it has.
///
/// `clean` is the line as the reading hands it over. The words are matched inside the line
/// because "smells" and "gone off" are said as part of a longer phrase ("it smells a bit",
/// "the mince has gone off"), and a word-by-word test would miss them.
pub fn says_it_has_gone_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::rem(rt::k(K + 50 /*  %s  */), &rt::lower(&rt::str(&{ let o1367 = v_clean.clone(); if rt::truthy(&o1367) { o1367 } else { rt::k(K + 1 /*  */).clone() } }))?)?;
    return Ok(V::Bool({ let mut r1368 = false;
    'g1368: for x1369 in rt::iter(&rt::g(n::G_GONE_OFF_SIGNS))? {
    let v_sign = x1369;
    if (rt::contains(&v_low, &rt::rem(rt::k(K + 50 /*  %s  */), &v_sign)?)? || rt::contains(&v_low, &rt::rem(rt::k(K + 183 /*  %s */), &v_sign)?)?) { r1368 = true; break 'g1368; }
    }
r1368 }));
}
static SIG_says_it_has_gone_off: rt::Sig = rt::Sig { name: "says_it_has_gone_off", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// The line's own words, with any earlier line put back out of it.
///
/// A follow-up is read with the line before it in front of it ("can i freeze it" after "im
/// making a chilli tonight" reads as "im making a chilli tonight can i freeze it"), which is what
/// lets "how long does it need" reach the dish at all. The cost is that a row keyed on a word
/// from the earlier line answers a line that never said it: the cooked pot's question was handed
/// to the row about freezing the *vegetable*. A row that has to be about what this line names
/// reads the line through here instead of `clean`.
///
/// Two shapes carry an earlier line: `leans_on` (the reading says which line it leans on) and
/// `said_now` (a module wrote the subject of the conversation into the line and kept the typed
/// line beside it).
pub fn said_in_this_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_understood = a[0].clone();
    let mut v_memory = a[1].clone();
    let mut v_typed = V::Undef;
    let mut v_focus = V::Undef;
    let mut v_text = V::Undef;
    let mut v_leans = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_low = V::Undef;
    if rt::isa(&v_memory, &[B::dict]) {
        v_typed = rt::get(&v_memory, rt::k(K + 184 /* asked_now */))?;
        if (rt::isa(&v_typed, &[B::str]) && rt::truthy(&rt::strip(&v_typed)?)) {
            return Ok(rt::strip(&v_typed)?);
        }
    }
    if !rt::isa(&v_understood, &[B::dict]) {
        return Ok(rt::k(K + 1 /*  */).clone());
    }
    v_typed = rt::get(&v_understood, rt::k(K + 185 /* said_now */))?;
    if (rt::isa(&v_typed, &[B::str]) && rt::truthy(&rt::strip(&v_typed)?)) {
        return Ok(rt::strip(&v_typed)?);
    }
    v_focus = rt::get(&v_understood, rt::k(K + 140 /* focus */))?;
    if (rt::truthy(&rt::get(&v_understood, rt::k(K + 186 /* setup */))?) && rt::isa(&v_focus, &[B::list]) && rt::truthy(&v_focus)) {
        return Ok(rt::strip(&rt::join(rt::k(K + 4 /*   */), { let mut l1370: Vec<V> = Vec::new();
        for x1371 in rt::iter(&v_focus)? {
        let v_word = x1371;
        l1370.push(rt::str(&v_word));
        }
l1370 })?)?);
    }
    v_text = rt::str(&{ let o1373 = rt::get(&v_understood, rt::k(K + 3 /* clean */))?; if rt::truthy(&o1373) { o1373 } else { { let o1372 = rt::get(&v_understood, rt::k(K + 2 /* text */))?; if rt::truthy(&o1372) { o1372 } else { rt::k(K + 1 /*  */).clone() } } } });
    v_leans = rt::get(&v_understood, rt::k(K + 12 /* leans_on */))?;
    v_carried = if rt::isa(&v_leans, &[B::dict]) { rt::str(&{ let o1374 = rt::get(&v_leans, rt::k(K + 2 /* text */))?; if rt::truthy(&o1374) { o1374 } else { rt::k(K + 1 /*  */).clone() } }) } else { rt::k(K + 1 /*  */).clone() };
    if rt::truthy(&v_carried) {
        let p1375_0 = rt::lower(&v_text)?;
        let p1375_1 = rt::lower(&v_carried)?;
        v_low = p1375_0;
        v_carried = p1375_1;
        if rt::contains(&v_low, &v_carried)? {
            v_text = rt::method(&v_low, "replace", &[v_carried.clone(), rt::k(K + 4 /*   */).clone()], &[])?;
        }
    }
    return Ok(rt::strip(&v_text)?);
}
static SIG_said_in_this_line: rt::Sig = rt::Sig { name: "said_in_this_line", params: &["understood", "memory"], positional: 2, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    let r1376: Result<(), rt::Exc> = 't1376: {
        rt::gset(n::G__DREAM, rt::tr!('t1376, rt::import_from(crate::memory::ID, "dream")));
        Ok(())
    };
    if let Err(e1376) = r1376 {
        {
            rt::gset(n::G__DREAM, V::None);
        }
    }
    rt::gset(n::G_SLIPS, V::dict(rt::Dict::default()));
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_COMMON_WORDS, rt::import_from(crate::understanding::normalize::ID, "LEXICON")?);
    rt::gset(n::G_TIME_WORDS, rt::import_from(crate::understanding::normalize::ID, "TIME_WORDS")?);
    rt::gset(n::G_GRAMMAR_ONLY, rt::b(B::frozenset, &[rt::k(K + 187).clone()], &[])?);
    rt::gset(n::G_names_a_thing, rt::def(&SIG_names_a_thing, vec![], self::names_a_thing));
    rt::gset(n::G_WORD, rt::pattern(rt::k(K + 188 /* [a-z0-9]+(?:'[a-z]+)? */), &V::Int(0))?);
    let r1378: Result<(), rt::Exc> = 't1378: {
        Ok(())
    };
    if let Err(e1378) = r1378 {
        {
        }
    }
    rt::gset(n::G_ASKING_MODALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 189 /* can could would should may might must shall will */))?], &[])?);
    rt::gset(n::G_ASKING_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 190 /* i you we they he she it u */))?], &[])?);
    rt::gset(n::G__asking_with, rt::def(&SIG__asking_with, vec![], self::_asking_with));
    rt::gset(n::G_MIN_SCORE, V::Int(4));
    rt::gset(n::G_MODAL_PHRASES, rt::k(K + 191).clone());
    rt::gset(n::G_FEELING_WORDS, rt::k(K + 192).clone());
    rt::gset(n::G_ASK_ABOUT, rt::k(K + 193).clone());
    rt::gset(n::G_ORIGIN_ASK, rt::k(K + 194).clone());
    rt::gset(n::G_NOT_A_NOSE, rt::k(K + 195).clone());
    rt::gset(n::G_TOOTH_OUT, rt::k(K + 196).clone());
    rt::gset(n::G_TOOTH_OR_GUM, rt::k(K + 197).clone());
    rt::gset(n::G_WORD_WEIGHT, V::Int(2));
    rt::gset(n::G_PHRASE_WEIGHT, V::Int(3));
    rt::gset(n::G__SAVING_VERB, rt::pattern(rt::k(K + 198), &V::Int(2))?);
    rt::gset(n::G__SAVING_FOR_A_TRIP, rt::pattern(rt::k(K + 199), &V::Int(2))?);
    rt::gset(n::G__AFFORD_THE_TRIP, rt::pattern(rt::k(K + 200), &V::Int(2))?);
    rt::gset(n::G_saving_for_a_trip, rt::def(&SIG_saving_for_a_trip, vec![], self::saving_for_a_trip));
    rt::gset(n::G_PRESENT_ASK, rt::k(K + 201).clone());
    rt::gset(n::G_IMPROVE, rt::k(K + 202).clone());
    rt::gset(n::G_HOW_OFTEN_WORDS, rt::k(K + 203).clone());
    rt::gset(n::G_the_line, rt::def(&SIG_the_line, vec![], self::the_line));
    rt::gset(n::G_said_text, rt::def(&SIG_said_text, vec![], self::said_text));
    rt::gset(n::G_guard_passes, rt::def(&SIG_guard_passes, vec![], self::guard_passes));
    rt::gset(n::G_asks_how_often, rt::def(&SIG_asks_how_often, vec![], self::asks_how_often));
    rt::gset(n::G_SANDING_JOB, rt::pattern(rt::k(K + 204), &V::Int(2))?);
    rt::gset(n::G_a_sanding_job, rt::def(&SIG_a_sanding_job, vec![], self::a_sanding_job));
    rt::gset(n::G_SAID_LEADS, rt::k(K + 205).clone());
    rt::gset(n::G_said, rt::def(&SIG_said, vec![rt::g_checked(n::G_SAID_LEADS, "SAID_LEADS")?], self::said));
    rt::gset(n::G__WRAPPED, V::tuple(vec![rt::pattern(rt::k(K + 206), &V::Int(0))?, rt::pattern(rt::k(K + 207), &V::Int(0))?, rt::pattern(rt::k(K + 208), &V::Int(0))?, rt::pattern(rt::k(K + 209), &V::Int(0))?]));
    rt::gset(n::G__NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 210))?], &[])?);
    rt::gset(n::G__NOT_A_THING, rt::b(B::frozenset, &[rt::k(K + 211).clone()], &[])?);
    rt::gset(n::G_ASK_FRAME_IDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 212))?], &[])?);
    rt::gset(n::G_AS_A_KIND, rt::b(B::frozenset, &[rt::split(rt::k(K + 213 /* something anything nothing everything */))?], &[])?);
    rt::gset(n::G_MIN_TYPO_LENGTH, V::Int(4));
    rt::gset(n::G_RING_AS_A_CALL, rt::k(K + 214).clone());
    rt::gset(n::G_ENDINGS, rt::k(K + 215).clone());
    rt::gset(n::G_MIN_FORM, V::Int(3));
    rt::gset(n::G_Entry, V::Class(&CLASS_Entry));
    rt::gset(n::G_PLACES_AFTER_BACK, rt::k(K + 216).clone());
    rt::gset(n::G_BACK_OF_THE_HOUSE, rt::pattern(&rt::rem(rt::k(K + 217 /* \\bback\\s+(?:%s)\\b */), &rt::g_checked(n::G_PLACES_AFTER_BACK, "PLACES_AFTER_BACK")?)?, &V::Int(0))?);
    rt::gset(n::G_THE_BACK_ITSELF, rt::pattern(&rt::rem(rt::k(K + 218), &rt::g_checked(n::G_PLACES_AFTER_BACK, "PLACES_AFTER_BACK")?)?, &V::Int(0))?);
    rt::gset(n::G_APPLIANCE_NAMES, rt::k(K + 219).clone());
    rt::gset(n::G_the_appliance_swallows_the_name, rt::def(&SIG_the_appliance_swallows_the_name, vec![], self::the_appliance_swallows_the_name));
    rt::gset(n::G_the_back_is_a_body_part, rt::def(&SIG_the_back_is_a_body_part, vec![], self::the_back_is_a_body_part));
    rt::gset(n::G__avoid_words, rt::def(&SIG__avoid_words, vec![], self::_avoid_words));
    rt::gset(n::G_PEOPLE_MALE, rt::k(K + 220).clone());
    rt::gset(n::G_PEOPLE_FEMALE, rt::k(K + 221).clone());
    rt::gset(n::G_about_them, rt::def(&SIG_about_them, vec![V::Undef, rt::g_checked(n::G_PEOPLE_MALE, "PEOPLE_MALE")?, rt::g_checked(n::G_PEOPLE_FEMALE, "PEOPLE_FEMALE")?], self::about_them));
    rt::gset(n::G_WHERE_PHRASES, rt::k(K + 222).clone());
    rt::gset(n::G_PRICE_COMPARED, rt::k(K + 223).clone());
    rt::gset(n::G_asks_where, rt::def(&SIG_asks_where, vec![], self::asks_where));
    rt::gset(n::G_WHERE_PART_WORDS, rt::k(K + 224).clone());
    rt::gset(n::G_asks_where_a_shop_answers, rt::def(&SIG_asks_where_a_shop_answers, vec![], self::asks_where_a_shop_answers));
    rt::gset(n::G_THE_FAULT, rt::k(K + 225).clone());
    rt::gset(n::G__BOUNDED, V::dict(rt::Dict::default()));
    rt::gset(n::G__BOUNDED_KEEP, V::Int(40000));
    rt::gset(n::G__bounded, rt::def(&SIG__bounded, vec![], self::_bounded));
    rt::gset(n::G_the_fault, rt::def(&SIG_the_fault, vec![V::Undef, V::Undef, rt::g_checked(n::G_THE_FAULT, "THE_FAULT")?], self::the_fault));
    rt::gset(n::G_FOOD_SUBJECT, rt::k(K + 226).clone());
    rt::gset(n::G_HAS_GONE, rt::pattern(rt::k(K + 227 /* \\b(?:has|have|had|'s|s|is|was)\\s+(?:gone|went)\\b(.*)$ */), &V::Int(0))?);
    rt::gset(n::G_GONE_INTENSIFIER, rt::b(B::frozenset, &[rt::split(rt::k(K + 228))?], &[])?);
    rt::gset(n::G_GONE_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 229))?], &[])?);
    rt::gset(n::G_STOPPED_WORKING, rt::k(K + 230).clone());
    rt::gset(n::G_a_thing_has_stopped, rt::def(&SIG_a_thing_has_stopped, vec![], self::a_thing_has_stopped));
    rt::gset(n::G_the_thing_has_gone, rt::def(&SIG_the_thing_has_gone, vec![], self::the_thing_has_gone));
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_FOOD_NAMED, rt::add(&rt::g_checked(n::G_FOOD_SUBJECT, "FOOD_SUBJECT")?, rt::k(K + 231))?);
    rt::gset(n::G_SMELL_VERBS, rt::b(B::frozenset, &[rt::k(K + 232).clone()], &[])?);
    rt::gset(n::G__BAD_IS_A_STATE, rt::b(B::frozenset, &[rt::k(K + 233).clone()], &[])?);
    rt::gset(n::G_OFF_SAID_OF_FOOD, rt::b(B::frozenset, &[rt::k(K + 234).clone()], &[])?);
    rt::gset(n::G_A_GOOD_SMELL, rt::b(B::frozenset, &[rt::k(K + 235).clone()], &[])?);
    rt::gset(n::G_BEFORE_OFF, rt::b(B::frozenset, &[rt::k(K + 236).clone()], &[])?);
    rt::gset(n::G_OFF_STATE_ASKS, rt::k(K + 237).clone());
    rt::gset(n::G_food_has_gone_off, rt::def(&SIG_food_has_gone_off, vec![], self::food_has_gone_off));
    rt::gset(n::G_JOB_GUARD, rt::k(K + 238).clone());
    rt::gset(n::G__BORROWING_IN_THE_LINE, rt::pattern(rt::k(K + 239), &V::Int(0))?);
    rt::gset(n::G__OFF_A_PERSON, rt::pattern(rt::k(K + 240), &V::Int(0))?);
    rt::gset(n::G_a_price_not_a_loan, rt::def(&SIG_a_price_not_a_loan, vec![], self::a_price_not_a_loan));
    rt::gset(n::G__FLAT_YOU_LIVE_IN, rt::pattern(rt::k(K + 241), &V::Int(2))?);
    rt::gset(n::G__THE_HEAT_OF_AN_ARGUMENT, rt::pattern(rt::k(K + 242), &V::Int(2))?);
    rt::gset(n::G_not_the_heat_of_an_argument, rt::def(&SIG_not_the_heat_of_an_argument, vec![], self::not_the_heat_of_an_argument));
    rt::gset(n::G__ORDER_OF_STEPS, rt::pattern(rt::k(K + 243), &rt::bit_or(&V::Int(64), &V::Int(2))?)?);
    rt::gset(n::G_the_ask_is_the_order_of_steps, rt::def(&SIG_the_ask_is_the_order_of_steps, vec![], self::the_ask_is_the_order_of_steps));
    rt::gset(n::G_not_the_ask_about_the_order, rt::def(&SIG_not_the_ask_about_the_order, vec![], self::not_the_ask_about_the_order));
    rt::gset(n::G_not_the_flat_you_live_in, rt::def(&SIG_not_the_flat_you_live_in, vec![], self::not_the_flat_you_live_in));
    rt::gset(n::G__A_BAKE_OR_A_PAN, rt::pattern(rt::k(K + 244), &V::Int(2))?);
    rt::gset(n::G__CAME_OUT_FLAT, rt::pattern(rt::k(K + 245), &V::Int(2))?);
    rt::gset(n::G__THE_GROUND_UNDERFOOT, rt::pattern(rt::k(K + 246), &V::Int(2))?);
    rt::gset(n::G_not_the_flat_of_something_made, rt::def(&SIG_not_the_flat_of_something_made, vec![], self::not_the_flat_of_something_made));
    rt::gset(n::G__YEAR_OLD_FIGURE, rt::pattern(rt::k(K + 247), &V::Int(2))?);
    rt::gset(n::G__A_THING_SAID_IS, rt::pattern(rt::k(K + 248), &V::Int(2))?);
    rt::gset(n::G__A_THING_JUST_BEFORE, rt::pattern(rt::k(K + 249 /* \\b(?:my|our|the|his|her|their)\\s+[a-z][a-z']{1,14}\\s*,?\\s*$ */), &V::Int(2))?);
    rt::gset(n::G__A_THING_POINTED_AT, rt::pattern(rt::k(K + 250), &V::Int(2))?);
    rt::gset(n::G__PEOPLE_AGED, rt::pattern(rt::k(K + 251), &V::Int(2))?);
    rt::gset(n::G_the_years_are_a_things, rt::def(&SIG_the_years_are_a_things, vec![], self::the_years_are_a_things));
    rt::gset(n::G__CHILD_WORDS, rt::b(B::frozenset, &[rt::k(K + 252).clone()], &[])?);
    rt::gset(n::G__CHILD_PHRASES, rt::b(B::frozenset, &[rt::k(K + 253).clone()], &[])?);
    rt::gset(n::G__A_YEARS_OLD, rt::pattern(rt::k(K + 254 /* \\b(?:years?|yrs?) old\\b */), &V::Int(2))?);
    rt::gset(n::G__the_age_is_a_childs, rt::def(&SIG__the_age_is_a_childs, vec![], self::_the_age_is_a_childs));
    rt::gset(n::G__key_says_years_old, rt::def(&SIG__key_says_years_old, vec![], self::_key_says_years_old));
    rt::gset(n::G__CHILDS_AGE_ROWS, V::dict(rt::Dict::default()));
    rt::gset(n::G__KEEPING_AN_EYE, rt::pattern(rt::k(K + 255), &V::Int(2))?);
    rt::gset(n::G_not_keeping_an_eye_on_it, rt::def(&SIG_not_keeping_an_eye_on_it, vec![], self::not_keeping_an_eye_on_it));
    rt::gset(n::G_SHORT_OF_SLEEP, rt::pattern(rt::k(K + 256), &V::Int(2))?);
    rt::gset(n::G_NOT_TIRED_AFTER_ALL, rt::pattern(rt::k(K + 257), &V::Int(2))?);
    rt::gset(n::G_A_DEVICE_THAT_SLEEPS, rt::b(B::frozenset, &[rt::k(K + 258).clone()], &[])?);
    rt::gset(n::G__A_PERSON_WHO_SLEEPS, rt::b(B::frozenset, &[rt::k(K + 259).clone()], &[])?);
    rt::gset(n::G__SLEEPY_MARKS, rt::add(&rt::k(K + 166 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone(), rt::k(K + 151 /* ’ */))?);
    rt::gset(n::G__the_device_is_the_one_falling_asleep, rt::def(&SIG__the_device_is_the_one_falling_asleep, vec![], self::_the_device_is_the_one_falling_asleep));
    rt::gset(n::G_the_body_is_short_of_sleep, rt::def(&SIG_the_body_is_short_of_sleep, vec![], self::the_body_is_short_of_sleep));
    rt::gset(n::G_not_a_sleepy_body, rt::def(&SIG_not_a_sleepy_body, vec![], self::not_a_sleepy_body));
    rt::gset(n::G_all_of, rt::def(&SIG_all_of, vec![], self::all_of));
    rt::gset(n::G__the_whole_line, rt::def(&SIG__the_whole_line, vec![], self::_the_whole_line));
    rt::gset(n::G_entry, rt::def(&SIG_entry, vec![V::Undef, V::Undef, V::Undef, rt::k(K + 8).clone(), V::Int(0), rt::k(K + 8).clone(), rt::k(K + 8).clone(), V::Bool(false), V::Bool(false), V::None, rt::k(K + 8).clone(), V::Bool(false), rt::k(K + 1 /*  */).clone(), rt::k(K + 8).clone()], self::entry));
    rt::gset(n::G_KINDS_WORDS, rt::k(K + 260).clone());
    rt::gset(n::G_KINDS_SHAPE, rt::k(K + 261 /* options */).clone());
    rt::gset(n::G_KINDS_FOLLOW_UP_WORDS, rt::k(K + 262).clone());
    rt::gset(n::G_KINDS_ASKS_ME, rt::pattern(rt::k(K + 263), &V::Int(0))?);
    rt::gset(n::G_KINDS_ASKS_WITH_A_VERB, rt::pattern(rt::k(K + 264), &V::Int(0))?);
    rt::gset(n::G_KINDS_SAYS_HOW_IT_IS, rt::pattern(rt::k(K + 265), &V::Int(0))?);
    rt::gset(n::G_KINDS_NAMED_A_USE, rt::pattern(rt::k(K + 266), &V::Int(0))?);
    rt::gset(n::G_asks_the_kinds, rt::def(&SIG_asks_the_kinds, vec![], self::asks_the_kinds));
    rt::gset(n::G_kinds_entries, rt::def(&SIG_kinds_entries, vec![], self::kinds_entries));
    rt::gset(n::G__CONTRACTION, rt::b(B::frozenset, &[rt::k(K + 267).clone()], &[])?);
    rt::gset(n::G_IRREGULAR_PLURALS, rt::k(K + 268).clone());
    rt::gset(n::G__CURLY, rt::b(B::str_maketrans, &[rt::k(K + 269).clone()], &[])?);
    rt::gset(n::G__CURLY_ANY, rt::k(K + 270).clone());
    rt::gset(n::G__doubles_for_an_ending, rt::def(&SIG__doubles_for_an_ending, vec![], self::_doubles_for_an_ending));
    rt::gset(n::G__is_consonant, rt::def(&SIG__is_consonant, vec![], self::_is_consonant));
    rt::gset(n::G__forms, rt::def(&SIG__forms, vec![], self::_forms));
    rt::gset(n::G__FORMS_CACHE, V::dict(rt::Dict::default()));
    rt::gset(n::G__FORMS_CACHE_KEEP, V::Int(50000));
    rt::gset(n::G__work_out_forms, rt::def(&SIG__work_out_forms, vec![], self::_work_out_forms));
    rt::gset(n::G_NOT_THE_STEM, rt::b(B::frozenset, &[rt::k(K + 271).clone()], &[])?);
    rt::gset(n::G_NOT_A_WORD_WITH_AN_S, rt::b(B::frozenset, &[rt::k(K + 272).clone()], &[])?);
    rt::gset(n::G_NOT_THE_STEM_WITH_E, rt::b(B::frozenset, &[rt::k(K + 273).clone()], &[])?);
    rt::gset(n::G_NOT_A_BASE, rt::b(B::frozenset, &[rt::split(rt::k(K + 274))?], &[])?);
    rt::gset(n::G_NOT_THE_DOUBLED_STEM, rt::b(B::frozenset, &[rt::k(K + 275).clone()], &[])?);
    rt::gset(n::G__add, rt::def(&SIG__add, vec![], self::_add));
    rt::gset(n::G__CHAT_PHRASES, rt::k(K + 276).clone());
    rt::gset(n::G__CHAT_TAIL, rt::k(K + 277).clone());
    rt::gset(n::G__ABOUT_THE_CHAT, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 278 /* (?:^|\\s)(?: */), &rt::g_checked(n::G__CHAT_PHRASES, "_CHAT_PHRASES")?)?, rt::k(K + 279 /* ) */))?, &rt::g_checked(n::G__CHAT_TAIL, "_CHAT_TAIL")?)?, rt::k(K + 280 /* $ */))?, &V::Int(0))?);
    rt::gset(n::G_about_the_chat, rt::def(&SIG_about_the_chat, vec![], self::about_the_chat));
    rt::gset(n::G__bare_is_the_word, rt::def(&SIG__bare_is_the_word, vec![], self::_bare_is_the_word));
    rt::gset(n::G__FUNCTION_WORDS, rt::b(B::frozenset, &[rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_CORE, "CORE")?)?], &[])?);
    rt::gset(n::G__cvc, rt::def(&SIG__cvc, vec![], self::_cvc));
    rt::gset(n::G_tokens, rt::def(&SIG_tokens, vec![], self::tokens));
    rt::gset(n::G__THROAT, rt::pattern(rt::k(K + 281), &V::Int(0))?);
    rt::gset(n::G__BRIDGES, rt::add(&rt::b(B::tuple, &[rt::g_checked(crate::understanding::lexicon::n::G_HANDOFF_BRIDGES, "HANDOFF_BRIDGES")?], &[])?, rt::k(K + 282))?);
    rt::gset(n::G__BRIDGE, rt::pattern(&rt::add(&rt::add(rt::k(K + 283 /* ^\\s*(?: */), &rt::join(rt::k(K + 49 /* | */), { let mut l1382: Vec<V> = Vec::new();
    for x1383 in rt::iter(&rt::b(B::sorted, &[rt::g_checked(n::G__BRIDGES, "_BRIDGES")?], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
    let v_one = x1383;
    l1382.push(rt::b(B::re_escape, &[v_one.clone()], &[])?);
    }
l1382 })?)?, rt::k(K + 284 /* )\\b[\\s,.:;\\-\\u2013\\u2014]* */))?, &V::Int(0))?);
    rt::gset(n::G__PUNCTUATION, rt::pattern(rt::k(K + 285 /* ^\\s*[,.:;\\-\\u2013\\u2014]+[\\s,.:;\\-\\u2013\\u2014]* */), &V::Int(0))?);
    rt::gset(n::G__past_a_handoff, rt::def(&SIG__past_a_handoff, vec![], self::_past_a_handoff));
    rt::gset(n::G_CARER_FRAME, rt::pattern(rt::k(K + 286), &V::Int(2))?);
    rt::gset(n::G_AN_ILLNESS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 287 /* \\b(?: */), &rt::method(rt::k(K + 49 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(crate::understanding::lexicon::n::G_BODY_PARTS, "BODY_PARTS")?], &[])?], &[])?)?, rt::k(K + 49 /* | */))?, &rt::method(rt::k(K + 49 /* | */), "join", &[rt::split(rt::k(K + 288))?], &[])?)?, rt::k(K + 289 /* )(?:s|es)?\\b */))?, &V::Int(2))?);
    rt::gset(n::G__past_the_carer, rt::def(&SIG__past_the_carer, vec![], self::_past_the_carer));
    rt::gset(n::G_DEAD_AS_VERY_AFTER, rt::b(B::frozenset, &[rt::k(K + 290).clone()], &[])?);
    rt::gset(n::G__without_a_dead_that_only_means_very, rt::def(&SIG__without_a_dead_that_only_means_very, vec![], self::_without_a_dead_that_only_means_very));
    rt::gset(n::G__MARKS, rt::add(&rt::k(K + 166 /* !\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ */).clone(), rt::k(K + 151 /* ’ */))?);
    rt::gset(n::G_COOKING_AS_A_NAME, rt::b(B::frozenset, &[rt::k(K + 291).clone()], &[])?);
    rt::gset(n::G__without_a_cooking_that_is_a_name, rt::def(&SIG__without_a_cooking_that_is_a_name, vec![], self::_without_a_cooking_that_is_a_name));
    rt::gset(n::G_CHILD_BY_PLACE, rt::pattern(rt::k(K + 292), &V::Int(2))?);
    rt::gset(n::G_CHILD_PLACE_WORDS, rt::b(B::frozenset, &[rt::k(K + 293).clone()], &[])?);
    rt::gset(n::G_CHILD_SIZE_WORDS, rt::b(B::frozenset, &[rt::k(K + 294).clone()], &[])?);
    rt::gset(n::G_CHILD_AFTER_A_SIZE, rt::b(B::frozenset, &[rt::k(K + 295).clone()], &[])?);
    rt::gset(n::G_EVERYDAY_CHILD, rt::b(B::frozenset, &[rt::k(K + 296).clone()], &[])?);
    rt::gset(n::G_A_CHILD_WORD_BY_ITSELF, rt::pattern(rt::k(K + 297), &V::Int(2))?);
    rt::gset(n::G_A_CHILD_GETTING_OLDER, rt::pattern(rt::k(K + 298), &V::Int(2))?);
    rt::gset(n::G_A_TEEN, rt::pattern(rt::k(K + 299), &V::Int(2))?);
    rt::gset(n::G_NOT_A_CHILD_SAID, rt::b(B::frozenset, &[rt::split(rt::k(K + 300))?], &[])?);
    rt::gset(n::G_TWO_OF_US, rt::pattern(rt::k(K + 301), &V::Int(2))?);
    rt::gset(n::G__with_the_animal_in_hand, rt::def(&SIG__with_the_animal_in_hand, vec![], self::_with_the_animal_in_hand));
    rt::gset(n::G__THE_PRONOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 302))?], &[])?);
    rt::gset(n::G__the_animal_rules_out_that_card, rt::def(&SIG__the_animal_rules_out_that_card, vec![], self::_the_animal_rules_out_that_card));
    rt::gset(n::G__with_the_child_by_place, rt::def(&SIG__with_the_child_by_place, vec![], self::_with_the_child_by_place));
    rt::gset(n::G__one_edit, rt::def(&SIG__one_edit, vec![], self::_one_edit));
    rt::gset(n::G__stem, rt::def(&SIG__stem, vec![], self::_stem));
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G__COMMON, rt::bit_or(&rt::b(B::frozenset, &[rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_COMMON, "COMMON")?)?], &[])?, &rt::b(B::frozenset, &[rt::split(&rt::g_checked(crate::understanding::lexicon::n::G_CORE, "CORE")?)?], &[])?)?);
    rt::gset(n::G__STEMS, rt::bit_or(&rt::freeze({ let mut t1384 = rt::Set::default();
    for x1385 in rt::iter(&rt::g_checked(n::G__COMMON, "_COMMON")?)? {
    let v_word = x1385;
    let y1384 = self::_stem(&[v_word.clone()])?;
    rt::set_put(&mut t1384, y1384)?;
    }
t1384 }), &rt::g_checked(n::G__COMMON, "_COMMON")?)?);
    rt::gset(n::G__engine_reads, rt::def(&SIG__engine_reads, vec![], self::_engine_reads));
    rt::gset(n::G__typo_forms, rt::def(&SIG__typo_forms, vec![], self::_typo_forms));
    rt::gset(n::G_PLURAL_ONLY_PHRASES, rt::b(B::frozenset, &[rt::k(K + 303).clone()], &[])?);
    rt::gset(n::G__wanted, rt::def(&SIG__wanted, vec![], self::_wanted));
    rt::gset(n::G__WANTED_CACHE, V::dict(rt::Dict::default()));
    rt::gset(n::G__ARTICLE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 304 /* the a an */))?], &[])?);
    rt::gset(n::G__MIN_BARE_WORDS, V::Int(3));
    rt::gset(n::G_BARE_WEIGHT, rt::sub(&rt::g_checked(n::G_PHRASE_WEIGHT, "PHRASE_WEIGHT")?, &V::Int(1))?);
    rt::gset(n::G__wanted_bare, rt::def(&SIG__wanted_bare, vec![], self::_wanted_bare));
    rt::gset(n::G__ARTICLE_FORMS, rt::method(&rt::b(B::frozenset, &[], &[])?, "union", &{ let mut i1387: Vec<V> = Vec::new();
i1387.extend(rt::collect(&rt::generator({ let mut l1388: Vec<V> = Vec::new();
    for x1389 in rt::iter(&rt::g_checked(n::G__ARTICLE_WORDS, "_ARTICLE_WORDS")?)? {
    let v_word = x1389;
    l1388.push(self::_forms(&[v_word.clone()])?);
    }
l1388 }))?); i1387 }, &[])?);
    rt::gset(n::G__phrase_span_bare, rt::def(&SIG__phrase_span_bare, vec![], self::_phrase_span_bare));
    rt::gset(n::G__shape, rt::def(&SIG__shape, vec![], self::_shape));
    rt::gset(n::G__SHAPE_CACHE, V::dict(rt::Dict::default()));
    rt::gset(n::G__WHERE, rt::b(B::object, &[], &[])?);
    rt::gset(n::G__LINE_FORMS, rt::b(B::object, &[], &[])?);
    rt::gset(n::G__PHRASE_SPANS, rt::b(B::object, &[], &[])?);
    rt::gset(n::G__WANTING, rt::b(B::object, &[], &[])?);
    rt::gset(n::G__ASK_ABOUT_SOMEONE, rt::b(B::object, &[], &[])?);
    rt::gset(n::G__line_forms, rt::def(&SIG__line_forms, vec![], self::_line_forms));
    rt::gset(n::G__where, rt::def(&SIG__where, vec![], self::_where));
    rt::gset(n::G__phrase_span, rt::def(&SIG__phrase_span, vec![V::Undef, V::Undef, V::None], self::_phrase_span));
    rt::gset(n::G__SAID_BETWEEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 305))?], &[])?);
    rt::gset(n::G__A_BREATH, V::Int(2));
    rt::gset(n::G__ASK_FRAME_FORMS, V::None);
    rt::gset(n::G__ask_frame_forms, rt::def(&SIG__ask_frame_forms, vec![], self::_ask_frame_forms));
    rt::gset(n::G__phrase_span_between, rt::def(&SIG__phrase_span_between, vec![V::Undef, V::Undef, V::None], self::_phrase_span_between));
    rt::gset(n::G__ONE_SPELLING, rt::k(K + 306).clone());
    rt::gset(n::G__ONE_SPELLING_EITHER_WAY, V::dict(rt::Dict::default()));
    'l1393: for x1392 in rt::iter(&rt::g_checked(n::G__ONE_SPELLING, "_ONE_SPELLING")?)? {
        let w1394 = x1392;
        let u1394 = rt::unpack(&w1394, 2)?;
        rt::gset(n::G__short, u1394[0].clone());
        rt::gset(n::G__long, u1394[1].clone());
        let _ = rt::method(&rt::method(&rt::g_checked(n::G__ONE_SPELLING_EITHER_WAY, "_ONE_SPELLING_EITHER_WAY")?, "setdefault", &[rt::g_checked(n::G__short, "_short")?, rt::b(B::set, &[], &[])?], &[])?, "add", &[rt::g_checked(n::G__long, "_long")?], &[])?;
        let _ = rt::method(&rt::method(&rt::g_checked(n::G__ONE_SPELLING_EITHER_WAY, "_ONE_SPELLING_EITHER_WAY")?, "setdefault", &[rt::g_checked(n::G__long, "_long")?, rt::b(B::set, &[], &[])?], &[])?, "add", &[rt::g_checked(n::G__short, "_short")?], &[])?;
    }
    rt::gset(n::G__the_same_words, rt::def(&SIG__the_same_words, vec![], self::_the_same_words));
    rt::gset(n::G__PHRASE_OTHER_SPELLINGS, V::dict(rt::Dict::default()));
    rt::gset(n::G__OTHER_SPELLINGS_KEEP, V::Int(4000));
    rt::gset(n::G__work_out_the_same_words, rt::def(&SIG__work_out_the_same_words, vec![], self::_work_out_the_same_words));
    rt::gset(n::G__phrase_span_work, rt::def(&SIG__phrase_span_work, vec![], self::_phrase_span_work));
    rt::gset(n::G__phrase_span_spelling, rt::def(&SIG__phrase_span_spelling, vec![], self::_phrase_span_spelling));
    rt::gset(n::G__phrase_found, rt::def(&SIG__phrase_found, vec![], self::_phrase_found));
    rt::gset(n::G__PART_FORMS, V::dict(rt::Dict::default()));
    rt::gset(n::G__PART_FORMS_KEEP, V::Int(20000));
    rt::gset(n::G__part_forms, rt::def(&SIG__part_forms, vec![], self::_part_forms));
    rt::gset(n::G__part_matches, rt::def(&SIG__part_matches, vec![V::Undef, V::Undef, V::None], self::_part_matches));
    rt::gset(n::G__part_match, rt::def(&SIG__part_match, vec![V::Undef, V::Undef, rt::k(K + 8).clone(), V::None], self::_part_match));
    rt::gset(n::G__part_score, rt::def(&SIG__part_score, vec![V::Undef, V::Undef, V::None], self::_part_score));
    rt::gset(n::G__own_words, rt::def(&SIG__own_words, vec![], self::_own_words));
    rt::gset(n::G__misspelt_avoid, rt::def(&SIG__misspelt_avoid, vec![V::Undef, V::Undef, V::None], self::_misspelt_avoid));
    rt::gset(n::G_WANTING, rt::k(K + 307).clone());
    rt::gset(n::G_WANT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 308))?], &[])?);
    rt::gset(n::G_WANT_KNOWING, rt::k(K + 309).clone());
    rt::gset(n::G_ASK_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 310))?], &[])?);
    rt::gset(n::G_ASK_PERSON_PRONOUNS, rt::k(K + 311).clone());
    rt::gset(n::G_ASK_PERSON_POSSESSIVES, rt::k(K + 312).clone());
    rt::gset(n::G__about_someone_else, rt::def(&SIG__about_someone_else, vec![], self::_about_someone_else));
    rt::gset(n::G__said_about_someone, rt::def(&SIG__said_about_someone, vec![V::Undef, V::Undef, V::None], self::_said_about_someone));
    rt::gset(n::G__ask_about_someone_only, rt::def(&SIG__ask_about_someone_only, vec![V::Undef, V::Undef, V::None], self::_ask_about_someone_only));
    rt::gset(n::G__the_subject_it_avoids, rt::def(&SIG__the_subject_it_avoids, vec![V::Undef, V::Undef, V::Undef, V::None], self::_the_subject_it_avoids));
    rt::gset(n::G__the_subject_the_line_leans_on, rt::def(&SIG__the_subject_the_line_leans_on, vec![], self::_the_subject_the_line_leans_on));
    rt::gset(n::G__the_ask_said, rt::def(&SIG__the_ask_said, vec![V::Undef, V::Undef, V::None], self::_the_ask_said));
    rt::gset(n::G__wanting, rt::def(&SIG__wanting, vec![V::Undef, V::None], self::_wanting));
    rt::gset(n::G__only_the_want, rt::def(&SIG__only_the_want, vec![V::Undef, V::Undef, V::None], self::_only_the_want));
    rt::gset(n::G__key_on_the_want, rt::def(&SIG__key_on_the_want, vec![V::Undef, V::Undef, V::None], self::_key_on_the_want));
    rt::gset(n::G_DENY_SAID_OF, rt::b(B::frozenset, &[rt::split(rt::k(K + 313))?], &[])?);
    rt::gset(n::G_DENIERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 314 /* not no dont doesnt didnt isnt arent wasnt werent aint */))?], &[])?);
    rt::gset(n::G_STATES_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 315 /* having getting being been in */))?], &[])?);
    rt::gset(n::G_DENY_BETWEEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 316 /* really still even any more all at very too quite a an the */))?], &[])?);
    rt::gset(n::G__denier_inside, rt::def(&SIG__denier_inside, vec![], self::_denier_inside));
    rt::gset(n::G__denied, rt::def(&SIG__denied, vec![], self::_denied));
    rt::gset(n::G__FRAME_MASK, rt::b(B::object, &[], &[])?);
    rt::gset(n::G_ASK_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 317))?], &[])?);
    rt::gset(n::G_WHEN_WORDS, rt::b(B::frozenset, &[rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_TIME_WORDS, "TIME_WORDS")?, &V::set({ let mut t1397 = rt::Set::default();
    for x1398 in rt::iter(&rt::g_checked(n::G_TIME_WORDS, "TIME_WORDS")?)? {
    let v_word = x1398;
    let y1397 = rt::add(&v_word, rt::k(K + 60 /* s */))?;
    rt::set_put(&mut t1397, y1397)?;
    }
t1397 }))?, &rt::const_set(rt::k(K + 318), false))?], &[])?);
    rt::gset(n::G_A_LENGTH_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 319))?], &[])?);
    rt::gset(n::G_A_STAND_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 320))?], &[])?);
    rt::gset(n::G_A_SAYS_NOTHING, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_ASK_FRAME, "ASK_FRAME")?, &rt::g_checked(n::G_WHEN_WORDS, "WHEN_WORDS")?)?, &rt::g_checked(n::G_A_LENGTH_WORD, "A_LENGTH_WORD")?)?, &rt::g_checked(n::G_A_STAND_IN, "A_STAND_IN")?)?);
    rt::gset(n::G__only_the_frame, rt::def(&SIG__only_the_frame, vec![], self::_only_the_frame));
    rt::gset(n::G__TAKE_OFF, V::None);
    rt::gset(n::G__says_removal, rt::def(&SIG__says_removal, vec![], self::_says_removal));
    rt::gset(n::G_FRAME_WORDS, rt::k(K + 321).clone());
    rt::gset(n::G_FRAME_ENDS, rt::b(B::frozenset, &[rt::k(K + 322).clone()], &[])?);
    rt::gset(n::G_FRAME_PRONOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 323 /* it its them they this that those these he she him his her */))?], &[])?);
    rt::gset(n::G__FRAME_PRONOUN_FORMS, V::None);
    rt::gset(n::G__frame_pronoun_forms, rt::def(&SIG__frame_pronoun_forms, vec![], self::_frame_pronoun_forms));
    rt::gset(n::G__the_subjects_own_clause, rt::def(&SIG__the_subjects_own_clause, vec![], self::_the_subjects_own_clause));
    rt::gset(n::G__a_clause_about_the_thing, rt::def(&SIG__a_clause_about_the_thing, vec![], self::_a_clause_about_the_thing));
    rt::gset(n::G__frame_starts, rt::def(&SIG__frame_starts, vec![], self::_frame_starts));
    rt::gset(n::G__FRAME_STARTS, V::None);
    rt::gset(n::G__frame_masked, rt::def(&SIG__frame_masked, vec![], self::_frame_masked));
    rt::gset(n::G__key_names, rt::def(&SIG__key_names, vec![], self::_key_names));
    rt::gset(n::G__unframed, rt::def(&SIG__unframed, vec![], self::_unframed));
    rt::gset(n::G_ASK_PHRASE_WORDS, rt::b(B::frozenset, &[rt::k(K + 324).clone()], &[])?);
    rt::gset(n::G__ASK_PHRASE_MASK, rt::b(B::object, &[], &[])?);
    rt::gset(n::G__without_ask_phrase, rt::def(&SIG__without_ask_phrase, vec![], self::_without_ask_phrase));
    rt::gset(n::G_REPORT_LEADS, rt::b(B::frozenset, &[rt::k(K + 325).clone()], &[])?);
    rt::gset(n::G_REPORT_PERSON, rt::b(B::frozenset, &[rt::k(K + 326).clone()], &[])?);
    rt::gset(n::G_REPORT_FILLER, rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_REPORT_LEADS, "REPORT_LEADS")?, &rt::g_checked(n::G_REPORT_PERSON, "REPORT_PERSON")?)?, &rt::b(B::frozenset, &[rt::k(K + 327).clone()], &[])?)?);
    rt::gset(n::G_HAPPENING_AGAIN, rt::b(B::frozenset, &[rt::k(K + 328).clone()], &[])?);
    rt::gset(n::G__said_again, rt::def(&SIG__said_again, vec![V::Undef, V::Undef, V::None], self::_said_again));
    rt::gset(n::G__bare_report, rt::def(&SIG__bare_report, vec![V::Undef, V::Undef, V::None], self::_bare_report));
    rt::gset(n::G_EXPLAIN_LEADS, rt::b(B::frozenset, &[rt::k(K + 329).clone()], &[])?);
    rt::gset(n::G_EXPLAIN_FILLER, rt::bit_or(&rt::g_checked(n::G_EXPLAIN_LEADS, "EXPLAIN_LEADS")?, &rt::b(B::frozenset, &[rt::k(K + 330).clone()], &[])?)?);
    rt::gset(n::G__asks_to_explain, rt::def(&SIG__asks_to_explain, vec![V::Undef, V::Undef, V::None], self::_asks_to_explain));
    rt::gset(n::G__only_as_a_kind, rt::def(&SIG__only_as_a_kind, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::None], self::_only_as_a_kind));
    rt::gset(n::G__says_a_shape, rt::def(&SIG__says_a_shape, vec![], self::_says_a_shape));
    rt::gset(n::G_score, rt::def(&SIG_score, vec![V::Undef, V::Undef, V::None, V::None, V::Bool(true), V::Bool(false)], self::score));
    rt::gset(n::G_PACK_DATE, rt::k(K + 331).clone());
    rt::gset(n::G_DAY_WORDS, rt::k(K + 332).clone());
    rt::gset(n::G_ASKS_FOR_THE_HANDS, rt::pattern(rt::k(K + 333), &V::Int(0))?);
    rt::gset(n::G_A_HAND_OR_EYE_DOES_IT, rt::pattern(rt::k(K + 334), &V::Int(0))?);
    rt::gset(n::G_ASKS_WHAT_IT_SAYS, rt::pattern(rt::k(K + 335), &V::Int(0))?);
    rt::gset(n::G_OWN_THING_ON_THEIR_SIDE, rt::pattern(rt::k(K + 336), &V::Int(0))?);
    rt::gset(n::G_THEIR_OWN_HANDS_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 337))?], &[])?);
    rt::gset(n::G__under_their_own_hands, rt::def(&SIG__under_their_own_hands, vec![], self::_under_their_own_hands));
    rt::gset(n::G_A_HOUSE_WARMING_UP, rt::k(K + 338).clone());
    rt::gset(n::G_A_WEATHER_ASK, rt::k(K + 339).clone());
    rt::gset(n::G_A_WHAT_TO_WEAR, rt::k(K + 340).clone());
    rt::gset(n::G_KEPT_FOODS, rt::k(K + 341).clone());
    rt::gset(n::G_KEEPING_WORDS, rt::k(K + 342).clone());
    rt::gset(n::G_GOES_IN, rt::pattern(rt::k(K + 343 /* \\b(?:go|goes|going|went)\\s+(?:in|into)\\b|\\bputs?\\s+in\\b */), &V::Int(2))?);
    rt::gset(n::G_COUNTED_INTO_A_THING, rt::pattern(rt::k(K + 344), &V::Int(2))?);
    rt::gset(n::G_HOW_MANY_DAYS, rt::pattern(rt::k(K + 345 /* \\bhow many (?:days|weeks|months)\\b */), &V::Int(2))?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_KEEPS_OR_STORES, rt::pattern(rt::k(K + 346), &V::Int(2))?);
    rt::gset(n::G_not_a_count_for_the_box_or_the_dish, rt::def(&SIG_not_a_count_for_the_box_or_the_dish, vec![], self::not_a_count_for_the_box_or_the_dish));
    rt::gset(n::G_a_food_is_being_kept, rt::def(&SIG_a_food_is_being_kept, vec![], self::a_food_is_being_kept));
    rt::gset(n::G_CONTAINERS, rt::k(K + 347).clone());
    rt::gset(n::G_only_a_container, rt::def(&SIG_only_a_container, vec![], self::only_a_container));
    rt::gset(n::G_A_HOURS_ASK, rt::k(K + 348).clone());
    rt::gset(n::G_DISH_ASK, rt::k(K + 349).clone());
    rt::gset(n::G__KEEPING_VERB, rt::b(B::frozenset, &[rt::k(K + 350).clone()], &[])?);
    rt::gset(n::G__RESULT_VERB, rt::b(B::frozenset, &[rt::k(K + 351).clone()], &[])?);
    rt::gset(n::G__SPOILING, rt::b(B::frozenset, &[rt::k(K + 352).clone()], &[])?);
    rt::gset(n::G__ING_NOUNS, rt::b(B::frozenset, &[rt::k(K + 353).clone()], &[])?);
    rt::gset(n::G__KEEPING_KEY, rt::b(B::frozenset, &[rt::k(K + 350).clone()], &[])?);
    rt::gset(n::G__LIFE_KEY, rt::b(B::frozenset, &[rt::k(K + 354).clone()], &[])?);
    rt::gset(n::G__KEEPING_ROWS, V::dict(rt::Dict::default()));
    rt::gset(n::G__keeping_row, rt::def(&SIG__keeping_row, vec![], self::_keeping_row));
    rt::gset(n::G__gerund, rt::def(&SIG__gerund, vec![], self::_gerund));
    rt::gset(n::G__later_words, rt::def(&SIG__later_words, vec![V::Undef, V::Undef, V::Int(3)], self::_later_words));
    rt::gset(n::G__RECURRING, rt::b(B::frozenset, &[rt::k(K + 355).clone()], &[])?);
    rt::gset(n::G__RECURRING_ANYWAY, rt::b(B::frozenset, &[rt::k(K + 356).clone()], &[])?);
    rt::gset(n::G__RECURRING_WITH, rt::b(B::frozenset, &[rt::k(K + 357).clone()], &[])?);
    rt::gset(n::G__keeps_failing_at, rt::def(&SIG__keeps_failing_at, vec![V::Undef, V::None], self::_keeps_failing_at));
    rt::gset(n::G__keeps_failing, rt::def(&SIG__keeps_failing, vec![V::Undef, V::None], self::_keeps_failing));
    rt::gset(n::G__SUBJECT_POINTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 358 /* a an the my your our his her its it of in on at for to */))?], &[])?);
    rt::gset(n::G__the_whole_subject, rt::def(&SIG__the_whole_subject, vec![V::Undef, V::Undef, V::None], self::_the_whole_subject));
    rt::gset(n::G_MACHINE_SOUNDS, rt::k(K + 359).clone());
    rt::gset(n::G__rarity, rt::def(&SIG__rarity, vec![], self::_rarity));
    rt::gset(n::G__TAIL_ASK_WORDS, V::None);
    rt::gset(n::G__the_tail_asks_about, rt::def(&SIG__the_tail_asks_about, vec![], self::_the_tail_asks_about));
    rt::gset(n::G__rank, rt::def(&SIG__rank, vec![V::Undef, V::Undef, V::Undef, V::None], self::_rank));
    rt::gset(n::G__CACHE, V::dict(rt::Dict::default()));
    rt::gset(n::G__CACHE_KEEP, V::Int(6));
    rt::gset(n::G__key_words, rt::def(&SIG__key_words, vec![], self::_key_words));
    rt::gset(n::G__KEY_FORMS, V::dict(rt::Dict::default()));
    rt::gset(n::G__key_forms, rt::def(&SIG__key_forms, vec![], self::_key_forms));
    rt::gset(n::G__two_positions, rt::def(&SIG__two_positions, vec![], self::_two_positions));
    rt::gset(n::G__word_index, rt::def(&SIG__word_index, vec![], self::_word_index));
    rt::gset(n::G__INDEX, V::dict(rt::Dict::default()));
    rt::gset(n::G__reaching, rt::def(&SIG__reaching, vec![], self::_reaching));
    rt::gset(n::G__domain_rarity, rt::def(&SIG__domain_rarity, vec![], self::_domain_rarity));
    rt::gset(n::G__vocabulary, rt::def(&SIG__vocabulary, vec![], self::_vocabulary));
    rt::gset(n::G_NOT_THE_ADJECTIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 360))?], &[])?);
    rt::gset(n::G__y_word_stems, rt::def(&SIG__y_word_stems, vec![], self::_y_word_stems));
    rt::gset(n::G__a_word_itself, rt::def(&SIG__a_word_itself, vec![], self::_a_word_itself));
    rt::gset(n::G__read_the_adjective, rt::def(&SIG__read_the_adjective, vec![], self::_read_the_adjective));
    rt::gset(n::G__A_PERSON, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_PEOPLE_MALE, "PEOPLE_MALE")?], &[])?, &rt::b(B::frozenset, &[rt::g_checked(n::G_PEOPLE_FEMALE, "PEOPLE_FEMALE")?], &[])?)?, &rt::b(B::frozenset, &[rt::k(K + 361).clone()], &[])?)?);
    rt::gset(n::G__NOT_A_THING_HAD, rt::b(B::frozenset, &[rt::k(K + 362).clone()], &[])?);
    rt::gset(n::G__read_a_thing_had, rt::def(&SIG__read_a_thing_had, vec![], self::_read_a_thing_had));
    rt::gset(n::G__read_typos, rt::def(&SIG__read_typos, vec![], self::_read_typos));
    rt::gset(n::G__FILLER, rt::b(B::frozenset, &[rt::k(K + 363).clone()], &[])?);
    rt::gset(n::G__without_possessive, rt::def(&SIG__without_possessive, vec![], self::_without_possessive));
    rt::gset(n::G_FEELING_ABOUT_A_THING, rt::add(&rt::g_checked(n::G_FEELING_WORDS, "FEELING_WORDS")?, rt::k(K + 364))?);
    rt::gset(n::G_FEELING_ABOUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 365 /* about of with over at by */))?], &[])?);
    rt::gset(n::G_FEELING_ENDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 366))?], &[])?);
    rt::gset(n::G_FEELING_NAMES_NOTHING, rt::b(B::frozenset, &[rt::split(rt::k(K + 367 /* \n    it them everything nothing anything something all\n */))?], &[])?);
    rt::gset(n::G_FEELING_DOMAINS, rt::b(B::frozenset, &[rt::k(K + 368).clone()], &[])?);
    rt::gset(n::G_FEELING_FAULT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 369))?], &[])?);
    rt::gset(n::G__names_a_fault, rt::def(&SIG__names_a_fault, vec![], self::_names_a_fault));
    rt::gset(n::G_FEELING_SPEAKER, rt::b(B::frozenset, &[rt::k(K + 370).clone()], &[])?);
    rt::gset(n::G__speaker_is_feeling, rt::def(&SIG__speaker_is_feeling, vec![], self::_speaker_is_feeling));
    rt::gset(n::G_FEARED_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 371))?], &[])?);
    rt::gset(n::G__names_a_feared_thing, rt::def(&SIG__names_a_feared_thing, vec![], self::_names_a_feared_thing));
    rt::gset(n::G__feeling_occasion, rt::def(&SIG__feeling_occasion, vec![], self::_feeling_occasion));
    rt::gset(n::G__WHERE_I_PUT, rt::pattern(rt::k(K + 372 /* \\bwhere\\s+(?:did|have|has|had)\\s+i\\s+(?:put|leave)\\b */), &V::Int(0))?);
    rt::gset(n::G__WHERE_TO_KEEP, rt::pattern(rt::k(K + 373), &V::Int(0))?);
    rt::gset(n::G__KEPT_SOMEWHERE, rt::b(B::frozenset, &[rt::split(rt::k(K + 374))?], &[])?);
    rt::gset(n::G__the_kept_rows, rt::def(&SIG__the_kept_rows, vec![], self::_the_kept_rows));
    rt::gset(n::G__HOLDS_MONEY, rt::pattern(rt::k(K + 375), &V::Int(0))?);
    rt::gset(n::G__a_price_judged_is_not_answered_here, rt::def(&SIG__a_price_judged_is_not_answered_here, vec![], self::_a_price_judged_is_not_answered_here));
    rt::gset(n::G__THE_THING_JUDGED, rt::pattern(rt::k(K + 376), &V::Int(2))?);
    rt::gset(n::G__POINTS_AT_IT, rt::b(B::frozenset, &[rt::split(rt::k(K + 377))?], &[])?);
    rt::gset(n::G__the_thing_the_chat_is_on, rt::def(&SIG__the_thing_the_chat_is_on, vec![], self::_the_thing_the_chat_is_on));
    rt::gset(n::G__a_range_for_the_thing, rt::def(&SIG__a_range_for_the_thing, vec![V::Undef, V::None], self::_a_range_for_the_thing));
    rt::gset(n::G_find, rt::def(&SIG_find, vec![V::Undef, V::None, V::None, V::Bool(false)], self::find));
    rt::gset(n::G__A_PLACE_ON_THEM, rt::pattern(rt::k(K + 378), &V::Int(2))?);
    rt::gset(n::G__without_the_place, rt::def(&SIG__without_the_place, vec![], self::_without_the_place));
    rt::gset(n::G__NOT_GONE, rt::pattern(rt::k(K + 379), &V::Int(2))?);
    rt::gset(n::G__SUBJECT_LEAD, rt::pattern(rt::k(K + 380 /* ^(?:and|but|so|well|ok|okay|hi|hello|um|er)\\b[,\\s]* */), &V::Int(2))?);
    rt::gset(n::G__POSSESSIVE, rt::pattern(rt::k(K + 381), &V::Int(2))?);
    rt::gset(n::G__a_thing_that_has_not_gone, rt::def(&SIG__a_thing_that_has_not_gone, vec![], self::_a_thing_that_has_not_gone));
    rt::gset(n::G__what_is_wrong_with_them, rt::def(&SIG__what_is_wrong_with_them, vec![], self::_what_is_wrong_with_them));
    rt::gset(n::G__OF_THE_RULE_OUT, rt::b(B::dict_fromkeys, &[rt::split(rt::k(K + 382))?, V::Bool(true)], &[])?);
    rt::gset(n::G__without_the_ruled_out, rt::def(&SIG__without_the_ruled_out, vec![], self::_without_the_ruled_out));
    rt::gset(n::G__THE_DEGREE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 383 /* degree degrees */))?], &[])?);
    rt::gset(n::G__THE_HEAT_OF_THE_DAY, rt::b(B::frozenset, &[rt::split(rt::k(K + 384))?], &[])?);
    rt::gset(n::G__the_degrees_are_a_temperature, rt::def(&SIG__the_degrees_are_a_temperature, vec![], self::_the_degrees_are_a_temperature));
    rt::gset(n::G__answers_a_qualification, rt::def(&SIG__answers_a_qualification, vec![], self::_answers_a_qualification));
    rt::gset(n::G__THE_WH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 385 /* what whats why how when where which who whose whom */))?], &[])?);
    rt::gset(n::G__ASK_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 386))?], &[])?);
    rt::gset(n::G__PLACES_PEOPLE_LIVE_IN, rt::b(B::frozenset, &[rt::split(rt::k(K + 387))?], &[])?);
    rt::gset(n::G__COLD_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 388 /* cold freezing frozen chilly baltic perishing */))?], &[])?);
    rt::gset(n::G__BETWEEN_A_PLACE_AND_ITS_COLD, rt::b(B::frozenset, &[rt::split(rt::k(K + 389))?], &[])?);
    rt::gset(n::G__HOW_A_PERSON_IS_COLD, rt::b(B::frozenset, &[rt::split(rt::k(K + 390))?], &[])?);
    rt::gset(n::G__SAYS_OF_THEMSELVES, rt::b(B::frozenset, &[rt::split(rt::k(K + 391 /* i im ive id iam me myself */))?], &[])?);
    rt::gset(n::G__the_person_says_they_are_cold, rt::def(&SIG__the_person_says_they_are_cold, vec![], self::_the_person_says_they_are_cold));
    rt::gset(n::G__the_place_the_line_says_is_cold, rt::def(&SIG__the_place_the_line_says_is_cold, vec![], self::_the_place_the_line_says_is_cold));
    rt::gset(n::G__answers_the_cold_of_a_person, rt::def(&SIG__answers_the_cold_of_a_person, vec![V::Undef, V::None], self::_answers_the_cold_of_a_person));
    rt::gset(n::G__answers_the_cold_of_a_place, rt::def(&SIG__answers_the_cold_of_a_place, vec![], self::_answers_the_cold_of_a_place));
    rt::gset(n::G__the_card_for_the_place_first, rt::def(&SIG__the_card_for_the_place_first, vec![], self::_the_card_for_the_place_first));
    rt::gset(n::G__the_ask_reading, rt::def(&SIG__the_ask_reading, vec![], self::_the_ask_reading));
    rt::gset(n::G__the_ask_on_its_own, rt::def(&SIG__the_ask_on_its_own, vec![], self::_the_ask_on_its_own));
    rt::gset(n::G__the_best_entry, rt::def(&SIG__the_best_entry, vec![V::Undef, V::None, V::None, V::Bool(false)], self::_the_best_entry));
    rt::gset(n::G__DEFINITION_ASK, rt::pattern(rt::k(K + 392), &V::Int(2))?);
    rt::gset(n::G__DEFINITION_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 393))?], &[])?);
    rt::gset(n::G__DEFINITION_POINTERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 394))?], &[])?);
    rt::gset(n::G__DEFINITION_TROUBLE, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 395))?], &[])?, &rt::const_set(rt::k(K + 152), true))?);
    rt::gset(n::G__DEFINITION_EMPTY, rt::b(B::frozenset, &[rt::split(rt::k(K + 396))?], &[])?);
    rt::gset(n::G__the_thing_asked_about, rt::def(&SIG__the_thing_asked_about, vec![], self::_the_thing_asked_about));
    rt::gset(n::G__words_of, rt::def(&SIG__words_of, vec![], self::_words_of));
    rt::gset(n::G__asks_what_it_is_for, rt::def(&SIG__asks_what_it_is_for, vec![], self::_asks_what_it_is_for));
    rt::gset(n::G__DEFINING_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 397))?], &[])?);
    rt::gset(n::G__BE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 398 /* is are was were */))?], &[])?);
    rt::gset(n::G__SUBJECT_AT_MOST, V::Int(6));
    rt::gset(n::G__DEFINITION_ARTICLES, rt::b(B::frozenset, &[rt::split(rt::k(K + 399 /* a an the */))?], &[])?);
    rt::gset(n::G__BEFORE_THE_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 400))?], &[])?);
    rt::gset(n::G__a_number, rt::def(&SIG__a_number, vec![], self::_a_number));
    rt::gset(n::G__the_thing_in, rt::def(&SIG__the_thing_in, vec![], self::_the_thing_in));
    rt::gset(n::G__the_reply_defines, rt::def(&SIG__the_reply_defines, vec![V::Undef, V::Undef, V::Bool(false)], self::_the_reply_defines));
    rt::gset(n::G__the_key_names_the_thing, rt::def(&SIG__the_key_names_the_thing, vec![], self::_the_key_names_the_thing));
    rt::gset(n::G_NAME_ALONE_DOMAINS, rt::b(B::frozenset, &[rt::split(rt::k(K + 401 /* family health body babyfood pregnancy */))?], &[])?);
    rt::gset(n::G_NOT_A_NAME_ALONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 402))?], &[])?);
    rt::gset(n::G_A_STATE_AS_A_NAME_END, rt::b(B::frozenset, &[rt::split(rt::k(K + 403 /* closed shut blocked swollen broken numb off blocked */))?], &[])?);
    rt::gset(n::G_A_STATE_IN_THE_PHRASE, rt::b(B::frozenset, &[rt::split(rt::k(K + 404))?], &[])?);
    rt::gset(n::G__said_as_a_report, rt::def(&SIG__said_as_a_report, vec![V::Undef, V::Undef, V::Undef, V::None], self::_said_as_a_report));
    rt::gset(n::G__the_name_card, rt::def(&SIG__the_name_card, vec![V::Undef, V::Undef, V::None, V::None], self::_the_name_card));
    rt::gset(n::G__the_name_alone, rt::def(&SIG__the_name_alone, vec![V::Undef, V::Undef, V::Undef, V::None, V::None, V::None, V::Bool(false)], self::_the_name_alone));
    rt::gset(n::G__declared_for, rt::def(&SIG__declared_for, vec![], self::_declared_for));
    rt::gset(n::G__defines, rt::def(&SIG__defines, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::None], self::_defines));
    rt::gset(n::G__named_things, rt::def(&SIG__named_things, vec![], self::_named_things));
    rt::gset(n::G_PLAN_WORDS, rt::k(K + 405).clone());
    rt::gset(n::G__plans_it, rt::def(&SIG__plans_it, vec![], self::_plans_it));
    rt::gset(n::G__names_one, rt::def(&SIG__names_one, vec![], self::_names_one));
    rt::gset(n::G_POINTS_BACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 406))?], &[])?);
    rt::gset(n::G_FOLLOW_ON_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 407))?], &[])?);
    rt::gset(n::G__only_asking_about_it, rt::def(&SIG__only_asking_about_it, vec![], self::_only_asking_about_it));
    rt::gset(n::G_names_nothing_of_its_own, rt::def(&SIG_names_nothing_of_its_own, vec![], self::names_nothing_of_its_own));
    rt::gset(n::G_leans_on_a_subject, rt::def(&SIG_leans_on_a_subject, vec![], self::leans_on_a_subject));
    rt::gset(n::G__ROWS_CACHE, V::dict(rt::Dict::default()));
    rt::gset(n::G__ROWS_KEEP, V::Int(40));
    rt::gset(n::G_ASK_NAME_CAP, V::Int(40));
    rt::gset(n::G_ASK_PLAIN_CAP, V::Int(400));
    rt::gset(n::G__the_names_in_the_ask, rt::def(&SIG__the_names_in_the_ask, vec![], self::_the_names_in_the_ask));
    rt::gset(n::G__the_ask_in_order, rt::def(&SIG__the_ask_in_order, vec![], self::_the_ask_in_order));
    rt::gset(n::G_ASK_FRAME_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 408))?], &[])?);
    rt::gset(n::G__two_clauses, rt::def(&SIG__two_clauses, vec![], self::_two_clauses));
    rt::gset(n::G__rows_key, rt::def(&SIG__rows_key, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false), rt::k(K + 8).clone(), rt::k(K + 8).clone()], self::_rows_key));
    rt::gset(n::G__line_rows, rt::def(&SIG__line_rows, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 8).clone(), V::Bool(true), V::None, V::Bool(false), rt::k(K + 8).clone(), rt::k(K + 8).clone()], self::_line_rows));
    rt::gset(n::G__scanned_rows, rt::def(&SIG__scanned_rows, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Bool(false), rt::k(K + 8).clone(), rt::k(K + 8).clone()], self::_scanned_rows));
    rt::gset(n::G__the_longest_run, rt::def(&SIG__the_longest_run, vec![], self::_the_longest_run));
    rt::gset(n::G__row_order, rt::def(&SIG__row_order, vec![], self::_row_order));
    rt::gset(n::G_PLAIN_MARGIN, V::Int(3));
    rt::gset(n::G__plainer, rt::def(&SIG__plainer, vec![V::Undef, V::Undef, rt::g_checked(n::G_PLAIN_MARGIN, "PLAIN_MARGIN")?], self::_plainer));
    rt::gset(n::G_SUBSTITUTE_WORDS, rt::b(B::frozenset, &[rt::k(K + 409).clone()], &[])?);
    rt::gset(n::G__the_subjects_own_row, rt::def(&SIG__the_subjects_own_row, vec![], self::_the_subjects_own_row));
    rt::gset(n::G__offers_a_substitute, rt::def(&SIG__offers_a_substitute, vec![], self::_offers_a_substitute));
    rt::gset(n::G_RETURNED_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 410))?], &[])?);
    rt::gset(n::G_BODY_WORDS, rt::g_checked(crate::understanding::lexicon::n::G_BODY_PARTS, "BODY_PARTS")?);
    rt::gset(n::G_GENERAL_BODY, rt::b(B::frozenset, &[rt::k(K + 411).clone()], &[])?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_SPECIFIC_PARTS, V::Int(2));
    rt::gset(n::G_PART_INSIDE, rt::k(K + 412).clone());
    rt::gset(n::G__inside, rt::def(&SIG__inside, vec![], self::_inside));
    rt::gset(n::G__CUT_BESIDE, rt::b(B::frozenset, &[rt::k(K + 413).clone()], &[])?);
    rt::gset(n::G__a_cut_of_meat, rt::def(&SIG__a_cut_of_meat, vec![], self::_a_cut_of_meat));
    rt::gset(n::G__body_parts, rt::def(&SIG__body_parts, vec![], self::_body_parts));
    rt::gset(n::G__key_body_parts, rt::def(&SIG__key_body_parts, vec![], self::_key_body_parts));
    rt::gset(n::G__a_part_the_line_does_not_have, rt::def(&SIG__a_part_the_line_does_not_have, vec![], self::_a_part_the_line_does_not_have));
    rt::gset(n::G__another_part, rt::def(&SIG__another_part, vec![], self::_another_part));
    rt::gset(n::G__STILL_GOOD_ASHERS, rt::b(B::frozenset, &[rt::k(K + 414).clone()], &[])?);
    rt::gset(n::G__KEEPING_WORDS, rt::b(B::frozenset, &[rt::k(K + 415).clone()], &[])?);
    rt::gset(n::G__KEEPING_ANSWER, rt::k(K + 416).clone());
    rt::gset(n::G__asks_if_it_is_still_good, rt::def(&SIG__asks_if_it_is_still_good, vec![], self::_asks_if_it_is_still_good));
    rt::gset(n::G__A_KEEP_AND_A_LENGTH, rt::pattern(rt::k(K + 417), &V::Int(0))?);
    rt::gset(n::G__a_keeping_row, rt::def(&SIG__a_keeping_row, vec![], self::_a_keeping_row));
    rt::gset(n::G__a_keeping_key, rt::def(&SIG__a_keeping_key, vec![], self::_a_keeping_key));
    rt::gset(n::G_COLOUR_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 418))?], &[])?);
    rt::gset(n::G_A_COLOUR_USED, rt::pattern(rt::k(K + 419), &V::Int(2))?);
    rt::gset(n::G_ASKING_FIRST, rt::b(B::frozenset, &[rt::split(rt::k(K + 420))?], &[])?);
    rt::gset(n::G_A_COLOUR_ASKED, rt::pattern(&rt::rem(rt::k(K + 421), &V::tuple(vec![rt::method(rt::k(K + 49 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_COLOUR_WORDS, "COLOUR_WORDS")?], &[])?], &[])?, rt::method(rt::k(K + 49 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_COLOUR_WORDS, "COLOUR_WORDS")?], &[])?], &[])?]))?, &V::Int(2))?);
    rt::gset(n::G_COLOUR_ASKED_WORDS, rt::bit_or(&rt::g_checked(n::G_COLOUR_WORDS, "COLOUR_WORDS")?, &rt::b(B::frozenset, &[rt::k(K + 422).clone()], &[])?)?);
    rt::gset(n::G_WEARING, rt::b(B::frozenset, &[rt::split(rt::k(K + 423))?], &[])?);
    rt::gset(n::G_OCCASION, rt::pattern(rt::k(K + 424), &V::Int(2))?);
    rt::gset(n::G_A_DRESS_CODE_AFTER, rt::k(K + 425).clone());
    rt::gset(n::G__a_dress_code, rt::def(&SIG__a_dress_code, vec![], self::_a_dress_code));
    rt::gset(n::G_AFTER_A_COLOUR_STANDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 426))?], &[])?);
    rt::gset(n::G_WORN_AFTER_A_COLOUR, rt::b(B::frozenset, &[rt::split(rt::k(K + 427))?], &[])?);
    rt::gset(n::G__the_colour_is_the_whole_ask, rt::def(&SIG__the_colour_is_the_whole_ask, vec![], self::_the_colour_is_the_whole_ask));
    rt::gset(n::G_a_colour_is_worn, rt::def(&SIG_a_colour_is_worn, vec![], self::a_colour_is_worn));
    rt::gset(n::G__the_words_without_a_colour, rt::def(&SIG__the_words_without_a_colour, vec![], self::_the_words_without_a_colour));
    rt::gset(n::G__BARE_IN_A_KEY, rt::b(B::frozenset, &[rt::split(rt::k(K + 428))?], &[])?);
    rt::gset(n::G__the_key_words, rt::def(&SIG__the_key_words, vec![], self::_the_key_words));
    rt::gset(n::G_THE_SAME_OCCASION, { let mut d1404 = rt::Dict::default();
rt::dict_put(&mut d1404, rt::k(K + 429 /* funeral */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 430 /* funeral funerals wake wakes memorial burial cremation */))?], &[])?)?;
rt::dict_put(&mut d1404, rt::k(K + 431 /* wedding */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 432 /* wedding weddings married marriage */))?], &[])?)?;
rt::dict_put(&mut d1404, rt::k(K + 433 /* christening */).clone(), rt::b(B::frozenset, &[rt::split(rt::k(K + 434 /* christening christenings baptism baptisms naming */))?], &[])?)?;
rt::dict_put(&mut d1404, rt::k(K + 435 /* prom */).clone(), rt::b(B::frozenset, &[rt::k(K + 436).clone()], &[])?)?;
rt::dict_put(&mut d1404, rt::k(K + 437 /* graduation */).clone(), rt::b(B::frozenset, &[rt::k(K + 438).clone()], &[])?)?;
rt::dict_put(&mut d1404, rt::k(K + 439 /* interview */).clone(), rt::b(B::frozenset, &[rt::k(K + 440).clone()], &[])?)?;
V::dict(d1404) });
    rt::gset(n::G__the_occasion_family, rt::def(&SIG__the_occasion_family, vec![], self::_the_occasion_family));
    rt::gset(n::G__the_occasion_words, rt::def(&SIG__the_occasion_words, vec![], self::_the_occasion_words));
    rt::gset(n::G__the_card_for_the_occasion_asked, rt::def(&SIG__the_card_for_the_occasion_asked, vec![], self::_the_card_for_the_occasion_asked));
    rt::gset(n::G__the_answer_the_colour_dragged_in, rt::def(&SIG__the_answer_the_colour_dragged_in, vec![], self::_the_answer_the_colour_dragged_in));
    rt::gset(n::G__best, rt::def(&SIG__best, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::None, V::Bool(false)], self::_best));
    rt::gset(n::G_HOUSEHOLD_WORDS, rt::k(K + 441).clone());
    rt::gset(n::G__household_reading, rt::def(&SIG__household_reading, vec![], self::_household_reading));
    rt::gset(n::G__other_reading, rt::def(&SIG__other_reading, vec![], self::_other_reading));
    rt::gset(n::G_CONTEXT_WORDS, V::Int(8));
    rt::gset(n::G_SPECIFIC, V::Int(3));
    rt::gset(n::G__says_a_key_word, rt::def(&SIG__says_a_key_word, vec![V::Undef, V::Undef, V::None], self::_says_a_key_word));
    rt::gset(n::G__touches, rt::def(&SIG__touches, vec![V::Undef, V::Undef, V::None], self::_touches));
    rt::gset(n::G__parts_across, rt::def(&SIG__parts_across, vec![], self::_parts_across));
    rt::gset(n::G_key_words, rt::def(&SIG_key_words, vec![], self::key_words));
    rt::gset(n::G_about, rt::def(&SIG_about, vec![], self::about));
    rt::gset(n::G_WEIGHT_UNITS, rt::b(B::frozenset, &[rt::k(K + 442).clone()], &[])?);
    rt::gset(n::G_a_weight, rt::def(&SIG_a_weight, vec![], self::a_weight));
    rt::gset(n::G_PERSON_PRONOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 443 /* he she they him them */))?], &[])?);
    rt::gset(n::G__refers_to_the_person, rt::def(&SIG__refers_to_the_person, vec![], self::_refers_to_the_person));
    rt::gset(n::G_SPEAKER_ONLY, rt::k(K + 444).clone());
    rt::gset(n::G_HANDLING_WORDS, rt::k(K + 445).clone());
    rt::gset(n::G__says_how_the_speaker_handles_it, rt::def(&SIG__says_how_the_speaker_handles_it, vec![], self::_says_how_the_speaker_handles_it));
    rt::gset(n::G__following_on, rt::def(&SIG__following_on, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, rt::k(K + 8).clone(), V::None], self::_following_on));
    rt::gset(n::G__WEAR_ASK, rt::pattern(rt::k(K + 446), &V::Int(0))?);
    rt::gset(n::G_asks_what_to_wear, rt::def(&SIG_asks_what_to_wear, vec![], self::asks_what_to_wear));
    rt::gset(n::G__topic_domains, rt::def(&SIG__topic_domains, vec![V::Undef, V::None], self::_topic_domains));
    rt::gset(n::G__in_topic, rt::def(&SIG__in_topic, vec![], self::_in_topic));
    rt::gset(n::G_about_the_topic, rt::def(&SIG_about_the_topic, vec![], self::about_the_topic));
    rt::gset(n::G_MISSING_WORDS, rt::pattern(rt::k(K + 447), &V::Int(0))?);
    rt::gset(n::G__is_a_person, rt::def(&SIG__is_a_person, vec![], self::_is_a_person));
    rt::gset(n::G__says_what_is_missing, rt::def(&SIG__says_what_is_missing, vec![], self::_says_what_is_missing));
    rt::gset(n::G__reaches, rt::def(&SIG__reaches, vec![], self::_reaches));
    rt::gset(n::G_names_its_own_subject, rt::def(&SIG_names_its_own_subject, vec![], self::names_its_own_subject));
    rt::gset(n::G__wrapped_subject, rt::def(&SIG__wrapped_subject, vec![V::Undef, V::None], self::_wrapped_subject));
    rt::gset(n::G__the_ask_it_wraps, rt::def(&SIG__the_ask_it_wraps, vec![], self::_the_ask_it_wraps));
    rt::gset(n::G_COMMON_WORD, V::Int(12));
    rt::gset(n::G_names_one_thing, rt::def(&SIG_names_one_thing, vec![], self::names_one_thing));
    rt::gset(n::G__the_subject_alone, rt::def(&SIG__the_subject_alone, vec![V::Undef, V::Undef, V::Undef, V::Undef, V::None], self::_the_subject_alone));
    rt::gset(n::G_GONE_OFF_SIGNS, rt::k(K + 448).clone());
    rt::gset(n::G_says_it_has_gone_off, rt::def(&SIG_says_it_has_gone_off, vec![], self::says_it_has_gone_off));
    rt::gset(n::G_said_in_this_line, rt::def(&SIG_said_in_this_line, vec![V::Undef, V::None], self::said_in_this_line));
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
