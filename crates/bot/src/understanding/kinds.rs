//! Generated from `bot/understanding/kinds.py` by tools/py2rs.py.
//!
//! What kind of line this is: the broad kind, the finer intent, and what it asks for.
//!
//! `kind` keeps the four values other lanes already read (empty, greeting, thanks, question,
//! statement). `intent` and `asks` say more, and every richer answer is a new key, so a module
//! written against `kind` keeps working.
//!
//! The classification is driven by small word sets, checked in order from the most specific
//! reading to the most general, so adding a word to one set improves every line that uses it.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 520;
const K: u32 = 73845;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 39472;
    pub const G_lexicon: u32 = 39473;
    pub const G_KIN: u32 = 39474;
    pub const G_UP_TO_LEADS: u32 = 39475;
    pub const G_background_clause: u32 = 39476;
    pub const G_background_positions: u32 = 39477;
    pub const G_opens_without_subject: u32 = 39478;
    pub const G_strip_leaders: u32 = 39479;
    pub const G_NEGATIONS: u32 = 39480;
    pub const G_PRONOUNS: u32 = 39481;
    pub const G_SUBJECT_NEGATIONS: u32 = 39482;
    pub const G_GREETINGS: u32 = 39483;
    pub const G_FAREWELLS: u32 = 39484;
    pub const G_THANKS: u32 = 39485;
    pub const G_QUESTION_WORDS: u32 = 39486;
    pub const G_THANKS_ASK_NOUNS: u32 = 39487;
    pub const G_THANKS_ASK_PREPS: u32 = 39488;
    pub const G_THANKS_ASK_WORDS: u32 = 39489;
    pub const G_GIVEN_ADVICE: u32 = 39490;
    pub const G_QUESTION_STARTS: u32 = 39491;
    pub const G_YESNO_STARTS: u32 = 39492;
    pub const G_AFFIRM: u32 = 39493;
    pub const G_DENY: u32 = 39494;
    pub const G_ACK: u32 = 39495;
    pub const G_LAUGH: u32 = 39496;
    pub const G_POLITE: u32 = 39497;
    pub const G_RECOMMEND: u32 = 39498;
    pub const G_TIPS: u32 = 39499;
    pub const G_TIPS_WANTED: u32 = 39500;
    pub const G_TIPS_ABOUT: u32 = 39501;
    pub const G_TIPS_SUBJECT: u32 = 39502;
    pub const G_TIPS_AMOUNT: u32 = 39503;
    pub const G_HELP_ASK: u32 = 39504;
    pub const G_HELP_ASK_SUBJECT: u32 = 39505;
    pub const G_HELP_ASK_TAIL_CLAUSE: u32 = 39506;
    pub const G_HELP_ASK_NOT: u32 = 39507;
    pub const G_HELP_ASK_OWN_SUBJECT: u32 = 39508;
    pub const G__asks_for_help: u32 = 39509;
    pub const G_VERDICT_ASK: u32 = 39510;
    pub const G_QUESTION_WORD: u32 = 39511;
    pub const G__asks_a_verdict: u32 = 39512;
    pub const G_LIMIT_SHAPES: u32 = 39513;
    pub const G_LIMIT_SOFT_BEFORE: u32 = 39514;
    pub const G_LIMIT_SOFT_AFTER: u32 = 39515;
    pub const G_LIMIT_ROOM: u32 = 39516;
    pub const G_LIMIT_REFUSAL: u32 = 39517;
    pub const G_LIMIT_A_FACT: u32 = 39518;
    pub const G_LIMIT_NOT_A_START: u32 = 39519;
    pub const G_PAST_ENDS: u32 = 39520;
    pub const G_A_THING_NOT_A_CLAIM: u32 = 39521;
    pub const G_CLAIM_ENDS: u32 = 39522;
    pub const G_CLAIM_STEMS: u32 = 39523;
    pub const G__claim_forms: u32 = 39524;
    pub const G_names_a_claim: u32 = 39525;
    pub const G_LIMIT_NOT_A_THING: u32 = 39526;
    pub const G_RULED_OUT: u32 = 39527;
    pub const G_RULED_OUT_ENDS: u32 = 39528;
    pub const G_RULED_OUT_NO_THING: u32 = 39529;
    pub const G__A_CLASS_OF_THING: u32 = 39530;
    pub const G__a_class_of_thing: u32 = 39531;
    pub const G_RULED_OUT_CORRECTION: u32 = 39532;
    pub const G__ruled_out_of: u32 = 39533;
    pub const G__limit_of: u32 = 39534;
    pub const G_RECOMMEND_PHRASES: u32 = 39535;
    pub const G_OPINION: u32 = 39536;
    pub const G_CHOICE: u32 = 39537;
    pub const G_OPPOSITE_PAIRS: u32 = 39538;
    pub const G_SCALE_ASK: u32 = 39539;
    pub const G_two_ends_of_one_scale: u32 = 39540;
    pub const G_REFUSED_PAIR: u32 = 39541;
    pub const G__turns_the_pair_down: u32 = 39542;
    pub const G_COMPARE: u32 = 39543;
    pub const G_REQUEST: u32 = 39544;
    pub const G_STEPS: u32 = 39545;
    pub const G_STEPS_WORD: u32 = 39546;
    pub const G_WRITE: u32 = 39547;
    pub const G_A_COMPARISON: u32 = 39548;
    pub const G_SELF_ONLY_CUES: u32 = 39549;
    pub const G_CONFUSED_SELF_ONLY: u32 = 39550;
    pub const G_LABEL_ON_A_PERSON: u32 = 39551;
    pub const G_THING_OR_PERSON_CUES: u32 = 39552;
    pub const G_OWN_PERIOD_NOUNS: u32 = 39553;
    pub const G_OWN_PERIOD_FILLER: u32 = 39554;
    pub const G_OWN_PERIOD_HEADS: u32 = 39555;
    pub const G_OWN_PERIOD_STOPS: u32 = 39556;
    pub const G_NOT_THE_SPEAKERS_DAY: u32 = 39557;
    pub const G_OWN_PERIOD_REACH: u32 = 39558;
    pub const G_PERIOD_CUES: u32 = 39559;
    pub const G_A_PERIOD: u32 = 39560;
    pub const G_A_MONTH_PERIOD: u32 = 39561;
    pub const G_A_MONEY_SUBJECT: u32 = 39562;
    pub const G_A_LIMIT_ABOUT_PEOPLE: u32 = 39563;
    pub const G_LAUGHED_OFF_AFTER: u32 = 39564;
    pub const G__laughed_off: u32 = 39565;
    pub const G_SAD_PLAIN_CUES: u32 = 39566;
    pub const G_SELF_ONLY_STATE: u32 = 39567;
    pub const G_BODY_STATE_CUES: u32 = 39568;
    pub const G_IDIOM_STATES: u32 = 39569;
    pub const G_HEART_DEGREES: u32 = 39570;
    pub const G_HEART_IN_A_STATE: u32 = 39571;
    pub const G_BROKEN_HEARTED: u32 = 39572;
    pub const G_A_BROKEN_HEART: u32 = 39573;
    pub const G_BROKE_A_HEART: u32 = 39574;
    pub const G_EMOTION_WORDS: u32 = 39575;
    pub const G_ALWAYS_SELF_ONLY: u32 = 39576;
    pub const G_SAID_AS_A_NEGATION: u32 = 39577;
    pub const G_NOT_A_MOOD_THERE: u32 = 39578;
    pub const G_GOOD_EMOTION_NAMES: u32 = 39579;
    pub const G_NEGATIVE: u32 = 39580;
    pub const G_POSITIVE: u32 = 39581;
    pub const G_TERMS_OF_ADDRESS: u32 = 39582;
    pub const G_ADDRESSED_LINES: u32 = 39583;
    pub const G_OK_WORDS: u32 = 39584;
    pub const G_SAYS_HOW_THEY_ARE: u32 = 39585;
    pub const G_STATING_VERB: u32 = 39586;
    pub const G_SPEAKER: u32 = 39587;
    pub const G_NEWS: u32 = 39588;
    pub const G_ABOUT_BOT: u32 = 39589;
    pub const G_ABOUT_BOT_END: u32 = 39590;
    pub const G_ROBOT_WORDS: u32 = 39591;
    pub const G_GENDER_WORDS: u32 = 39592;
    pub const G_TASTE_VERBS: u32 = 39593;
    pub const G__a_person_they_like: u32 = 39594;
    pub const G_LEARNED_ON: u32 = 39595;
    pub const G__a_thing_they_own: u32 = 39596;
    pub const G_ASSISTANT_NAMES: u32 = 39597;
    pub const G_PRODUCT_ASK_WORDS: u32 = 39598;
    pub const G_PRODUCT_ASK_TAIL: u32 = 39599;
    pub const G_SELF_WORDS: u32 = 39600;
    pub const G_SELF_ASK: u32 = 39601;
    pub const G_SELF_FILLER: u32 = 39602;
    pub const G_NOT_AFTER_THE_BOT: u32 = 39603;
    pub const G_NOT_BEFORE_THE_BOT: u32 = 39604;
    pub const G_NOT_AUX: u32 = 39605;
    pub const G_CLAUSE_OPENERS: u32 = 39606;
    pub const G_CAPABILITY: u32 = 39607;
    pub const G_CAPABILITY_FILLER: u32 = 39608;
    pub const G_CAPABILITY_CARRIER: u32 = 39609;
    pub const G_CORRECTION: u32 = 39610;
    pub const G_GOING_ON_WHEN: u32 = 39611;
    pub const G_DOING_FILLER: u32 = 39612;
    pub const G_BEEN_WHEN: u32 = 39613;
    pub const G_BEEN_SAID: u32 = 39614;
    pub const G_SPENT_TIME: u32 = 39615;
    pub const G_STILL_COMING: u32 = 39616;
    pub const G_SMALL_TALK: u32 = 39617;
    pub const G_ASK_KEYS: u32 = 39618;
    pub const G_SHORT_REPLIES: u32 = 39619;
    pub const G_AGREEMENT_IDIOMS: u32 = 39620;
    pub const G_agreement_of: u32 = 39621;
    pub const G_EVENT_WORDS: u32 = 39622;
    pub const G_MATH_WORDS: u32 = 39623;
    pub const G_DEFINITION: u32 = 39624;
    pub const G_ASKS_ABOUT_A_PERSON: u32 = 39625;
    pub const G_BARE_DEFINITION: u32 = 39626;
    pub const G_NOT_A_DEFINITION_HEAD: u32 = 39627;
    pub const G__has_any: u32 = 39628;
    pub const G_SMALL_TALK_WORDS: u32 = 39629;
    pub const G_ADDRESS_WORDS: u32 = 39630;
    pub const G_SMALL_TALK_LEFTOVER: u32 = 39631;
    pub const G_small_talk_only: u32 = 39632;
    pub const G_CUE_FOLLOW: u32 = 39633;
    pub const G_PHRASE_OPENERS: u32 = 39634;
    pub const G_CLAUSE_VERBS: u32 = 39635;
    pub const G_CLAUSE_HELPERS: u32 = 39636;
    pub const G_STATE_NOUNS: u32 = 39637;
    pub const G_STATE_TAIL: u32 = 39638;
    pub const G_SPEAKER_TAIL: u32 = 39639;
    pub const G_cue_about_person: u32 = 39640;
    pub const G_ING_THINGS: u32 = 39641;
    pub const G_ING_TAKES_NO_OBJECT: u32 = 39642;
    pub const G__a_verb_holds_it: u32 = 39643;
    pub const G__state_before: u32 = 39644;
    pub const G__speaker_before: u32 = 39645;
    pub const G__verb_after: u32 = 39646;
    pub const G__clause_follows: u32 = 39647;
    pub const G_BODY_SUBJECT: u32 = 39648;
    pub const G__a_body_part_before: u32 = 39649;
    pub const G_STATE_JOINERS: u32 = 39650;
    pub const G_OBJECT_MARKERS: u32 = 39651;
    pub const G_TIME_MARKERS: u32 = 39652;
    pub const G_TAIL_STOPS: u32 = 39653;
    pub const G__takes_an_object: u32 = 39654;
    pub const G__object_after: u32 = 39655;
    pub const G__state_cue: u32 = 39656;
    pub const G_VERB_ONLY_STATE: u32 = 39657;
    pub const G_COPULA_BEFORE: u32 = 39658;
    pub const G__a_copula_before: u32 = 39659;
    pub const G__state_of_a_person: u32 = 39660;
    pub const G__said_of_the_speaker: u32 = 39661;
    pub const G_ABILITY_AT: u32 = 39662;
    pub const G_EPISODE_NOUNS: u32 = 39663;
    pub const G__names_an_episode: u32 = 39664;
    pub const G_STATE_AS_FEELING: u32 = 39665;
    pub const G_FEELING_NOT_MOOD: u32 = 39666;
    pub const G_FEELING_FILLER: u32 = 39667;
    pub const G_FEELING_COPULA: u32 = 39668;
    pub const G_FEELING_CUES_BEFORE: u32 = 39669;
    pub const G_a_broken_heart_shape: u32 = 39670;
    pub const G_NOT_THEIR_OWN: u32 = 39671;
    pub const G_A_PERSON_ELSE: u32 = 39672;
    pub const G_A_PERSON_IS_THE_SUBJECT: u32 = 39673;
    pub const G_A_POSSESSED_HEART: u32 = 39674;
    pub const G__somebody_elses_heart: u32 = 39675;
    pub const G_HAVE_A_BROKEN_HEART: u32 = 39676;
    pub const G__a_broken_heart_is_theirs: u32 = 39677;
    pub const G_HEDGED_LOW: u32 = 39678;
    pub const G_HEDGED_DOUBT: u32 = 39679;
    pub const G_HEDGED_OK: u32 = 39680;
    pub const G_HEDGED_WRAPPER: u32 = 39681;
    pub const G__a_hedged_low: u32 = 39682;
    pub const G__copula_just_before: u32 = 39683;
    pub const G__state_as_feeling: u32 = 39684;
    pub const G_WORK_ON_ME: u32 = 39685;
    pub const G_ACT_ON_FILLER: u32 = 39686;
    pub const G_PARTS_OF_ME: u32 = 39687;
    pub const G_ACT_ON_LEAD: u32 = 39688;
    pub const G__works_on_the_speaker: u32 = 39689;
    pub const G__skeleton: u32 = 39690;
    pub const G__SOUND_CUES: u32 = 39691;
    pub const G__sound_cues: u32 = 39692;
    pub const G_feeling_by_sound: u32 = 39693;
    pub const G_FEELING_SOUND_FRAME: u32 = 39694;
    pub const G_SOUND_FOLLOWS: u32 = 39695;
    pub const G__a_feeling_can_end_here: u32 = 39696;
    pub const G__feeling_said_as_a_sound: u32 = 39697;
    pub const G__a_period_of_their_own: u32 = 39698;
    pub const G_ACTS_ON_THE_SPEAKER: u32 = 39699;
    pub const G_LAUGH_AT_THE_END: u32 = 39700;
    pub const G_A_BODY_SUBJECT: u32 = 39701;
    pub const G__acts_on_the_speaker: u32 = 39702;
    pub const G_GETTING_WORSE: u32 = 39703;
    pub const G_NO_BETTER: u32 = 39704;
    pub const G_BETTER_OFF: u32 = 39705;
    pub const G_GOOD_WORD_MISSING: u32 = 39706;
    pub const G_GOOD_WORD_COMPARED: u32 = 39707;
    pub const G_GOOD_WORD_BY_COMPARISON: u32 = 39708;
    pub const G_emotion_of: u32 = 39709;
    pub const G_REFERRING: u32 = 39710;
    pub const G_POINTED_AT: u32 = 39711;
    pub const G__capability_question: u32 = 39712;
    pub const G_ME_ASKS: u32 = 39713;
    pub const G_ME_TAIL: u32 = 39714;
    pub const G_ME_LEAD: u32 = 39715;
    pub const G__asks_how_the_bot_sees_me: u32 = 39716;
    pub const G_WHO_TALKING: u32 = 39717;
    pub const G_WHO_A_THING: u32 = 39718;
    pub const G_WHO_TAIL: u32 = 39719;
    pub const G__asks_who_this_is: u32 = 39720;
    pub const G_WHERE_BOT_TAIL: u32 = 39721;
    pub const G__asks_where_the_bot_is: u32 = 39722;
    pub const G_ANSWERING_A_QUOTED_ASK: u32 = 39723;
    pub const G_WHILE_ASK: u32 = 39724;
    pub const G_KEEPING_ASK: u32 = 39725;
    pub const G_STOP_ASK: u32 = 39726;
    pub const G_STOP_ASK_FILLER: u32 = 39727;
    pub const G_a_stop_ask: u32 = 39728;
    pub const G__about_bot_kind: u32 = 39729;
    pub const G_STATE_WORDS: u32 = 39730;
    pub const G_PERSON_NOUNS: u32 = 39731;
    pub const G_OTHER_PEOPLE: u32 = 39732;
    pub const G_MOOD_NOUNS: u32 = 39733;
    pub const G_PERSON_SUBJECT: u32 = 39734;
    pub const G_BEFORE_STATE: u32 = 39735;
    pub const G_PERSON_PREPOSITIONS: u32 = 39736;
    pub const G_CONJUNCTIONS: u32 = 39737;
    pub const G_BETWEEN_STATE_AND_NOUN: u32 = 39738;
    pub const G_TIME_FILLERS: u32 = 39739;
    pub const G_MOOD_TAIL: u32 = 39740;
    pub const G_MOOD_TAIL_WORDS: u32 = 39741;
    pub const G_MOOD_TAIL_TAKEN: u32 = 39742;
    pub const G__without_mood_tail: u32 = 39743;
    pub const G__last_subject_pos: u32 = 39744;
    pub const G__last_subject: u32 = 39745;
    pub const G_PARTICLE_STATES: u32 = 39746;
    pub const G_COPULA_STATES: u32 = 39747;
    pub const G_NOUN_STATES: u32 = 39748;
    pub const G_SUPPLY_WORDS: u32 = 39749;
    pub const G_SUPPLY_PREPOSITIONS: u32 = 39750;
    pub const G_OWN_RESERVES: u32 = 39751;
    pub const G_DEGREE: u32 = 39752;
    pub const G_DETERMINERS: u32 = 39753;
    pub const G_MOTION_WORDS: u32 = 39754;
    pub const G_TIME_AFTER_A_PARTICLE: u32 = 39755;
    pub const G__particle_is_a_place: u32 = 39756;
    pub const G__a_direction: u32 = 39757;
    pub const G_MANIPULATE: u32 = 39758;
    pub const G_COPULA: u32 = 39759;
    pub const G__copula_before: u32 = 39760;
    pub const G__noun_reading: u32 = 39761;
    pub const G__thing_turned_down: u32 = 39762;
    pub const G_NUMBER_WORDS: u32 = 39763;
    pub const G_EVENT_NOUNS: u32 = 39764;
    pub const G__is_person: u32 = 39765;
    pub const G__names_a_thing: u32 = 39766;
    pub const G_RELATIVE_SUBJECTS: u32 = 39767;
    pub const G__names_somebody_else: u32 = 39768;
    pub const G__whose_state: u32 = 39769;
    pub const G_BE_FORMS: u32 = 39770;
    pub const G_ECHO_CARRIERS: u32 = 39771;
    pub const G__echoed_state: u32 = 39772;
    pub const G__carried_over: u32 = 39773;
    pub const G__state_owner: u32 = 39774;
    pub const G__about_a_supply: u32 = 39775;
    pub const G_shortage_of: u32 = 39776;
    pub const G_BOT_LIFE: u32 = 39777;
    pub const G_BOT_LIFE_FILLER: u32 = 39778;
    pub const G_BOT_LIFE_ASK: u32 = 39779;
    pub const G_ITSELF_LONG: u32 = 39780;
    pub const G_ITSELF_LIFE: u32 = 39781;
    pub const G__how_long_itself: u32 = 39782;
    pub const G_ITSELF_WHEN: u32 = 39783;
    pub const G_ITSELF_WHEN_TAIL: u32 = 39784;
    pub const G__when_itself: u32 = 39785;
    pub const G_BOT_DOINGS: u32 = 39786;
    pub const G_BOT_COUNTED: u32 = 39787;
    pub const G_COUNT_OPENERS: u32 = 39788;
    pub const G_BOT_HAVE: u32 = 39789;
    pub const G_BOT_CHATS: u32 = 39790;
    pub const G_BOT_DOERS: u32 = 39791;
    pub const G_COUNT_FILLERS: u32 = 39792;
    pub const G__counts_its_own_doings: u32 = 39793;
    pub const G__a_count_of_chats: u32 = 39794;
    pub const G__the_doer_is_the_bot: u32 = 39795;
    pub const G__asks_about_its_experience: u32 = 39796;
    pub const G_EXPERIENCE_ASK: u32 = 39797;
    pub const G_EXPERIENCE_WORDS: u32 = 39798;
    pub const G_THEIR_PROBLEM: u32 = 39799;
    pub const G_A_YOUR_KIN: u32 = 39800;
    pub const G_A_YOUR_OWN_THING: u32 = 39801;
    pub const G_A_HOW_MANY_OF_THE_BOTS_OWN: u32 = 39802;
    pub const G_A_WHAT_ITS_LIKE: u32 = 39803;
    pub const G__asks_about_its_own_life: u32 = 39804;
    pub const G_JOIN_OPENERS: u32 = 39805;
    pub const G_A_PERSON_AFTER_A_POSSESSIVE: u32 = 39806;
    pub const G_LEARNING_WORDS: u32 = 39807;
    pub const G_A_HAVING: u32 = 39808;
    pub const G_CHILD_NOUNS: u32 = 39809;
    pub const G_POSSESSIVE_WORDS: u32 = 39810;
    pub const G_MAKER_WORDS: u32 = 39811;
    pub const G__the_bots_own_not: u32 = 39812;
    pub const G__I_SAID_IT: u32 = 39813;
    pub const G__recalls_their_own_line: u32 = 39814;
    pub const G__self_ask: u32 = 39815;
    pub const G__about_bot: u32 = 39816;
    pub const G__asks_if_the_bot_is_a_product: u32 = 39817;
    pub const G__starts_with: u32 = 39818;
    pub const G_BEFORE_COURTESY: u32 = 39819;
    pub const G_without_filler: u32 = 39820;
    pub const G_COURTESY_THING: u32 = 39821;
    pub const G__a_thing_named_after_the_courtesy: u32 = 39822;
    pub const G__after_thanks: u32 = 39823;
    pub const G_the_line_after_a_courtesy: u32 = 39824;
    pub const G_NEEDS_ANSWER: u32 = 39825;
    pub const G_STILL_WRONG: u32 = 39826;
    pub const G_FOUND: u32 = 39827;
    pub const G_SLIPPED_FROM: u32 = 39828;
    pub const G_FALL: u32 = 39829;
    pub const G_FELL_WORDS: u32 = 39830;
    pub const G__a_fall: u32 = 39831;
    pub const G_GREETING_TAIL: u32 = 39832;
    pub const G_INTRODUCES: u32 = 39833;
    pub const G__after_greeting: u32 = 39834;
    pub const G_after_greeting: u32 = 39835;
    pub const G_FAREWELL_TAIL: u32 = 39836;
    pub const G__SAID_ON_ITS_OWN: u32 = 39837;
    pub const G__THANKS_WORDS: u32 = 39838;
    pub const G__NIGHT_WISHES: u32 = 39839;
    pub const G__WISH_WORDS: u32 = 39840;
    pub const G__after_farewell: u32 = 39841;
    pub const G_farewell_only: u32 = 39842;
    pub const G_greeting_only: u32 = 39843;
    pub const G_NAMING_WORDS: u32 = 39844;
    pub const G__says_what_they_are: u32 = 39845;
    pub const G__a_name: u32 = 39846;
    pub const G_HELP_WAS_GOOD: u32 = 39847;
    pub const G_BEFORE_HELP_WAS_GOOD: u32 = 39848;
    pub const G_AFTER_HELP_WAS_GOOD: u32 = 39849;
    pub const G_AFTER_HELP_WAS_GOOD_SAID_OUT: u32 = 39850;
    pub const G__says_the_help_was_good: u32 = 39851;
    pub const G__thanks_only: u32 = 39852;
    pub const G_THANKS_ABOUT: u32 = 39853;
    pub const G_BETTER: u32 = 39854;
    pub const G_SAYS_ABOUT_YOU: u32 = 39855;
    pub const G_PRAISING: u32 = 39856;
    pub const G_PRAISING_VERB: u32 = 39857;
    pub const G_PRAISE_SAID: u32 = 39858;
    pub const G_TURNED_ROUND: u32 = 39859;
    pub const G_STEP_VERBS: u32 = 39860;
    pub const G_STEP_ANY_OBJECT: u32 = 39861;
    pub const G_STEP_WRONG: u32 = 39862;
    pub const G_SIGNING_OFF: u32 = 39863;
    pub const G__a_clause_of_its_own: u32 = 39864;
    pub const G__a_step_done: u32 = 39865;
    pub const G__the_step_went_wrong: u32 = 39866;
    pub const G__a_fall_that_is_not_one: u32 = 39867;
    pub const G__praises_the_thing: u32 = 39868;
    pub const G_AGREE_TAIL: u32 = 39869;
    pub const G_AGREE_AFTER_NOT: u32 = 39870;
    pub const G_NOT_FILLER: u32 = 39871;
    pub const G_THANKS_NOISE: u32 = 39872;
    pub const G_ADDRESSED: u32 = 39873;
    pub const G__agrees: u32 = 39874;
    pub const G__ends_with_thanks: u32 = 39875;
    pub const G_OPENING_FRAME: u32 = 39876;
    pub const G_OPENING_WORDS: u32 = 39877;
    pub const G_OPENING_MAX: u32 = 39878;
    pub const G_TALK_ASK_VERBS: u32 = 39879;
    pub const G_TALK_TAIL_WORDS: u32 = 39880;
    pub const G_TALK_ASK_OPENERS: u32 = 39881;
    pub const G_TALK_OPENING: u32 = 39882;
    pub const G_TALK_HEAD: u32 = 39883;
    pub const G_TALK_TAIL: u32 = 39884;
    pub const G__talk_opening: u32 = 39885;
    pub const G_talk_frame: u32 = 39886;
    pub const G_opening_line: u32 = 39887;
    pub const G__short_reply: u32 = 39888;
    pub const G_COMMIT_OPEN: u32 = 39889;
    pub const G_COMMIT_TRY: u32 = 39890;
    pub const G_COMMIT_SUBJECT: u32 = 39891;
    pub const G_COMMIT_ALONE: u32 = 39892;
    pub const G_COMMIT_ALONE_TAIL: u32 = 39893;
    pub const G_HEDGED_COMMIT: u32 = 39894;
    pub const G_HEDGED_ALONE: u32 = 39895;
    pub const G_COMMIT_NO_HARM: u32 = 39896;
    pub const G_HEDGE_LEAD_ONE: u32 = 39897;
    pub const G_HEDGE_LEAD_TWO: u32 = 39898;
    pub const G_NO_HARM_SUBJECT: u32 = 39899;
    pub const G_COMMIT_STOP: u32 = 39900;
    pub const G__cant_for_cannot: u32 = 39901;
    pub const G__agrees_to_try: u32 = 39902;
    pub const G_ASK_THE_ROOM: u32 = 39903;
    pub const G_ASK_THE_ROOM_ANY: u32 = 39904;
    pub const G_ASK_THE_ROOM_WANTS: u32 = 39905;
    pub const G_ASK_THE_ROOM_VERB: u32 = 39906;
    pub const G__asks_the_room: u32 = 39907;
    pub const G_TAIL_ASKS: u32 = 39908;
    pub const G_TAIL_ASK_FILLER: u32 = 39909;
    pub const G_SETUP_MOST_WORDS: u32 = 39910;
    pub const G_SETUP_NOTHING: u32 = 39911;
    pub const G_SETUP_CONNECTIVES: u32 = 39912;
    pub const G__asks_at_the_end: u32 = 39913;
    pub const G_FRAME_NOT_A_SETUP: u32 = 39914;
    pub const G_A_FRAME_IN_FRONT: u32 = 39915;
    pub const G__says_nothing_but_the_floor: u32 = 39916;
    pub const G_the_setup: u32 = 39917;
    pub const G__opens_question: u32 = 39918;
    pub const G_TIPS_FRAME: u32 = 39919;
    pub const G_QUESTION_NOUNS: u32 = 39920;
    pub const G_ASKING_VERBS: u32 = 39921;
    pub const G_ASK_ABOUT: u32 = 39922;
    pub const G_ASK_FRAMES: u32 = 39923;
    pub const G_PAST_ASK: u32 = 39924;
    pub const G_ALREADY_ASKED: u32 = 39925;
    pub const G_ASK_MODALS: u32 = 39926;
    pub const G_ASK_AUX: u32 = 39927;
    pub const G_ASK_TARGET: u32 = 39928;
    pub const G_HAND_OVER_VERBS: u32 = 39929;
    pub const G_HAND_OVER_TO: u32 = 39930;
    pub const G_HAND_OVER_MINE: u32 = 39931;
    pub const G_HAND_OVER_LEADS: u32 = 39932;
    pub const G_HAND_OVER_MODALS: u32 = 39933;
    pub const G_HAND_OVER_SUBJECTS: u32 = 39934;
    pub const G__hands_a_question_to_the_speaker: u32 = 39935;
    pub const G__asks_a_question_coming: u32 = 39936;
    pub const G__asks_for_tips: u32 = 39937;
    pub const G_YOU_WORDS: u32 = 39938;
    pub const G_ASK_VERBS: u32 = 39939;
    pub const G_ASK_FOLLOW: u32 = 39940;
    pub const G__asks_the_bot: u32 = 39941;
    pub const G_ANY_ANSWER_WANTED: u32 = 39942;
    pub const G_ANY_ANSWER_LINKS: u32 = 39943;
    pub const G_ANY_ALREADY_ASKS: u32 = 39944;
    pub const G_after_any_link: u32 = 39945;
    pub const G__asks_after_any: u32 = 39946;
    pub const G__names_a_person: u32 = 39947;
    pub const G_ASK_FOR_A_NAME: u32 = 39948;
    pub const G_COMPARATIVE: u32 = 39949;
    pub const G_DESCRIBES: u32 = 39950;
    pub const G_AFTER_COMPARATIVE: u32 = 39951;
    pub const G_A_PERSON_AFTER: u32 = 39952;
    pub const G_A_PERSON_NAMED: u32 = 39953;
    pub const G_OWNS_A_PERSON: u32 = 39954;
    pub const G_COMPARISON: u32 = 39955;
    pub const G_ASKS_IT_BACK: u32 = 39956;
    pub const G_FILLER_BEFORE: u32 = 39957;
    pub const G_FILLER_AFTER: u32 = 39958;
    pub const G_BOUT: u32 = 39959;
    pub const G__ask_words: u32 = 39960;
    pub const G__asks_it_back: u32 = 39961;
    pub const G_GREETING_ASK_WORDS: u32 = 39962;
    pub const G_GREETING_ASK_SUBJECT: u32 = 39963;
    pub const G_GREETING_ASK_STATE: u32 = 39964;
    pub const G_GREETING_ASK_ABOUT_SOMETHING: u32 = 39965;
    pub const G_GREETING_ASK_SECOND_PERSON: u32 = 39966;
    pub const G_GREETING_WHAT_SAYING: u32 = 39967;
    pub const G_asks_how_i_am: u32 = 39968;
    pub const G_TAG_RIGHT_NOT: u32 = 39969;
    pub const G_TAG_ENDINGS: u32 = 39970;
    pub const G_TAG_PLAN: u32 = 39971;
    pub const G_TAG_TIME_NUMBER: u32 = 39972;
    pub const G_TAG_CHECKABLE: u32 = 39973;
    pub const G__tag_tells_a_plan: u32 = 39974;
    pub const G__tag_checks_a_fact: u32 = 39975;
    pub const G__asks_for_confirmation: u32 = 39976;
    pub const G_BOT_DAY_WORDS: u32 = 39977;
    pub const G_BOT_DAY_SHAPES: u32 = 39978;
    pub const G__asks_about_the_bot_day: u32 = 39979;
    pub const G_ASKS_IF_ANYTHING: u32 = 39980;
    pub const G_SPENDS_ITS_TIME: u32 = 39981;
    pub const G__asks_how_it_spends_its_time: u32 = 39982;
    pub const G_ABOUT_AT_A_TIME: u32 = 39983;
    pub const G_FREE_OR_BUSY: u32 = 39984;
    pub const G_FIRST_PERSON: u32 = 39985;
    pub const G_MANNERS_WORDS: u32 = 39986;
    pub const G__asks_whether_the_bot_is_about: u32 = 39987;
    pub const G_MANNERS_OPENERS: u32 = 39988;
    pub const G_WHEN_IN_THE_ASK: u32 = 39989;
    pub const G_SAYS_WHAT_ARE_YOU: u32 = 39990;
    pub const G_KEEPS_BUSY_SHAPE: u32 = 39991;
    pub const G_the_manners_question: u32 = 39992;
    pub const G_NEW_ASK_WORDS: u32 = 39993;
    pub const G_NEW_FRAME: u32 = 39994;
    pub const G_NEW_ASK_AHEAD: u32 = 39995;
    pub const G__asks_what_is_new_with_the_bot: u32 = 39996;
    pub const G__asks_what_the_bot_is_doing: u32 = 39997;
    pub const G__asks_what_the_bot_has_been_doing: u32 = 39998;
    pub const G__wants_a_recommendation: u32 = 39999;
    pub const G_GRATITUDE_OBJECT: u32 = 40000;
    pub const G_GRATITUDE_JOINERS: u32 = 40001;
    pub const G_GRATITUDE_ASK_AGAIN: u32 = 40002;
    pub const G_TIP_WORDS: u32 = 40003;
    pub const G_COURTESY_WORD: u32 = 40004;
    pub const G__the_thing_a_thank_you_is_for: u32 = 40005;
    pub const G__asks: u32 = 40006;
    pub const G_A_DATE_FIGURE: u32 = 40007;
    pub const G__a_bare_definition: u32 = 40008;
    pub const G__ask_labels: u32 = 40009;
    pub const G_NOUN_REQUEST_MAX: u32 = 40010;
    pub const G_PLACE_WORD: u32 = 40011;
    pub const G_NOUN_REQUEST_SELF: u32 = 40012;
    pub const G_VERBISH: u32 = 40013;
    pub const G_BARE_VERBS: u32 = 40014;
    pub const G_VERB_FORMS: u32 = 40015;
    pub const G__third_person: u32 = 40016;
    pub const G_VERB_THIRD: u32 = 40017;
    pub const G_PAST_AUX: u32 = 40018;
    pub const G__verb_form: u32 = 40019;
    pub const G_noun_phrase_request: u32 = 40020;
    pub const G_INTEREST_HEAD: u32 = 40021;
    pub const G_INTEREST_NOT: u32 = 40022;
    pub const G_INTEREST_TAIL: u32 = 40023;
    pub const G_STARTED_OUT: u32 = 40024;
    pub const G_BACK_INTO: u32 = 40025;
    pub const G_taking_up: u32 = 40026;
    pub const G_WH_CONTINUES: u32 = 40027;
    pub const G_NOT_A_SUBJECT: u32 = 40028;
    pub const G_SUBJECT_OF_ITS_OWN: u32 = 40029;
    pub const G__bare_subject: u32 = 40030;
    pub const G__continues_the_sentence: u32 = 40031;
    pub const G_NEGATORS: u32 = 40032;
    pub const G_NEGATION_SKIP: u32 = 40033;
    pub const G_DENY_BETWEEN: u32 = 40034;
    pub const G_DENY_BEFORE: u32 = 40035;
    pub const G_denied: u32 = 40036;
    pub const G__a_state_of_the_speaker: u32 = 40037;
    pub const G_SUMMONS_WHO: u32 = 40038;
    pub const G_SUMMONS_WHO_PHRASES: u32 = 40039;
    pub const G_SUMMONS_SEE: u32 = 40040;
    pub const G_SUMMONS_WRITTEN: u32 = 40041;
    pub const G_LETTER_RECEIVED: u32 = 40042;
    pub const G_LETTER_ASKED_FOR: u32 = 40043;
    pub const G_LETTER_SOMEONE_ELSES: u32 = 40044;
    pub const G_LETTER_ITSELF: u32 = 40045;
    pub const G_SUMMONS_RANG: u32 = 40046;
    pub const G_SUMMONS_CALL_DONE: u32 = 40047;
    pub const G_SUMMONS_SAID: u32 = 40048;
    pub const G_SUMMONS_WANTS: u32 = 40049;
    pub const G_SUMMONS_VERB: u32 = 40050;
    pub const G_SUMMONS_NOT: u32 = 40051;
    pub const G__asks_for_it_rather_than_got_it: u32 = 40052;
    pub const G__a_letter_someone_else_got: u32 = 40053;
    pub const G_summons_of: u32 = 40054;
    pub const G__said_to_somebody: u32 = 40055;
    pub const G_STOMACH_WORDS: u32 = 40056;
    pub const G_BODY_STATE_WORDS: u32 = 40057;
    pub const G__a_body_not_a_mood: u32 = 40058;
    pub const G_BACK_AT: u32 = 40059;
    pub const G_BACK_JOIN: u32 = 40060;
    pub const G_BACK_ASKING: u32 = 40061;
    pub const G_BACK_NOT_A_SUBJECT: u32 = 40062;
    pub const G_BACK_AFTER: u32 = 40063;
    pub const G__asks_what_was_meant: u32 = 40064;
    pub const G_MEANT_APPLIED_TO: u32 = 40065;
    pub const G__asks_back: u32 = 40066;
    pub const G_says_how_they_are: u32 = 40067;
    pub const G_VERDICT_NOUNS: u32 = 40068;
    pub const G_COPULAS: u32 = 40069;
    pub const G_VERDICT_FILLER: u32 = 40070;
    pub const G_VERDICT_ADJECTIVES: u32 = 40071;
    pub const G_PRONOUN_SUBJECT: u32 = 40072;
    pub const G_ASKING_SUBJECT: u32 = 40073;
    pub const G_NOT_A_THING: u32 = 40074;
    pub const G_a_bad_verdict: u32 = 40075;
    pub const G_verdicts_a_thing: u32 = 40076;
    pub const G__polarity: u32 = 40077;
    pub const G__thanks_still_asks: u32 = 40078;
    pub const G_PICKING: u32 = 40079;
    pub const G_TO_A_VERB: u32 = 40080;
    pub const G_SAYS_WHAT_IT_IS: u32 = 40081;
    pub const G_OPENS_A_FRAME: u32 = 40082;
    pub const G_PICKING_QUALITY: u32 = 40083;
    pub const G__only_the_ask: u32 = 40084;
    pub const G_classify: u32 = 40085;
    pub const G_ROUTINE_SHAPE: u32 = 40086;
    pub const G_ROUTINE_IS_A_FAULT: u32 = 40087;
    pub const G_ROUTINE_IN_THE_PAST: u32 = 40088;
    pub const G__ROUTINE_SUBJECT: u32 = 40089;
    pub const G_SHIFT_LATE: u32 = 40090;
    pub const G_SHIFT_EARLY: u32 = 40091;
    pub const G_SHIFT_NIGHT: u32 = 40092;
    pub const G_shift_worked: u32 = 40093;
    pub const G_A_REPORTED_VERB: u32 = 40094;
    pub const G_A_SUGGESTED_CLAUSE: u32 = 40095;
    pub const G_A_TOLD_TO: u32 = 40096;
    pub const G_A_NOT_A_SUGGESTION: u32 = 40097;
    pub const G_A_SAID_BY: u32 = 40098;
    pub const G_A_SAID_BY_ANYONE: u32 = 40099;
    pub const G__a_suggestion_from_someone: u32 = 40100;
    pub const G_is_a_routine: u32 = 40101;
    pub const G_CARE_HOME_PLACE: u32 = 40102;
    pub const G_CARE_HOME_NOT: u32 = 40103;
    pub const G_CARE_HOME_KIN: u32 = 40104;
    pub const G_CARE_HOME_MOVED: u32 = 40105;
    pub const G_CARE_HOME_VISIT: u32 = 40106;
    pub const G_CARE_HOME_GUILT: u32 = 40107;
    pub const G_CARE_HOME_BRING_ASKS: u32 = 40108;
    pub const G_CARE_HOME_BRING_WORD: u32 = 40109;
    pub const G_CARE_HOME_BRING_WHO: u32 = 40110;
    pub const G_a_home_carried_forward: u32 = 40111;
    pub const G_a_care_home: u32 = 40112;
    pub const G__MONEY_NOUN: u32 = 40113;
    pub const G__A_PRICE_ASK: u32 = 40114;
    pub const G__A_POST_HOLDER: u32 = 40115;
    pub const G__A_HOW_MUCH_I_SPENT: u32 = 40116;
    pub const G__A_MY_OWN_FIGURE: u32 = 40117;
    pub const G__MONEY: u32 = 40118;
    pub const G__UNITS: u32 = 40119;
    pub const G__UNITS_BOUGHT: u32 = 40120;
    pub const G__A_AN_AMOUNT_OF_A_THING: u32 = 40121;
    pub const G__A_A_CONVERSION: u32 = 40122;
    pub const G__A_HOW_MUCH_OF_A_UNIT: u32 = 40123;
    pub const G__A_THE_CLOCK: u32 = 40124;
    pub const G__A_HOW_MUCH_IT_HOLDS: u32 = 40125;
    pub const G__A_HOW_MUCH_ENOUGH: u32 = 40126;
    pub const G__A_HOW_MUCH_IS_IN: u32 = 40127;
    pub const G__A_HOW_MUCH_A_FEELING: u32 = 40128;
    pub const G__A_ARITHMETIC: u32 = 40129;
    pub const G__A_HAS_A_NUMBER: u32 = 40130;
    pub const G__A_A_DIFFERENCE: u32 = 40131;
    pub const G__A_DID_YOU_SEE: u32 = 40132;
    pub const G__A_BARE_RECORD: u32 = 40133;
    pub const G__A_PAST_YEAR: u32 = 40134;
    pub const G__A_HISTORY_ITSELF: u32 = 40135;
    pub const G__A_HOW_A_THING_MEASURES: u32 = 40136;
    pub const G__A_A_TRAFFIC_LIGHT: u32 = 40137;
    pub const G__A_A_PLAN_ABOUT_THE_WEATHER: u32 = 40138;
    pub const G__A_WEATHER_HERE: u32 = 40139;
    pub const G__A_HOW_OLD_IS_THE_WORLD: u32 = 40140;
    pub const G__MONEY_ASKED: u32 = 40141;
    pub const G__MONEY_FOR: u32 = 40142;
    pub const G__A_PLACE_THAT_KEEPS_HOURS: u32 = 40143;
    pub const G__A_LINE_THAT_NAMES_A_PLACE: u32 = 40144;
    pub const G__NOT_A_FITTING_THAT_OPENS: u32 = 40145;
    pub const G__A_DAY_WORD: u32 = 40146;
    pub const G__NOT_OPEN_TO_SOMEBODY: u32 = 40147;
    pub const G__HOURS: u32 = 40148;
    pub const G__WEATHER: u32 = 40149;
    pub const G__NEWS: u32 = 40150;
    pub const G__AVAILABILITY: u32 = 40151;
    pub const G__TIMETABLE: u32 = 40152;
    pub const G__A_SERVICE: u32 = 40153;
    pub const G__A_DAY_OR_TIME: u32 = 40154;
    pub const G__AServiceOnADay: u32 = 40155;
    pub const G__A_SERVICE_STATE: u32 = 40156;
    pub const G__SERVICE_ON_A_DAY: u32 = 40157;
    pub const G__RATE: u32 = 40158;
    pub const G__EVENT: u32 = 40159;
    pub const G__A_FRESHENING: u32 = 40160;
    pub const G__CHANGING: u32 = 40161;
    pub const G__A_HOW_IT_WORKS: u32 = 40162;
    pub const G__A_MY_OWN_PLAN: u32 = 40163;
    pub const G__A_AN_OCCASION_OF_THEIR_OWN: u32 = 40164;
    pub const G__A_SAYS_NOW: u32 = 40165;
    pub const G__A_HOW_MANY: u32 = 40166;
    pub const G__A_COUNT: u32 = 40167;
    pub const G__A_RECORD: u32 = 40168;
    pub const G__A_DEFINITION: u32 = 40169;
    pub const G__A_WORKING: u32 = 40170;
    pub const G__A_HISTORY: u32 = 40171;
    pub const G__A_MEASURE: u32 = 40172;
    pub const G__A_MADE_OF: u32 = 40173;
    pub const G__A_METHOD: u32 = 40174;
    pub const G__A_WORD_MEANS: u32 = 40175;
    pub const G__SETTLED: u32 = 40176;
    pub const G__SEALED_ASKS: u32 = 40177;
    pub const G__ASKS_WITH_A_QUESTION_WORD: u32 = 40178;
    pub const G__ASKS_MID_LINE: u32 = 40179;
    pub const G__ASKS_AFTER_A_COMMA: u32 = 40180;
    pub const G__ASKS_AFTER_A_COMMA_WORD: u32 = 40181;
    pub const G__ASKS_WITH_AN_AUXILIARY: u32 = 40182;
    pub const G__A_REPORTS_THE_ASK: u32 = 40183;
    pub const G__a_line_asks: u32 = 40184;
    pub const G__as_typed: u32 = 40185;
    pub const G__carried_on: u32 = 40186;
    pub const G__text: u32 = 40187;
    pub const G__BARE_LIVE_LEAD: u32 = 40188;
    pub const G__A_BARE_LIVE: u32 = 40189;
    pub const G__A_REPORTS: u32 = 40190;
    pub const G__A_BARE_ASK: u32 = 40191;
    pub const G__A_BARE_LIVE_WORDS: u32 = 40192;
    pub const G__A_FOLLOW_UP_WORDS: u32 = 40193;
    pub const G__A_BARE_TAIL: u32 = 40194;
    pub const G__A_DETERMINER: u32 = 40195;
    pub const G_over_time: u32 = 40196;
}


/// True when the line asks for help in a shape that does not open like a question.
///
/// "anything i can do about it", "any way of making it easier", "anything that helps". The ask
/// has to be the line's own question, so a negation before it ("there isnt anything i can do")
/// or a copula after it ("anything i can do is never enough") leaves the line a statement.
pub fn _asks_for_help(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_tail = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK_OWN_SUBJECT), "search", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    'l2: for x1 in rt::iter(&rt::method(&rt::g(n::G_HELP_ASK), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x1;
        if rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK_NOT), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
            continue 'l2;
        }
        v_tail = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
        if (rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK_SUBJECT), "search", &[v_tail.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_HELP_ASK_TAIL_CLAUSE), "search", &[v_tail.clone()], &[])?)) {
            continue 'l2;
        }
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__asks_for_help: rt::Sig = rt::Sig { name: "_asks_for_help", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks for a judgement of the thing just said.
///
/// The verdict is usually the whole line ("is that bad"), and the cap below is what keeps a line
/// with a subject of its own out. But the same question is asked after the thing it is about, and
/// that line carries no reading at all by the whole-line form: "my resting heart rate is 90 is
/// that bad", "i left the chicken out all night is it safe", "they said two weeks is that normal"
/// (48 of the deck's 60,260 turns got no shape of their own this way, and 18 more got a wrong one).
/// The tail is read by the same pattern, and the cap stays on the *verdict clause* rather than on
/// the line, so a short statement in front of the verdict does not hide it.
pub fn _asks_a_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_flat = V::Undef;
    let mut v_words = V::Undef;
    let mut v_start = V::Undef;
    v_flat = rt::b(B::re_sub, &[rt::k(K + 0 /* [^a-z0-9 ]+ */).clone(), rt::k(K + 1 /*   */).clone(), rt::lower(&{ let o3 = v_text.clone(); if rt::truthy(&o3) { o3 } else { rt::k(K + 2 /*  */).clone() } })?], &[])?;
    v_flat = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 3 /* \\s+ */).clone(), rt::k(K + 1 /*   */).clone(), v_flat.clone()], &[])?)?;
    if !rt::truthy(&v_flat) {
        return Ok(V::Bool(false));
    }
    v_words = rt::split(&v_flat)?;
    if rt::gt(&V::int(rt::len(&v_words)?), &V::Int(30))? {
        return Ok(V::Bool(false));
    }
    if !rt::is_none(&rt::method(&rt::g(n::G_VERDICT_ASK), "fullmatch", &[v_flat.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    'l5: for x4 in rt::iter(&rt::b(B::range, &[V::Int(1), rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?], &[])?)? {
        v_start = x4;
        if rt::gt(&rt::sub(&V::int(rt::len(&v_words)?), &v_start)?, &V::Int(7))? {
            continue 'l5;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_QUESTION_WORD), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::None, &v_start, &V::None)?], &[])?], &[])?) {
            return Ok(V::Bool(false));
        }
        if !rt::is_none(&rt::method(&rt::g(n::G_VERDICT_ASK), "fullmatch", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &v_start, &V::None, &V::None)?], &[])?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_a_verdict: rt::Sig = rt::Sig { name: "_asks_a_verdict", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The stems a word could be, so "changed", "changes" and "change" all answer to one.
pub fn _claim_forms(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_forms = V::Undef;
    let mut v_cut = V::Undef;
    let mut v__suffix = V::Undef;
    let mut v_form = V::Undef;
    v_forms = rt::set(vec![v_word.clone()])?;
    'l7: for x6 in rt::iter(&rt::g(n::G_CLAIM_ENDS))? {
        let w8 = x6;
        let u8 = rt::unpack(&w8, 2)?;
        v_cut = u8[0].clone();
        v__suffix = u8[1].clone();
        if rt::gt(&V::int(rt::len(&v_word)?), &rt::add(&v_cut, &V::Int(2))?)? {
            let _ = rt::method(&v_forms, "add", &[rt::slice(&v_word, &V::None, &rt::neg(&v_cut)?, &V::None)?], &[])?;
        }
    }
    if rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* ing */).clone()], &[])?) {
        let _ = rt::method(&v_forms, "add", &[rt::add(&rt::slice(&v_word, &V::None, &V::Int(-3), &V::None)?, rt::k(K + 5 /* e */))?], &[])?;
    }
    'l10: for x9 in rt::iter(&rt::b(B::list, &[v_forms.clone()], &[])?)? {
        v_form = x9;
        if (rt::gt(&V::int(rt::len(&v_form)?), &V::Int(3))? && rt::eq(&rt::index(&v_form, &V::Int(-1))?, &rt::index(&v_form, &V::Int(-2))?)) {
            let _ = rt::method(&v_forms, "add", &[rt::slice(&v_form, &V::None, &V::Int(-1), &V::None)?], &[])?;
        }
    }
    return Ok(V::set({ let mut t11 = rt::Set::default();
    for x12 in rt::iter(&v_forms)? {
    let v_form = x12;
    let y11 = if (rt::truthy(&rt::method(&v_form, "endswith", &[rt::k(K + 6 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_form)?), &V::Int(3))?) { rt::slice(&v_form, &V::None, &V::Int(-1), &V::None)? } else { v_form.clone() };
    rt::set_put(&mut t11, y11)?;
    }
t11 }));
}
static SIG__claim_forms: rt::Sig = rt::Sig { name: "_claim_forms", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the word after "nothing" is the verb of a clause with its object left out.
pub fn names_a_claim(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    v_word = rt::lower(&rt::str(&{ let o13 = v_word.clone(); if rt::truthy(&o13) { o13 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if rt::contains(&rt::g(n::G_A_THING_NOT_A_CLAIM), &v_word)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r14 = false;
    'g14: for x15 in rt::iter(&self::_claim_forms(&[v_word.clone()])?)? {
    let v_form = x15;
    if rt::contains(&rt::g(n::G_CLAIM_STEMS), &v_form)? { r14 = true; break 'g14; }
    }
r14 }));
}
static SIG_names_a_claim: rt::Sig = rt::Sig { name: "names_a_claim", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// The words of a class a refusal can be handed back inside ("not a thriller", "not tablets").
pub fn _a_class_of_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = V::Undef;
    let mut v_members = V::Undef;
    if !rt::truthy(&rt::g(n::G__A_CLASS_OF_THING)) {
        let _ = rt::import_from(crate::compose::ruledout::ID, "RULED_OUT_CLASS")?;
        let _ = rt::import_from(crate::compose::ruledout::ID, "RULED_OUT_INSTANCES")?;
        v_words = rt::b(B::set, &[rt::g(crate::compose::ruledout::n::G_RULED_OUT_CLASS)], &[])?;
        'l17: for x16 in rt::iter(&rt::method(&rt::g(crate::compose::ruledout::n::G_RULED_OUT_INSTANCES), "values", &[], &[])?)? {
            v_members = x16;
            let z18 = rt::b(B::set, &[v_members.clone()], &[])?;
            rt::ior(&mut v_words, &z18)?;
        }
        let _ = rt::method(&rt::g(n::G__A_CLASS_OF_THING), "append", &[rt::b(B::frozenset, &[v_words.clone()], &[])?], &[])?;
    }
    return Ok(rt::index(&rt::g(n::G__A_CLASS_OF_THING), &V::Int(0))?);
}
static SIG__a_class_of_thing: rt::Sig = rt::Sig { name: "_a_class_of_thing", params: &[], positional: 0, vararg: false, kwarg: false };

/// The words of a thing the line says it does not mean, for the reader to skip.
///
/// "for a holiday not a house" hands over ["house"]; "a laptop not a tablet" hands over
/// ["tablet"]. A cue with no article in front of it is a verb being denied ("i could not
/// sleep"), not a thing ruled out, so nothing comes of it, and a cue with nothing in front of it
/// but the ask rules nothing out: "recommend a film" / "not a series" is a question about films,
/// and its reader needs the word "series" to tell one from the other.
pub fn _ruled_out_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_gone = V::Undef;
    let mut v_match = V::Undef;
    let mut v_said_before = V::Undef;
    let mut v_before = V::Undef;
    let mut v_same_thing = V::Undef;
    let mut v_word = V::Undef;
    if !rt::truthy(&v_text) {
        return Ok(V::list(vec![]));
    }
    v_gone = V::list(vec![]);
    'l20: for x19 in rt::iter(&rt::method(&rt::g(n::G_RULED_OUT), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x19;
        v_said_before = rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        v_before = rt::slice(&V::list({ let mut l21: Vec<V> = Vec::new();
        for x22 in rt::iter(&rt::split(&v_said_before)?)? {
        let v_word = x22;
        l21.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 7 /*  .,!?;:'’ */).clone()], &[])?)?);
        }
l21 }), &V::Int(-3), &V::None, &V::None)?;
        if !rt::truthy(&V::list({ let mut l23: Vec<V> = Vec::new();
        for x24 in rt::iter(&v_before)? {
        let v_word = x24;
        if !(rt::truthy(&v_word) && !rt::contains(&rt::g(n::G_RULED_OUT_NO_THING), &v_word)?) { continue; }
        l23.push(v_word.clone());
        }
l23 })) {
            continue 'l20;
        }
        if rt::truthy(&V::list({ let mut l25: Vec<V> = Vec::new();
        for x26 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
        let v_word = x26;
        if !rt::contains(&self::_a_class_of_thing(&[])?, &rt::lower(&v_word)?)? { continue; }
        l25.push(v_word.clone());
        }
l25 })) {
            continue 'l20;
        }
        v_same_thing = V::Bool(rt::contains(rt::k(K + 8), &rt::lower(&rt::index(&rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?, &V::Int(-1))?)?)?);
        if (!rt::truthy(&v_same_thing) && !rt::truthy(&rt::method(&rt::g(n::G_RULED_OUT_CORRECTION), "search", &[v_said_before.clone()], &[])?)) {
            continue 'l20;
        }
        'l28: for x27 in rt::iter(&rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
            v_word = x27;
            v_word = rt::method(&v_word, "strip", &[rt::k(K + 9 /*  .,!?;:'’“” */).clone()], &[])?;
            if !rt::truthy(&v_word) {
                break 'l28;
            }
            if rt::contains(&rt::g(n::G_RULED_OUT_ENDS), &rt::lower(&v_word)?)? {
                break 'l28;
            }
            let _ = rt::method(&v_gone, "append", &[v_word.clone()], &[])?;
            if rt::ge(&V::int(rt::len(&v_gone)?), &V::Int(4))? {
                break 'l28;
            }
        }
    }
    return Ok(v_gone.clone());
}
static SIG__ruled_out_of: rt::Sig = rt::Sig { name: "_ruled_out_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The thing the line rules out, or None when the line says more than that.
///
/// The whole line has to be the limit, with only the softeners people put round one. "no
/// horror" is a limit; "no horror but i liked the last one" is a line of its own, and "no
/// thanks" rules out nothing at all.
pub fn _limit_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_ask = V::Undef;
    let mut v__ = V::Undef;
    let mut v_shorter = V::Undef;
    let mut v__name = V::Undef;
    let mut v_shape = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    let mut v_before = V::Undef;
    if !rt::truthy(&v_text) {
        return Ok(V::None);
    }
    v_ask = rt::lower(&rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_text, "replace", &[rt::k(K + 10 /* | */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?)?;
    'l30: for x29 in rt::iter(&rt::b(B::range, &[V::Int(3)], &[])?)? {
        v__ = x29;
        v_shorter = rt::method(&rt::g(n::G_LIMIT_SOFT_BEFORE), "sub", &[rt::k(K + 2 /*  */).clone(), v_ask.clone()], &[])?;
        if !rt::eq(&v_shorter, &v_ask) {
            v_ask = v_shorter.clone();
        }
        v_shorter = rt::method(&rt::method(&rt::g(n::G_LIMIT_SOFT_AFTER), "sub", &[rt::k(K + 2 /*  */).clone(), v_ask.clone()], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?;
        if !rt::eq(&v_shorter, &v_ask) {
            v_ask = v_shorter.clone();
        }
        if rt::eq(&v_ask, &rt::method(&rt::method(&rt::g(n::G_LIMIT_SOFT_BEFORE), "sub", &[rt::k(K + 2 /*  */).clone(), rt::method(&rt::g(n::G_LIMIT_SOFT_AFTER), "sub", &[rt::k(K + 2 /*  */).clone(), v_ask.clone()], &[])?], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?) {
            break 'l30;
        }
    }
    'l32: for x31 in rt::iter(&rt::g(n::G_LIMIT_SHAPES))? {
        let w33 = x31;
        let u33 = rt::unpack(&w33, 2)?;
        v__name = u33[0].clone();
        v_shape = u33[1].clone();
        v_match = rt::method(&v_shape, "search", &[v_ask.clone()], &[])?;
        if rt::is_none(&v_match) {
            continue 'l32;
        }
        v_thing = rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?;
        v_words = rt::split(&v_thing)?;
        if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 8), &rt::index(&v_words, &V::Int(-1))?)?) {
            v_thing = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?;
            v_words = rt::split(&v_thing)?;
        }
        if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_LIMIT_ROOM))?) {
            continue 'l32;
        }
        if { let mut r34 = false;
        'g34: for x35 in rt::iter(&v_words)? {
        let v_word = x35;
        if rt::contains(&rt::g(n::G_LIMIT_NOT_A_THING), &v_word)? { r34 = true; break 'g34; }
        }
r34 } {
            continue 'l32;
        }
        if { let mut r36 = false;
        'g36: for x37 in rt::iter(&v_words)? {
        let v_word = x37;
        if rt::contains(&rt::g(n::G_LIMIT_REFUSAL), &v_word)? { r36 = true; break 'g36; }
        }
r36 } {
            continue 'l32;
        }
        if rt::contains(&rt::g(n::G_LIMIT_NOT_A_START), &rt::index(&v_words, &V::Int(0))?)? {
            continue 'l32;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_PAST_ENDS), "match", &[rt::index(&v_words, &V::Int(-1))?], &[])?) {
            continue 'l32;
        }
        if (rt::truthy(&rt::method(&v_ask, "startswith", &[rt::k(K + 12 /* nothing */).clone()], &[])?) && rt::truthy(&self::names_a_claim(&[rt::index(&v_words, &V::Int(-1))?])?)) {
            continue 'l32;
        }
        if { let mut r38 = false;
        'g38: for x39 in rt::iter(&v_words)? {
        let v_word = x39;
        if (rt::contains(&rt::g(n::G_LIMIT_A_FACT), &v_word)? || rt::truthy(&rt::method(&v_word, "isdigit", &[], &[])?)) { r38 = true; break 'g38; }
        }
r38 } {
            continue 'l32;
        }
        v_before = rt::method(&rt::slice(&v_ask, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?;
        if (rt::truthy(&v_before) && !rt::eq_str(&rt::method(&rt::g(n::G_LIMIT_SOFT_BEFORE), "sub", &[rt::k(K + 2 /*  */).clone(), rt::add(&v_before, rt::k(K + 1 /*   */))?], &[])?, "")) {
            continue 'l32;
        }
        return Ok(v_thing.clone());
    }
    return Ok(V::None);
}
static SIG__limit_of: rt::Sig = rt::Sig { name: "_limit_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the "or" in the line joins opposites rather than two things to pick between.
pub fn two_ends_of_one_scale(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_one = V::Undef;
    let mut v_other = V::Undef;
    let mut v_first = V::Undef;
    let mut v_second = V::Undef;
    if !(rt::truthy(&rt::method(&rt::g(n::G_SCALE_ASK), "match", &[v_text.clone()], &[])?) || rt::contains(&v_text, rt::k(K + 13 /* sooner or later */))?) {
        return Ok(V::Bool(false));
    }
    'l41: for x40 in rt::iter(&rt::g(n::G_OPPOSITE_PAIRS))? {
        let w42 = x40;
        let u42 = rt::unpack(&w42, 2)?;
        v_one = u42[0].clone();
        v_other = u42[1].clone();
        'l44: for x43 in rt::iter(&V::tuple(vec![V::tuple(vec![v_one.clone(), v_other.clone()]), V::tuple(vec![v_other.clone(), v_one.clone()])]))? {
            let w45 = x43;
            let u45 = rt::unpack(&w45, 2)?;
            v_first = u45[0].clone();
            v_second = u45[1].clone();
            if rt::truthy(&rt::b(B::re_search, &[{ let mut s46 = String::new(); s46.push_str("\\b(?:the |a |an )?"); rt::push_str(&mut s46, &v_first); s46.push_str("\\s+or\\s+(?:the |a |an )?"); rt::push_str(&mut s46, &v_second); s46.push_str("\\b"); V::from(s46) }, v_text.clone()], &[])?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_two_ends_of_one_scale: rt::Sig = rt::Sig { name: "two_ends_of_one_scale", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the thing before the "or" turns both sides down rather than asking which.
pub fn _turns_the_pair_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_head = V::Undef;
    v_head = rt::index(&rt::method(&rt::lower(&rt::str(&{ let o47 = v_text.clone(); if rt::truthy(&o47) { o47 } else { rt::k(K + 2 /*  */).clone() } }))?, "split", &[rt::k(K + 14 /*  or  */).clone()], &[])?, &V::Int(0))?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_REFUSED_PAIR), "search", &[v_head.clone()], &[])?)));
}
static SIG__turns_the_pair_down: rt::Sig = rt::Sig { name: "_turns_the_pair_down", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the phrase is followed by laughter: "im beside myself laughing".
pub fn _laughed_off(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_match = V::Undef;
    'l49: for x48 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x48;
        if rt::truthy(&rt::method(&rt::g(n::G_LAUGHED_OFF_AFTER), "match", &[rt::strip(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__laughed_off: rt::Sig = rt::Sig { name: "_laughed_off", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// True when a sex word is what the bot is asked to like, not what it is.
pub fn _a_person_they_like(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    'l51: for x50 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w52 = x50;
        let u52 = rt::unpack(&w52, 2)?;
        v_at = u52[0].clone();
        v_word = u52[1].clone();
        if (rt::contains(&rt::g(n::G_TASTE_VERBS), &v_word)? && rt::meets(&rt::b(B::set, &[rt::slice(&v_norm, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?], &[])?, &rt::g(n::G_GENDER_WORDS))?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_person_they_like: rt::Sig = rt::Sig { name: "_a_person_they_like", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the data or the internet in the line is not what the bot was made of.
pub fn _a_thing_they_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    if !rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_LEARNED_ON))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::sub(&rt::g(n::G_SELF_ASK), &rt::g(n::G_LEARNED_ON))?)?));
}
static SIG__a_thing_they_own: rt::Sig = rt::Sig { name: "_a_thing_they_own", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The idiom of agreement the whole line is, or None: "tell me about it", "you and me both".
///
/// The idiom has to be the whole line, or the whole of its first clause: "tell me about it, i
/// had one last year" agrees and then says why, and the normaliser writes the clause mark that
/// tells the two apart. Anything tighter is the ask the words look like - "tell me about the
/// boiler", and also "tell me about it properly", which wants a fuller answer and not a nod.
pub fn agreement_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_first = V::Undef;
    let mut v_flat = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&v_text)?, "replace", &[rt::k(K + 16 /* , */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?;
    v_first = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::index(&rt::method(&v_said, "split", &[rt::k(K + 10 /* | */).clone()], &[])?, &V::Int(0))?)?], &[])?;
    v_flat = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_said, "replace", &[rt::k(K + 10 /* | */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?], &[])?;
    return Ok('n53: {     for x54 in rt::iter(&rt::g(n::G_AGREEMENT_IDIOMS))? {
    let v_phrase = x54;
    if !(rt::eq(&v_flat, &v_phrase) || rt::eq(&v_first, &v_phrase)) { continue; }
    break 'n53 v_phrase.clone();
    }
V::None });
}
static SIG_agreement_of: rt::Sig = rt::Sig { name: "agreement_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _has_any(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrases = a[1].clone();
    return Ok(V::Bool({ let mut r55 = false;
    'g55: for x56 in rt::iter(&v_phrases)? {
    let v_phrase = x56;
    if rt::contains(&v_text, &v_phrase)? { r55 = true; break 'g55; }
    }
r55 }));
}
static SIG__has_any: rt::Sig = rt::Sig { name: "_has_any", params: &["text", "phrases"], positional: 2, vararg: false, kwarg: false };

/// True when the line is a greeting or a word about the weather and nothing else.
///
/// The greeting is taken out first and what is left has to be filler, which is what keeps the
/// phrase from matching inside a longer thought: "raining" is small talk in "raining again"
/// and weather in "raining cats and dogs"; "how are you" is a greeting, and "how are you
/// supposed to defrost a turkey" is a question about a turkey.
pub fn small_talk_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_size = V::Undef;
    let mut v_at = V::Undef;
    let mut v_rest = V::Undef;
    if (!rt::truthy(&v_norm) || rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(10))?) {
        return Ok(V::Bool(false));
    }
    'l58: for x57 in rt::iter(&rt::g(n::G_SMALL_TALK_WORDS))? {
        v_phrase = x57;
        v_size = V::int(rt::len(&v_phrase)?);
        'l60: for x59 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_norm)?), &v_size)?, &V::Int(1))?], &[])?)? {
            v_at = x59;
            if !rt::eq(&rt::b(B::tuple, &[rt::slice(&v_norm, &v_at, &rt::add(&v_at, &v_size)?, &V::None)?], &[])?, &v_phrase) {
                continue 'l60;
            }
            v_rest = rt::bit_or(&rt::b(B::set, &[rt::slice(&v_norm, &V::None, &v_at, &V::None)?], &[])?, &rt::b(B::set, &[rt::slice(&v_norm, &rt::add(&v_at, &v_size)?, &V::None, &V::None)?], &[])?)?;
            if !rt::truthy(&rt::sub(&v_rest, &rt::g(n::G_SMALL_TALK_LEFTOVER))?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG_small_talk_only: rt::Sig = rt::Sig { name: "small_talk_only", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when this feeling word says how someone feels, not what something was like.
///
/// The word is found whole ("mad" is not in "made"), and it counts when it ends a clause or
/// is followed by a preposition, a connective or a time word: "im mad", "she was cross with
/// me", "driving me mad", "mad at my sister", "im mad now". It does not count when it comes
/// straight before another word: "a mad day", "mad busy", "a sad film", "happy birthday".
pub fn cue_about_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_found = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    let mut v_following = V::Undef;
    if rt::contains(&rt::g(n::G_PARTICLE_STATES), &v_cue)? {
        'l62: for x61 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
            v_found = x61;
            if rt::truthy(&self::_a_direction(&[v_text.clone(), rt::method(&v_found, "start", &[], &[])?])?) {
                return Ok(V::Bool(false));
            }
        }
    }
    if rt::contains(&rt::g(n::G_CUE_FOLLOW), &rt::index(&rt::split(&v_cue)?, &V::Int(-1))?)? {
        return Ok(V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)));
    }
    'l64: for x63 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x63;
        if rt::truthy(&self::_a_verb_holds_it(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
            continue 'l64;
        }
        v_rest = rt::method(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?, "lstrip", &[], &[])?;
        if (!rt::truthy(&v_rest) || rt::contains(rt::k(K + 17 /* .,!?;:-| */), &rt::index(&v_rest, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
        v_following = rt::method(&rt::index(&rt::split(&v_rest)?, &V::Int(0))?, "strip", &[rt::k(K + 17 /* .,!?;:-| */).clone()], &[])?;
        if (!rt::truthy(&v_following) || rt::contains(&rt::g(n::G_CUE_FOLLOW), &rt::lower(&v_following)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&rt::method(&rt::slice(&v_following, &V::None, &V::Int(1), &V::None)?, "isupper", &[], &[])?) && !rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON), &rt::lower(&v_following)?)?) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&rt::g(n::G_STATE_NOUNS), &rt::lower(&v_following)?)? && rt::truthy(&self::_state_before(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?)) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&rt::g(n::G_PHRASE_OPENERS), &rt::lower(&v_following)?)? && rt::truthy(&self::_clause_follows(&[v_rest.clone()])?)) {
            return Ok(V::Bool(true));
        }
        if (rt::truthy(&self::_speaker_before(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?) && rt::truthy(&self::_verb_after(&[v_rest.clone()])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_cue_about_person: rt::Sig = rt::Sig { name: "cue_about_person", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// True when the word in front of a feeling word is a verb doing something to it.
///
/// "im moving flat on saturday" is a move to a flat and "im renting flat next month" is about
/// the tenancy, but both read as a low mood because a feeling word followed by a preposition
/// counted as the person's own state. An -ing word in front of it is the verb that takes it as
/// its object, wherever the person cue sits - but only a verb that can take an object at all
/// (ING_TAKES_NO_OBJECT), because "im sitting sad" is the person's own state with a verb going
/// on beside it, not a thing done to the sadness. A copula or a feeling verb is let through,
/// because those are what make the word describe the person: "i was feeling flat", "my tomato
/// plants are looking sad".
pub fn _a_verb_holds_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_last = V::Undef;
    v_words = V::list({ let mut l65: Vec<V> = Vec::new();
    for x66 in rt::iter(&rt::split(&rt::slice(&v_text, &V::None, &v_at, &V::None)?)?)? {
    let v_word = x66;
    l65.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
    }
l65 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_last = rt::index(&v_words, &V::Int(-1))?;
    return Ok({ let o69 = rt::method(&v_last, "endswith", &[rt::k(K + 4 /* ing */).clone()], &[])?; if !rt::truthy(&o69) { o69 } else { { let o68 = V::Bool(!rt::contains(&rt::g(n::G_FEELING_CUES_BEFORE), &v_last)?); if !rt::truthy(&o68) { o68 } else { { let o67 = V::Bool(!rt::contains(&rt::g(n::G_ING_THINGS), &v_last)?); if !rt::truthy(&o67) { o67 } else { V::Bool(!rt::contains(&rt::g(n::G_ING_TAKES_NO_OBJECT), &v_last)?) } } } } } });
}
static SIG__a_verb_holds_it: rt::Sig = rt::Sig { name: "_a_verb_holds_it", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// True when the words before a feeling word say the state is the speaker's own.
///
/// "im in a mad mood", "i was in such a low state", "in a right temper": a preposition and an
/// article in front of the feeling word are what make the state noun next to it the person's.
pub fn _state_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l70: Vec<V> = Vec::new();
    for x71 in rt::iter(&rt::split(&rt::slice(&v_text, &V::None, &v_at, &V::None)?)?)? {
    let v_word = x71;
    l70.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
    }
l70 });
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_STATE_TAIL), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::Int(-4), &V::None, &V::None)?], &[])?], &[])?)));
}
static SIG__state_before: rt::Sig = rt::Sig { name: "_state_before", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// True when the words in front of a feeling word make it the speaker's own state.
///
/// "i am gutted", "i was scared", "i feel low", with a degree word allowed in between
/// ("im so gutted"). It says nothing about "i have a mad idea" or "we had a mad time".
///
/// The words are read as typed, so the short forms are spelled out first: people write "im"
/// far more often than "i am", and "im gutted mum cancelled" is the same feeling as "i am
/// gutted my mum cancelled".
pub fn _speaker_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_recent = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l72: Vec<V> = Vec::new();
    for x73 in rt::iter(&rt::split(&rt::slice(&v_text, &V::None, &v_at, &V::None)?)?)? {
    let v_word = x73;
    l72.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
    }
l72 });
    'l74: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_FEELING_FILLER), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l74; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    v_tail = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &V::Int(-5), &V::None, &V::None)?], &[])?;
    v_tail = rt::b(B::re_sub, &[rt::k(K + 19 /* \\bi'?m\\b */).clone(), rt::k(K + 20 /* i am */).clone(), v_tail.clone()], &[])?;
    v_tail = rt::b(B::re_sub, &[rt::k(K + 21 /* \\bi'?ve\\b */).clone(), rt::k(K + 22 /* i have */).clone(), v_tail.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_SPEAKER_TAIL), "search", &[v_tail.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_recent = rt::slice(&v_words, &V::Int(-4), &V::None, &V::None)?;
    if rt::contains(&v_recent, rt::k(K + 23 /* my */))? {
        'l76: for x75 in rt::iter(&rt::slice(&v_recent, &rt::add(&rt::method(&v_recent, "index", &[rt::k(K + 23 /* my */).clone()], &[])?, &V::Int(1))?, &V::None, &V::None)?)? {
            v_word = x75;
            if rt::contains(&rt::g(n::G_MOOD_NOUNS), &v_word)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__speaker_before: rt::Sig = rt::Sig { name: "_speaker_before", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// True when a clause follows a feeling word: a helper or a verb in the next few words.
pub fn _verb_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_word = V::Undef;
    v_words = V::list({ let mut l77: Vec<V> = Vec::new();
    for x78 in rt::iter(&rt::slice(&rt::split(&v_rest)?, &V::None, &V::Int(5), &V::None)?)? {
    let v_word = x78;
    l77.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
    }
l77 });
    'l80: for x79 in rt::iter(&v_words)? {
        v_word = x79;
        if (rt::contains(&rt::g(n::G_CLAUSE_HELPERS), &v_word)? || rt::contains(&rt::g(n::G_CLAUSE_VERBS), &v_word)?) {
            return Ok(V::Bool(true));
        }
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 24).clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__verb_after: rt::Sig = rt::Sig { name: "_verb_after", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// True when the words after a feeling word are a clause: "the dog ate it", "my sister
/// forgot my birthday". False for a bare phrase that describes the thing: "day at work".
pub fn _clause_follows(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_end = V::Undef;
    let mut v_i = V::Undef;
    let mut v_word = V::Undef;
    let mut v_clause = V::Undef;
    v_words = V::list({ let mut l81: Vec<V> = Vec::new();
    for x82 in rt::iter(&rt::split(&v_rest)?)? {
    let v_word = x82;
    l81.push(rt::method(&v_word, "strip", &[rt::k(K + 25 /* .,!?;:-|'\" */).clone()], &[])?);
    }
l81 });
    v_end = V::int(rt::len(&v_words)?);
    'l84: for x83 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w85 = x83;
        let u85 = rt::unpack(&w85, 2)?;
        v_i = u85[0].clone();
        v_word = u85[1].clone();
        if (rt::truthy(&v_word) && rt::contains(rt::k(K + 17 /* .,!?;:-| */), &rt::index(&v_word, &V::Int(-1))?)?) {
            v_end = rt::add(&v_i, &V::Int(1))?;
            break 'l84;
        }
    }
    v_clause = V::list({ let mut l86: Vec<V> = Vec::new();
    for x87 in rt::iter(&rt::slice(&v_words, &V::None, &rt::b(B::min, &[v_end.clone(), V::Int(8)], &[])?, &V::None)?)? {
    let v_word = x87;
    if !rt::truthy(&v_word) { continue; }
    l86.push(rt::lower(&v_word)?);
    }
l86 });
    if !rt::truthy(&v_clause) {
        return Ok(V::Bool(false));
    }
    'l89: for x88 in rt::iter(&rt::slice(&v_clause, &V::Int(1), &V::None, &V::None)?)? {
        v_word = x88;
        if (rt::contains(&rt::g(n::G_CUE_FOLLOW), &v_word)? || rt::contains(&rt::g(n::G_CLAUSE_VERBS), &v_word)? || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 26 /* ed */).clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__clause_follows: rt::Sig = rt::Sig { name: "_clause_follows", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// True for "my stomach is upset", where the word before the cue is a body part.
pub fn _a_body_part_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    'l91: for x90 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x90;
        v_before = V::list({ let mut l92: Vec<V> = Vec::new();
        for x93 in rt::iter(&rt::split(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?)? {
        let v_word = x93;
        l92.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
        }
l92 });
        v_before = V::list({ let mut l94: Vec<V> = Vec::new();
        for x95 in rt::iter(&v_before)? {
        let v_word = x95;
        if !(!rt::contains(&rt::g(n::G_FEELING_FILLER), &v_word)? && !rt::eq_str(&v_word, "is")) { continue; }
        l94.push(v_word.clone());
        }
l94 });
        if (rt::truthy(&v_before) && rt::contains(&rt::g(n::G_BODY_SUBJECT), &rt::index(&v_before, &V::Int(-1))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_body_part_before: rt::Sig = rt::Sig { name: "_a_body_part_before", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// True when what follows a state cue turns it into an action with an object.
pub fn _takes_an_object(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    v_words = V::list({ let mut l96: Vec<V> = Vec::new();
    for x97 in rt::iter(&rt::split(&rt::slice(&v_text, &v_end, &V::None, &V::None)?)?)? {
    let v_word = x97;
    l96.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
    }
l96 });
    'l99: for x98 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w100 = x98;
        let u100 = rt::unpack(&w100, 2)?;
        v_pos = u100[0].clone();
        v_word = u100[1].clone();
        if (!rt::truthy(&v_word) || rt::contains(&rt::g(n::G_TAIL_STOPS), &v_word)?) {
            return Ok(V::Bool(false));
        }
        if rt::contains(&rt::g(n::G_OBJECT_MARKERS), &v_word)? {
            v_after = rt::slice(&v_words, &rt::add(&v_pos, &V::Int(1))?, &rt::add(&v_pos, &V::Int(2))?, &V::None)?;
            if (rt::contains(&rt::g(n::G_TIME_MARKERS), &v_word)? && rt::truthy(&v_after) && rt::contains(&rt::g(n::G_TIME_FILLERS), &rt::index(&v_after, &V::Int(0))?)?) {
                return Ok(V::Bool(false));
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__takes_an_object: rt::Sig = rt::Sig { name: "_takes_an_object", params: &["text", "end"], positional: 2, vararg: false, kwarg: false };

/// True when any place this cue occurs in the line is followed by an object.
pub fn _object_after(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    return Ok(V::Bool({ let mut r101 = false;
    'g101: for x102 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
    let v_match = x102;
    if rt::truthy(&self::_takes_an_object(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?) { r101 = true; break 'g101; }
    }
r101 }));
}
static SIG__object_after: rt::Sig = rt::Sig { name: "_object_after", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// The word in `SELF_ONLY_STATE` this cue is built on, or None: "wiped out" is "wiped".
pub fn _state_cue(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_cue = a[0].clone();
    let mut v_head = V::Undef;
    if rt::contains(&rt::g(n::G_SELF_ONLY_STATE), &v_cue)? {
        return Ok(v_cue.clone());
    }
    v_head = rt::index(&rt::split(&v_cue)?, &V::Int(0))?;
    return Ok(if rt::contains(&rt::g(n::G_SELF_ONLY_STATE), &v_head)? { v_head.clone() } else { V::None });
}
static SIG__state_cue: rt::Sig = rt::Sig { name: "_state_cue", params: &["cue"], positional: 1, vararg: false, kwarg: false };

/// True when a copula or a feeling verb comes just before `start`: "im so pooped".
pub fn _a_copula_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_start = a[1].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l103: Vec<V> = Vec::new();
    for x104 in rt::iter(&rt::split(&rt::slice(&v_text, &V::None, &v_start, &V::None)?)?)? {
    let v_word = x104;
    l103.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
    }
l103 });
    'l105: loop {
        if !(rt::truthy(&v_words) && (rt::contains(&rt::g(n::G_FEELING_FILLER), &rt::index(&v_words, &V::Int(-1))?)? || rt::contains(rt::k(K + 28), &rt::index(&v_words, &V::Int(-1))?)?)) { break 'l105; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    return Ok(V::Bool((rt::truthy(&v_words) && rt::contains(&rt::g(n::G_COPULA_BEFORE), &rt::index(&v_words, &V::Int(-1))?)?)));
}
static SIG__a_copula_before: rt::Sig = rt::Sig { name: "_a_copula_before", params: &["text", "start"], positional: 2, vararg: false, kwarg: false };

/// True when a person is what the feeling word is said of: "im low", "they were shattered".
///
/// The word before the cue is the subject, skipping the joiners, so a thing is still a thing:
/// "the battery is low", "the windscreen is shattered", "work has been awful lately".
pub fn _state_of_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_words = V::Undef;
    let mut v_subject = V::Undef;
    'l107: for x106 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x106;
        if (rt::contains(&rt::g(n::G_SUPPLY_WORDS), &v_cue)? && rt::truthy(&self::_about_a_supply(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?)) {
            continue 'l107;
        }
        if (rt::contains(&rt::g(n::G_VERB_ONLY_STATE), &v_cue)? && !rt::truthy(&self::_a_copula_before(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?)) {
            continue 'l107;
        }
        if rt::truthy(&self::_takes_an_object(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?) {
            continue 'l107;
        }
        v_words = V::list({ let mut l108: Vec<V> = Vec::new();
        for x109 in rt::iter(&rt::split(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?)? {
        let v_word = x109;
        l108.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
        }
l108 });
        'l110: loop {
            if !(rt::truthy(&v_words) && (rt::contains(&rt::g(n::G_STATE_JOINERS), &rt::index(&v_words, &V::Int(-1))?)? || rt::contains(&rt::g(n::G_FEELING_FILLER), &rt::index(&v_words, &V::Int(-1))?)?)) { break 'l110; }
            let _ = rt::method(&v_words, "pop", &[], &[])?;
        }
        if !rt::truthy(&v_words) {
            return Ok(V::Bool(true));
        }
        v_subject = rt::index(&v_words, &V::Int(-1))?;
        if (rt::contains(&rt::g(n::G_PERSON_SUBJECT), &v_subject)? || rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_subject)?) {
            return Ok(V::Bool(true));
        }
        if (rt::contains(&rt::g(n::G_MOOD_NOUNS), &v_subject)? && rt::contains(&rt::slice(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?, &V::Int(-3), &V::None, &V::None)?, rt::k(K + 23 /* my */))?) {
            return Ok(V::Bool(true));
        }
        if rt::truthy(&self::_speaker_before(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
            return Ok(V::Bool(true));
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(false));
}
static SIG__state_of_a_person: rt::Sig = rt::Sig { name: "_state_of_a_person", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// True when this cue comes straight after a self cue: "im empty", "i feel out of sorts".
///
/// A word that is also an ordinary word for a thing needs it: "the flat is cold" and "an empty
/// shelf" name a thing's state, and "a blank page" a page's.
pub fn _said_of_the_speaker(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_match = V::Undef;
    'l112: for x111 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x111;
        if rt::truthy(&self::_speaker_before(&[v_text.clone(), rt::method(&v_match, "start", &[], &[])?])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__said_of_the_speaker: rt::Sig = rt::Sig { name: "_said_of_the_speaker", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// True for "panic attack": the cue runs into the noun for its own episode.
pub fn _names_an_episode(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_match = V::Undef;
    'l114: for x113 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 29 /* \\b\\s+(\\w+) */))?, v_text.clone()], &[])?)? {
        v_match = x113;
        if rt::contains(&rt::g(n::G_EPISODE_NOUNS), &rt::lower(&rt::method(&v_match, "group", &[V::Int(1)], &[])?)?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__names_an_episode: rt::Sig = rt::Sig { name: "_names_an_episode", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// True when the line says a heart is broken, in any of the shapes people type it.
pub fn a_broken_heart_shape(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o115 = v_text.clone(); if rt::truthy(&o115) { o115 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 30 /* ’ */).clone(), rt::k(K + 31 /* ' */).clone()], &[])?)?], &[])?;
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G_HEART_IN_A_STATE), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BROKEN_HEARTED), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_BROKE_A_HEART), "search", &[v_low.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_BROKEN_HEART), "search", &[v_low.clone()], &[])?))));
}
static SIG_a_broken_heart_shape: rt::Sig = rt::Sig { name: "a_broken_heart_shape", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the broken heart the line names is somebody else's, and the line says whose.
///
/// "she is heartbroken" and "my mum is heartbroken" give another person as the subject and the
/// feeling after it, which is their state and not the speaker's. It is read from the words,
/// because there is no state word here for `_state_owner` to hang an owner on - "heartbroken"
/// is a feeling but not a state word - so without this the line is nobody's, and the speaker's
/// card answers somebody else's trouble.
pub fn _somebody_elses_heart(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    let mut v_person = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o116 = v_text.clone(); if rt::truthy(&o116) { o116 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 30 /* ’ */).clone(), rt::k(K + 31 /* ' */).clone()], &[])?)?], &[])?;
    if (!rt::truthy(&self::a_broken_heart_shape(&[v_low.clone()])?) || rt::truthy(&self::_a_broken_heart_is_theirs(&[v_low.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_POSSESSED_HEART), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_PERSON_IS_THE_SUBJECT), "match", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    v_words = rt::split(&v_low)?;
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(rt::k(K + 32), &rt::index(&v_words, &V::Int(0))?)?) {
        v_person = rt::method(&rt::index(&v_words, &V::Int(1))?, "strip", &[rt::k(K + 33 /* .,!?'\" */).clone()], &[])?;
        if (rt::contains(&rt::g(n::G_A_PERSON_ELSE), &v_person)? || rt::contains(&rt::g(n::G_A_PERSON_ELSE), &rt::slice(&v_person, &V::None, &V::Int(-1), &V::None)?)?) {
            if rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 34 /* heart */).clone()]), V::list(vec![rt::k(K + 35 /* hearts */).clone()])]), &rt::slice(&v_words, &V::Int(2), &V::Int(3), &V::None)?)? {
                return Ok(V::Bool(false));
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__somebody_elses_heart: rt::Sig = rt::Sig { name: "_somebody_elses_heart", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the heart the line breaks is the speaker's own.
///
/// "my heart is broken" and "im broken hearted" are the person's, and so is "i have a broken
/// heart". "her heart is broken" and "my mum's heart is broken"
/// are somebody else's, and "how do i get over a broken heart" is one in general - the sad
/// pool's advice is written for the person who is in it, so only the speaker's own heart
/// counts. The owner is read from the word in front of the heart, because that is where the
/// line puts it, and a name or a relation with an "s" on it ("mums heart", "friends heart")
/// is as much somebody else's as "her".
pub fn _a_broken_heart_is_theirs(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_words = V::Undef;
    let mut v_starts = V::Undef;
    let mut v_at = V::Undef;
    let mut v_window = V::Undef;
    let mut v_owner = V::Undef;
    v_low = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::lower(&rt::str(&{ let o117 = v_text.clone(); if rt::truthy(&o117) { o117 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 30 /* ’ */).clone(), rt::k(K + 31 /* ' */).clone()], &[])?)?], &[])?;
    if !rt::truthy(&self::a_broken_heart_shape(&[v_low.clone()])?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::split(&v_low)?;
    v_starts = V::list({ let mut l118: Vec<V> = Vec::new();
    for x119 in rt::iter(&V::tuple(vec![rt::b(B::re_search, &[rt::k(K + 36 /* \\bhearts?\\b */).clone(), v_low.clone()], &[])?, rt::b(B::re_search, &[rt::k(K + 37 /* \\bbroken\\b */).clone(), v_low.clone()], &[])?]))? {
    let v_match = x119;
    if !rt::truthy(&v_match) { continue; }
    l118.push(rt::method(&v_match, "start", &[], &[])?);
    }
l118 });
    v_at = if rt::truthy(&v_starts) { V::int(rt::len(&rt::split(&rt::slice(&v_low, &V::None, &rt::b(B::min, &[v_starts.clone()], &[])?, &V::None)?)?)?) } else { V::Int(0) };
    v_window = rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(2))?], &[])?, &v_at, &V::None)?;
    v_owner = if rt::truthy(&v_window) { rt::index(&v_window, &V::Int(-1))? } else { rt::k(K + 2 /*  */).clone() };
    if rt::truthy(&rt::method(&rt::g(n::G_HAVE_A_BROKEN_HEART), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_BROKE_A_HEART), "search", &[v_low.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_NOT_THEIR_OWN), &v_owner)? || rt::truthy(&rt::method(&v_owner, "endswith", &[rt::k(K + 38 /* 's */).clone()], &[])?) || (rt::truthy(&rt::method(&v_owner, "endswith", &[rt::k(K + 6 /* s */).clone()], &[])?) && !rt::contains(rt::k(K + 39), &v_owner)?)) {
        return Ok(V::Bool(false));
    }
    if { let mut r120 = false;
    'g120: for x121 in rt::iter(&v_window)? {
    let v_word = x121;
    if rt::contains(rt::k(K + 40), &v_word)? { r120 = true; break 'g120; }
    }
r120 } {
        return Ok(V::Bool(true));
    }
    if rt::contains(rt::k(K + 41), &v_owner)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((!rt::truthy(&rt::b(B::re_search, &[rt::k(K + 43 /* \\b(?:her|his|their|your)\\b */).clone(), v_low.clone()], &[])?) && rt::truthy(&rt::b(B::re_match, &[rt::k(K + 42 /* ^(?:i|im|i'm|ive|i've|we|we're|weve|we've|our)\\b */).clone(), v_low.clone()], &[])?))));
}
static SIG__a_broken_heart_is_theirs: rt::Sig = rt::Sig { name: "_a_broken_heart_is_theirs", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is the polite way of saying not great: "could be better".
///
/// The reading hands this the line with a bar where one clause ends and the next begins
/// ("could be better | you"), so the bar is punctuation like the rest of it.
pub fn _a_hedged_low(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_doubted = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_count = V::Undef;
    let mut v_answer = V::Undef;
    v_words = V::list({ let mut l122: Vec<V> = Vec::new();
    for x123 in rt::iter(&rt::split(&rt::lower(&rt::str(&{ let o124 = v_text.clone(); if rt::truthy(&o124) { o124 } else { rt::k(K + 2 /*  */).clone() } }))?)?)? {
    let v_word = x123;
    l122.push(rt::method(&v_word, "strip", &[rt::k(K + 44 /* .,!?;:-'\"| */).clone()], &[])?);
    }
l122 });
    v_words = V::list({ let mut l125: Vec<V> = Vec::new();
    for x126 in rt::iter(&v_words)? {
    let v_word = x126;
    if !rt::truthy(&v_word) { continue; }
    l125.push(v_word.clone());
    }
l125 });
    v_doubted = V::Bool(false);
    'l128: for x127 in rt::iter(&rt::g(n::G_HEDGED_DOUBT))? {
        v_phrase = x127;
        v_count = V::int(rt::len(&rt::split(&v_phrase)?)?);
        if (rt::gt(&V::int(rt::len(&v_words)?), &v_count)? && rt::eq(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_words, &rt::neg(&v_count)?, &V::None, &V::None)?], &[])?, &v_phrase)) {
            v_words = rt::slice(&v_words, &V::None, &rt::neg(&v_count)?, &V::None)?;
            v_doubted = V::Bool(true);
            break 'l128;
        }
    }
    'l129: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_HEDGED_WRAPPER), &rt::index(&v_words, &V::Int(0))?)?) { break 'l129; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    'l130: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_HEDGED_WRAPPER), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l130; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    v_answer = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    return Ok({ let o132 = V::Bool(rt::contains(&rt::g(n::G_HEDGED_LOW), &v_answer)?); if rt::truthy(&o132) { o132 } else { { let o131 = v_doubted.clone(); if !rt::truthy(&o131) { o131 } else { V::Bool(rt::contains(&rt::g(n::G_HEDGED_OK), &v_answer)?) } } } });
}
static SIG__a_hedged_low: rt::Sig = rt::Sig { name: "_a_hedged_low", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when a copula or feeling verb sits directly before the word, degrees aside.
pub fn _copula_just_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_word = V::Undef;
    'l134: for x133 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_words, &V::None, &v_pos, &V::None)?], &[])?)? {
        v_word = x133;
        if rt::contains(&rt::g(n::G_FEELING_FILLER), &v_word)? {
            continue 'l134;
        }
        return Ok(V::Bool(rt::contains(&rt::g(n::G_FEELING_COPULA), &v_word)?));
    }
    return Ok(V::Bool(false));
}
static SIG__copula_just_before: rt::Sig = rt::Sig { name: "_copula_just_before", params: &["words", "pos"], positional: 2, vararg: false, kwarg: false };

/// True when a state word of the list above is the speaker's mood in this line.
pub fn _state_as_feeling(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    v_words = V::list({ let mut l135: Vec<V> = Vec::new();
    for x136 in rt::iter(&rt::split(&rt::lower(&v_text)?)?)? {
    let v_word = x136;
    l135.push(rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?);
    }
l135 });
    'l138: for x137 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w139 = x137;
        let u139 = rt::unpack(&w139, 2)?;
        v_pos = u139[0].clone();
        v_word = u139[1].clone();
        if !rt::contains(&rt::g(n::G_STATE_AS_FEELING), &v_word)? {
            continue 'l138;
        }
        if rt::truthy(&self::_thing_turned_down(&[v_words.clone(), v_pos.clone()])?) {
            continue 'l138;
        }
        if !rt::truthy(&self::_copula_just_before(&[v_words.clone(), v_pos.clone()])?) {
            continue 'l138;
        }
        if rt::truthy(&self::_particle_is_a_place(&[v_words.clone(), v_pos.clone()])?) {
            continue 'l138;
        }
        v_after = if rt::lt(&rt::add(&v_pos, &V::Int(1))?, &V::int(rt::len(&v_words)?))? { rt::index(&v_words, &rt::add(&v_pos, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
        if rt::contains(&rt::g(n::G_FEELING_NOT_MOOD), &v_after)? {
            continue 'l138;
        }
        if rt::contains(rt::k(K + 45), &self::_whose_state(&[v_words.clone(), v_pos.clone(), V::None])?)? {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__state_as_feeling: rt::Sig = rt::Sig { name: "_state_as_feeling", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The feeling a thing does to the speaker, or None: "work is stressing me out".
///
/// Only the shape <thing> <verb> me/us, and only a verb whose stem is a feeling, so "he
/// stressed the point" is not it. The person acted on has to be "me" or "us": "the kids are
/// tiring my mum out" is her state, not the speaker's.
pub fn _works_on_the_speaker(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    let mut v_feeling = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_back = V::Undef;
    let mut v_named = V::Undef;
    let mut v_acted_on = V::Undef;
    let mut v_ahead = V::Undef;
    v_words = V::list({ let mut l140: Vec<V> = Vec::new();
    for x141 in rt::iter(&rt::split(&rt::str(&{ let o142 = v_text.clone(); if rt::truthy(&o142) { o142 } else { rt::k(K + 2 /*  */).clone() } }))?)? {
    let v_word = x141;
    l140.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 46 /* .,!?;:-|\"'() */).clone()], &[])?)?);
    }
l140 });
    'l144: for x143 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w145 = x143;
        let u145 = rt::unpack(&w145, 2)?;
        v_pos = u145[0].clone();
        v_word = u145[1].clone();
        v_feeling = rt::get(&rt::g(n::G_WORK_ON_ME), &v_word)?;
        if !rt::truthy(&v_feeling) {
            continue 'l144;
        }
        v_lead = V::None;
        'l147: for x146 in rt::iter(&rt::b(B::range, &[rt::sub(&v_pos, &V::Int(1))?, rt::b(B::max, &[rt::sub(&v_pos, &V::Int(4))?, V::Int(-1)], &[])?, V::Int(-1)], &[])?)? {
            v_back = x146;
            if (rt::contains(&rt::g(n::G_ACT_ON_FILLER), &rt::index(&v_words, &v_back)?)? || rt::contains(&rt::g(n::G_ACT_ON_LEAD), &rt::index(&v_words, &v_back)?)?) {
                continue 'l147;
            }
            v_lead = rt::index(&v_words, &v_back)?;
            break 'l147;
        }
        if rt::contains(rt::k(K + 47), &v_lead)? {
            continue 'l144;
        }
        v_named = V::list({ let mut l148: Vec<V> = Vec::new();
        for x149 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[rt::sub(&v_pos, &V::Int(4))?, V::Int(0)], &[])?, &v_pos, &V::None)?)? {
        let v_word = x149;
        if !!rt::contains(&rt::g(n::G_ACT_ON_FILLER), &v_word)? { continue; }
        l148.push(v_word.clone());
        }
l148 });
        if { let mut r150 = false;
        'g150: for x151 in rt::iter(&v_named)? {
        let v_word = x151;
        if rt::contains(&rt::g(n::G_PARTS_OF_ME), &v_word)? { r150 = true; break 'g150; }
        }
r150 } {
            continue 'l144;
        }
        if (rt::truthy(&v_lead) && (rt::truthy(&rt::method(&v_lead, "endswith", &[rt::k(K + 48 /* nt */).clone()], &[])?) || rt::contains(rt::k(K + 49), &v_lead)?)) {
            continue 'l144;
        }
        v_acted_on = V::None;
        'l153: for x152 in rt::iter(&rt::b(B::range, &[rt::add(&v_pos, &V::Int(1))?, rt::b(B::min, &[rt::add(&v_pos, &V::Int(4))?, V::int(rt::len(&v_words)?)], &[])?], &[])?)? {
            v_ahead = x152;
            if rt::contains(&rt::g(n::G_ACT_ON_FILLER), &rt::index(&v_words, &v_ahead)?)? {
                continue 'l153;
            }
            v_acted_on = rt::index(&v_words, &v_ahead)?;
            break 'l153;
        }
        if !rt::contains(rt::k(K + 50), &v_acted_on)? {
            continue 'l144;
        }
        return Ok(v_feeling.clone());
    }
    return Ok(V::None);
}
static SIG__works_on_the_speaker: rt::Sig = rt::Sig { name: "_works_on_the_speaker", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// A word with its vowels taken out: the letters that carry how it sounds.
pub fn _skeleton(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(rt::join(rt::k(K + 2 /*  */), { let mut l154: Vec<V> = Vec::new();
    for x155 in rt::iter(&rt::lower(&v_word)?)? {
    let v_letter = x155;
    if !(rt::truthy(&rt::method(&v_letter, "isalpha", &[], &[])?) && !rt::contains(rt::k(K + 51 /* aeiouy */), &v_letter)?) { continue; }
    l154.push(v_letter.clone());
    }
l154 })?);
}
static SIG__skeleton: rt::Sig = rt::Sig { name: "_skeleton", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// ({skeleton: {emotion name: cues}}, every single feeling word) this file knows.
pub fn _sound_cues(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_index = V::Undef;
    let mut v_known = V::Undef;
    let mut v_name = V::Undef;
    let mut v_cues = V::Undef;
    let mut v_cue = V::Undef;
    if rt::is_none(&rt::g(n::G__SOUND_CUES)) {
        v_index = V::dict(rt::Dict::default());
        v_known = rt::b(B::set, &[], &[])?;
        'l158: for x157 in rt::iter(&rt::method(&rt::g(n::G_EMOTION_WORDS), "items", &[], &[])?)? {
            let w159 = x157;
            let u159 = rt::unpack(&w159, 2)?;
            v_name = u159[0].clone();
            v_cues = u159[1].clone();
            'l161: for x160 in rt::iter(&v_cues)? {
                v_cue = x160;
                if rt::contains(&v_cue, rt::k(K + 1 /*   */))? {
                    continue 'l161;
                }
                let _ = rt::method(&v_known, "add", &[v_cue.clone()], &[])?;
                if rt::lt(&V::int(rt::len(&v_cue)?), &V::Int(4))? {
                    continue 'l161;
                }
                let _ = rt::method(&rt::method(&rt::method(&v_index, "setdefault", &[self::_skeleton(&[v_cue.clone()])?, V::dict(rt::Dict::default())], &[])?, "setdefault", &[v_name.clone(), V::list(vec![])], &[])?, "append", &[v_cue.clone()], &[])?;
            }
        }
        rt::gset(n::G__SOUND_CUES, V::tuple(vec![v_index.clone(), v_known.clone()]));
    }
    return Ok(rt::g(n::G__SOUND_CUES));
}
static SIG__sound_cues: rt::Sig = rt::Sig { name: "_sound_cues", params: &[], positional: 0, vararg: false, kwarg: false };

/// The feeling a word is the sound of, when it is not the feeling's spelling, or None.
///
/// People type "im board" for bored, "im tried" for tired, "im anxty" for anxiety. Each is
/// another word or no word, so the misspelling fixer may not touch it - but in the "im" frame
/// the word says how the person is, and the vowels are what chat typing loses. Only a word
/// that keeps the feeling's consonants, in order and with the same first letter, is read this
/// way, and only when one feeling matches: "board" is bored, "im cory" and "im karen" stay
/// names because no feeling sounds like them.
pub fn feeling_by_sound(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_low = V::Undef;
    let mut v_index = V::Undef;
    let mut v_known = V::Undef;
    let mut v_matches = V::Undef;
    let mut v_found = V::Undef;
    if !rt::isa(&v_word, &[B::str]) {
        return Ok(V::None);
    }
    v_low = rt::lower(&rt::method(&rt::strip(&v_word)?, "strip", &[rt::k(K + 52 /* .,!?;:'\"() */).clone()], &[])?)?;
    if (rt::lt(&V::int(rt::len(&v_low)?), &V::Int(4))? || !rt::truthy(&rt::method(&v_low, "isalpha", &[], &[])?)) {
        return Ok(V::None);
    }
    let w163 = self::_sound_cues(&[])?;
    let u163 = rt::unpack(&w163, 2)?;
    v_index = u163[0].clone();
    v_known = u163[1].clone();
    if rt::contains(&v_known, &v_low)? {
        return Ok(V::None);
    }
    if rt::contains(&rt::g(crate::understanding::lexicon::n::G_COMMON_NAMES), &v_low)? {
        return Ok(V::None);
    }
    v_matches = { let o165 = rt::get(&v_index, &self::_skeleton(&[v_low.clone()])?)?; if rt::truthy(&o165) { o165 } else { V::dict(rt::Dict::default()) } };
    v_found = rt::b(B::sorted, &[V::set({ let mut t166 = rt::Set::default();
    for x167 in rt::iter(&rt::method(&v_matches, "items", &[], &[])?)? {
    let u168 = rt::unpack(&x167, 2)?;
    let v_name = u168[0].clone();
    let v_cues = u168[1].clone();
    if !{ let mut r169 = false;
    'g169: for x170 in rt::iter(&v_cues)? {
    let v_cue = x170;
    if rt::eq(&rt::slice(&v_cue, &V::None, &V::Int(1), &V::None)?, &rt::slice(&v_low, &V::None, &V::Int(1), &V::None)?) { r169 = true; break 'g169; }
    }
r169 } { continue; }
    let y166 = v_name.clone();
    rt::set_put(&mut t166, y166)?;
    }
t166 })], &[])?;
    return Ok(if rt::eq(&V::int(rt::len(&v_found)?), &V::Int(1)) { rt::index(&v_found, &V::Int(0))? } else { V::None });
}
static SIG_feeling_by_sound: rt::Sig = rt::Sig { name: "feeling_by_sound", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when what follows the word lets it be the state rather than the thing.
pub fn _a_feeling_can_end_here(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_rest = V::Undef;
    v_rest = rt::method(&rt::slice(&v_text, &v_end, &V::None, &V::None)?, "lstrip", &[], &[])?;
    if (!rt::truthy(&v_rest) || rt::contains(rt::k(K + 53 /* .,!?;: */), &rt::index(&v_rest, &V::Int(0))?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_SOUND_FOLLOWS), &rt::method(&rt::index(&rt::split(&v_rest)?, &V::Int(0))?, "strip", &[rt::k(K + 54 /* .,!?;:'\" */).clone()], &[])?)?));
}
static SIG__a_feeling_can_end_here: rt::Sig = rt::Sig { name: "_a_feeling_can_end_here", params: &["text", "end"], positional: 2, vararg: false, kwarg: false };

/// The feeling a word straight after "im" is the sound of, or None.
pub fn _feeling_said_as_a_sound(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_match = V::Undef;
    let mut v_name = V::Undef;
    'l172: for x171 in rt::iter(&rt::method(&rt::g(n::G_FEELING_SOUND_FRAME), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x171;
        if rt::truthy(&self::_takes_an_object(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?) {
            continue 'l172;
        }
        if !rt::truthy(&self::_a_feeling_can_end_here(&[v_text.clone(), rt::method(&v_match, "end", &[], &[])?])?) {
            continue 'l172;
        }
        v_name = self::feeling_by_sound(&[rt::method(&v_match, "group", &[V::Int(1)], &[])?])?;
        if rt::truthy(&v_name) {
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__feeling_said_as_a_sound: rt::Sig = rt::Sig { name: "_feeling_said_as_a_sound", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the state word describes a day or a week the speaker had.
///
/// "i had a low day", "ive had a low few weeks", "today was a low day": the state stands in
/// front of the period, so nothing in front of it is a person. The head of the clause has to be
/// the speaker or the day itself, or the period belongs to something else ("the battery was low
/// all day") and the state is that thing's.
pub fn _a_period_of_their_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_match = V::Undef;
    let mut v_after = V::Undef;
    let mut v_seen = V::Undef;
    let mut v_before = V::Undef;
    let mut v_word = V::Undef;
    'l174: for x173 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x173;
        v_after = V::list({ let mut l175: Vec<V> = Vec::new();
        for x176 in rt::iter(&rt::split(&rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?)? {
        let v_word = x176;
        l175.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
        }
l175 });
        v_seen = V::Int(0);
        'l177: loop {
            if !(rt::truthy(&v_after) && rt::lt(&v_seen, &V::Int(3))? && rt::contains(&rt::g(n::G_OWN_PERIOD_FILLER), &rt::index(&v_after, &V::Int(0))?)?) { break 'l177; }
            let _ = rt::method(&v_after, "pop", &[V::Int(0)], &[])?;
            let z178 = V::Int(1);
            rt::iadd(&mut v_seen, &z178)?;
        }
        if (!rt::truthy(&v_after) || !rt::contains(&rt::g(n::G_OWN_PERIOD_NOUNS), &rt::index(&v_after, &V::Int(0))?)?) {
            continue 'l174;
        }
        v_before = V::list({ let mut l179: Vec<V> = Vec::new();
        for x180 in rt::iter(&rt::split(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?)? {
        let v_word = x180;
        l179.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 46 /* .,!?;:-|\"'() */).clone()], &[])?)?);
        }
l179 });
        'l182: for x181 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_before, &rt::neg(&rt::g(n::G_OWN_PERIOD_REACH))?, &V::None, &V::None)?], &[])?)? {
            v_word = x181;
            if rt::contains(&rt::g(n::G_OWN_PERIOD_STOPS), &v_word)? {
                break 'l182;
            }
            if rt::contains(&rt::g(n::G_OWN_PERIOD_HEADS), &v_word)? {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_period_of_their_own: rt::Sig = rt::Sig { name: "_a_period_of_their_own", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// The feeling a line about something acting on the speaker carries, or None.
pub fn _acts_on_the_speaker(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_pattern = V::Undef;
    let mut v_name = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_LAUGH_AT_THE_END), "search", &[v_text.clone()], &[])?) {
        return Ok(V::None);
    }
    'l184: for x183 in rt::iter(&rt::g(n::G_ACTS_ON_THE_SPEAKER))? {
        let w185 = x183;
        let u185 = rt::unpack(&w185, 2)?;
        v_pattern = u185[0].clone();
        v_name = u185[1].clone();
        'l187: for x186 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 55 /* \\b(?: */), &v_pattern)?, rt::k(K + 56 /* ) */))?, v_text.clone()], &[])?)? {
            v_match = x186;
            v_before = rt::slice(&rt::split(&rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?)?, &V::Int(-2), &V::None, &V::None)?;
            if { let mut r188 = false;
            'g188: for x189 in rt::iter(&v_before)? {
            let v_word = x189;
            if rt::contains(&rt::g(n::G_A_BODY_SUBJECT), &rt::method(&v_word, "strip", &[rt::k(K + 54 /* .,!?;:'\" */).clone()], &[])?)? { r188 = true; break 'g188; }
            }
r188 } {
                continue 'l187;
            }
            return Ok(v_name.clone());
        }
    }
    return Ok(V::None);
}
static SIG__acts_on_the_speaker: rt::Sig = rt::Sig { name: "_acts_on_the_speaker", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The feeling the line names about a person, or None: "a mad day" is a busy one.
pub fn emotion_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_name = V::Undef;
    let mut v_cues = V::Undef;
    let mut v_cue = V::Undef;
    let mut v_state = V::Undef;
    let mut v_idiom = V::Undef;
    let mut v_acted = V::Undef;
    let mut v_sounded = V::Undef;
    let mut v_worked_on = V::Undef;
    v_text = rt::method(&rt::g(n::G_BETTER_OFF), "sub", &[rt::k(K + 1 /*   */).clone(), v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G_NO_BETTER), "sub", &[rt::k(K + 57 /* worse */).clone(), v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G_GETTING_WORSE), "sub", &[{ static SIG: rt::Sig = rt::Sig { name: "<lambda>", params: &["match"], positional: 1, vararg: false, kwarg: false }; let defaults = vec![]; 
rt::def(&SIG, defaults, move |a: &[V]| -> R {
    let _depth = rt::enter()?;
    let mut v_match = a[0].clone();
    Ok(rt::add(&rt::method(&v_match, "group", &[V::Int(1)], &[])?, rt::k(K + 58 /*  worse */))?)
}) }, v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G_IDIOM_STATES), "sub", &[rt::k(K + 1 /*   */).clone(), v_text.clone()], &[])?;
    v_text = rt::method(&rt::g(n::G_ABILITY_AT), "sub", &[rt::k(K + 1 /*   */).clone(), v_text.clone()], &[])?;
    'l191: for x190 in rt::iter(&rt::method(&rt::g(n::G_EMOTION_WORDS), "items", &[], &[])?)? {
        let w192 = x190;
        let u192 = rt::unpack(&w192, 2)?;
        v_name = u192[0].clone();
        v_cues = u192[1].clone();
        'l194: for x193 in rt::iter(&v_cues)? {
            v_cue = x193;
            v_state = self::_state_cue(&[v_cue.clone()])?;
            if (rt::truthy(&v_state) && !rt::truthy(&self::_state_of_a_person(&[v_text.clone(), v_state.clone()])?)) {
                continue 'l194;
            }
            if rt::contains(&rt::g(n::G_BODY_STATE_CUES), &v_cue)? {
                if (rt::truthy(&self::_a_body_part_before(&[v_text.clone(), v_cue.clone()])?) || rt::truthy(&self::_object_after(&[v_text.clone(), v_cue.clone()])?)) {
                    continue 'l194;
                }
            }
            v_idiom = rt::get(&rt::g(n::G_NOT_A_MOOD_THERE), &v_cue)?;
            if (!rt::is_none(&v_idiom) && rt::truthy(&rt::method(&v_idiom, "search", &[v_text.clone()], &[])?)) {
                continue 'l194;
            }
            if (rt::contains(&rt::g(n::G_LABEL_ON_A_PERSON), &v_cue)? && rt::truthy(&self::_said_of_the_speaker(&[v_text.clone(), v_cue.clone()])?)) {
                continue 'l194;
            }
            if ((rt::contains(&rt::g(n::G_SELF_ONLY_CUES), &v_cue)? || rt::contains(&rt::g(n::G_ALWAYS_SELF_ONLY), &v_cue)? || rt::contains(&rt::g(n::G_THING_OR_PERSON_CUES), &v_cue)? || rt::contains(&rt::g(n::G_CONFUSED_SELF_ONLY), &v_cue)? || rt::contains(&rt::g(n::G_A_COMPARISON), &v_cue)?) && !rt::truthy(&self::_said_of_the_speaker(&[v_text.clone(), v_cue.clone()])?)) {
                continue 'l194;
            }
            if (rt::contains(&rt::g(n::G_THING_OR_PERSON_CUES), &v_cue)? && rt::truthy(&self::_laughed_off(&[v_text.clone(), v_cue.clone()])?)) {
                continue 'l194;
            }
            if (rt::contains(&rt::g(n::G_PERIOD_CUES), &v_cue)? && rt::truthy(&rt::method(&rt::g(n::G_A_PERIOD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_A_LIMIT_ABOUT_PEOPLE), "search", &[v_text.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G_A_MONTH_PERIOD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_MONEY_SUBJECT), "search", &[v_text.clone()], &[])?))) {
                continue 'l194;
            }
            if (rt::contains(&rt::g(n::G_SAID_AS_A_NEGATION), &v_cue)? && !rt::truthy(&self::denied(&[v_text.clone(), v_cue.clone()])?)) {
                continue 'l194;
            }
            if (!rt::contains(&rt::g(n::G_GOOD_EMOTION_NAMES), &v_name)? && !rt::contains(&rt::g(n::G_SAID_AS_A_NEGATION), &v_cue)? && rt::truthy(&self::denied(&[v_text.clone(), v_cue.clone()])?)) {
                continue 'l194;
            }
            if (rt::contains(&rt::g(n::G_GOOD_EMOTION_NAMES), &v_name)? && rt::truthy(&rt::method(&rt::g(n::G_GOOD_WORD_MISSING), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_GOOD_WORD_COMPARED), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G_GOOD_WORD_BY_COMPARISON), "search", &[v_text.clone()], &[])?)) {
                return Ok(rt::k(K + 59 /* sad */).clone());
            }
            if (rt::truthy(&self::cue_about_person(&[v_text.clone(), v_cue.clone()])?) || rt::truthy(&self::_names_an_episode(&[v_text.clone(), v_cue.clone()])?)) {
                return Ok(v_name.clone());
            }
        }
    }
    v_acted = self::_acts_on_the_speaker(&[v_text.clone()])?;
    if rt::truthy(&v_acted) {
        return Ok(v_acted.clone());
    }
    if rt::truthy(&self::a_broken_heart_shape(&[v_text.clone()])?) {
        return Ok(rt::k(K + 59 /* sad */).clone());
    }
    v_sounded = self::_feeling_said_as_a_sound(&[v_text.clone()])?;
    if rt::truthy(&v_sounded) {
        return Ok(v_sounded.clone());
    }
    v_worked_on = self::_works_on_the_speaker(&[v_text.clone()])?;
    if rt::truthy(&v_worked_on) {
        return Ok(v_worked_on.clone());
    }
    if rt::truthy(&self::_state_as_feeling(&[v_text.clone()])?) {
        return Ok(rt::k(K + 59 /* sad */).clone());
    }
    'l196: for x195 in rt::iter(&rt::method(&rt::g(n::G_EMOTION_WORDS), "items", &[], &[])?)? {
        let w197 = x195;
        let u197 = rt::unpack(&w197, 2)?;
        v_name = u197[0].clone();
        v_cues = u197[1].clone();
        if rt::contains(&rt::g(n::G_GOOD_EMOTION_NAMES), &v_name)? {
            continue 'l196;
        }
        'l199: for x198 in rt::iter(&v_cues)? {
            v_cue = x198;
            if (rt::contains(&rt::g(n::G_NOT_THE_SPEAKERS_DAY), &v_cue)? || rt::contains(&rt::g(n::G_PERIOD_CUES), &v_cue)?) {
                continue 'l199;
            }
            if rt::truthy(&self::denied(&[v_text.clone(), v_cue.clone()])?) {
                continue 'l199;
            }
            if rt::truthy(&self::_a_period_of_their_own(&[v_text.clone(), v_cue.clone()])?) {
                return Ok(v_name.clone());
            }
        }
    }
    return Ok(V::None);
}
static SIG_emotion_of: rt::Sig = rt::Sig { name: "emotion_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True for "what can you do?" and "what can you help with?"; False when the phrase is
/// followed by something the person wants done ("with leftover rice", "me cook tonight") or
/// points back at the thing in play ("about that", "for it").
pub fn _capability_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_compact = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_wanted = V::Undef;
    let mut v_start = V::Undef;
    let mut v_tail = V::Undef;
    let mut v_rest = V::Undef;
    v_compact = V::list({ let mut l200: Vec<V> = Vec::new();
    for x201 in rt::iter(&v_norm)? {
    let v_word = x201;
    if !!rt::contains(&rt::g(n::G_CAPABILITY_FILLER), &v_word)? { continue; }
    l200.push(v_word.clone());
    }
l200 });
    'l203: for x202 in rt::iter(&rt::g(n::G_CAPABILITY))? {
        v_phrase = x202;
        v_wanted = rt::split(&v_phrase)?;
        'l205: for x204 in rt::iter(&rt::b(B::range, &[rt::add(&rt::sub(&V::int(rt::len(&v_compact)?), &V::int(rt::len(&v_wanted)?))?, &V::Int(1))?], &[])?)? {
            v_start = x204;
            if !rt::eq(&rt::slice(&v_compact, &v_start, &rt::add(&v_start, &V::int(rt::len(&v_wanted)?))?, &V::None)?, &v_wanted) {
                continue 'l205;
            }
            v_tail = rt::slice(&v_compact, &rt::add(&v_start, &V::int(rt::len(&v_wanted)?))?, &V::None, &V::None)?;
            v_rest = V::list({ let mut l206: Vec<V> = Vec::new();
            for x207 in rt::iter(&v_tail)? {
            let v_word = x207;
            if !!rt::contains(&rt::g(n::G_CAPABILITY_CARRIER), &v_word)? { continue; }
            l206.push(v_word.clone());
            }
l206 });
            if rt::truthy(&v_rest) {
                return Ok(V::Bool(false));
            }
            if { let mut r208 = false;
            'g208: for x209 in rt::iter(&rt::b(B::enumerate, &[v_tail.clone()], &[])?)? {
            let u210 = rt::unpack(&x209, 2)?;
            let v_i = u210[0].clone();
            let v_word = u210[1].clone();
            if (rt::contains(&rt::g(n::G_REFERRING), &v_word)? && rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_tail)?))? && rt::contains(&rt::g(n::G_POINTED_AT), &rt::index(&v_tail, &rt::add(&v_i, &V::Int(1))?)?)?) { r208 = true; break 'g208; }
            }
r208 } {
                return Ok(V::Bool(false));
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__capability_question: rt::Sig = rt::Sig { name: "_capability_question", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks the bot what it makes of the person.
///
/// A tag of honesty is not a new subject: "what do you think of me tbh" is the same ask, and
/// the chat-speak repair turns that tag into the words "to be honest" before this reads the
/// line, so the softening phrases people end a feeling with are peeled off first. The same
/// repair can also turn the "me" before the tag into "my" ("what do you think of me tbh" reads
/// as "what do you think of my to be honest"), which is why the pronoun is read back: the ask
/// is the ask, and the word in front of a tag is not a noun for the repair to fix.
pub fn _asks_how_the_bot_sees_me(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_size = V::Undef;
    let mut v_ask = V::Undef;
    v_words = rt::b(B::list, &[v_norm.clone()], &[])?;
    v_changed = V::Bool(true);
    'l211: loop {
        if !(rt::truthy(&v_changed) && rt::truthy(&v_words)) { break 'l211; }
        v_changed = V::Bool(false);
        'l213: for x212 in rt::iter(&rt::g(n::G_MOOD_TAIL))? {
            v_phrase = x212;
            v_size = V::int(rt::len(&rt::split(&v_phrase)?)?);
            if (rt::lt(&v_size, &V::int(rt::len(&v_words)?))? && rt::eq(&rt::slice(&v_words, &rt::neg(&v_size)?, &V::None, &V::None)?, &rt::split(&v_phrase)?)) {
                rt::set_slice(&v_words, &rt::neg(&v_size)?, &V::None, &V::tuple(vec![]))?;
                v_changed = V::Bool(true);
            }
        }
        'l214: loop {
            if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_ME_LEAD), &rt::index(&v_words, &V::Int(0))?)?) { break 'l214; }
            let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
            v_changed = V::Bool(true);
        }
        'l215: loop {
            if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_ME_TAIL), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l215; }
            let _ = rt::method(&v_words, "pop", &[], &[])?;
            v_changed = V::Bool(true);
        }
    }
    v_ask = if (rt::truthy(&v_words) && rt::eq_str(&rt::index(&v_words, &V::Int(-1))?, "my")) { rt::add(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?, &V::list(vec![rt::k(K + 60 /* me */).clone()]))? } else { v_words.clone() };
    return Ok(V::Bool((rt::contains(&rt::g(n::G_ME_ASKS), &rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?)? || rt::contains(&rt::g(n::G_ME_ASKS), &rt::method(rt::k(K + 1 /*   */), "join", &[v_ask.clone()], &[])?)?)));
}
static SIG__asks_how_the_bot_sees_me: rt::Sig = rt::Sig { name: "_asks_how_the_bot_sees_me", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for the whole-line ask about who the person is talking to.
pub fn _asks_who_this_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_rest = V::Undef;
    v_words = rt::b(B::tuple, &[v_norm.clone()], &[])?;
    'l216: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_WHO_TAIL), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l216; }
        v_words = rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?;
    }
    if rt::contains(rt::k(K + 61), &v_words)? {
        return Ok(V::Bool(true));
    }
    if (rt::eq(&rt::slice(&v_words, &V::None, &V::Int(4), &V::None)?, rt::k(K + 62)) && rt::contains(rt::k(K + 63), &V::int(rt::len(&v_words)?))?) {
        return Ok(V::Bool((rt::contains(&rt::g(n::G_WHO_TALKING), &rt::index(&v_words, &V::Int(4))?)? && rt::contains(rt::k(K + 64), &rt::index(&v_words, &V::Int(5))?)?)));
    }
    if (rt::contains(rt::k(K + 65), &rt::slice(&v_words, &V::None, &V::Int(3), &V::None)?)? && rt::contains(rt::k(K + 66), &V::int(rt::len(&v_words)?))?) {
        if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(6)) && !rt::eq_str(&rt::index(&v_words, &V::Int(3))?, "just")) {
            return Ok(V::Bool(false));
        }
        v_at = if rt::eq(&V::int(rt::len(&v_words)?), &V::Int(6)) { V::Int(1) } else { V::Int(0) };
        return Ok(V::Bool((rt::contains(&rt::g(n::G_WHO_TALKING), &rt::index(&v_words, &rt::add(&V::Int(3), &v_at)?)?)? && rt::contains(rt::k(K + 64), &rt::index(&v_words, &rt::add(&V::Int(4), &v_at)?)?)?)));
    }
    if rt::contains(rt::k(K + 68), &rt::slice(&v_words, &V::None, &V::Int(3), &V::None)?)? {
        if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(5)) && rt::contains(rt::k(K + 64), &rt::index(&v_words, &V::Int(3))?)?) {
            return Ok(V::Bool((rt::contains(&rt::g(n::G_WHO_A_THING), &rt::index(&v_words, &V::Int(4))?)? || rt::contains(rt::k(K + 69), &rt::index(&v_words, &V::Int(4))?)?)));
        }
        if (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(6)) && rt::contains(rt::k(K + 64), &rt::index(&v_words, &V::Int(3))?)? && rt::contains(rt::k(K + 69), &rt::index(&v_words, &V::Int(4))?)?) {
            return Ok(V::Bool(rt::contains(&rt::g(n::G_WHO_A_THING), &rt::index(&v_words, &V::Int(5))?)?));
        }
    }
    if (rt::contains(rt::k(K + 70), &rt::slice(&v_words, &V::None, &V::Int(2), &V::None)?)? && rt::contains(rt::k(K + 71), &V::int(rt::len(&v_words)?))?) {
        v_rest = rt::slice(&v_words, &V::Int(2), &V::None, &V::None)?;
        if (rt::truthy(&v_rest) && rt::contains(rt::k(K + 69), &rt::index(&v_rest, &V::Int(0))?)?) {
            v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
        }
        if (rt::truthy(&v_rest) && rt::eq_str(&rt::index(&v_rest, &V::Int(0))?, "real")) {
            v_rest = rt::slice(&v_rest, &V::Int(1), &V::None, &V::None)?;
        }
        return Ok(V::Bool((rt::truthy(&v_rest) && { let mut r219 = true;
        'g219: for x220 in rt::iter(&v_rest)? {
        let v_word = x220;
        if !rt::contains(&rt::g(n::G_WHO_A_THING), &v_word)? { r219 = false; break 'g219; }
        }
r219 })));
    }
    return Ok(V::Bool(false));
}
static SIG__asks_who_this_is: rt::Sig = rt::Sig { name: "_asks_who_this_is", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for the whole-line ask about where the bot is.
pub fn _asks_where_the_bot_is(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    v_words = rt::b(B::tuple, &[v_norm.clone()], &[])?;
    if (!rt::truthy(&v_words) || !rt::contains(rt::k(K + 73), &rt::index(&v_words, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    if rt::eq(&rt::slice(&v_rest, &V::None, &V::Int(2), &V::None)?, rt::k(K + 74)) {
        v_rest = rt::slice(&v_rest, &V::Int(2), &V::None, &V::None)?;
    } else {
        if (rt::eq(&rt::slice(&v_rest, &V::None, &V::Int(2), &V::None)?, rt::k(K + 75)) && rt::eq(&rt::slice(&v_rest, &V::Int(2), &V::Int(3), &V::None)?, rt::k(K + 76))) {
            v_rest = rt::slice(&v_rest, &V::Int(3), &V::None, &V::None)?;
        } else {
            if rt::eq(&rt::slice(&v_rest, &V::None, &V::Int(2), &V::None)?, rt::k(K + 77)) {
                v_rest = rt::slice(&v_rest, &V::Int(2), &V::None, &V::None)?;
            } else {
                return Ok(V::Bool(false));
            }
        }
    }
    return Ok(V::Bool({ let mut r221 = true;
    'g221: for x222 in rt::iter(&v_rest)? {
    let v_word = x222;
    if !rt::contains(&rt::g(n::G_WHERE_BOT_TAIL), &v_word)? { r221 = false; break 'g221; }
    }
r221 }));
}
static SIG__asks_where_the_bot_is: rt::Sig = rt::Sig { name: "_asks_where_the_bot_is", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks whether the person should stop or go.
pub fn a_stop_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l223: Vec<V> = Vec::new();
    for x224 in rt::iter(&rt::split(&rt::method(&rt::lower(&rt::str(&{ let o225 = v_line.clone(); if rt::truthy(&o225) { o225 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 16 /* , */).clone(), rt::k(K + 1 /*   */).clone()], &[])?)?)? {
    let v_word = x224;
    if !!rt::contains(rt::k(K + 78), &v_word)? { continue; }
    l223.push(v_word.clone());
    }
l223 });
    'l226: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_STOP_ASK_FILLER), &rt::method(&rt::index(&v_words, &V::Int(0))?, "strip", &[rt::k(K + 79 /* .,!? */).clone()], &[])?)?) { break 'l226; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_STOP_ASK), "fullmatch", &[rt::method(&rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?, "strip", &[rt::k(K + 80 /*  .!? */).clone()], &[])?], &[])?)));
}
static SIG_a_stop_ask: rt::Sig = rt::Sig { name: "a_stop_ask", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Which kind of about-the-bot question this is, or None.
///
/// "memory" asks what the bot remembers, "help" what it can do, and "identity" what it is;
/// "warmth" asks what it makes of the person, which is the one ask about the bot that is about
/// both of them. The reply modules pick the phrasing from this, so each kind is read on the
/// words that actually ask it and nothing else is pulled in.
pub fn _about_bot_kind(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_norm = a[2].clone();
    let mut v_bare = V::Undef;
    let mut v_flat = V::Undef;
    v_bare = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::strip(&v_text)?)?, rt::k(K + 1 /*   */))?;
    v_flat = rt::method(&rt::method(&{ let o227 = v_text.clone(); if rt::truthy(&o227) { o227 } else { rt::k(K + 2 /*  */).clone() } }, "replace", &[rt::k(K + 81 /*  |  */).clone(), rt::k(K + 1 /*   */).clone()], &[])?, "replace", &[rt::k(K + 10 /* | */).clone(), rt::k(K + 1 /*   */).clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G_WHILE_ASK), "search", &[v_flat.clone()], &[])?) {
        return Ok(rt::k(K + 82 /* while */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_KEEPING_ASK), "search", &[v_flat.clone()], &[])?) || rt::truthy(&self::a_stop_ask(&[v_flat.clone()])?)) {
        return Ok(rt::k(K + 83 /* keeping */).clone());
    }
    if rt::truthy(&self::_asks_where_the_bot_is(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 84 /* where */).clone());
    }
    if rt::truthy(&self::_asks_who_this_is(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 85 /* identity */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ANSWERING_A_QUOTED_ASK), "search", &[{ let o228 = v_text.clone(); if rt::truthy(&o228) { o228 } else { rt::k(K + 2 /*  */).clone() } }], &[])?) && !rt::truthy(&self::_self_ask(&[v_norm.clone()])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_how_the_bot_sees_me(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 86 /* warmth */).clone());
    }
    if (rt::contains(&v_words, rt::k(K + 87 /* remember */))? && rt::meets(&rt::const_set(rt::k(K + 88), false), &v_words)?) {
        return Ok(rt::k(K + 89 /* memory */).clone());
    }
    if rt::truthy(&self::_capability_question(&[rt::b(B::list, &[v_norm.clone()], &[])?])?) {
        return Ok(rt::k(K + 90 /* help */).clone());
    }
    if rt::truthy(&self::_asks_if_the_bot_is_a_product(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 91 /* model */).clone());
    }
    if rt::truthy(&self::_recalls_their_own_line(&[v_norm.clone()])?) {
        return Ok(V::None);
    }
    if rt::truthy(&self::_asks_what_is_new_with_the_bot(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 92 /* doings */).clone());
    }
    if rt::truthy(&self::_asks_what_the_bot_has_been_doing(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 92 /* doings */).clone());
    }
    if rt::truthy(&self::_asks_whether_the_bot_is_about(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 92 /* doings */).clone());
    }
    if rt::truthy(&self::_asks_how_it_spends_its_time(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 92 /* doings */).clone());
    }
    if (rt::truthy(&self::_asks_what_the_bot_is_doing(&[v_norm.clone()])?) && rt::meets(&rt::const_set(rt::k(K + 93), true), &v_words)? && rt::meets(&v_words, &rt::g(n::G_ASKS_IF_ANYTHING))?) {
        return Ok(rt::k(K + 92 /* doings */).clone());
    }
    if rt::truthy(&self::_asks_about_its_experience(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 92 /* doings */).clone());
    }
    if rt::truthy(&self::_self_ask(&[v_norm.clone()])?) {
        return Ok(if rt::meets(&rt::const_set(rt::k(K + 94), true), &v_words)? { rt::k(K + 89 /* memory */).clone() } else { rt::k(K + 85 /* identity */).clone() });
    }
    if (rt::truthy(&self::_how_long_itself(&[v_norm.clone()])?) || rt::truthy(&self::_when_itself(&[v_norm.clone()])?)) {
        return Ok(rt::k(K + 89 /* memory */).clone());
    }
    if rt::truthy(&self::_counts_its_own_doings(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 89 /* memory */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_YOUR_KIN), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_YOUR_OWN_THING), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?], &[])?)) {
        return Ok(rt::k(K + 95 /* life */).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_A_HOW_MANY_OF_THE_BOTS_OWN), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?], &[])?) && rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_BOT_LIFE))?) {
        return Ok(rt::k(K + 95 /* life */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_WHAT_ITS_LIKE), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?], &[])?) {
        return Ok(rt::k(K + 85 /* identity */).clone());
    }
    if rt::truthy(&self::_asks_about_its_own_life(&[v_norm.clone()])?) {
        return Ok(rt::k(K + 95 /* life */).clone());
    }
    if (rt::truthy(&self::_has_any(&[v_bare.clone(), rt::g(n::G_ABOUT_BOT)])?) || rt::truthy(&rt::method(&rt::strip(&v_text)?, "endswith", &[rt::g(n::G_ABOUT_BOT_END)], &[])?)) {
        return Ok(rt::k(K + 85 /* identity */).clone());
    }
    if (rt::meets(&rt::const_set(rt::k(K + 88), false), &v_words)? && rt::meets(&v_words, &rt::g(n::G_ROBOT_WORDS))? && rt::contains(&v_words, rt::k(K + 96 /* are */))?) {
        return Ok(rt::k(K + 85 /* identity */).clone());
    }
    return Ok(V::None);
}
static SIG__about_bot_kind: rt::Sig = rt::Sig { name: "_about_bot_kind", params: &["text", "words", "norm"], positional: 3, vararg: false, kwarg: false };

/// The clause as it reads without the words people soften a feeling with on the end.
pub fn _without_mood_tail(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_size = V::Undef;
    v_words = rt::b(B::list, &[v_clause.clone()], &[])?;
    v_changed = V::Bool(true);
    'l229: loop {
        if !(rt::truthy(&v_changed) && rt::truthy(&v_words)) { break 'l229; }
        v_changed = V::Bool(false);
        if rt::contains(&rt::g(n::G_MOOD_TAIL_WORDS), &rt::index(&v_words, &V::Int(-1))?)? {
            let _ = rt::method(&v_words, "pop", &[], &[])?;
            v_changed = V::Bool(true);
            continue 'l229;
        }
        'l231: for x230 in rt::iter(&rt::g(n::G_MOOD_TAIL))? {
            v_phrase = x230;
            v_size = V::int(rt::len(&rt::split(&v_phrase)?)?);
            if (rt::ge(&v_size, &V::int(rt::len(&v_words)?))? || !rt::eq(&rt::slice(&v_words, &rt::neg(&v_size)?, &V::None, &V::None)?, &rt::split(&v_phrase)?)) {
                continue 'l231;
            }
            if rt::contains(&rt::g(n::G_MOOD_TAIL_TAKEN), &rt::index(&v_words, &rt::sub(&rt::neg(&v_size)?, &V::Int(1))?)?)? {
                continue 'l231;
            }
            rt::set_slice(&v_words, &rt::neg(&v_size)?, &V::None, &V::tuple(vec![]))?;
            v_changed = V::Bool(true);
            break 'l231;
        }
    }
    return Ok(v_words.clone());
}
static SIG__without_mood_tail: rt::Sig = rt::Sig { name: "_without_mood_tail", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// Where the last word of a clause that could be the thing its state is about sits.
pub fn _last_subject_pos(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    'l233: for x232 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?, V::Int(-1), V::Int(-1)], &[])?)? {
        v_pos = x232;
        v_word = rt::index(&v_words, &v_pos)?;
        if rt::contains(&rt::g(n::G_BEFORE_STATE), &v_word)? {
            continue 'l233;
        }
        if (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))? && (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 97 /* ly */).clone()], &[])?) || rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* ing */).clone()], &[])?))) {
            continue 'l233;
        }
        if (rt::truthy(&rt::method(&rt::method(&v_word, "replace", &[rt::k(K + 98 /* . */).clone(), rt::k(K + 2 /*  */).clone()], &[])?, "isdigit", &[], &[])?) || rt::contains(&rt::g(n::G_NUMBER_WORDS), &v_word)?) {
            continue 'l233;
        }
        return Ok(v_pos.clone());
    }
    return Ok(V::None);
}
static SIG__last_subject_pos: rt::Sig = rt::Sig { name: "_last_subject_pos", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The last word of a clause that could be the thing its state is about.
pub fn _last_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_pos = V::Undef;
    v_pos = self::_last_subject_pos(&[v_words.clone()])?;
    return Ok(if rt::is_none(&v_pos) { V::None } else { rt::index(&v_words, &v_pos)? });
}
static SIG__last_subject: rt::Sig = rt::Sig { name: "_last_subject", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the particle at `pos` is a place or a movement, not how somebody is.
///
/// "im going down the pub", "im off down the road", "walking up the hill", "down the stairs": a
/// word of going in front of it, or an article and a noun that is not a length of time behind
/// it. "im down the pub" is the same line with the going left out.
pub fn _particle_is_a_place(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_pos = a[1].clone();
    if (rt::truthy(&v_pos) && rt::contains(&rt::g(n::G_MOTION_WORDS), &rt::index(&v_words, &rt::sub(&v_pos, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::lt(&rt::sub(&V::int(rt::len(&v_words)?), &v_pos)?, &V::Int(2))? || !rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_words, &rt::add(&v_pos, &V::Int(1))?)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!{ let mut r234 = false;
    'g234: for x235 in rt::iter(&rt::slice(&v_words, &rt::add(&v_pos, &V::Int(2))?, &rt::add(&v_pos, &V::Int(5))?, &V::None)?)? {
    let v_word = x235;
    if rt::contains(&rt::g(n::G_TIME_AFTER_A_PARTICLE), &v_word)? { r234 = true; break 'g234; }
    }
r234 }));
}
static SIG__particle_is_a_place: rt::Sig = rt::Sig { name: "_particle_is_a_place", params: &["words", "pos"], positional: 2, vararg: false, kwarg: false };

/// True when the particle at the character offset `at` is a place, not a feeling.
pub fn _a_direction(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_at = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_pos = V::Undef;
    v_words = V::list({ let mut l236: Vec<V> = Vec::new();
    for x237 in rt::iter(&rt::split(&rt::lower(&v_text)?)?)? {
    let v_word = x237;
    l236.push(rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?);
    }
l236 });
    v_pos = V::int(rt::len(&rt::split(&rt::lower(&rt::slice(&v_text, &V::None, &v_at, &V::None)?)?)?)?);
    return Ok({ let o238 = V::Bool(rt::lt(&v_pos, &V::int(rt::len(&v_words)?))?); if !rt::truthy(&o238) { o238 } else { self::_particle_is_a_place(&[v_words.clone(), v_pos.clone()])? } });
}
static SIG__a_direction: rt::Sig = rt::Sig { name: "_a_direction", params: &["text", "at"], positional: 2, vararg: false, kwarg: false };

/// True when the word before the state is a copula or a feeling verb, not a thing.
pub fn _copula_before(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_word = V::Undef;
    'l240: for x239 in rt::iter(&rt::b(B::reversed, &[rt::slice(&v_words, &V::None, &v_pos, &V::None)?], &[])?)? {
        v_word = x239;
        if rt::contains(&rt::g(n::G_COPULA), &v_word)? {
            return Ok(V::Bool(true));
        }
        if rt::contains(&rt::g(n::G_BEFORE_STATE), &v_word)? {
            continue 'l240;
        }
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__copula_before: rt::Sig = rt::Sig { name: "_copula_before", params: &["words", "pos"], positional: 2, vararg: false, kwarg: false };

/// True when the word here is a plain noun: "a new flat", "the flat".
pub fn _noun_reading(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_pos = a[1].clone();
    if (rt::truthy(&v_pos) && rt::contains(&rt::g(n::G_DEGREE), &rt::index(&v_words, &rt::sub(&v_pos, &V::Int(1))?)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r241 = false;
    'g241: for x242 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_pos, &V::Int(2))?], &[])?, &v_pos, &V::None)?)? {
    let v_word = x242;
    if rt::contains(&rt::g(n::G_DETERMINERS), &v_word)? { r241 = true; break 'g241; }
    }
r241 }));
}
static SIG__noun_reading: rt::Sig = rt::Sig { name: "_noun_reading", params: &["words", "pos"], positional: 2, vararg: false, kwarg: false };

/// "turn the heat down", "shut it down": a verb, a thing, then a particle.
pub fn _thing_turned_down(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_pos = a[1].clone();
    if (rt::lt(&v_pos, &V::Int(2))? || !rt::contains(&rt::g(n::G_DETERMINERS), &rt::index(&v_words, &rt::sub(&v_pos, &V::Int(2))?)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::eq(&v_pos, &V::Int(2)) || rt::contains(&rt::g(n::G_MANIPULATE), &rt::index(&v_words, &rt::sub(&v_pos, &V::Int(3))?)?)?)));
}
static SIG__thing_turned_down: rt::Sig = rt::Sig { name: "_thing_turned_down", params: &["words", "pos"], positional: 2, vararg: false, kwarg: false };

/// True when the word can be the one who has a feeling: "i", "my mum", "my son".
pub fn _is_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    return Ok(V::Bool((rt::contains(&rt::g(n::G_PERSON_SUBJECT), &v_word)? || rt::contains(&rt::g(n::G_PERSON_NOUNS), &v_word)? || rt::contains(&rt::g(n::G_MOOD_NOUNS), &v_word)? || rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_word)? || rt::contains(rt::k(K + 99), &v_word)?)));
}
static SIG__is_person: rt::Sig = rt::Sig { name: "_is_person", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the word at `at` is a thing that was named: "the soup", "my phone battery".
pub fn _names_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_at = a[1].clone();
    if rt::contains(&rt::g(n::G_EVENT_NOUNS), &rt::index(&v_words, &v_at)?)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r243 = false;
    'g243: for x244 in rt::iter(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(3))?], &[])?, &v_at, &V::None)?)? {
    let v_word = x244;
    if rt::contains(&rt::g(n::G_DETERMINERS), &v_word)? { r243 = true; break 'g243; }
    }
r243 }));
}
static SIG__names_a_thing: rt::Sig = rt::Sig { name: "_names_a_thing", params: &["words", "at"], positional: 2, vararg: false, kwarg: false };

/// True when the words up to `at` name a person rather than a thing: "my 5 year old".
pub fn _names_somebody_else(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_at = a[1].clone();
    return Ok(V::Bool((rt::eq_str(&rt::index(&v_words, &v_at)?, "old") && rt::contains(&rt::slice(&v_words, &rt::b(B::max, &[V::Int(0), rt::sub(&v_at, &V::Int(3))?], &[])?, &v_at, &V::None)?, rt::k(K + 100 /* year */))?)));
}
static SIG__names_somebody_else: rt::Sig = rt::Sig { name: "_names_somebody_else", params: &["words", "at"], positional: 2, vararg: false, kwarg: false };

/// "self", "other" or "thing": whose state the word at `pos` is, as far as this clause says.
///
/// `head` is where the state word starts when it is more than one word ("fed up"), so the
/// subject is looked for before the whole state and the rest is read after it.
pub fn _whose_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_pos = a[1].clone();
    let mut v_head = a[2].clone();
    let mut v_following = V::Undef;
    let mut v_subject_at = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_subject = V::Undef;
    let mut v_word = V::Undef;
    v_following = V::list({ let mut l245: Vec<V> = Vec::new();
    for x246 in rt::iter(&rt::slice(&v_words, &rt::add(&v_pos, &V::Int(1))?, &V::None, &V::None)?)? {
    let v_word = x246;
    l245.push(v_word.clone());
    }
l245 });
    v_subject_at = self::_last_subject_pos(&[rt::slice(&v_words, &V::None, &if rt::is_none(&v_head) { v_pos.clone() } else { v_head.clone() }, &V::None)?])?;
    if (!rt::is_none(&v_subject_at) && rt::contains(&rt::g(n::G_RELATIVE_SUBJECTS), &rt::index(&v_words, &v_subject_at)?)?) {
        v_earlier = self::_last_subject_pos(&[rt::slice(&v_words, &V::None, &v_subject_at, &V::None)?])?;
        if !rt::is_none(&v_earlier) {
            v_subject_at = v_earlier.clone();
        }
    }
    v_subject = if rt::is_none(&v_subject_at) { V::None } else { rt::index(&v_words, &v_subject_at)? };
    if (!rt::is_none(&v_subject) && rt::truthy(&self::_copula_before(&[v_words.clone(), v_pos.clone()])?)) {
        if (rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_subject)? || rt::truthy(&self::_names_somebody_else(&[v_words.clone(), v_subject_at.clone()])?)) {
            return Ok(rt::k(K + 102 /* other */).clone());
        }
        if rt::truthy(&self::_is_person(&[v_subject.clone()])?) {
            return Ok(rt::k(K + 103 /* self */).clone());
        }
        if rt::truthy(&self::_names_a_thing(&[v_words.clone(), v_subject_at.clone()])?) {
            return Ok(rt::k(K + 104 /* thing */).clone());
        }
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    if (rt::truthy(&v_following) && rt::contains(&rt::g(n::G_PERSON_PREPOSITIONS), &rt::index(&v_following, &V::Int(0))?)?) {
        if rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_subject)? {
            return Ok(rt::k(K + 102 /* other */).clone());
        }
        if (!rt::is_none(&v_subject) && !rt::truthy(&self::_is_person(&[v_subject.clone()])?)) {
            return Ok(rt::k(K + 104 /* thing */).clone());
        }
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    'l248: for x247 in rt::iter(&v_following)? {
        v_word = x247;
        if rt::contains(&rt::g(n::G_CONJUNCTIONS), &v_word)? {
            break 'l248;
        }
        if (rt::contains(&rt::g(n::G_BETWEEN_STATE_AND_NOUN), &v_word)? || rt::contains(&rt::g(n::G_TIME_FILLERS), &v_word)?) {
            continue 'l248;
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 97 /* ly */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
            continue 'l248;
        }
        if rt::contains(&rt::g(n::G_DETERMINERS), &v_word)? {
            continue 'l248;
        }
        if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* ing */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_word)?), &V::Int(4))?) {
            return Ok(rt::k(K + 103 /* self */).clone());
        }
        if rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_word)? {
            return Ok(rt::k(K + 102 /* other */).clone());
        }
        if (rt::contains(&rt::g(n::G_PERSON_NOUNS), &v_word)? || rt::contains(&rt::g(n::G_MOOD_NOUNS), &v_word)?) {
            return Ok(rt::k(K + 103 /* self */).clone());
        }
        return Ok(rt::k(K + 104 /* thing */).clone());
    }
    if rt::is_none(&v_subject) {
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    if rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_subject)? {
        return Ok(rt::k(K + 102 /* other */).clone());
    }
    if (rt::contains(&rt::g(n::G_PERSON_SUBJECT), &v_subject)? || rt::contains(&rt::g(n::G_PERSON_NOUNS), &v_subject)?) {
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    if rt::contains(&rt::g(n::G_MOOD_NOUNS), &v_subject)? {
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    if rt::contains(rt::k(K + 99), &v_subject)? {
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    if rt::truthy(&self::_names_a_thing(&[v_words.clone(), v_subject_at.clone()])?) {
        return Ok(rt::k(K + 104 /* thing */).clone());
    }
    return Ok(rt::k(K + 103 /* self */).clone());
}
static SIG__whose_state: rt::Sig = rt::Sig { name: "_whose_state", params: &["words", "pos", "head"], positional: 3, vararg: false, kwarg: false };

/// "self", "other" or None: whose state a tail after a state word carries over, if any.
///
/// `words` is what follows the state word ("and so am i", "me too", "and the kids too"). A tail
/// that names no person carries nothing: "so is the weather" is not somebody's state.
pub fn _echoed_state(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_carried = V::Undef;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(6))?) {
        return Ok(V::None);
    }
    v_carried = { let o253 = V::Bool((rt::eq_str(&rt::index(&v_words, &V::Int(0))?, "so") && rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_BE_FORMS), &rt::index(&v_words, &V::Int(1))?)?)); if rt::truthy(&o253) { o253 } else { { let o252 = V::Bool(rt::eq(&rt::slice(&v_words, &V::Int(-1), &V::None, &V::None)?, &V::list(vec![rt::k(K + 110 /* too */).clone()]))); if rt::truthy(&o252) { o252 } else { { let o251 = V::Bool(rt::eq(&rt::slice(&v_words, &V::Int(-2), &V::None, &V::None)?, &V::list(vec![rt::k(K + 108 /* as */).clone(), rt::k(K + 109 /* well */).clone()]))); if rt::truthy(&o251) { o251 } else { { let o250 = V::Bool(rt::eq(&rt::slice(&v_words, &V::Int(-1), &V::None, &V::None)?, &V::list(vec![rt::k(K + 107 /* also */).clone()]))); if rt::truthy(&o250) { o250 } else { { let o249 = V::Bool(rt::eq(&rt::slice(&v_words, &V::None, &V::Int(2), &V::None)?, &V::list(vec![rt::k(K + 105 /* same */).clone(), rt::k(K + 106 /* here */).clone()]))); if rt::truthy(&o249) { o249 } else { V::Bool((rt::eq(&V::int(rt::len(&v_words)?), &V::Int(2)) && rt::contains(&rt::g(n::G_PERSON_SUBJECT), &rt::index(&v_words, &V::Int(0))?)? && rt::contains(&rt::g(n::G_BE_FORMS), &rt::index(&v_words, &V::Int(1))?)?)) } } } } } } } } } };
    if !rt::truthy(&v_carried) {
        return Ok(V::None);
    }
    if rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 105 /* same */).clone(), rt::k(K + 106 /* here */).clone()]), V::list(vec![rt::k(K + 60 /* me */).clone(), rt::k(K + 110 /* too */).clone()]), V::list(vec![rt::k(K + 105 /* same */).clone(), rt::k(K + 105 /* same */).clone()])]), &rt::slice(&v_words, &V::None, &V::Int(2), &V::None)?)? {
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    if { let mut r254 = false;
    'g254: for x255 in rt::iter(&v_words)? {
    let v_word = x255;
    if rt::contains(&rt::g(n::G_PERSON_SUBJECT), &v_word)? { r254 = true; break 'g254; }
    }
r254 } {
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    if { let mut r256 = false;
    'g256: for x257 in rt::iter(&v_words)? {
    let v_word = x257;
    if rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_word)? { r256 = true; break 'g256; }
    }
r256 } {
        return Ok(rt::k(K + 102 /* other */).clone());
    }
    return Ok(V::None);
}
static SIG__echoed_state: rt::Sig = rt::Sig { name: "_echoed_state", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The owner an echo after the state word hands the same state to, or None.
///
/// The echo sits in the same clause as the state word more often than not ("my plant is sad and
/// so am i" is one clause), so it is read from the words after the state rather than from a
/// clause of its own.
pub fn _carried_over(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_state_at = a[1].clone();
    let mut v_tail = V::Undef;
    v_tail = if !rt::is_none(&v_state_at) { rt::slice(&v_words, &rt::add(&v_state_at, &V::Int(1))?, &V::None, &V::None)? } else { v_words.clone() };
    'l258: loop {
        if !(rt::truthy(&v_tail) && rt::contains(&rt::g(n::G_CONJUNCTIONS), &rt::index(&v_tail, &V::Int(0))?)?) { break 'l258; }
        v_tail = rt::slice(&v_tail, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(self::_echoed_state(&[v_tail.clone()])?);
}
static SIG__carried_over: rt::Sig = rt::Sig { name: "_carried_over", params: &["words", "state_at"], positional: 2, vararg: false, kwarg: false };

/// "self", "other", "thing" or None: whose state the line names, if it names one.
pub fn _state_owner(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_owner = V::Undef;
    let mut v_carried = V::Undef;
    let mut v_clause = V::Undef;
    let mut v_words = V::Undef;
    let mut v_echo = V::Undef;
    let mut v_state_at = V::Undef;
    let mut v_pos = V::Undef;
    let mut v_word = V::Undef;
    let mut v_head = V::Undef;
    let mut v_whose = V::Undef;
    v_owner = V::None;
    v_carried = V::None;
    if rt::truthy(&self::_works_on_the_speaker(&[rt::join(rt::k(K + 1 /*   */), { let mut l259: Vec<V> = Vec::new();
    for x260 in rt::iter(&v_clauses)? {
    let v_clause = x260;
    l259.push(if rt::isa(&v_clause, &[B::list, B::tuple]) { rt::join(rt::k(K + 1 /*   */), { let mut l261: Vec<V> = Vec::new();
    for x262 in rt::iter(&v_clause)? {
    let v_word = x262;
    l261.push(rt::str(&v_word));
    }
l261 })? } else { rt::str(&v_clause) });
    }
l259 })?])?) {
        return Ok(rt::k(K + 103 /* self */).clone());
    }
    'l264: for x263 in rt::iter(&v_clauses)? {
        v_clause = x263;
        v_words = self::_without_mood_tail(&[v_clause.clone()])?;
        if (!rt::is_none(&v_owner) && !{ let mut r265 = false;
        'g265: for x266 in rt::iter(&v_words)? {
        let v_word = x266;
        if rt::contains(&rt::g(n::G_STATE_WORDS), &v_word)? { r265 = true; break 'g265; }
        }
r265 }) {
            v_echo = self::_echoed_state(&[v_words.clone()])?;
            if rt::eq_str(&v_echo, "self") {
                return Ok(rt::k(K + 103 /* self */).clone());
            }
            if rt::truthy(&v_echo) {
                v_owner = v_echo.clone();
            }
        }
        v_state_at = V::None;
        'l268: for x267 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
            let w269 = x267;
            let u269 = rt::unpack(&w269, 2)?;
            v_pos = u269[0].clone();
            v_word = u269[1].clone();
            if !rt::contains(&rt::g(n::G_STATE_WORDS), &v_word)? {
                continue 'l268;
            }
            v_state_at = v_pos.clone();
            if (rt::contains(&rt::g(n::G_NOUN_STATES), &v_word)? && rt::truthy(&self::_noun_reading(&[v_words.clone(), v_pos.clone()])?)) {
                continue 'l268;
            }
            if rt::contains(&rt::g(n::G_PARTICLE_STATES), &v_word)? {
                if rt::truthy(&self::_thing_turned_down(&[v_words.clone(), v_pos.clone()])?) {
                    v_owner = rt::k(K + 104 /* thing */).clone();
                    continue 'l268;
                }
                if !rt::truthy(&self::_copula_before(&[v_words.clone(), v_pos.clone()])?) {
                    continue 'l268;
                }
            }
            if (rt::contains(&rt::g(n::G_COPULA_STATES), &v_word)? && (rt::eq(&v_pos, &V::Int(0)) || !rt::truthy(&self::_copula_before(&[v_words.clone(), v_pos.clone()])?))) {
                continue 'l268;
            }
            v_head = V::None;
            if rt::eq_str(&v_word, "fed") {
                if !rt::contains(&rt::slice(&v_words, &rt::add(&v_pos, &V::Int(1))?, &rt::add(&v_pos, &V::Int(2))?, &V::None)?, rt::k(K + 113 /* up */))? {
                    continue 'l268;
                }
                let p270_0 = v_pos.clone();
                let p270_1 = rt::add(&v_pos, &V::Int(1))?;
                v_head = p270_0;
                v_pos = p270_1;
            }
            v_whose = self::_whose_state(&[v_words.clone(), v_pos.clone(), v_head.clone()])?;
            if (rt::is_none(&v_whose) && rt::contains(&rt::bit_or(&rt::g(n::G_PERSON_SUBJECT), &rt::g(n::G_PERSON_NOUNS))?, &v_carried)?) {
                v_whose = rt::k(K + 103 /* self */).clone();
            }
            if rt::eq_str(&v_whose, "self") {
                return Ok(rt::k(K + 103 /* self */).clone());
            }
            if rt::truthy(&v_whose) {
                v_owner = v_whose.clone();
            }
        }
        if !rt::is_none(&v_owner) {
            v_echo = self::_carried_over(&[v_words.clone(), v_state_at.clone()])?;
            if rt::eq_str(&v_echo, "self") {
                return Ok(rt::k(K + 103 /* self */).clone());
            }
            if rt::truthy(&v_echo) {
                v_owner = v_echo.clone();
            }
        }
        v_carried = { let o271 = self::_last_subject(&[v_words.clone()])?; if rt::truthy(&o271) { o271 } else { v_carried.clone() } };
    }
    return Ok(v_owner.clone());
}
static SIG__state_owner: rt::Sig = rt::Sig { name: "_state_owner", params: &["clauses"], positional: 1, vararg: false, kwarg: false };

/// True when the state word ending at `end` is followed by "on/in/of" and a thing.
///
/// "im low on milk", "we are low on petrol", "im low in iron": the state is a shortage of the
/// thing, so it is not the person's mood. The person who has run out of milk is not having a
/// low day, and neither is a car that is low on petrol.
pub fn _about_a_supply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_end = a[1].clone();
    let mut v_rest = V::Undef;
    let mut v_thing = V::Undef;
    v_rest = V::list({ let mut l272: Vec<V> = Vec::new();
    for x273 in rt::iter(&rt::split(&rt::slice(&v_text, &v_end, &V::None, &V::None)?)?)? {
    let v_word = x273;
    l272.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
    }
l272 });
    if (rt::lt(&V::int(rt::len(&v_rest)?), &V::Int(2))? || !rt::contains(&rt::g(n::G_SUPPLY_PREPOSITIONS), &rt::index(&v_rest, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    v_thing = rt::index(&v_rest, &V::Int(1))?;
    return Ok(V::Bool((!rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_thing)? && !rt::contains(&rt::g(n::G_PERSON_NOUNS), &v_thing)? && !rt::contains(&rt::g(n::G_PERSON_SUBJECT), &v_thing)?)));
}
static SIG__about_a_supply: rt::Sig = rt::Sig { name: "_about_a_supply", params: &["text", "end"], positional: 2, vararg: false, kwarg: false };

/// The thing the line says has run out, or None when nothing has.
///
/// `_about_a_supply` already keeps a mood word off "im low on milk", but leaving the line with
/// no mood in it is not enough: the composer's own feeling cue ("im low") matched anyway and
/// the person who was out of milk got the condolence for a low day. Naming the thing here means
/// every module reads a shortage of milk instead of a mood, once, for every turn.
pub fn shortage_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_out = V::Undef;
    v_words = V::list({ let mut l274: Vec<V> = Vec::new();
    for x275 in rt::iter(&rt::split(&v_text)?)? {
    let v_word = x275;
    l274.push(rt::lower(&rt::method(&v_word, "strip", &[rt::k(K + 18 /* .,!?;:-|\"' */).clone()], &[])?)?);
    }
l274 });
    'l277: for x276 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w278 = x276;
        let u278 = rt::unpack(&w278, 2)?;
        v_at = u278[0].clone();
        v_word = u278[1].clone();
        if (!rt::contains(&rt::g(n::G_SUPPLY_WORDS), &v_word)? || rt::ge(&rt::add(&v_at, &V::Int(2))?, &V::int(rt::len(&v_words)?))?) {
            continue 'l277;
        }
        if !rt::contains(&rt::g(n::G_SUPPLY_PREPOSITIONS), &rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)?)? {
            continue 'l277;
        }
        v_thing = rt::index(&v_words, &rt::add(&v_at, &V::Int(2))?)?;
        if (rt::contains(&rt::g(n::G_DETERMINERS), &v_thing)? || rt::contains(&rt::g(n::G_OWN_RESERVES), &v_thing)? || rt::contains(&rt::g(n::G_OTHER_PEOPLE), &v_thing)?) {
            continue 'l277;
        }
        if (rt::contains(&rt::g(n::G_PERSON_NOUNS), &v_thing)? || rt::contains(&rt::g(n::G_PERSON_SUBJECT), &v_thing)?) {
            continue 'l277;
        }
        return Ok(v_thing.clone());
    }
    v_out = rt::b(B::re_search, &[rt::k(K + 114 /* \\b(?:run|ran|running) out of ([a-z]+) */).clone(), v_text.clone()], &[])?;
    if (rt::truthy(&v_out) && !rt::contains(&rt::g(n::G_OWN_RESERVES), &rt::method(&v_out, "group", &[V::Int(1)], &[])?)? && !rt::contains(&rt::g(n::G_DETERMINERS), &rt::method(&v_out, "group", &[V::Int(1)], &[])?)?) {
        return Ok(rt::method(&v_out, "group", &[V::Int(1)], &[])?);
    }
    return Ok(V::None);
}
static SIG_shortage_of: rt::Sig = rt::Sig { name: "shortage_of", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks how long the bot itself has been going.
///
/// "how long have you been going", "how long have you been around", "how long have you been
/// talking to people": the answer is the bot's own and there is nothing in the world to measure
/// or look up, so the line is about the bot. A word of the world after the ask ("how long have
/// you been cooking that stew") leaves the line to the topic it names.
pub fn _how_long_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_ITSELF_LONG), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::sub(&rt::b(B::set, &[rt::split(&rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?, &rt::g(n::G_ITSELF_LIFE))?)));
}
static SIG__how_long_itself: rt::Sig = rt::Sig { name: "_how_long_itself", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks when the bot itself started.
///
/// "when did you start", "when were you built", "how long ago did you start": the answer is the
/// bot's own (nothing came before this chat), so the line is about the bot and the knowledge
/// base has nothing to look up.
pub fn _when_itself(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_ITSELF_WHEN), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&rt::sub(&rt::b(B::set, &[rt::split(&rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?], &[])?, &rt::g(n::G_ITSELF_WHEN_TAIL))?)));
}
static SIG__when_itself: rt::Sig = rt::Sig { name: "_when_itself", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line counts something of the bot's own life rather than working a sum out.
///
/// "how many people have you talked to" is a question about the bot, and read as a number it
/// reached the maths entry and answered a stranger with a porridge recipe. The line has to
/// open on "how many/much", count a thing the bot's doings happen to (people, conversations,
/// questions), say "you", and name one of those doings.
pub fn _counts_its_own_doings(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_rest = V::Undef;
    v_words = rt::b(B::list, &[v_norm.clone()], &[])?;
    v_at = V::Int(0);
    'l279: loop {
        if !(rt::lt(&v_at, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::g(n::G_COUNT_OPENERS), &rt::index(&v_words, &v_at)?)?) { break 'l279; }
        let z280 = V::Int(1);
        rt::iadd(&mut v_at, &z280)?;
    }
    if !rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 115 /* how */).clone(), rt::k(K + 116 /* many */).clone()]), V::list(vec![rt::k(K + 115 /* how */).clone(), rt::k(K + 117 /* much */).clone()])]), &rt::slice(&v_words, &v_at, &rt::add(&v_at, &V::Int(2))?, &V::None)?)? {
        return Ok(V::Bool(false));
    }
    v_rest = rt::slice(&v_words, &rt::add(&v_at, &V::Int(2))?, &V::None, &V::None)?;
    if (!rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_BOT_COUNTED))? || !rt::meets(&rt::const_set(rt::k(K + 118), true), &rt::b(B::set, &[v_rest.clone()], &[])?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r281 = false;
    'g281: for x282 in rt::iter(&rt::b(B::enumerate, &[v_rest.clone()], &[])?)? {
    let u283 = rt::unpack(&x282, 2)?;
    let v_i = u283[0].clone();
    let v_w = u283[1].clone();
    if !(rt::contains(&rt::g(n::G_BOT_DOINGS), &v_w)? || (rt::contains(&rt::g(n::G_BOT_HAVE), &v_w)? && rt::truthy(&self::_a_count_of_chats(&[v_rest.clone()])?))) { continue; }
    if rt::truthy(&self::_the_doer_is_the_bot(&[v_rest.clone(), v_i.clone()])?) { r281 = true; break 'g281; }
    }
r281 }));
}
static SIG__counts_its_own_doings: rt::Sig = rt::Sig { name: "_counts_its_own_doings", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when what the line counts is the chat itself ("how many chats did you have today").
pub fn _a_count_of_chats(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_BOT_CHATS))?));
}
static SIG__a_count_of_chats: rt::Sig = rt::Sig { name: "_a_count_of_chats", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// Whether the doing at `doing` is the bot's own, or nobody-in-particular's.
///
/// "how many people have you talked to" is the bot talking, and "how many questions do people
/// ask you" is the bot being asked: both count the bot's day. "how many questions does the
/// doctor ask you" is the doctor asking, and the only person it is about is the one typing, so
/// the memory answer would be a reply to a question nobody asked. Walking back over the
/// auxiliaries and the adverbs lands on the doer, and the doer has to be the bot or a word that
/// names nobody in particular.
pub fn _the_doer_is_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_doing = a[1].clone();
    let mut v_at = V::Undef;
    v_at = rt::sub(&v_doing, &V::Int(1))?;
    'l284: loop {
        if !(rt::ge(&v_at, &V::Int(0))? && (rt::contains(&rt::g(n::G_COUNT_FILLERS), &rt::index(&v_rest, &v_at)?)? || rt::truthy(&rt::method(&rt::index(&v_rest, &v_at)?, "endswith", &[rt::k(K + 97 /* ly */).clone()], &[])?))) { break 'l284; }
        let z285 = V::Int(1);
        rt::isub(&mut v_at, &z285)?;
    }
    return Ok(V::Bool((rt::ge(&v_at, &V::Int(0))? && rt::contains(&rt::g(n::G_BOT_DOERS), &rt::index(&v_rest, &v_at)?)?)));
}
static SIG__the_doer_is_the_bot: rt::Sig = rt::Sig { name: "_the_doer_is_the_bot", params: &["rest", "doing"], positional: 2, vararg: false, kwarg: false };

/// True for "have you ever ..." put to the bot about a life it has not had.
///
/// "have you ever had a day like that", "have you ever been in love", "were you ever ill": the
/// thing asked about is the bot's own experience, and a program has none, so the honest answer
/// is that nothing like that has happened to it. All three went to the search hedge, which asked
/// the person to go and look it up as though they had asked about the world.
///
/// What keeps this from taking turns it should not answer is the vocabulary, the same way the
/// other asks about the bot's life are held: every word after the ask has to be a word of a life
/// (been, had, felt, ill, love, a day) or a word that says nothing on its own. A line that names
/// a thing of the world is a question about that thing and keeps its own answer - "have you ever
/// eaten a jacket potato" is the potato recipe, "have you ever seen a double yolk egg" is the egg
/// card, "have you ever heard of truffle oil" is a knowledge ask. A problem of theirs in the same
/// breath is theirs too ("have you ever seen my boiler do this").
pub fn _asks_about_its_experience(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_words = rt::b(B::list, &[v_norm.clone()], &[])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    v_match = rt::method(&rt::g(n::G_EXPERIENCE_ASK), "match", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::split(&rt::slice(&v_said, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    if !rt::truthy(&v_rest) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_THEIR_PROBLEM))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r286 = true;
    'g286: for x287 in rt::iter(&v_rest)? {
    let v_word = x287;
    if !(rt::contains(&rt::g(n::G_EXPERIENCE_WORDS), &v_word)? || rt::contains(&rt::g(n::G_BOT_LIFE), &v_word)? || rt::contains(&rt::g(n::G_BOT_LIFE_FILLER), &v_word)?) { r286 = false; break 'g286; }
    }
r286 }));
}
static SIG__asks_about_its_experience: rt::Sig = rt::Sig { name: "_asks_about_its_experience", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about the bot's own life and names nothing of the world.
///
/// "do you have kids", "have you got a pet", "what's your job", "do you get paid": the subject
/// is the bot and the thing asked about is one a program does not have, so there is nothing in
/// the world to look up and a search hedge is no answer. Every word has to be a thing of that
/// kind, so a line that names anything else is left alone.
pub fn _asks_about_its_own_life(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_match = V::Undef;
    let mut v_rest = V::Undef;
    v_words = rt::b(B::list, &[v_norm.clone()], &[])?;
    if (!rt::truthy(&v_words) || !rt::meets(&rt::const_set(rt::k(K + 119), true), &rt::b(B::set, &[v_words.clone()], &[])?)?) {
        return Ok(V::Bool(false));
    }
    v_match = rt::method(&rt::g(n::G_BOT_LIFE_ASK), "match", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::Bool(false));
    }
    v_rest = rt::split(&rt::slice(&rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?)?;
    if (!rt::truthy(&v_rest) || rt::truthy(&rt::sub(&rt::sub(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_BOT_LIFE))?, &rt::g(n::G_BOT_LIFE_FILLER))?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_BOT_LIFE))?));
}
static SIG__asks_about_its_own_life: rt::Sig = rt::Sig { name: "_asks_about_its_own_life", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the "not" at this position is the bot's own negative, not a clause's.
///
/// Three places it stands at: right after the bot ("youre not chatgpt", "are you not real",
/// "you not being real is fine"), right before it because a contraction carries the not in
/// front of the subject ("cant you sleep", "didnt you understand me"), and after a subject
/// that came first ("you cant sleep" is "you can not sleep"). The last one is only read that
/// way when nothing opens a clause of the line's own in front of it, because "what do you do
/// when you cant sleep" is a question about the night and the bot in it is the person.
pub fn _the_bots_own_not(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_i = a[1].clone();
    if (rt::lt(&rt::add(&v_i, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::g(n::G_NOT_BEFORE_THE_BOT), &rt::index(&v_norm, &rt::add(&v_i, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::ge(&v_i, &V::Int(1))? && rt::contains(&rt::g(n::G_NOT_AFTER_THE_BOT), &rt::index(&v_norm, &rt::sub(&v_i, &V::Int(1))?)?)?) {
        return Ok(V::Bool(true));
    }
    if (rt::ge(&v_i, &V::Int(2))? && rt::contains(&rt::g(n::G_NOT_BEFORE_THE_BOT), &rt::index(&v_norm, &rt::sub(&v_i, &V::Int(2))?)?)? && rt::contains(&rt::g(n::G_NOT_AUX), &rt::index(&v_norm, &rt::sub(&v_i, &V::Int(1))?)?)? && (rt::lt(&v_i, &V::Int(3))? || !rt::contains(&rt::g(n::G_CLAUSE_OPENERS), &rt::index(&v_norm, &rt::sub(&v_i, &V::Int(3))?)?)?)) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool(false));
}
static SIG__the_bots_own_not: rt::Sig = rt::Sig { name: "_the_bots_own_not", params: &["norm", "i"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks for something the person themselves said.
pub fn _recalls_their_own_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G__I_SAID_IT), "match", &[rt::join(rt::k(K + 1 /*   */), { let mut l288: Vec<V> = Vec::new();
    for x289 in rt::iter(&v_norm)? {
    let v_word = x289;
    if !rt::truthy(&v_word) { continue; }
    l288.push(rt::str(&v_word));
    }
l288 })?], &[])?)));
}
static SIG__recalls_their_own_line: rt::Sig = rt::Sig { name: "_recalls_their_own_line", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is a question about the bot and names nothing else.
///
/// "do you have hobbies", "who made you", "what should i call you" qualify. "how do you spell
/// necessary" and "what can you do with leftover rice" do not, because a word outside the
/// bot's own vocabulary is in the line, so the topic keeps them.
pub fn _self_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_left = V::Undef;
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if (!rt::truthy(&v_words) || !rt::meets(&v_words, &rt::const_set(rt::k(K + 120), true))?) {
        return Ok(V::Bool(false));
    }
    if !rt::meets(&v_words, &rt::g(n::G_SELF_ASK))? {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_a_person_they_like(&[v_norm.clone()])?) || rt::truthy(&self::_a_thing_they_own(&[v_norm.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&v_norm) && rt::contains(&rt::g(n::G_JOIN_OPENERS), &rt::index(&v_norm, &V::Int(0))?)? && rt::meets(&v_words, &rt::g(n::G_MAKER_WORDS))?) {
        return Ok(V::Bool(false));
    }
    if { let mut r290 = false;
    'g290: for x291 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_norm)?), &V::Int(1))?], &[])?)? {
    let v_i = x291;
    if (rt::contains(&rt::g(n::G_POSSESSIVE_WORDS), &rt::index(&v_norm, &v_i)?)? && rt::contains(&rt::g(n::G_A_PERSON_AFTER_A_POSSESSIVE), &rt::index(&v_norm, &rt::add(&v_i, &V::Int(1))?)?)?) { r290 = true; break 'g290; }
    }
r290 } {
        return Ok(V::Bool(false));
    }
    if { let mut r292 = false;
    'g292: for x293 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_norm)?), &V::Int(1))?], &[])?)? {
    let v_i = x293;
    if (rt::contains(&rt::g(n::G_LEARNING_WORDS), &rt::index(&v_norm, &v_i)?)? && rt::eq_str(&rt::index(&v_norm, &rt::add(&v_i, &V::Int(1))?)?, "from")) { r292 = true; break 'g292; }
    }
r292 } {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_A_HAVING))? && rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_CHILD_NOUNS))?) {
        return Ok(V::Bool(false));
    }
    v_left = rt::sub(&rt::sub(&rt::sub(&v_words, &rt::g(n::G_SELF_WORDS))?, &rt::g(n::G_SELF_FILLER))?, &rt::const_set(rt::k(K + 120), true))?;
    if rt::contains(&v_words, rt::k(K + 122 /* not */))? {
        if { let mut r294 = false;
        'g294: for x295 in rt::iter(&rt::b(B::range, &[V::Int(1), V::int(rt::len(&v_norm)?)], &[])?)? {
        let v_i = x295;
        if (rt::eq_str(&rt::index(&v_norm, &v_i)?, "not") && !rt::truthy(&self::_the_bots_own_not(&[v_norm.clone(), v_i.clone()])?)) { r294 = true; break 'g294; }
        }
r294 } {
            return Ok(V::Bool(false));
        }
        v_left = rt::sub(&v_left, &rt::const_set(rt::k(K + 123), false))?;
    }
    return Ok(V::Bool(!rt::truthy(&v_left)));
}
static SIG__self_ask: rt::Sig = rt::Sig { name: "_self_ask", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line asks about the bot itself, not about something it was asked to do.
pub fn _about_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = a[1].clone();
    let mut v_norm = a[2].clone();
    return Ok(V::Bool(!rt::is_none(&self::_about_bot_kind(&[v_text.clone(), v_words.clone(), v_norm.clone()])?)));
}
static SIG__about_bot: rt::Sig = rt::Sig { name: "_about_bot", params: &["text", "words", "norm"], positional: 3, vararg: false, kwarg: false };

/// True for a yes/no ask that names an assistant product: "are you claude".
///
/// "are you claude" asks whether there is a model under this, which is the "model" kind and not
/// the "identity" one, so the answer that says there is no model keeps the turn. The same words
/// as a statement ("so youre claude") say what the bot is, not what it is made of.
pub fn _asks_if_the_bot_is_a_product(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_tail = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_norm)?), &V::Int(2))? || rt::gt(&V::int(rt::len(&v_norm)?), &rt::g(n::G_PRODUCT_ASK_WORDS))? || !rt::contains(rt::k(K + 124), &rt::index(&v_norm, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_ROBOT_WORDS))? {
        return Ok(V::Bool(false));
    }
    v_tail = rt::b(B::list, &[v_norm.clone()], &[])?;
    'l296: loop {
        if !(rt::truthy(&v_tail) && rt::contains(&rt::g(n::G_PRODUCT_ASK_TAIL), &rt::index(&v_tail, &V::Int(-1))?)?) { break 'l296; }
        let _ = rt::method(&v_tail, "pop", &[], &[])?;
    }
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_tail)?), &V::Int(1))? && rt::contains(&rt::g(n::G_ASSISTANT_NAMES), &rt::index(&v_tail, &V::Int(-1))?)?)));
}
static SIG__asks_if_the_bot_is_a_product: rt::Sig = rt::Sig { name: "_asks_if_the_bot_is_a_product", params: &["norm"], positional: 1, vararg: false, kwarg: false };

pub fn _starts_with(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_phrases = a[1].clone();
    let mut v_bare = V::Undef;
    v_bare = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    return Ok(V::Bool({ let mut r297 = false;
    'g297: for x298 in rt::iter(&v_phrases)? {
    let v_p = x298;
    if (rt::eq(&v_bare, &v_p) || rt::truthy(&rt::method(&v_bare, "startswith", &[rt::add(&v_p, rt::k(K + 1 /*   */))?], &[])?)) { r297 = true; break 'g297; }
    }
r297 }));
}
static SIG__starts_with: rt::Sig = rt::Sig { name: "_starts_with", params: &["words", "phrases"], positional: 2, vararg: false, kwarg: false };

/// This line with one interjection taken off the front, or the line itself.
pub fn without_filler(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    if (rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(1))? && rt::contains(&rt::g(n::G_BEFORE_COURTESY), &rt::index(&v_norm, &V::Int(0))?)?) {
        return Ok(rt::slice(&v_norm, &V::Int(1), &V::None, &V::None)?);
    }
    return Ok(v_norm.clone());
}
static SIG_without_filler: rt::Sig = rt::Sig { name: "without_filler", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the courtesy word is the first half of a thing's name: "thank you card".
pub fn _a_thing_named_after_the_courtesy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_rest = V::Undef;
    v_rest = self::_after_thanks(&[v_norm.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_rest) && rt::contains(&rt::g(n::G_COURTESY_THING), &rt::index(&v_rest, &V::Int(0))?)?)));
}
static SIG__a_thing_named_after_the_courtesy: rt::Sig = rt::Sig { name: "_a_thing_named_after_the_courtesy", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The words left when a leading "thanks" is taken off, or None if it is not there.
pub fn _after_thanks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    'l300: for x299 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_THANKS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_phrase = x299;
        v_words = rt::split(&v_phrase)?;
        if rt::eq(&rt::slice(&v_norm, &V::None, &V::int(rt::len(&v_words)?), &V::None)?, &v_words) {
            v_rest = rt::slice(&v_norm, &V::int(rt::len(&v_words)?), &V::None, &V::None)?;
            if (rt::truthy(&rt::slice(&v_rest, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_COURTESY_THING), &rt::index(&v_rest, &V::Int(0))?)?) {
                return Ok(V::None);
            }
            return Ok(v_rest.clone());
        }
    }
    return Ok(V::None);
}
static SIG__after_thanks: rt::Sig = rt::Sig { name: "_after_thanks", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The words a line goes on with after a leading "thanks", or None if it starts with one.
///
/// A thank-you is often a wrapper round a line that still needs an answer ("thanks, my boss
/// is a nightmare"), and the caller needs to see the line inside it.
pub fn the_line_after_a_courtesy(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(self::_after_thanks(&[self::without_filler(&[v_norm.clone()])?])?);
}
static SIG_the_line_after_a_courtesy: rt::Sig = rt::Sig { name: "the_line_after_a_courtesy", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// Did the rest of the line say somebody fell, rather than found or forgot something?
pub fn _a_fall(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    'l302: for x301 in rt::iter(&rt::b(B::enumerate, &[v_rest.clone()], &[])?)? {
        let w303 = x301;
        let u303 = rt::unpack(&w303, 2)?;
        v_index = u303[0].clone();
        v_word = u303[1].clone();
        if (rt::contains(&rt::g(n::G_FALL), &v_word)? || rt::truthy(&rt::method(&v_word, "startswith", &[rt::k(K + 125 /* collaps */).clone()], &[])?)) {
            return Ok(V::Bool(true));
        }
        if rt::eq_str(&v_word, "fell") {
            v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_rest)?))? { rt::index(&v_rest, &rt::add(&v_index, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
            if !rt::contains(rt::k(K + 127), &v_after)? {
                return Ok(V::Bool(true));
            }
            continue 'l302;
        }
        if rt::contains(rt::k(K + 128), &v_word)? {
            v_after = rt::slice(&v_rest, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(7))?, &V::None)?;
            if (rt::truthy(&rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_SLIPPED_FROM), &rt::index(&v_after, &V::Int(0))?)?) {
                continue 'l302;
            }
            if rt::truthy(&V::list({ let mut l304: Vec<V> = Vec::new();
            for x305 in rt::iter(&v_after)? {
            let v_one = x305;
            if !rt::contains(&rt::g(n::G_FOUND), &v_one)? { continue; }
            l304.push(v_one.clone());
            }
l304 })) {
                continue 'l302;
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_fall: rt::Sig = rt::Sig { name: "_a_fall", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// The words left when a leading greeting is taken off, or None if there is not one.
pub fn _after_greeting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    'l307: for x306 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_GREETINGS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_phrase = x306;
        v_words = rt::split(&v_phrase)?;
        if rt::eq(&rt::slice(&v_norm, &V::None, &V::int(rt::len(&v_words)?), &V::None)?, &v_words) {
            return Ok(rt::slice(&v_norm, &V::int(rt::len(&v_words)?), &V::None, &V::None)?);
        }
    }
    return Ok(V::None);
}
static SIG__after_greeting: rt::Sig = rt::Sig { name: "_after_greeting", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The words a line says after a leading hello, or None when it opens with none.
///
/// For the readers that answer what a line says rather than how it opens: "hi, I'm
/// vegetarian" says the diet and the hello only opens it, and a module that can answer the
/// diet needs the rest of the words.
pub fn after_greeting(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(self::_after_greeting(&[rt::b(B::list, &[{ let o308 = v_norm.clone(); if rt::truthy(&o308) { o308 } else { V::list(vec![]) } }], &[])?])?);
}
static SIG_after_greeting: rt::Sig = rt::Sig { name: "after_greeting", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The words left when a leading farewell is taken off, or None if there is not one.
pub fn _after_farewell(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    'l310: for x309 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_FAREWELLS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_phrase = x309;
        v_words = rt::split(&v_phrase)?;
        if rt::eq(&rt::slice(&v_norm, &V::None, &V::int(rt::len(&v_words)?), &V::None)?, &v_words) {
            return Ok(rt::slice(&v_norm, &V::int(rt::len(&v_words)?), &V::None, &V::None)?);
        }
    }
    return Ok(V::None);
}
static SIG__after_farewell: rt::Sig = rt::Sig { name: "_after_farewell", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a goodbye, not a goodbye wrapped round something to answer.
///
/// A farewell word is an ordinary word in its own right - "night" is when the baby wakes,
/// "later" is when something happens, "care" is what a nurse gives - so the goodbye has to be
/// the whole line. "night night", "good night all" and "see you tomorrow" are goodbyes; "night
/// feeds are killing me", "night shift this week", "good night routine for a baby" and "take
/// care of your mum" are lines about something, and the answer belongs to what they say.
pub fn farewell_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_left = V::Undef;
    v_rest = self::_after_farewell(&[v_norm.clone()])?;
    if rt::is_none(&v_rest) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_NEEDS_ANSWER))? {
        return Ok(V::Bool(false));
    }
    v_left = V::list({ let mut l311: Vec<V> = Vec::new();
    for x312 in rt::iter(&v_rest)? {
    let v_word = x312;
    if !!rt::contains(&rt::g(n::G__WISH_WORDS), &v_word)? { continue; }
    l311.push(v_word.clone());
    }
l311 });
    if (rt::lt(&V::int(rt::len(&v_left)?), &V::int(rt::len(&v_rest)?))? && { let mut r313 = true;
    'g313: for x314 in rt::iter(&v_left)? {
    let v_word = x314;
    if !(rt::contains(&rt::g(n::G_FAREWELL_TAIL), &v_word)? || rt::contains(&rt::g(n::G_POLITE), &v_word)?) { r313 = false; break 'g313; }
    }
r313 }) {
        return Ok(V::Bool(true));
    }
    if (rt::truthy(&v_rest) && rt::contains(&rt::g(n::G__THANKS_WORDS), &rt::index(&v_rest, &V::Int(0))?)?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r315 = true;
    'g315: for x316 in rt::iter(&v_rest)? {
    let v_word = x316;
    if !(rt::contains(&rt::g(n::G_FAREWELL_TAIL), &v_word)? || rt::contains(&rt::g(n::G_POLITE), &v_word)? || rt::contains(&rt::g(n::G__SAID_ON_ITS_OWN), &v_word)? || rt::contains(&rt::g(n::G_TERMS_OF_ADDRESS), &v_word)?) { r315 = false; break 'g315; }
    }
r315 }));
}
static SIG_farewell_only: rt::Sig = rt::Sig { name: "farewell_only", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line is a hello, not a hello wrapped round something to answer.
///
/// "hi", "morning all" and "hey, quick question" are greetings, and so is "hi, I'm Sam",
/// which gives a name and nothing else. "hi, my boiler is leaking" is a report: the rest of
/// the line decides the kind, because a hello-shaped answer to a leaking boiler is useless.
pub fn greeting_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_rest = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_tail = V::Undef;
    v_rest = self::_after_greeting(&[v_norm.clone()])?;
    if rt::is_none(&v_rest) {
        return Ok(V::Bool(false));
    }
    if { let mut r317 = true;
    'g317: for x318 in rt::iter(&v_rest)? {
    let v_word = x318;
    if !(rt::contains(&rt::g(n::G_GREETING_TAIL), &v_word)? || rt::contains(&rt::g(n::G_POLITE), &v_word)?) { r317 = false; break 'g317; }
    }
r317 } {
        return Ok(V::Bool(true));
    }
    if (rt::le(&V::int(rt::len(&v_rest)?), &V::Int(2))? && !rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_NEEDS_ANSWER))? && !rt::truthy(&self::_says_what_they_are(&[v_rest.clone()])?)) {
        return Ok(V::Bool(true));
    }
    'l320: for x319 in rt::iter(&rt::g(n::G_INTRODUCES))? {
        v_lead = x319;
        if !rt::eq(&rt::b(B::tuple, &[rt::slice(&v_rest, &V::None, &V::int(rt::len(&v_lead)?), &V::None)?], &[])?, &v_lead) {
            continue 'l320;
        }
        v_tail = V::list({ let mut l321: Vec<V> = Vec::new();
        for x322 in rt::iter(&rt::slice(&v_rest, &V::int(rt::len(&v_lead)?), &V::None, &V::None)?)? {
        let v_word = x322;
        if !!rt::contains(&rt::g(n::G_NAMING_WORDS), &v_word)? { continue; }
        l321.push(v_word.clone());
        }
l321 });
        if !{ let c323_0 = V::Int(1); let c323_1 = V::int(rt::len(&v_tail)?); rt::le(&c323_0, &c323_1)? && { let c323_2 = V::Int(2); rt::le(&c323_1, &c323_2)? } } {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool({ let mut r324 = true;
        'g324: for x325 in rt::iter(&v_tail)? {
        let v_word = x325;
        if !rt::truthy(&self::_a_name(&[v_word.clone()])?) { r324 = false; break 'g324; }
        }
r324 }));
    }
    return Ok(V::Bool(false));
}
static SIG_greeting_only: rt::Sig = rt::Sig { name: "greeting_only", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// Whether the words after a hello say what the person is, has or does.
///
/// A hello with a name after it is a greeting ("hi, I'm Sam"), and the same hello with a fact
/// after it is a person telling you the fact ("hi, I'm vegetarian", "hi, im diabetic"): the
/// words are the whole of the line in the second, and the hello is only how it opens. Which
/// one it is, is the fact store's reading (`facts.about_themselves`) - the only reading that
/// can tell a name from a fact about the person - and it is the same question the store asks
/// before it says the fact back (`bot/memory/ack.py`). Imported here because the fact store
/// reads this module.
pub fn _says_what_they_are(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let _ = rt::import_from(crate::memory::facts::ID, "about_themselves")?;
    return Ok(V::Bool(rt::truthy(&crate::memory::facts::about_themselves(&[rt::method(rt::k(K + 1 /*   */), "join", &[v_rest.clone()], &[])?])?)));
}
static SIG__says_what_they_are: rt::Sig = rt::Sig { name: "_says_what_they_are", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// Whether a word said after "I'm" is a name: "hi, I'm Sam" against "hi, I'm a nurse".
pub fn _a_name(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let _ = rt::import_from(crate::memory::facts::ID, "reads_as_a_name")?;
    return Ok(V::Bool(rt::truthy(&crate::memory::facts::reads_as_a_name(&[v_word.clone()])?)));
}
static SIG__a_name: rt::Sig = rt::Sig { name: "_a_name", params: &["word"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line says the last answer helped, without a thanks word.
pub fn _says_the_help_was_good(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_said = V::Undef;
    let mut v_tail = V::Undef;
    v_words = rt::b(B::list, &[v_norm.clone()], &[])?;
    'l326: loop {
        if !(rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? && rt::contains(&rt::g(n::G_BEFORE_HELP_WAS_GOOD), &rt::index(&v_words, &V::Int(0))?)?) { break 'l326; }
        v_words = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
    }
    'l327: loop {
        if !rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? { break 'l327; }
        v_said = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
        v_tail = 'n328: {         for x329 in rt::iter(&rt::g(n::G_AFTER_HELP_WAS_GOOD_SAID_OUT))? {
        let v_phrase = x329;
        if !rt::truthy(&rt::method(&v_said, "endswith", &[rt::add(rt::k(K + 1 /*   */), &v_phrase)?], &[])?) { continue; }
        break 'n328 rt::split(&v_phrase)?;
        }
V::None };
        if (rt::is_none(&v_tail) && rt::contains(&rt::g(n::G_AFTER_HELP_WAS_GOOD), &rt::index(&v_words, &V::Int(-1))?)?) {
            v_tail = V::list(vec![rt::index(&v_words, &V::Int(-1))?]);
        }
        if (rt::is_none(&v_tail) || rt::lt(&rt::sub(&V::int(rt::len(&v_words)?), &V::int(rt::len(&v_tail)?))?, &V::Int(2))?) {
            break 'l327;
        }
        v_words = rt::slice(&v_words, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?;
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_HELP_WAS_GOOD), &rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?)?));
}
static SIG__says_the_help_was_good: rt::Sig = rt::Sig { name: "_says_the_help_was_good", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when "thanks" is the whole line, not a wrapper round a problem.
///
/// "thanks, that worked" and "thanks for staying with me" are thanks; "thanks, my boiler
/// keeps losing pressure" reports a fault, and the answer belongs to the boiler, so the
/// rest of the line decides the kind.
pub fn _thanks_only(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_clauses = a[1].clone();
    let mut v_rest = V::Undef;
    v_rest = self::_after_thanks(&[v_norm.clone()])?;
    if rt::is_none(&v_rest) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_NEEDS_ANSWER))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_STILL_WRONG), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_rest.clone()], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_clause_of_its_own(&[v_rest.clone(), v_clauses.clone()])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_a_fall(&[v_rest.clone()])?)));
}
static SIG__thanks_only: rt::Sig = rt::Sig { name: "_thanks_only", params: &["norm", "clauses"], positional: 2, vararg: false, kwarg: false };

/// True when the rest of a line that opens with a thank-you says something of its own.
///
/// A thank-you at the front of a line is a wrapper round what follows it, and what follows it
/// is often the point: "cheers, im skint till friday" is news about the week, and read as a
/// thank-you it was answered with the answer to the turn before, all over again. The
/// thank-you does hold what comes after it when that is short ("thanks, it worked"), opens
/// with what the thanks is about ("thanks, that explains the boiler"), is agreement ("thanks,
/// that worked a treat"), or says things are better ("thanks, i feel much better now"). A
/// clause of four words or more that does none of those is the line, and the line needs an
/// answer.
pub fn _a_clause_of_its_own(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_clauses = a[1].clone();
    let mut v_clause = V::Undef;
    if (!rt::truthy(&v_rest) || rt::contains(&rt::g(n::G_THANKS_ABOUT), &rt::index(&v_rest, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_starts_with(&[v_rest.clone(), rt::g(n::G_THANKS)])?) {
        return Ok(V::Bool(false));
    }
    if rt::lt(&V::int(rt::len(&v_rest)?), &V::Int(4))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_step_done(&[v_rest.clone()])?) {
        return Ok(self::_the_step_went_wrong(&[v_rest.clone()])?);
    }
    if (rt::truthy(&self::_agrees(&[v_rest.clone()])?) || rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_BETTER))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_praises_the_thing(&[v_rest.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_SAYS_ABOUT_YOU))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_a_fall_that_is_not_one(&[v_rest.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&v_rest, rt::k(K + 129 /* temperature */))? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SIGNING_OFF), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_rest.clone()], &[])?], &[])?) {
        return Ok(V::Bool(false));
    }
    'l332: for x330 in rt::iter(&rt::slice(&{ let o331 = v_clauses.clone(); if rt::truthy(&o331) { o331 } else { V::list(vec![]) } }, &V::Int(1), &V::None, &V::None)?)? {
        v_clause = x330;
        if (rt::ge(&V::int(rt::len(&v_clause)?), &V::Int(4))? && !rt::contains(&rt::g(n::G_THANKS_ABOUT), &rt::index(&v_clause, &V::Int(0))?)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_clause_of_its_own: rt::Sig = rt::Sig { name: "_a_clause_of_its_own", params: &["rest", "clauses"], positional: 2, vararg: false, kwarg: false };

/// True when the rest of the line reports doing a step of the advice, and nothing went wrong.
///
/// "thanks, i cleared the cache" and "cheers, i restarted the router" are the person saying they
/// did what the bot suggested. The step is named as a thing being acted on ("the", "my", "it"),
/// so a line about the person's own day keeps its own answer: "thanks, i booked a table for
/// friday" is still news, and "thanks, i tried the new place on saturday" is a thing they did
/// rather than a report back. A step that went wrong is the news, not the thank-you.
pub fn _a_step_done(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_after = V::Undef;
    if (rt::lt(&V::int(rt::len(&v_rest)?), &V::Int(3))? || !rt::contains(rt::k(K + 130), &rt::index(&v_rest, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if (!rt::contains(&rt::g(n::G_STEP_VERBS), &rt::index(&v_rest, &V::Int(1))?)? && !(rt::eq_str(&rt::index(&v_rest, &V::Int(1))?, "gave") && rt::contains(&rt::slice(&v_rest, &V::Int(2), &V::Int(4), &V::None)?, rt::k(K + 132 /* go */))?)) {
        return Ok(V::Bool(false));
    }
    v_after = rt::slice(&v_rest, &V::Int(2), &V::None, &V::None)?;
    if rt::contains(rt::k(K + 133), &rt::index(&v_rest, &V::Int(1))?)? {
        return Ok(V::Bool(rt::eq(&rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?, &V::list(vec![rt::k(K + 134 /* it */).clone()]))));
    }
    if (rt::contains(&rt::g(n::G_STEP_ANY_OBJECT), &rt::index(&v_rest, &V::Int(1))?)? && !rt::contains(&V::tuple(vec![V::list(vec![rt::k(K + 134 /* it */).clone()]), V::list(vec![rt::k(K + 135 /* the */).clone()])]), &rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&v_after, rt::k(K + 135 /* the */))? || rt::contains(&v_after, rt::k(K + 23 /* my */))? || rt::eq(&rt::slice(&v_after, &V::None, &V::Int(1), &V::None)?, &V::list(vec![rt::k(K + 134 /* it */).clone()])))));
}
static SIG__a_step_done: rt::Sig = rt::Sig { name: "_a_step_done", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// True when a step of the advice is reported as having failed.
pub fn _the_step_went_wrong(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[rt::slice(&v_rest, &V::Int(2), &V::None, &V::None)?], &[])?, &rt::g(n::G_STEP_WRONG))?));
}
static SIG__the_step_went_wrong: rt::Sig = rt::Sig { name: "_the_step_went_wrong", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// True when the rest names a fall that is not one, so it stays part of the thank-you.
///
/// "thanks, i fell asleep at nine" and "thanks, i fell for it" say something went well; the
/// words are the ones an accident uses, and an accident is what makes the line news, so the
/// rest of the line has to say what kind of fall it was. _a_fall already tells those two from
/// "thanks, i slipped in the garden".
pub fn _a_fall_that_is_not_one(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    if !rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_FELL_WORDS))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::truthy(&self::_a_fall(&[v_rest.clone()])?)));
}
static SIG__a_fall_that_is_not_one: rt::Sig = rt::Sig { name: "_a_fall_that_is_not_one", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// True when what follows the thank-you is a compliment about a thing, not news of its own.
///
/// "thanks, the oven temperature was perfect" and "thanks, the cake was delicious" praise the
/// thing the bot helped with and need no answer, so the thank-you still holds the line. Praise
/// said of the speaker ("thanks, im good now") is a thank-you too. A thing praised and then
/// complained about in the same breath is the complaint: "the meal was good but the service was
/// slow".
pub fn _praises_the_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    if !(rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::bit_or(&rt::g(n::G_PRAISING), &rt::g(n::G_PRAISING_VERB))?)? || rt::truthy(&rt::method(&rt::g(n::G_PRAISE_SAID), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_rest.clone()], &[])?], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::meets(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::g(n::G_TURNED_ROUND))?));
}
static SIG__praises_the_thing: rt::Sig = rt::Sig { name: "_praises_the_thing", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// Whether every word before the thanks is agreement, so the thanks is the whole answer.
///
/// "not" is the hard part: "not bad thanks" agrees, and "still not working thanks" does not,
/// because the person has just told you their thing is still broken. So what follows "not" is
/// the word that decides.
pub fn _agrees(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_rest = a[0].clone();
    let mut v_after = V::Undef;
    if !rt::contains(&v_rest, rt::k(K + 122 /* not */))? {
        return Ok(V::Bool({ let mut r333 = true;
        'g333: for x334 in rt::iter(&v_rest)? {
        let v_word = x334;
        if !rt::contains(&rt::g(n::G_AGREE_TAIL), &v_word)? { r333 = false; break 'g333; }
        }
r333 }));
    }
    v_after = rt::slice(&v_rest, &rt::add(&rt::method(&v_rest, "index", &[rt::k(K + 122 /* not */).clone()], &[])?, &V::Int(1))?, &V::None, &V::None)?;
    'l335: loop {
        if !(rt::truthy(&v_after) && rt::contains(&rt::g(n::G_NOT_FILLER), &rt::index(&v_after, &V::Int(0))?)?) { break 'l335; }
        v_after = rt::slice(&v_after, &V::Int(1), &V::None, &V::None)?;
    }
    if !(rt::truthy(&v_after) && rt::contains(&rt::g(n::G_AGREE_AFTER_NOT), &rt::index(&v_after, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r336 = true;
    'g336: for x337 in rt::iter(&v_after)? {
    let v_word = x337;
    if !(rt::contains(&rt::g(n::G_AGREE_TAIL), &v_word)? || rt::contains(&rt::g(n::G_AGREE_AFTER_NOT), &v_word)?) { r336 = false; break 'g336; }
    }
r336 }));
}
static SIG__agrees: rt::Sig = rt::Sig { name: "_agrees", params: &["rest"], positional: 1, vararg: false, kwarg: false };

/// True when a short line ends in thanks: "pretty good thanks", "brilliant thanks".
///
/// People answer the bot and thank it in one breath, and the tail is the whole point of the
/// line: "loving it thanks" is thanks, not news.
pub fn _ends_with_thanks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_said_to = V::Undef;
    let mut v_line = V::Undef;
    let mut v_named = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_words = V::Undef;
    let mut v_rest = V::Undef;
    v_said_to = V::int(rt::len(&v_norm)?);
    'l338: loop {
        if !(rt::truthy(&v_said_to) && rt::contains(&rt::g(n::G_ADDRESSED), &rt::index(&v_norm, &rt::sub(&v_said_to, &V::Int(1))?)?)?) { break 'l338; }
        let z339 = V::Int(1);
        rt::isub(&mut v_said_to, &z339)?;
    }
    v_line = rt::slice(&v_norm, &V::None, &v_said_to, &V::None)?;
    v_named = V::Bool(rt::lt(&v_said_to, &V::int(rt::len(&v_norm)?))?);
    'l341: for x340 in rt::iter(&rt::b(B::sorted, &[rt::g(n::G_THANKS)], &[("key", V::Builtin(B::len)), ("reverse", V::Bool(true))])?)? {
        v_phrase = x340;
        v_words = rt::split(&v_phrase)?;
        if (rt::gt(&V::int(rt::len(&v_line)?), &V::int(rt::len(&v_words)?))? && rt::eq(&rt::slice(&v_line, &rt::neg(&V::int(rt::len(&v_words)?))?, &V::None, &V::None)?, &v_words)) {
            v_rest = V::list({ let mut l342: Vec<V> = Vec::new();
            for x343 in rt::iter(&rt::slice(&v_line, &V::None, &rt::neg(&V::int(rt::len(&v_words)?))?, &V::None)?)? {
            let v_word = x343;
            if !!rt::contains(&rt::g(n::G_THANKS_NOISE), &v_word)? { continue; }
            l342.push(v_word.clone());
            }
l342 });
            if !rt::truthy(&v_rest) {
                return Ok(V::Bool(true));
            }
            if rt::gt(&V::int(rt::len(&v_rest)?), &V::Int(6))? {
                continue 'l341;
            }
            if (rt::le(&rt::b(B::set, &[v_rest.clone()], &[])?, &rt::bit_or(&rt::g(n::G_AFFIRM), &rt::g(n::G_ACK))?)? && !rt::truthy(&v_named)) {
                continue 'l341;
            }
            if (rt::truthy(&rt::slice(&v_rest, &V::None, &V::Int(1), &V::None)?) && rt::contains(rt::k(K + 136), &rt::index(&v_rest, &V::Int(0))?)?) {
                continue 'l341;
            }
            if !rt::truthy(&self::_agrees(&[v_rest.clone()])?) {
                continue 'l341;
            }
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__ends_with_thanks: rt::Sig = rt::Sig { name: "_ends_with_thanks", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks for room to talk, with nothing named yet in it.
pub fn _talk_opening(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_changed = V::Undef;
    let mut v_tail = V::Undef;
    v_words = rt::split(&v_text)?;
    v_changed = V::Bool(true);
    'l344: loop {
        if !(rt::truthy(&v_words) && rt::truthy(&v_changed)) { break 'l344; }
        v_changed = V::Bool(false);
        if rt::contains(&rt::g(n::G_TALK_HEAD), &rt::index(&v_words, &V::Int(0))?)? {
            let p345_0 = rt::slice(&v_words, &V::Int(1), &V::None, &V::None)?;
            let p345_1 = V::Bool(true);
            v_words = p345_0;
            v_changed = p345_1;
        }
        'l347: for x346 in rt::iter(&rt::g(n::G_TALK_TAIL))? {
            v_tail = x346;
            if (rt::gt(&V::int(rt::len(&v_words)?), &rt::add(&V::int(rt::len(&v_tail)?), &V::Int(1))?)? && rt::eq(&rt::b(B::tuple, &[rt::slice(&v_words, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None, &V::None)?], &[])?, &v_tail)) {
                let p348_0 = rt::slice(&v_words, &V::None, &rt::neg(&V::int(rt::len(&v_tail)?))?, &V::None)?;
                let p348_1 = V::Bool(true);
                v_words = p348_0;
                v_changed = p348_1;
                break 'l347;
            }
        }
    }
    return Ok(V::Bool((rt::truthy(&v_words) && rt::truthy(&rt::method(&rt::g(n::G_TALK_OPENING), "fullmatch", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?], &[])?))));
}
static SIG__talk_opening: rt::Sig = rt::Sig { name: "_talk_opening", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks for room to talk and names nothing in it.
///
/// `opening_line` uses this, and so does the reading: the frame is the whole line, so a word
/// inside it ("run", "brain", "share") is not a subject, and an answer that matched one of them
/// ("can i run something by you" found the fitness entry) is not an answer to this line.
pub fn talk_frame(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = V::Undef;
    v_text = rt::join(rt::k(K + 1 /*   */), { let mut l349: Vec<V> = Vec::new();
    for x350 in rt::iter(&v_norm)? {
    let v_word = x350;
    if !rt::truthy(&v_word) { continue; }
    l349.push(v_word.clone());
    }
l349 })?;
    return Ok({ let o351 = V::Bool(rt::truthy(&v_text)); if !rt::truthy(&o351) { o351 } else { self::_talk_opening(&[v_text.clone()])? } });
}
static SIG_talk_frame: rt::Sig = rt::Sig { name: "talk_frame", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line only says a question is coming, or asks for advice in general.
pub fn opening_line(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_text = V::Undef;
    v_words = V::list({ let mut l352: Vec<V> = Vec::new();
    for x353 in rt::iter(&v_norm)? {
    let v_word = x353;
    if !rt::truthy(&v_word) { continue; }
    l352.push(v_word.clone());
    }
l352 });
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_text = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    if rt::truthy(&self::_talk_opening(&[v_text.clone()])?) {
        return Ok(V::Bool(true));
    }
    if rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_OPENING_MAX))? {
        return Ok(V::Bool(false));
    }
    if rt::contains(rt::k(K + 137), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(V::Bool(false));
    }
    if !{ let mut r354 = true;
    'g354: for x355 in rt::iter(&v_words)? {
    let v_word = x355;
    if !rt::contains(&rt::g(n::G_OPENING_WORDS), &v_word)? { r354 = false; break 'g354; }
    }
r354 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_OPENING_FRAME), "search", &[v_text.clone()], &[])?)));
}
static SIG_opening_line: rt::Sig = rt::Sig { name: "opening_line", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is one of the set replies people give after a question.
pub fn _short_reply(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_phrase = V::Undef;
    'l357: for x356 in rt::iter(&rt::g(n::G_SHORT_REPLIES))? {
        v_phrase = x356;
        if (rt::eq(&v_text, &v_phrase) || rt::truthy(&rt::method(&v_text, "startswith", &[rt::add(&v_phrase, rt::k(K + 1 /*   */))?], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__short_reply: rt::Sig = rt::Sig { name: "_short_reply", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The line as one string, with a split "can not" written back as "cant".
///
/// The reading takes the apostrophe out ("cant" arrives as `can not`), and the phrases that
/// carry an agreement are typed with the apostrophe left out, so the two have to be joined.
pub fn _cant_for_cannot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    let mut v_joined = V::Undef;
    let mut v_index = V::Undef;
    v_joined = V::list(vec![]);
    v_index = V::Int(0);
    'l358: loop {
        if !rt::lt(&v_index, &V::int(rt::len(&v_words)?))? { break 'l358; }
        if (rt::eq_str(&rt::index(&v_words, &v_index)?, "can") && rt::eq(&rt::slice(&v_words, &rt::add(&v_index, &V::Int(1))?, &rt::add(&v_index, &V::Int(2))?, &V::None)?, &V::list(vec![rt::k(K + 122 /* not */).clone()]))) {
            let _ = rt::method(&v_joined, "append", &[rt::k(K + 139 /* cant */).clone()], &[])?;
            let z359 = V::Int(2);
            rt::iadd(&mut v_index, &z359)?;
            continue 'l358;
        }
        let _ = rt::method(&v_joined, "append", &[rt::index(&v_words, &v_index)?], &[])?;
        let z360 = V::Int(1);
        rt::iadd(&mut v_index, &z360)?;
    }
    return Ok(rt::method(rt::k(K + 1 /*   */), "join", &[v_joined.clone()], &[])?);
}
static SIG__cant_for_cannot: rt::Sig = rt::Sig { name: "_cant_for_cannot", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// True when the line is the person agreeing to do what was just suggested.
///
/// "will give it a go", "gonna try that", "ok give it a go": the subject is dropped and the
/// whole line is the commitment, so the only thing it can answer is the bot's last turn.
pub fn _agrees_to_try(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_hedged = V::Undef;
    let mut v_said = V::Undef;
    let mut v_lead = V::Undef;
    let mut v_rest = V::Undef;
    v_words = V::list({ let mut l361: Vec<V> = Vec::new();
    for x362 in rt::iter(&v_norm)? {
    let v_word = x362;
    if !(rt::truthy(&v_word) && !rt::eq_str(&v_word, "|")) { continue; }
    l361.push(v_word.clone());
    }
l361 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(9))?) {
        return Ok(V::Bool(false));
    }
    if { let mut r363 = false;
    'g363: for x364 in rt::iter(&v_words)? {
    let v_word = x364;
    if (rt::contains(&rt::g(n::G_QUESTION_WORDS), &v_word)? || rt::contains(&rt::g(n::G_COMMIT_STOP), &v_word)?) { r363 = true; break 'g363; }
    }
r363 } {
        return Ok(V::Bool(false));
    }
    v_bare = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    v_hedged = rt::b(B::list, &[v_words.clone()], &[])?;
    'l365: loop {
        if !rt::truthy(&v_hedged) { break 'l365; }
        if rt::contains(&rt::g(n::G_HEDGE_LEAD_ONE), &rt::index(&v_hedged, &V::Int(0))?)? {
            v_hedged = rt::slice(&v_hedged, &V::Int(1), &V::None, &V::None)?;
        } else {
            if rt::contains(&rt::g(n::G_HEDGE_LEAD_TWO), &rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_hedged, &V::None, &V::Int(2), &V::None)?], &[])?)? {
                v_hedged = rt::slice(&v_hedged, &V::Int(2), &V::None, &V::None)?;
            } else {
                break 'l365;
            }
        }
    }
    v_said = self::_cant_for_cannot(&[v_hedged.clone()])?;
    if (rt::truthy(&rt::slice(&rt::split(&v_said)?, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_NO_HARM_SUBJECT), &rt::index(&rt::split(&v_said)?, &V::Int(0))?)?) {
        v_said = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&rt::split(&v_said)?, &V::Int(1), &V::None, &V::None)?], &[])?;
    }
    if ({ let c366_0 = V::Int(0); let c366_1 = V::int(rt::len(&rt::split(&v_said)?)?); rt::lt(&c366_0, &c366_1)? && { let c366_2 = V::Int(7); rt::le(&c366_1, &c366_2)? } } && { let mut r367 = false;
    'g367: for x368 in rt::iter(&rt::g(n::G_COMMIT_NO_HARM))? {
    let v_phrase = x368;
    if (rt::eq(&v_said, &v_phrase) || rt::truthy(&rt::method(&v_said, "startswith", &[rt::add(&v_phrase, rt::k(K + 1 /*   */))?], &[])?)) { r367 = true; break 'g367; }
    }
r367 }) {
        return Ok(V::Bool(true));
    }
    if rt::contains(&rt::g(n::G_COMMIT_ALONE), &v_bare)? {
        return Ok(V::Bool(true));
    }
    if { let mut r369 = false;
    'g369: for x370 in rt::iter(&rt::g(n::G_COMMIT_ALONE))? {
    let v_phrase = x370;
    if (rt::truthy(&rt::method(&v_bare, "startswith", &[rt::add(&v_phrase, rt::k(K + 1 /*   */))?], &[])?) && rt::le(&V::int(rt::len(&v_words)?), &V::Int(5))?) { r369 = true; break 'g369; }
    }
r369 } {
        return Ok(V::Bool(true));
    }
    if { let mut r371 = false;
    'g371: for x372 in rt::iter(&rt::g(n::G_COMMIT_ALONE_TAIL))? {
    let v_phrase = x372;
    if (rt::eq(&v_bare, &v_phrase) || rt::truthy(&rt::method(&v_bare, "startswith", &[rt::add(&v_phrase, rt::k(K + 1 /*   */))?], &[])?)) { r371 = true; break 'g371; }
    }
r371 } {
        return Ok(V::Bool(true));
    }
    v_lead = crate::understanding::normalize::strip_leaders(&[v_words.clone()])?;
    if (rt::truthy(&rt::slice(&v_lead, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_AFFIRM), &rt::index(&v_lead, &V::Int(0))?)?) {
        v_lead = rt::slice(&v_lead, &V::Int(1), &V::None, &V::None)?;
        if rt::eq(&rt::slice(&v_lead, &V::None, &V::Int(1), &V::None)?, &V::list(vec![rt::k(K + 140 /* one */).clone()])) {
            v_lead = rt::slice(&v_lead, &V::Int(1), &V::None, &V::None)?;
        }
    }
    if (rt::truthy(&rt::slice(&v_lead, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_COMMIT_SUBJECT), &rt::index(&v_lead, &V::Int(0))?)?) {
        v_lead = rt::slice(&v_lead, &V::Int(1), &V::None, &V::None)?;
    }
    if (rt::truthy(&rt::slice(&v_lead, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_HEDGED_COMMIT), &rt::index(&v_lead, &V::Int(0))?)?) {
        v_rest = rt::method(rt::k(K + 1 /*   */), "join", &[rt::slice(&v_lead, &V::Int(1), &V::None, &V::None)?], &[])?;
        return Ok(V::Bool({ let mut r373 = false;
        'g373: for x374 in rt::iter(&rt::g(n::G_HEDGED_ALONE))? {
        let v_phrase = x374;
        if (rt::eq(&v_rest, &v_phrase) || rt::truthy(&rt::method(&v_rest, "startswith", &[rt::add(&v_phrase, rt::k(K + 1 /*   */))?], &[])?)) { r373 = true; break 'g373; }
        }
r373 }));
    }
    if (rt::truthy(&rt::slice(&v_lead, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_COMMIT_SUBJECT), &rt::index(&v_lead, &V::Int(0))?)?) {
        v_lead = rt::slice(&v_lead, &V::Int(1), &V::None, &V::None)?;
    }
    if (!rt::truthy(&v_lead) || !rt::contains(&rt::g(n::G_COMMIT_OPEN), &rt::index(&v_lead, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    v_lead = rt::slice(&v_lead, &V::Int(1), &V::None, &V::None)?;
    if rt::eq(&rt::slice(&v_lead, &V::None, &V::Int(1), &V::None)?, &V::list(vec![rt::k(K + 141 /* to */).clone()])) {
        v_lead = rt::slice(&v_lead, &V::Int(1), &V::None, &V::None)?;
    }
    return Ok(V::Bool((rt::truthy(&v_lead) && rt::contains(&rt::g(n::G_COMMIT_TRY), &rt::index(&v_lead, &V::Int(0))?)?)));
}
static SIG__agrees_to_try: rt::Sig = rt::Sig { name: "_agrees_to_try", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when an open collective subject asks the room for something.
///
/// "anyone/anybody know a plumber" asks. "someone got hurt", "everyone got the memo",
/// "some1 found my keys" are reports: only a question word after the verb ("some1 know
/// where to get tyres") turns a someone/everyone line into a question.
pub fn _asks_the_room(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stripped = a[0].clone();
    if (rt::lt(&V::int(rt::len(&v_stripped)?), &V::Int(2))? || !rt::contains(&rt::g(n::G_ASK_THE_ROOM), &rt::index(&v_stripped, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if !rt::contains(&rt::g(n::G_ASK_THE_ROOM_VERB), &rt::index(&v_stripped, &V::Int(1))?)? {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_ASK_THE_ROOM_ANY), &rt::index(&v_stripped, &V::Int(0))?)? {
        return Ok(V::Bool(true));
    }
    if !rt::contains(&rt::g(n::G_ASK_FOR_A_NAME), &rt::index(&v_stripped, &V::Int(1))?)? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::gt(&V::int(rt::len(&v_stripped)?), &V::Int(2))? && rt::contains(&rt::g(n::G_ASK_THE_ROOM_WANTS), &rt::index(&v_stripped, &V::Int(2))?)?)));
}
static SIG__asks_the_room: rt::Sig = rt::Sig { name: "_asks_the_room", params: &["stripped"], positional: 1, vararg: false, kwarg: false };

/// True when the last clause asks for the answer without a question word.
pub fn _asks_at_the_end(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_stripped = V::Undef;
    v_stripped = { let o375 = crate::understanding::normalize::strip_leaders(&[v_clause.clone()])?; if rt::truthy(&o375) { o375 } else { v_clause.clone() } };
    if !rt::truthy(&v_stripped) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_opens_question(&[v_stripped.clone()])?) {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::meets(&rt::b(B::set, &[v_stripped.clone()], &[])?, &rt::g(n::G_TAIL_ASKS))? && rt::le(&rt::b(B::set, &[v_stripped.clone()], &[])?, &rt::bit_or(&rt::g(n::G_TAIL_ASKS), &rt::g(n::G_TAIL_ASK_FILLER))?)?)));
}
static SIG__asks_at_the_end: rt::Sig = rt::Sig { name: "_asks_at_the_end", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// Whether the clause is only the words that hold a conversation together.
///
/// "thanks, what should i cook tonight" says nothing about a situation, and neither does
/// "ok thanks. also, should i worry about the damp patch" - the courtesy and the "also" are the
/// turn, not the situation, and the answer must not be held to them.
pub fn _says_nothing_but_the_floor(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[{ let o376 = crate::understanding::normalize::strip_leaders(&[v_clause.clone()])?; if rt::truthy(&o376) { o376 } else { v_clause.clone() } }], &[])?;
    return Ok(V::Bool((!rt::truthy(&v_words) || rt::le(&v_words, &rt::bit_or(&rt::g(n::G_SETUP_NOTHING), &rt::g(n::G_SETUP_CONNECTIVES))?)?)));
}
static SIG__says_nothing_but_the_floor: rt::Sig = rt::Sig { name: "_says_nothing_but_the_floor", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// The situation a line describes before the question it ends on, else None.
///
/// "friends are coming for sunday lunch and one of them is vegan, what can i cook that everyone
/// will eat" says the situation and then asks; the ask is what the line is about (it is
/// `focus`) and the setup is what the answer has to hold to. Read whole, the situation's words
/// are the ones a reply is found by, and the answer goes to the situation instead of the
/// question: "my son has a football match on saturday and its freezing, what should he wear" is
/// answered with the temperature a baby's room should be, because the only thing the line named
/// that a card knows about is the freezing.
///
/// Two questions in one line have no setup ("what is your name and how old are you"): the
/// second is another ask, not the condition for the first.
pub fn the_setup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_clauses = V::Undef;
    let mut v_ask_at = V::Undef;
    let mut v_index = V::Undef;
    let mut v_before = V::Undef;
    let mut v_setup = V::Undef;
    v_clauses = V::list({ let mut l377: Vec<V> = Vec::new();
    for x378 in rt::iter(&{ let o379 = rt::get(&v_line, rt::k(K + 142 /* clauses */))?; if rt::truthy(&o379) { o379 } else { V::list(vec![]) } })? {
    let v_clause = x378;
    if !rt::truthy(&v_clause) { continue; }
    l377.push(v_clause.clone());
    }
l377 });
    if rt::lt(&V::int(rt::len(&v_clauses)?), &V::Int(2))? {
        return Ok(V::None);
    }
    v_ask_at = V::None;
    'l381: for x380 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_clauses)?), &V::Int(1))?, V::Int(0), V::Int(-1)], &[])?)? {
        v_index = x380;
        if rt::truthy(&self::_asks_at_the_end(&[rt::index(&v_clauses, &v_index)?])?) {
            v_ask_at = v_index.clone();
            break 'l381;
        }
    }
    if rt::is_none(&v_ask_at) {
        return Ok(V::None);
    }
    v_before = rt::slice(&v_clauses, &V::None, &v_ask_at, &V::None)?;
    if { let mut r382 = false;
    'g382: for x383 in rt::iter(&v_before)? {
    let v_clause = x383;
    if rt::truthy(&self::_opens_question(&[v_clause.clone()])?) { r382 = true; break 'g382; }
    }
r382 } {
        return Ok(V::None);
    }
    if { let mut r384 = true;
    'g384: for x385 in rt::iter(&v_before)? {
    let v_clause = x385;
    if !rt::truthy(&self::_says_nothing_but_the_floor(&[v_clause.clone()])?) { r384 = false; break 'g384; }
    }
r384 } {
        return Ok(V::None);
    }
    v_setup = rt::join(rt::k(K + 1 /*   */), { let mut l386: Vec<V> = Vec::new();
    for x387 in rt::iter(&v_before)? {
    let v_clause = x387;
    l386.push(rt::method(rt::k(K + 1 /*   */), "join", &[{ let o388 = crate::understanding::normalize::strip_leaders(&[v_clause.clone()])?; if rt::truthy(&o388) { o388 } else { v_clause.clone() } }], &[])?);
    }
l386 })?;
    v_setup = rt::method(&rt::method(&rt::g(n::G_A_FRAME_IN_FRONT), "sub", &[rt::k(K + 2 /*  */).clone(), v_setup.clone()], &[])?, "strip", &[rt::k(K + 143 /*  ,- */).clone()], &[])?;
    if !rt::truthy(&v_setup) {
        return Ok(V::None);
    }
    if rt::gt(&V::int(rt::len(&rt::split(&v_setup)?)?), &rt::g(n::G_SETUP_MOST_WORDS))? {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_FRAME_NOT_A_SETUP), "match", &[rt::add(rt::k(K + 1 /*   */), &v_setup)?], &[])?) {
        return Ok(V::None);
    }
    if !rt::truthy(&rt::sub(&rt::b(B::set, &[rt::split(&v_setup)?], &[])?, &rt::g(n::G_SETUP_CONNECTIVES))?) {
        return Ok(V::None);
    }
    return Ok(v_setup.clone());
}
static SIG_the_setup: rt::Sig = rt::Sig { name: "the_setup", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// True when a clause opens like a question ("is 8gb enough"), not like an order.
pub fn _opens_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_stripped = V::Undef;
    v_stripped = { let o389 = crate::understanding::normalize::strip_leaders(&[v_clause.clone()])?; if rt::truthy(&o389) { o389 } else { v_clause.clone() } };
    if rt::truthy(&self::_asks_the_room(&[v_stripped.clone()])?) {
        return Ok(V::Bool(true));
    }
    if (!rt::truthy(&v_stripped) || !rt::contains(&rt::g(n::G_QUESTION_STARTS), &rt::index(&v_stripped, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::gt(&V::int(rt::len(&v_stripped)?), &V::Int(2))? && rt::contains(&rt::g(n::G_NEGATIONS), &rt::index(&v_stripped, &V::Int(1))?)? && !rt::contains(&rt::g(n::G_SUBJECT_NEGATIONS), &rt::index(&v_stripped, &V::Int(1))?)? && !rt::contains(&rt::g(n::G_PRONOUNS), &rt::index(&v_stripped, &V::Int(2))?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&rt::index(&v_stripped, &V::Int(0))?, "do") && rt::gt(&V::int(rt::len(&v_stripped)?), &V::Int(1))? && rt::contains(&rt::g(n::G_QUESTION_WORDS), &rt::index(&v_stripped, &V::Int(1))?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&rt::g(n::G_YESNO_STARTS), &rt::index(&v_stripped, &V::Int(0))?)? && rt::gt(&V::int(rt::len(&v_stripped)?), &V::Int(1))? && rt::truthy(&self::_verb_form(&[rt::index(&v_stripped, &V::Int(1))?, rt::index(&v_stripped, &V::Int(0))?])?)) {
        return Ok(V::Bool(false));
    }
    if (rt::gt(&V::int(rt::len(&v_stripped)?), &V::Int(1))? && rt::truthy(&crate::understanding::normalize::opens_without_subject(&[v_stripped.clone(), V::Int(0)])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG__opens_question: rt::Sig = rt::Sig { name: "_opens_question", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when the line itself asks for a question to answer: "quiz me", "give me a question".
///
/// The verb has to open the line, or stand behind nothing but a modal or a courtesy, so the
/// person is the one doing the asking. "she quizzed me" and "he asked me a question" are a
/// question that already happened to somebody, and reading them as a request to be quizzed put
/// a general-knowledge question in front of a person who had said nothing of the kind.
pub fn _hands_a_question_to_the_speaker(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_handed_to = V::Undef;
    let mut v_before = V::Undef;
    let mut v_modal = V::Undef;
    v_words = V::list({ let mut l390: Vec<V> = Vec::new();
    for x391 in rt::iter(&v_norm)? {
    let v_word = x391;
    if !(rt::truthy(&v_word) && !rt::eq_str(&v_word, "|")) { continue; }
    l390.push(v_word.clone());
    }
l390 });
    'l393: for x392 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
        let w394 = x392;
        let u394 = rt::unpack(&w394, 2)?;
        v_at = u394[0].clone();
        v_word = u394[1].clone();
        if !rt::contains(&rt::g(n::G_HAND_OVER_VERBS), &v_word)? {
            continue 'l393;
        }
        v_handed_to = { let o395 = V::Bool(rt::contains(&rt::g(n::G_HAND_OVER_TO), &rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)?)?); if rt::truthy(&o395) { o395 } else { V::Bool((rt::contains(rt::k(K + 40), &rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)?)? && rt::lt(&rt::add(&v_at, &V::Int(2))?, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::g(n::G_HAND_OVER_MINE), &rt::index(&v_words, &rt::add(&v_at, &V::Int(2))?)?)?)) } };
        if !rt::truthy(&v_handed_to) {
            continue 'l393;
        }
        v_before = rt::slice(&v_words, &V::None, &v_at, &V::None)?;
        if !rt::truthy(&v_before) {
            return Ok(V::Bool(true));
        }
        v_modal = V::Bool({ let mut r396 = false;
        'g396: for x397 in rt::iter(&v_before)? {
        let v_w = x397;
        if rt::contains(&rt::g(n::G_HAND_OVER_MODALS), &v_w)? { r396 = true; break 'g396; }
        }
r396 });
        if !{ let mut r398 = true;
        'g398: for x399 in rt::iter(&v_before)? {
        let v_w = x399;
        if !(rt::contains(&rt::g(n::G_HAND_OVER_LEADS), &v_w)? || rt::contains(&rt::g(n::G_HAND_OVER_MODALS), &v_w)? || (rt::truthy(&v_modal) && rt::contains(&rt::g(n::G_HAND_OVER_SUBJECTS), &v_w)?)) { r398 = false; break 'g398; }
        }
r398 } {
            continue 'l393;
        }
        if (rt::truthy(&v_modal) || !{ let mut r400 = false;
        'g400: for x401 in rt::iter(&v_before)? {
        let v_w = x401;
        if rt::contains(&rt::g(n::G_HAND_OVER_SUBJECTS), &v_w)? { r400 = true; break 'g400; }
        }
r400 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__hands_a_question_to_the_speaker: rt::Sig = rt::Sig { name: "_hands_a_question_to_the_speaker", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line says a question is coming without asking it yet.
pub fn _asks_a_question_coming(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    let mut v_asked_here = V::Undef;
    let mut v_named = V::Undef;
    if (!{ let c402_0 = V::Int(0); let c402_1 = V::int(rt::len(&v_norm)?); rt::lt(&c402_0, &c402_1)? && { let c402_2 = V::Int(12); rt::le(&c402_1, &c402_2)? } } || rt::contains(&v_text, rt::k(K + 145 /* ? */))? || rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_ALREADY_ASKED))?) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&self::_hands_a_question_to_the_speaker(&[v_norm.clone()])?) {
        return Ok(V::Bool(false));
    }
    if rt::contains(rt::k(K + 146), &rt::index(&v_norm, &V::Int(0))?)? {
        return Ok(V::Bool(false));
    }
    if (rt::contains(rt::k(K + 147), &rt::index(&v_norm, &V::Int(0))?)? && rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(1))? && rt::contains(rt::k(K + 148), &rt::index(&v_norm, &V::Int(1))?)?) {
        return Ok(V::Bool(false));
    }
    'l404: for x403 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_norm, &V::None, &V::Int(5), &V::None)?], &[])?)? {
        let w405 = x403;
        let u405 = rt::unpack(&w405, 2)?;
        v_at = u405[0].clone();
        v_word = u405[1].clone();
        if (rt::eq_str(&v_word, "asked") && rt::eq(&v_at, &V::Int(1)) && rt::contains(rt::k(K + 130), &rt::index(&v_norm, &V::Int(0))?)?) {
            continue 'l404;
        }
        if rt::meets(&rt::b(B::set, &[rt::slice(&v_norm, &V::None, &v_at, &V::None)?], &[])?, &rt::g(n::G_PAST_ASK))? {
            continue 'l404;
        }
        v_after = if rt::lt(&rt::add(&v_at, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &rt::add(&v_at, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
        v_asked_here = { let o409 = V::Bool(rt::contains(&rt::g(n::G_ASKING_VERBS), &v_word)?); if !rt::truthy(&o409) { o409 } else { { let o408 = V::Bool(rt::contains(&rt::bit_or(&rt::g(n::G_ASK_TARGET), &rt::g(n::G_ASK_ABOUT))?, &v_after)?); if !rt::truthy(&o408) { o408 } else { V::Bool((rt::eq(&v_at, &V::Int(0)) || { let mut r406 = false;
        'g406: for x407 in rt::iter(&rt::slice(&v_norm, &V::None, &v_at, &V::None)?)? {
        let v_before = x407;
        if rt::contains(&rt::bit_or(&rt::g(n::G_ASK_MODALS), &rt::g(n::G_ASK_AUX))?, &v_before)? { r406 = true; break 'g406; }
        }
r406 } || rt::contains(&rt::g(n::G_ASK_TARGET), &v_after)?)) } } } };
        v_named = { let o410 = V::Bool(rt::contains(&rt::g(n::G_QUESTION_NOUNS), &v_word)?); if rt::truthy(&o410) { o410 } else { v_asked_here.clone() } };
        if !rt::truthy(&v_named) {
            continue 'l404;
        }
        if (rt::eq(&v_at, &V::Int(0)) || { let mut r411 = false;
        'g411: for x412 in rt::iter(&rt::slice(&v_norm, &V::None, &v_at, &V::None)?)? {
        let v_before = x412;
        if rt::contains(&rt::g(n::G_ASK_FRAMES), &v_before)? { r411 = true; break 'g411; }
        }
r411 }) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_a_question_coming: rt::Sig = rt::Sig { name: "_asks_a_question_coming", params: &["norm", "text"], positional: 2, vararg: false, kwarg: false };

/// True when a tip word here asks for advice, not a tip being left or given.
///
/// "any tips for a roast", "tips for a job interview", "got any hints about sourdough" and
/// "any tip on painting a door" ask; "a 10% tip", "he tips well", "tip the delivery driver"
/// and "the tip of my knife broke" are about a thing or an action.
///
/// A bare "any tips" with nothing in the line it is tips about is not read as an ask: the
/// subject it follows in the conversation (a bad night's sleep) is what an answer needs, and
/// turning the line into a request only swaps the ack for "I would rather not guess".
pub fn _asks_for_tips(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_norm = a[1].clone();
    let mut v_about = V::Undef;
    let mut v_match = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    v_about = V::list({ let mut l413: Vec<V> = Vec::new();
    for x414 in rt::iter(&v_norm)? {
    let v_word = x414;
    if !!rt::contains(&rt::g(n::G_TIPS_FRAME), &v_word)? { continue; }
    l413.push(v_word.clone());
    }
l413 });
    'l416: for x415 in rt::iter(&rt::method(&rt::g(n::G_TIPS), "finditer", &[v_text.clone()], &[])?)? {
        v_match = x415;
        let p417_0 = rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?;
        let p417_1 = rt::slice(&v_text, &rt::method(&v_match, "end", &[], &[])?, &V::None, &V::None)?;
        v_before = p417_0;
        v_after = p417_1;
        if rt::truthy(&rt::method(&rt::g(n::G_TIPS_AMOUNT), "search", &[v_before.clone()], &[])?) {
            continue 'l416;
        }
        if rt::truthy(&rt::method(&rt::g(n::G_TIPS_WANTED), "search", &[v_before.clone()], &[])?) {
            if rt::truthy(&v_about) {
                return Ok(V::Bool(true));
            }
            continue 'l416;
        }
        if rt::contains(rt::k(K + 150), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)? {
            if rt::truthy(&rt::method(&rt::g(n::G_TIPS_SUBJECT), "search", &[v_before.clone()], &[])?) {
                continue 'l416;
            }
            if (rt::truthy(&rt::method(&rt::g(n::G_TIPS_ABOUT), "match", &[v_after.clone()], &[])?) || !rt::truthy(&rt::method(&v_after, "strip", &[rt::k(K + 151 /*  ?.!, */).clone()], &[])?)) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__asks_for_tips: rt::Sig = rt::Sig { name: "_asks_for_tips", params: &["text", "norm"], positional: 2, vararg: false, kwarg: false };

/// True when the line asks the bot something in the second person.
pub fn _asks_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    if rt::lt(&V::int(rt::len(&v_norm)?), &V::Int(3))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::contains(&rt::g(n::G_YOU_WORDS), &rt::index(&v_norm, &V::Int(0))?)? && rt::contains(&rt::g(n::G_ASK_VERBS), &rt::index(&v_norm, &V::Int(1))?)? && rt::contains(&rt::g(n::G_ASK_FOLLOW), &rt::index(&v_norm, &V::Int(2))?)?)));
}
static SIG__asks_the_bot: rt::Sig = rt::Sig { name: "_asks_the_bot", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// The words after the link in "any news about X", or () when the line is another shape.
///
/// The tuple is what the line is about: "any word on the job" is about the job, and read whole
/// the topic was the word it was asked with. A line that only says the kind of answer wanted
/// ("any luck?") has nothing after the link, so it keeps the conversation's subject, and so does
/// one that puts the whole ask after it ("any idea how to stop him"): there the ask is the line
/// and the thing it is about came from the turns before.
pub fn after_any_link(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = V::Undef;
    if (!rt::truthy(&v_norm) || !rt::contains(rt::k(K + 152), &rt::index(&v_norm, &V::Int(0))?)?) {
        return Ok(rt::k(K + 153).clone());
    }
    if (rt::lt(&V::int(rt::len(&v_norm)?), &V::Int(2))? || !rt::contains(&rt::g(n::G_ANY_ANSWER_WANTED), &rt::index(&v_norm, &V::Int(1))?)?) {
        return Ok(rt::k(K + 153).clone());
    }
    'l419: for x418 in rt::iter(&rt::b(B::range, &[V::Int(2), V::int(rt::len(&v_norm)?)], &[])?)? {
        v_at = x418;
        if rt::contains(&rt::g(n::G_ANY_ANSWER_LINKS), &rt::index(&v_norm, &v_at)?)? {
            return Ok(rt::b(B::tuple, &[rt::slice(&v_norm, &rt::add(&v_at, &V::Int(1))?, &V::None, &V::None)?], &[])?);
        }
    }
    return Ok(rt::k(K + 153).clone());
}
static SIG_after_any_link: rt::Sig = rt::Sig { name: "after_any_link", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for "any word on the job" and its cousins, which ask without a question mark.
///
/// It has to name the thing after the link. "any luck" and "any ideas" on their own are
/// already read as well as they can be, and a bare frame says nothing new about the line.
pub fn _asks_after_any(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_about = V::Undef;
    if (!rt::truthy(&v_norm) || rt::lt(&V::int(rt::len(&v_norm)?), &V::Int(2))? || rt::contains(&rt::g(n::G_ANY_ALREADY_ASKS), &rt::index(&v_norm, &V::Int(1))?)?) {
        return Ok(V::Bool(false));
    }
    v_about = self::after_any_link(&[v_norm.clone()])?;
    return Ok(V::Bool((rt::truthy(&v_about) && !rt::truthy(&self::_names_a_person(&[v_about.clone()])?))));
}
static SIG__asks_after_any: rt::Sig = rt::Sig { name: "_asks_after_any", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the tail of an "any word about X" names a person rather than a thing.
pub fn _names_a_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_words = a[0].clone();
    return Ok(V::Bool({ let mut r420 = false;
    'g420: for x421 in rt::iter(&rt::b(B::range, &[rt::sub(&V::int(rt::len(&v_words)?), &V::Int(1))?], &[])?)? {
    let v_at = x421;
    if (rt::contains(&rt::g(n::G_OWNS_A_PERSON), &rt::index(&v_words, &v_at)?)? && rt::contains(&rt::g(n::G_A_PERSON_NAMED), &rt::index(&v_words, &rt::add(&v_at, &V::Int(1))?)?)?) { r420 = true; break 'g420; }
    }
r420 }));
}
static SIG__names_a_person: rt::Sig = rt::Sig { name: "_names_a_person", params: &["words"], positional: 1, vararg: false, kwarg: false };

/// The words of a line that may be a question turned back, fillers and "bout" removed.
pub fn _ask_words(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l422: Vec<V> = Vec::new();
    for x423 in rt::iter(&v_norm)? {
    let v_word = x423;
    l422.push(rt::method(&rt::g(n::G_BOUT), "get", &[v_word.clone(), v_word.clone()], &[])?);
    }
l422 });
    'l424: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_FILLER_BEFORE), &rt::index(&v_words, &V::Int(0))?)?) { break 'l424; }
        let _ = rt::method(&v_words, "pop", &[V::Int(0)], &[])?;
    }
    'l425: loop {
        if !(rt::truthy(&v_words) && rt::contains(&rt::g(n::G_FILLER_AFTER), &rt::index(&v_words, &V::Int(-1))?)?) { break 'l425; }
        let _ = rt::method(&v_words, "pop", &[], &[])?;
    }
    return Ok(v_words.clone());
}
static SIG__ask_words: rt::Sig = rt::Sig { name: "_ask_words", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line is the question turned back on the bot.
pub fn _asks_it_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(V::Bool(rt::contains(&rt::g(n::G_ASKS_IT_BACK), &rt::method(rt::k(K + 1 /*   */), "join", &[self::_ask_words(&[v_norm.clone()])?], &[])?)?));
}
static SIG__asks_it_back: rt::Sig = rt::Sig { name: "_asks_it_back", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks the bot how it is, however the greeting is spelled.
///
/// This is the greeting as a shape, so it does not depend on which spelling of it a phrase
/// list happens to hold: "how you been", "hows everything" and "what u saying" are the same
/// question as "how are you", and the caller that answers one answers them all. A state word
/// followed by "with", "about", "to" and the rest asks about something else ("you ok with
/// that", "you alright to drive"), so the short shape stands down for it.
pub fn asks_how_i_am(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_at = V::Undef;
    'l426: loop {
        if !(rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(2))? && rt::eq_str(&rt::index(&v_norm, &V::Int(-2))?, "with") && rt::contains(&rt::g(n::G_GREETING_ASK_SECOND_PERSON), &rt::index(&v_norm, &V::Int(-1))?)?) { break 'l426; }
        v_norm = rt::slice(&v_norm, &V::None, &V::Int(-2), &V::None)?;
    }
    if (!rt::truthy(&v_norm) || rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(8))?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if !rt::meets(&v_words, &rt::g(n::G_GREETING_ASK_SUBJECT))? {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::index(&v_norm, &V::Int(0))?, "what") {
        return Ok(V::Bool(rt::le(&v_words, &rt::g(n::G_GREETING_WHAT_SAYING))?));
    }
    if !rt::eq_str(&rt::index(&v_norm, &V::Int(0))?, "how") {
        if (rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(4))? || !rt::meets(&v_words, &rt::g(n::G_GREETING_ASK_STATE))? || !rt::meets(&v_words, &rt::g(n::G_GREETING_ASK_SECOND_PERSON))?) {
            return Ok(V::Bool(false));
        }
        v_at = 'n427: {         for x428 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let u429 = rt::unpack(&x428, 2)?;
        let v_index = u429[0].clone();
        let v_word = u429[1].clone();
        if !rt::contains(&rt::g(n::G_GREETING_ASK_STATE), &v_word)? { continue; }
        break 'n427 v_index.clone();
        }
rt::exhausted()? };
        if !{ let mut r430 = false;
        'g430: for x431 in rt::iter(&rt::slice(&v_norm, &V::None, &v_at, &V::None)?)? {
        let v_word = x431;
        if rt::contains(&rt::g(n::G_GREETING_ASK_SECOND_PERSON), &v_word)? { r430 = true; break 'g430; }
        }
r430 } {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(!(rt::gt(&V::int(rt::len(&v_norm)?), &rt::add(&v_at, &V::Int(1))?)? && rt::contains(&rt::g(n::G_GREETING_ASK_ABOUT_SOMETHING), &rt::index(&v_norm, &rt::add(&v_at, &V::Int(1))?)?)?)));
    }
    return Ok(V::Bool(rt::le(&v_words, &rt::g(n::G_GREETING_ASK_WORDS))?));
}
static SIG_asks_how_i_am: rt::Sig = rt::Sig { name: "asks_how_i_am", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the body of the line before the tag is a plan or an event with a time.
pub fn _tag_tells_a_plan(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_body = V::Undef;
    v_body = rt::slice(&v_norm, &V::None, &V::Int(-1), &V::None)?;
    if { let mut r432 = false;
    'g432: for x433 in rt::iter(&v_body)? {
    let v_word = x433;
    if rt::contains(&rt::g(n::G_TAG_PLAN), &v_word)? { r432 = true; break 'g432; }
    }
r432 } {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool({ let mut r434 = false;
    'g434: for x435 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_body, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
    let u436 = rt::unpack(&x435, 2)?;
    let v_index = u436[0].clone();
    let v_word = u436[1].clone();
    if (rt::eq_str(&v_word, "at") && rt::contains(&rt::g(n::G_TAG_TIME_NUMBER), &rt::index(&v_body, &rt::add(&v_index, &V::Int(1))?)?)?) { r434 = true; break 'g434; }
    }
r434 }));
}
static SIG__tag_tells_a_plan: rt::Sig = rt::Sig { name: "_tag_tells_a_plan", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the body before the tag says something the bot could confirm.
pub fn _tag_checks_a_fact(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_body = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    v_body = rt::slice(&v_norm, &V::None, &V::Int(-1), &V::None)?;
    'l438: for x437 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_body, &V::None, &V::Int(-1), &V::None)?], &[])?)? {
        let w439 = x437;
        let u439 = rt::unpack(&w439, 2)?;
        v_index = u439[0].clone();
        v_word = u439[1].clone();
        if (rt::contains(&rt::g(n::G_TAG_CHECKABLE), &v_word)? && rt::eq_str(&rt::index(&v_body, &rt::add(&v_index, &V::Int(1))?)?, "be")) {
            return Ok(V::Bool(false));
        }
    }
    return Ok(V::Bool({ let mut r440 = false;
    'g440: for x441 in rt::iter(&v_body)? {
    let v_word = x441;
    if rt::contains(&rt::g(n::G_TAG_CHECKABLE), &v_word)? { r440 = true; break 'g440; }
    }
r440 }));
}
static SIG__tag_checks_a_fact: rt::Sig = rt::Sig { name: "_tag_checks_a_fact", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line ends by asking the other person to agree with it.
///
/// The tag is not a question word, so the line used to read as news and got "Noted: ..."
/// or "I'm listening" instead of an answer. Only the end of the line is read, and "right"
/// needs a word in front that can end a statement: "im board right" is a tag, while
/// "im doing everything right", "ur right" and "i cant do anything right" are not.
pub fn _asks_for_confirmation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    if (rt::lt(&V::int(rt::len(&v_norm)?), &V::Int(3))? || !rt::contains(&rt::g(n::G_TAG_ENDINGS), &rt::index(&v_norm, &V::Int(-1))?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&self::_opens_question(&[v_norm.clone()])?) || rt::truthy(&self::_asks_the_bot(&[v_norm.clone()])?) || rt::truthy(&self::_tag_tells_a_plan(&[v_norm.clone()])?) || !rt::truthy(&self::_tag_checks_a_fact(&[v_norm.clone()])?)) {
        return Ok(V::Bool(false));
    }
    if rt::eq_str(&rt::index(&v_norm, &V::Int(-1))?, "right") {
        if rt::truthy(&rt::method(&rt::index(&v_norm, &V::Int(-2))?, "endswith", &[rt::k(K + 159).clone()], &[])?) {
            return Ok(V::Bool(false));
        }
        return Ok(V::Bool(!rt::contains(&rt::g(n::G_TAG_RIGHT_NOT), &rt::index(&v_norm, &V::Int(-2))?)?));
    }
    return Ok(V::Bool(rt::ge(&V::int(rt::len(&v_norm)?), &V::Int(4))?));
}
static SIG__asks_for_confirmation: rt::Sig = rt::Sig { name: "_asks_for_confirmation", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks the bot about its own day.
pub fn _asks_about_the_bot_day(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_line = V::Undef;
    v_words = self::_ask_words(&[v_norm.clone()])?;
    if !rt::truthy(&v_words) {
        return Ok(V::Bool(false));
    }
    v_line = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    return Ok(V::Bool({ let mut r442 = false;
    'g442: for x443 in rt::iter(&rt::g(n::G_BOT_DAY_SHAPES))? {
    let v_shape = x443;
    if rt::truthy(&rt::method(&v_shape, "fullmatch", &[v_line.clone()], &[])?) { r442 = true; break 'g442; }
    }
r442 }));
}
static SIG__asks_about_the_bot_day: rt::Sig = rt::Sig { name: "_asks_about_the_bot_day", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for "how do you spend your time" and its neighbours, in the words they are typed.
pub fn _asks_how_it_spends_its_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::truthy(&v_norm) || rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(12))?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if !rt::meets(&v_words, &rt::const_set(rt::k(K + 118), true))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_SPENDS_ITS_TIME), "search", &[rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?], &[])?)));
}
static SIG__asks_how_it_spends_its_time: rt::Sig = rt::Sig { name: "_asks_how_it_spends_its_time", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for "you busy tonight" and its neighbours: the bot, a time, and nothing else.
pub fn _asks_whether_the_bot_is_about(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    if (!rt::truthy(&v_norm) || rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(6))?) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if !rt::meets(&v_words, &rt::const_set(rt::k(K + 160), true))? {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::g(n::G_FIRST_PERSON))? {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::g(n::G_MANNERS_WORDS))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::meets(&v_words, &rt::g(n::G_ABOUT_AT_A_TIME))? || rt::meets(&v_words, &rt::g(n::G_FREE_OR_BUSY))?)));
}
static SIG__asks_whether_the_bot_is_about: rt::Sig = rt::Sig { name: "_asks_whether_the_bot_is_about", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the whole line asks how the bot is filling its time, however it is spelled.
///
/// "what are you up to", "whatcha doing today", "watcha up to mate". The same words put any
/// other way are a different ask: "u up" is whether anyone is there, and "what are you doing
/// with that" is about the thing in the person's hand, so the line has to open on `what` and
/// be made of nothing but the ask itself.
pub fn the_manners_question(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_lead = V::Undef;
    let mut v_words = V::Undef;
    v_lead = V::Int(0);
    'l444: loop {
        if !(rt::lt(&v_lead, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::g(n::G_UP_TO_LEADS), &rt::index(&v_norm, &v_lead)?)?) { break 'l444; }
        let z445 = V::Int(1);
        rt::iadd(&mut v_lead, &z445)?;
    }
    v_norm = rt::slice(&v_norm, &v_lead, &V::None, &V::None)?;
    if (!rt::truthy(&v_norm) || (!rt::contains(&rt::g(n::G_MANNERS_OPENERS), &rt::index(&v_norm, &V::Int(0))?)? && !rt::contains(&rt::g(n::G_SAYS_WHAT_ARE_YOU), &rt::index(&v_norm, &V::Int(0))?)?)) {
        return Ok(V::Bool(false));
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if (!rt::meets(&rt::const_set(rt::k(K + 93), true), &v_words)? && !rt::contains(&rt::g(n::G_SAYS_WHAT_ARE_YOU), &rt::index(&v_norm, &V::Int(0))?)?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_words, rt::k(K + 161 /* been */))? && rt::meets(&rt::const_set(rt::k(K + 162), false), &v_words)?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_words, rt::k(K + 163 /* busy */))? && rt::meets(&rt::const_set(rt::k(K + 164), false), &v_words)?) {
        return Ok(V::Bool(rt::le(&v_words, &rt::g(n::G_KEEPS_BUSY_SHAPE))?));
    }
    if !rt::meets(&rt::const_set(rt::k(K + 165), true), &v_words)? {
        return Ok(V::Bool(false));
    }
    if (rt::meets(&v_words, &rt::g(n::G_WHEN_IN_THE_ASK))? && !rt::meets(&rt::const_set(rt::k(K + 166), true), &v_words)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r446 = true;
    'g446: for x447 in rt::iter(&v_norm)? {
    let v_word = x447;
    if !(rt::contains(&rt::g(n::G_DOING_FILLER), &v_word)? || rt::contains(&rt::g(n::G_WHEN_IN_THE_ASK), &v_word)?) { r446 = false; break 'g446; }
    }
r446 }));
}
static SIG_the_manners_question: rt::Sig = rt::Sig { name: "the_manners_question", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for "what's new with you" and the same ask in the words people type it in.
pub fn _asks_what_is_new_with_the_bot(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(9))?) {
        return Ok(V::Bool(false));
    }
    if !rt::meets(&v_words, &rt::const_set(rt::k(K + 167), true))? {
        return Ok(V::Bool(false));
    }
    if !rt::meets(&v_words, &rt::g(n::G_NEW_FRAME))? {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::g(n::G_NEW_ASK_AHEAD))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::le(&v_words, &rt::g(n::G_NEW_ASK_WORDS))?));
}
static SIG__asks_what_is_new_with_the_bot: rt::Sig = rt::Sig { name: "_asks_what_is_new_with_the_bot", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for a line whose whole content is asking the bot how it is filling its time.
pub fn _asks_what_the_bot_is_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    if (!rt::truthy(&v_norm) || rt::gt(&V::int(rt::len(&v_norm)?), &V::Int(10))?) {
        return Ok(V::Bool(false));
    }
    if !(rt::meets(&rt::const_set(rt::k(K + 168), false), &rt::b(B::set, &[v_norm.clone()], &[])?)? || rt::contains(rt::k(K + 169), &rt::index(&v_norm, &V::Int(-1))?)? || rt::contains(&v_norm, rt::k(K + 113 /* up */))?) {
        return Ok(V::Bool(false));
    }
    if (rt::le(&rt::const_set(rt::k(K + 170), false), &rt::b(B::set, &[v_norm.clone()], &[])?)? && rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_GOING_ON_WHEN))?) {
        return Ok(V::Bool(false));
    }
    if { let mut r448 = true;
    'g448: for x449 in rt::iter(&v_norm)? {
    let v_word = x449;
    if !rt::contains(&rt::g(n::G_DOING_FILLER), &v_word)? { r448 = false; break 'g448; }
    }
r448 } {
        return Ok(V::Bool(true));
    }
    return Ok(self::_asks_what_the_bot_has_been_doing(&[v_norm.clone()])?);
}
static SIG__asks_what_the_bot_is_doing: rt::Sig = rt::Sig { name: "_asks_what_the_bot_is_doing", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True for the same ask with the time named, as long as that time has already gone.
///
/// "what did you do yesterday", "what were you up to at the weekend", "where were you last
/// night": the bot has no yesterday and no Saturday, so the honest answer is that it has
/// nothing of its own to report. Read as ordinary questions these went to the search hedge, to
/// the weekend-plan advice, or to "we're still at the beginning" as if the person had said what
/// they did. A day still to come is not this ask (`STILL_COMING`), and neither is a line that
/// puts the past auxiliary to work on a thing: "what did you do with the leftover paint".
pub fn _asks_what_the_bot_has_been_doing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if !rt::meets(&v_words, &rt::const_set(rt::k(K + 167), true))? {
        return Ok(V::Bool(false));
    }
    if rt::meets(&v_words, &rt::g(n::G_STILL_COMING))? {
        return Ok(V::Bool(false));
    }
    if !rt::meets(&v_words, &rt::g(n::G_BEEN_SAID))? {
        return Ok(V::Bool(false));
    }
    if (!rt::meets(&v_words, &rt::const_set(rt::k(K + 171), true))? && !rt::meets(&v_words, &rt::g(n::G_BEEN_WHEN))?) {
        return Ok(V::Bool(false));
    }
    if (rt::contains(&v_words, rt::k(K + 84 /* where */))? && rt::meets(&v_words, &rt::g(n::G_SPENT_TIME))? && rt::meets(&v_words, &rt::const_set(rt::k(K + 172), true))?) {
        return Ok(V::Bool(true));
    }
    if !rt::meets(&v_words, &rt::const_set(rt::k(K + 173), true))? {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r450 = true;
    'g450: for x451 in rt::iter(&v_norm)? {
    let v_word = x451;
    if !(rt::contains(&rt::g(n::G_DOING_FILLER), &v_word)? || rt::contains(&rt::g(n::G_BEEN_WHEN), &v_word)? || rt::contains(&rt::g(n::G_BEEN_SAID), &v_word)?) { r450 = false; break 'g450; }
    }
r450 }));
}
static SIG__asks_what_the_bot_has_been_doing: rt::Sig = rt::Sig { name: "_asks_what_the_bot_has_been_doing", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// Whether the words ask the bot to pick something out, rather than describe the speaker.
pub fn _wants_a_recommendation(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_before = V::Undef;
    let mut v_after = V::Undef;
    if (rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_COMPARATIVE))? && rt::truthy(&rt::method(&rt::g(n::G_COMPARISON), "search", &[rt::add(&rt::add(rt::k(K + 1 /*   */), &v_text)?, rt::k(K + 1 /*   */))?], &[])?)) {
        return Ok(V::Bool(true));
    }
    'l453: for x452 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w454 = x452;
        let u454 = rt::unpack(&w454, 2)?;
        v_index = u454[0].clone();
        v_word = u454[1].clone();
        if !rt::contains(&rt::g(n::G_COMPARATIVE), &v_word)? {
            continue 'l453;
        }
        v_before = if rt::truthy(&v_index) { rt::index(&v_norm, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
        v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
        if (rt::contains(&rt::g(n::G_A_PERSON_AFTER), &v_after)? && !(rt::contains(rt::k(K + 174), &v_after)? && rt::eq(&rt::slice(&v_norm, &rt::add(&v_index, &V::Int(2))?, &rt::add(&v_index, &V::Int(3))?, &V::None)?, &V::list(vec![rt::k(K + 175 /* for */).clone()])))) {
            continue 'l453;
        }
        if (!rt::contains(&rt::g(n::G_DESCRIBES), &v_before)? && !rt::contains(&rt::g(n::G_AFTER_COMPARATIVE), &v_after)?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::sub(&rt::g(n::G_RECOMMEND), &rt::g(n::G_COMPARATIVE))?)?));
}
static SIG__wants_a_recommendation: rt::Sig = rt::Sig { name: "_wants_a_recommendation", params: &["norm", "text"], positional: 2, vararg: false, kwarg: false };

/// The (start, end) of the words a thank you's "for" takes, or None when it is not one.
///
/// "thanks for the advice", "thanks a lot for the pointers", "thank you for the ideas": the
/// words before the "for" are the courtesy itself and words that only measure it.
pub fn _the_thing_a_thank_you_is_for(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_at = V::Undef;
    let mut v_word = V::Undef;
    let mut v_end = V::Undef;
    let mut v_run = V::Undef;
    if (!rt::truthy(&v_norm) || !rt::truthy(&self::_starts_with(&[v_norm.clone(), rt::g(n::G_THANKS)])?)) {
        return Ok(V::None);
    }
    'l456: for x455 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_norm, &V::None, &V::Int(5), &V::None)?], &[])?)? {
        let w457 = x455;
        let u457 = rt::unpack(&w457, 2)?;
        v_at = u457[0].clone();
        v_word = u457[1].clone();
        if !rt::eq_str(&v_word, "for") {
            continue 'l456;
        }
        if { let mut r458 = false;
        'g458: for x459 in rt::iter(&rt::slice(&v_norm, &V::None, &v_at, &V::None)?)? {
        let v_w = x459;
        if (!rt::contains(&rt::g(n::G_COURTESY_WORD), &v_w)? && !rt::contains(&rt::g(n::G_GRATITUDE_OBJECT), &v_w)?) { r458 = true; break 'g458; }
        }
r458 } {
            continue 'l456;
        }
        v_end = rt::add(&v_at, &V::Int(1))?;
        'l460: loop {
            if !(rt::lt(&v_end, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::bit_or(&rt::bit_or(&rt::g(n::G_GRATITUDE_OBJECT), &rt::g(n::G_RECOMMEND))?, &rt::g(n::G_TIP_WORDS))?, &rt::index(&v_norm, &v_end)?)?) { break 'l460; }
            if (rt::gt(&v_end, &rt::add(&v_at, &V::Int(1))?)? && rt::contains(&rt::g(n::G_GRATITUDE_ASK_AGAIN), &rt::index(&v_norm, &v_end)?)?) {
                break 'l460;
            }
            let z461 = V::Int(1);
            rt::iadd(&mut v_end, &z461)?;
        }
        if rt::gt(&v_end, &rt::add(&v_at, &V::Int(1))?)? {
            'l462: loop {
                if !(rt::lt(&rt::add(&v_end, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::g(n::G_GRATITUDE_JOINERS), &rt::index(&v_norm, &v_end)?)?) { break 'l462; }
                v_run = rt::add(&v_end, &V::Int(1))?;
                'l463: loop {
                    if !(rt::lt(&v_run, &V::int(rt::len(&v_norm)?))? && rt::contains(&rt::bit_or(&rt::bit_or(&rt::g(n::G_GRATITUDE_OBJECT), &rt::g(n::G_RECOMMEND))?, &rt::g(n::G_TIP_WORDS))?, &rt::index(&v_norm, &v_run)?)?) { break 'l463; }
                    let z464 = V::Int(1);
                    rt::iadd(&mut v_run, &z464)?;
                }
                if rt::eq(&v_run, &rt::add(&v_end, &V::Int(1))?) {
                    break 'l462;
                }
                if (rt::lt(&v_run, &V::int(rt::len(&v_norm)?))? && rt::eq_str(&rt::index(&v_norm, &v_run)?, "for")) {
                    break 'l462;
                }
                v_end = v_run.clone();
            }
            return Ok(V::tuple(vec![v_at.clone(), v_end.clone()]));
        }
    }
    return Ok(V::None);
}
static SIG__the_thing_a_thank_you_is_for: rt::Sig = rt::Sig { name: "_the_thing_a_thank_you_is_for", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// What the line asks for, as a set of short labels.
pub fn _asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_thing = V::Undef;
    let mut v_left = V::Undef;
    v_thing = self::_the_thing_a_thank_you_is_for(&[v_norm.clone()])?;
    if rt::truthy(&v_thing) {
        v_left = rt::add(&rt::slice(&v_norm, &V::None, &rt::index(&v_thing, &V::Int(0))?, &V::None)?, &rt::slice(&v_norm, &rt::index(&v_thing, &V::Int(1))?, &V::None, &V::None)?)?;
        return Ok(self::_ask_labels(&[v_left.clone(), rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::method(rt::k(K + 1 /*   */), "join", &[v_left.clone()], &[])?)?, rt::k(K + 1 /*   */))?])?);
    }
    return Ok(self::_ask_labels(&[v_norm.clone(), v_text.clone()])?);
}
static SIG__asks: rt::Sig = rt::Sig { name: "_asks", params: &["norm", "text"], positional: 2, vararg: false, kwarg: false };

/// True for a bare "what is X" that asks what the thing is, and False for the rest.
///
/// The head word decides most of it (see NOT_A_DEFINITION_HEAD), and a possessive head - "what
/// is peru's capital" - asks about somebody's thing rather than the meaning of a word.
pub fn _a_bare_definition(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_found = V::Undef;
    let mut v_head = V::Undef;
    v_found = rt::method(&rt::g(n::G_BARE_DEFINITION), "search", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_found) {
        return Ok(V::Bool(false));
    }
    v_head = rt::lower(&rt::method(&v_found, "group", &[V::Int(1)], &[])?)?;
    if (rt::truthy(&rt::method(&v_head, "endswith", &[rt::k(K + 176).clone()], &[])?) || rt::truthy(&rt::b(B::re_search, &[rt::k(K + 177 /* \\d */).clone(), v_head.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 178 /* \\s*s\\b */).clone(), rt::slice(&v_text, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?], &[])?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(!rt::contains(&rt::g(n::G_NOT_A_DEFINITION_HEAD), &v_head)?));
}
static SIG__a_bare_definition: rt::Sig = rt::Sig { name: "_a_bare_definition", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The asks the line itself makes, gratitude already taken off.
pub fn _ask_labels(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_asks = V::Undef;
    let mut v_words = V::Undef;
    let mut v_label = V::Undef;
    let mut v_digits = V::Undef;
    v_asks = rt::b(B::set, &[], &[])?;
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    if (rt::truthy(&self::_asks_the_room(&[v_norm.clone()])?) && rt::contains(&rt::g(n::G_ASK_FOR_A_NAME), &rt::index(&v_norm, &V::Int(1))?)?) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 179 /* recommend */).clone()], &[])?;
    }
    if rt::contains(&v_words, rt::k(K + 115 /* how */))? {
        if rt::contains(&v_words, rt::k(K + 180 /* long */))? {
            let _ = rt::method(&v_asks, "add", &[rt::k(K + 181 /* how_long */).clone()], &[])?;
        } else {
            if (rt::contains(&v_words, rt::k(K + 117 /* much */))? || rt::contains(&v_words, rt::k(K + 116 /* many */))?) {
                let _ = rt::method(&v_asks, "add", &[rt::k(K + 182 /* how_much */).clone()], &[])?;
            } else {
                if (rt::contains(&v_words, rt::k(K + 183 /* often */))? || rt::contains(&v_words, rt::k(K + 184 /* frequently */))?) {
                    let _ = rt::method(&v_asks, "add", &[rt::k(K + 185 /* how_often */).clone()], &[])?;
                } else {
                    let _ = rt::method(&v_asks, "add", &[rt::k(K + 115 /* how */).clone()], &[])?;
                }
            }
        }
    }
    'l466: for x465 in rt::iter(rt::k(K + 186))? {
        v_label = x465;
        if rt::contains(&v_words, &v_label)? {
            let _ = rt::method(&v_asks, "add", &[v_label.clone()], &[])?;
        }
    }
    if (rt::truthy(&self::_wants_a_recommendation(&[v_norm.clone(), v_text.clone()])?) || rt::truthy(&self::_has_any(&[v_text.clone(), rt::g(n::G_RECOMMEND_PHRASES)])?) || rt::truthy(&self::_asks_for_tips(&[v_text.clone(), v_norm.clone()])?)) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 179 /* recommend */).clone()], &[])?;
    }
    if (rt::truthy(&self::_has_any(&[v_text.clone(), rt::g(n::G_STEPS)])?) || rt::truthy(&rt::method(&rt::g(n::G_STEPS_WORD), "search", &[v_text.clone()], &[])?) || rt::truthy(&self::_asks_for_help(&[v_text.clone()])?)) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 187 /* steps */).clone()], &[])?;
    }
    if rt::truthy(&self::_has_any(&[v_text.clone(), rt::g(n::G_OPINION)])?) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 188 /* opinion */).clone()], &[])?;
    }
    if (rt::truthy(&self::_has_any(&[v_text.clone(), rt::g(n::G_COMPARE)])?) || rt::meets(&v_words, &rt::const_set(rt::k(K + 189), false))?) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 190 /* compare */).clone()], &[])?;
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G_ASKS_ABOUT_A_PERSON), "search", &[v_text.clone()], &[])?) && (rt::truthy(&self::_has_any(&[v_text.clone(), rt::g(n::G_DEFINITION)])?) || rt::truthy(&self::_a_bare_definition(&[v_text.clone()])?))) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 191 /* definition */).clone()], &[])?;
    }
    v_digits = V::Bool(rt::truthy(&rt::b(B::re_search, &[rt::k(K + 177 /* \\d */).clone(), rt::method(&rt::g(n::G_A_DATE_FIGURE), "sub", &[rt::k(K + 1 /*   */).clone(), v_text.clone()], &[])?], &[])?));
    if (rt::meets(&v_words, &rt::g(n::G_MATH_WORDS))? || rt::contains(&v_text, rt::k(K + 192 /* % */))? || (rt::truthy(&v_digits) && rt::meets(&rt::const_set(rt::k(K + 193), true), &v_words)?)) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 194 /* maths */).clone()], &[])?;
    }
    if (rt::truthy(&self::_has_any(&[v_text.clone(), rt::k(K + 195).clone()])?) && !rt::truthy(&self::two_ends_of_one_scale(&[v_text.clone()])?) && !rt::truthy(&self::_turns_the_pair_down(&[v_text.clone()])?)) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 196 /* choice */).clone()], &[])?;
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 197), true))? {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 198 /* list */).clone()], &[])?;
    }
    if rt::meets(&v_words, &rt::const_set(rt::k(K + 199), true))? {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 200 /* write */).clone()], &[])?;
    }
    if rt::truthy(&self::_asks_a_question_coming(&[v_norm.clone(), v_text.clone()])?) {
        let _ = rt::method(&v_asks, "add", &[rt::k(K + 201 /* question_coming */).clone()], &[])?;
    }
    return Ok(rt::b(B::sorted, &[v_asks.clone()], &[])?);
}
static SIG__ask_labels: rt::Sig = rt::Sig { name: "_ask_labels", params: &["norm", "text"], positional: 2, vararg: false, kwarg: false };

pub fn _third_person(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_stem = a[0].clone();
    if (rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(2))? && rt::truthy(&rt::method(&v_stem, "endswith", &[rt::k(K + 202 /* y */).clone()], &[])?) && !rt::contains(rt::k(K + 51 /* aeiouy */), &rt::index(&v_stem, &V::Int(-2))?)?) {
        return Ok(rt::add(&rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 203 /* ies */))?);
    }
    if rt::truthy(&rt::method(&v_stem, "endswith", &[rt::k(K + 204).clone()], &[])?) {
        return Ok(rt::add(&v_stem, rt::k(K + 205 /* es */))?);
    }
    return Ok(rt::add(&v_stem, rt::k(K + 6 /* s */))?);
}
static SIG__third_person: rt::Sig = rt::Sig { name: "_third_person", params: &["stem"], positional: 1, vararg: false, kwarg: false };

/// True when this word is a verb here rather than a thing the question is about.
pub fn _verb_form(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_word = a[0].clone();
    let mut v_auxiliary = a[1].clone();
    if (rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 4 /* ing */).clone()], &[])?) && !rt::contains(&rt::g(n::G_PAST_AUX), &v_auxiliary)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_VERB_FORMS), &v_word)?));
}
static SIG__verb_form: rt::Sig = rt::Sig { name: "_verb_form", params: &["word", "auxiliary"], positional: 2, vararg: false, kwarg: false };

/// True for a verbless line that names a thing and a place: a request for options there.
pub fn noun_phrase_request(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l467: Vec<V> = Vec::new();
    for x468 in rt::iter(&rt::index(&v_line, rt::k(K + 206 /* norm */))?)? {
    let v_word = x468;
    if !rt::truthy(&v_word) { continue; }
    l467.push(v_word.clone());
    }
l467 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G_NOUN_REQUEST_MAX))? || rt::truthy(&rt::index(&rt::index(&v_line, rt::k(K + 207 /* signals */))?, rt::k(K + 208 /* question_mark */))?)) {
        return Ok(V::Bool(false));
    }
    if { let mut r469 = false;
    'g469: for x470 in rt::iter(&v_words)? {
    let v_word = x470;
    if rt::contains(&rt::g(n::G_NOUN_REQUEST_SELF), &v_word)? { r469 = true; break 'g469; }
    }
r469 } {
        return Ok(V::Bool(false));
    }
    if { let mut r471 = false;
    'g471: for x472 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
    let u473 = rt::unpack(&x472, 2)?;
    let v_index = u473[0].clone();
    let v_word = u473[1].clone();
    if (rt::contains(&rt::g(n::G_VERBISH), &v_word)? && !rt::eq(&rt::slice(&v_words, &rt::sub(&v_index, &V::Int(1))?, &v_index, &V::None)?, &V::list(vec![rt::k(K + 141 /* to */).clone()]))) { r471 = true; break 'g471; }
    }
r471 } {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::ge(&V::int(rt::len(&v_words)?), &V::Int(2))? && { let mut r476 = false;
    'g476: for x477 in rt::iter(&v_words)? {
    let v_word = x477;
    if rt::contains(&rt::g(n::G_PLACE_WORD), &v_word)? { r476 = true; break 'g476; }
    }
r476 })));
}
static SIG_noun_phrase_request: rt::Sig = rt::Sig { name: "noun_phrase_request", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The activity the person is into, else None: `{"text", "words", "shape"}`.
///
/// `text` is the activity as typed ("im really into baking at the moment" -> "baking"), `words`
/// the same split up for matching, and `shape` is "started" for somebody beginning it ("ive got
/// into yoga", "im getting into gardening") and "doing" for somebody already at it ("im into
/// running").
pub fn taking_up(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_text = V::Undef;
    let mut v_match = V::Undef;
    let mut v_thing = V::Undef;
    let mut v_words = V::Undef;
    v_text = rt::str(&{ let o479 = rt::get(&{ let o481 = v_read.clone(); if rt::truthy(&o481) { o481 } else { V::dict(rt::Dict::default()) } }, rt::k(K + 210 /* clean */))?; if rt::truthy(&o479) { o479 } else { { let o478 = rt::get(&v_line, rt::k(K + 209 /* text */))?; if rt::truthy(&o478) { o478 } else { rt::k(K + 2 /*  */).clone() } } } });
    v_text = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 211 /* ['’] */).clone(), rt::k(K + 2 /*  */).clone(), v_text.clone()], &[])?)?;
    if (!rt::truthy(&v_text) || rt::contains(&rt::rem(rt::k(K + 212 /*  %s  */), &rt::lower(&v_text)?)?, rt::k(K + 213 /*  not  */))?) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::b(B::re_match, &[rt::k(K + 214 /* \\W*(?:am|is|are|was|were)\\s+(?:i|we|you|they|he|she)\\b */).clone(), v_text.clone(), V::Int(2)], &[])?) {
        return Ok(V::None);
    }
    v_match = rt::method(&rt::g(n::G_INTEREST_HEAD), "match", &[v_text.clone()], &[])?;
    if !rt::truthy(&v_match) {
        return Ok(V::None);
    }
    v_thing = rt::strip(&rt::method(&rt::g(n::G_INTEREST_TAIL), "sub", &[rt::k(K + 2 /*  */).clone(), rt::method(&rt::method(&v_match, "group", &[rt::k(K + 104 /* thing */).clone()], &[])?, "strip", &[rt::k(K + 11 /*  .,!? */).clone()], &[])?], &[])?)?;
    v_words = rt::split(&v_thing)?;
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(4))?) {
        return Ok(V::None);
    }
    if (rt::contains(&rt::g(n::G_INTEREST_NOT), &rt::index(&v_words, &V::Int(0))?)? || (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(1))? && rt::contains(&rt::g(n::G_INTEREST_NOT), &rt::index(&v_words, &V::Int(1))?)?)) {
        return Ok(V::None);
    }
    v_thing = rt::lower(&v_thing)?;
    if !rt::truthy(&v_thing) {
        return Ok(V::None);
    }
    return Ok({ let mut d482 = rt::Dict::default();
rt::dict_put(&mut d482, rt::k(K + 209 /* text */).clone(), v_thing.clone())?;
rt::dict_put(&mut d482, rt::k(K + 215 /* words */).clone(), v_words.clone())?;
rt::dict_put(&mut d482, rt::k(K + 216 /* shape */).clone(), if rt::truthy(&rt::method(&rt::g(n::G_STARTED_OUT), "search", &[v_text.clone()], &[])?) { rt::k(K + 217 /* started */).clone() } else { rt::k(K + 218 /* doing */).clone() })?;
rt::dict_put(&mut d482, rt::k(K + 219 /* back */).clone(), V::Bool(rt::truthy(&rt::method(&rt::g(n::G_BACK_INTO), "search", &[v_text.clone()], &[])?)))?;
V::dict(d482) });
}
static SIG_taking_up: rt::Sig = rt::Sig { name: "taking_up", params: &["line", "read"], positional: 2, vararg: false, kwarg: false };

/// True when a clause only names the thing: "my cat", "the boiler", "milo".
///
/// A clause with a verb in it says something about the thing, so a question after it is the
/// person's own question ("my back hurts, can i take ibuprofen").
pub fn _bare_subject(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clause = a[0].clone();
    let mut v_word = V::Undef;
    let mut v_first = V::Undef;
    if !rt::truthy(&v_clause) {
        return Ok(V::Bool(false));
    }
    'l484: for x483 in rt::iter(&v_clause)? {
        v_word = x483;
        if (rt::contains(&rt::g(n::G_VERBISH), &v_word)? || (rt::gt(&V::int(rt::len(&v_word)?), &V::Int(3))? && rt::truthy(&rt::method(&v_word, "endswith", &[rt::k(K + 24).clone()], &[])?))) {
            return Ok(V::Bool(false));
        }
    }
    v_first = rt::index(&v_clause, &V::Int(0))?;
    if rt::contains(&rt::g(n::G_DETERMINERS), &v_first)? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::eq(&V::int(rt::len(&v_clause)?), &V::Int(1)) && !rt::contains(&rt::g(n::G_NOT_A_SUBJECT), &v_first)?)));
}
static SIG__bare_subject: rt::Sig = rt::Sig { name: "_bare_subject", params: &["clause"], positional: 1, vararg: false, kwarg: false };

/// True when this clause only finishes the sentence the clause before it started.
pub fn _continues_the_sentence(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clauses = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_clause = V::Undef;
    if (rt::lt(&v_index, &V::Int(1))? || !rt::truthy(&self::_bare_subject(&[rt::index(&v_clauses, &rt::sub(&v_index, &V::Int(1))?)?])?)) {
        return Ok(V::Bool(false));
    }
    v_clause = rt::index(&v_clauses, &v_index)?;
    if { let mut r485 = false;
    'g485: for x486 in rt::iter(&rt::slice(&v_clause, &V::Int(1), &V::Int(3), &V::None)?)? {
    let v_word = x486;
    if rt::contains(&rt::g(n::G_SUBJECT_OF_ITS_OWN), &v_word)? { r485 = true; break 'g485; }
    }
r485 } {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_WH_CONTINUES), &rt::index(&v_clause, &V::Int(0))?)? {
        return Ok(V::Bool(true));
    }
    if !rt::contains(&rt::g(n::G_YESNO_STARTS), &rt::index(&v_clause, &V::Int(0))?)? {
        return Ok(V::Bool(false));
    }
    return Ok({ let o487 = V::Bool(rt::ge(&v_index, &V::Int(2))?); if !rt::truthy(&o487) { o487 } else { self::_bare_subject(&[rt::index(&v_clauses, &rt::sub(&v_index, &V::Int(2))?)?])? } });
}
static SIG__continues_the_sentence: rt::Sig = rt::Sig { name: "_continues_the_sentence", params: &["clauses", "index"], positional: 2, vararg: false, kwarg: false };

/// True when this feeling word is the thing the line rules out, not the state it is in.
pub fn denied(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_cue = a[1].clone();
    let mut v_match = V::Undef;
    'l489: for x488 in rt::iter(&rt::b(B::re_finditer, &[rt::add(&rt::add(rt::k(K + 15 /* \\b */), &rt::b(B::re_escape, &[v_cue.clone()], &[])?)?, rt::k(K + 15 /* \\b */))?, v_text.clone()], &[])?)? {
        v_match = x488;
        if rt::truthy(&rt::method(&rt::g(n::G_DENY_BEFORE), "search", &[rt::slice(&v_text, &V::None, &rt::method(&v_match, "start", &[], &[])?, &V::None)?], &[])?) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG_denied: rt::Sig = rt::Sig { name: "denied", params: &["text", "cue"], positional: 2, vararg: false, kwarg: false };

/// True when the word at `index` is said about how the speaker is: "im ok", "im not ok",
/// "we are doing ok". The words in between are the verb, a negator and the amount.
pub fn _a_state_of_the_speaker(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_verb = V::Undef;
    let mut v_back = V::Undef;
    let mut v_word = V::Undef;
    v_verb = V::Bool(false);
    v_back = rt::sub(&v_index, &V::Int(1))?;
    'l490: loop {
        if !(rt::ge(&v_back, &V::Int(0))? && rt::le(&rt::sub(&v_index, &v_back)?, &V::Int(4))?) { break 'l490; }
        v_word = rt::index(&v_norm, &v_back)?;
        if rt::contains(&rt::g(n::G_SPEAKER), &v_word)? {
            return Ok(v_verb.clone());
        }
        if rt::contains(&rt::g(n::G_STATING_VERB), &v_word)? {
            v_verb = V::Bool(true);
        } else {
            if (!rt::contains(&rt::g(n::G_NEGATORS), &v_word)? && !rt::contains(&rt::g(n::G_NEGATION_SKIP), &v_word)?) {
                return Ok(V::Bool(false));
            }
        }
        let z491 = V::Int(1);
        rt::isub(&mut v_back, &z491)?;
    }
    return Ok(V::Bool(false));
}
static SIG__a_state_of_the_speaker: rt::Sig = rt::Sig { name: "_a_state_of_the_speaker", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// Whether the asking or sending word comes before the letter that arrived.
///
/// "i asked for a letter from the bank" is the speaker asking for one, so advice on how to
/// answer it is the wrong direction. But a letter that arrived can ask for something itself -
/// "i got a letter from the council asking me to call" is still a letter to them, and the word
/// that names the asking sits after the word that says it arrived. So the veto only reaches as
/// far as the received word, the same way `_a_letter_someone_else_got` places the possessive.
pub fn _asks_for_it_rather_than_got_it(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_arrived = V::Undef;
    v_arrived = 'n492: {     for x493 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u494 = rt::unpack(&x493, 2)?;
    let v_index = u494[0].clone();
    let v_word = u494[1].clone();
    if !rt::contains(&rt::g(n::G_LETTER_RECEIVED), &v_word)? { continue; }
    break 'n492 v_index.clone();
    }
V::None };
    if rt::is_none(&v_arrived) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool({ let mut r495 = false;
    'g495: for x496 in rt::iter(&rt::slice(&v_norm, &V::None, &rt::add(&v_arrived, &V::Int(1))?, &V::None)?)? {
    let v_word = x496;
    if rt::contains(&rt::g(n::G_LETTER_ASKED_FOR), &v_word)? { r495 = true; break 'g495; }
    }
r495 }));
}
static SIG__asks_for_it_rather_than_got_it: rt::Sig = rt::Sig { name: "_asks_for_it_rather_than_got_it", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// Whether a possessive in front of the letter names a person other than the speaker.
///
/// "my neighbour got a letter from the council" and "my wife got a letter from the school" are
/// letters to them, not to the person writing, so there is nothing for them to answer. The
/// possessive has to sit before the letter word to count, and "i got my letter from the
/// council" names the letter itself, so that one keeps its summons.
pub fn _a_letter_someone_else_got(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_verb = a[1].clone();
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_after = V::Undef;
    'l498: for x497 in rt::iter(&rt::b(B::enumerate, &[rt::slice(&v_norm, &V::None, &v_verb, &V::None)?], &[])?)? {
        let w499 = x497;
        let u499 = rt::unpack(&w499, 2)?;
        v_index = u499[0].clone();
        v_word = u499[1].clone();
        if rt::contains(&rt::g(n::G_LETTER_SOMEONE_ELSES), &v_word)? {
            v_after = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
            if (rt::truthy(&v_after) && !rt::contains(&rt::g(n::G_LETTER_ITSELF), &v_after)?) {
                return Ok(V::Bool(true));
            }
        }
    }
    return Ok(V::Bool(false));
}
static SIG__a_letter_someone_else_got: rt::Sig = rt::Sig { name: "_a_letter_someone_else_got", params: &["norm", "verb"], positional: 2, vararg: false, kwarg: false };

/// {"who", "shape"} when the line is someone wanting a word with the speaker, else None.
///
/// `who` is the office or person who can call them in, `shape` is what they asked for:
/// "see" (wants a word, a meeting), "written" (a letter) or "rang" (a phone call). A question
/// is left alone: "what do i do if the council write to me" is asking for advice, not news.
pub fn summons_of(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_kind = a[1].clone();
    let mut v_words = V::Undef;
    let mut v_who = V::Undef;
    let mut v_at = V::Undef;
    let mut v_phrase = V::Undef;
    let mut v_verb = V::Undef;
    let mut v_joined = V::Undef;
    let mut v_letter_first = V::Undef;
    let mut v_rang = V::Undef;
    let mut v_gap = V::Undef;
    if (!rt::truthy(&v_norm) || rt::eq_str(&v_kind, "question")) {
        return Ok(V::None);
    }
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    v_who = V::None;
    v_at = V::None;
    'l501: for x500 in rt::iter(&rt::g(n::G_SUMMONS_WHO_PHRASES))? {
        v_phrase = x500;
        if rt::contains(&rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?, &v_phrase)? {
            v_who = v_phrase.clone();
            v_at = rt::method(&v_norm, "index", &[rt::index(&rt::split(&v_phrase)?, &V::Int(0))?], &[])?;
            break 'l501;
        }
    }
    if rt::is_none(&v_who) {
        v_who = 'n502: {         for x503 in rt::iter(&v_norm)? {
        let v_word = x503;
        if !rt::contains(&rt::g(n::G_SUMMONS_WHO), &v_word)? { continue; }
        break 'n502 v_word.clone();
        }
V::None };
        v_at = if rt::truthy(&v_who) { rt::method(&v_norm, "index", &[v_who.clone()], &[])? } else { V::None };
    }
    if rt::is_none(&v_who) {
        return Ok(V::None);
    }
    v_verb = 'n504: {     for x505 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u506 = rt::unpack(&x505, 2)?;
    let v_index = u506[0].clone();
    let v_word = u506[1].clone();
    if !(rt::contains(&rt::g(n::G_SUMMONS_VERB), &v_word)? && !rt::contains(rt::k(K + 221), &v_word)?) { continue; }
    break 'n504 v_index.clone();
    }
V::None };
    if rt::is_none(&v_verb) {
        v_verb = 'n507: {         for x508 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let u509 = rt::unpack(&x508, 2)?;
        let v_index = u509[0].clone();
        let v_word = u509[1].clone();
        if !rt::contains(&rt::g(n::G_SUMMONS_VERB), &v_word)? { continue; }
        break 'n507 v_index.clone();
        }
V::None };
    }
    v_joined = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?)?, rt::k(K + 1 /*   */))?;
    v_letter_first = V::Bool((!rt::is_none(&v_verb) && rt::gt(&v_at, &v_verb)? && { let mut r510 = false;
    'g510: for x511 in rt::iter(&rt::g(n::G_SUMMONS_WRITTEN))? {
    let v_phrase = x511;
    if rt::contains(&v_joined, &v_phrase)? { r510 = true; break 'g510; }
    }
r510 } && { let mut r512 = false;
    'g512: for x513 in rt::iter(&v_norm)? {
    let v_word = x513;
    if rt::contains(&rt::g(n::G_LETTER_RECEIVED), &v_word)? { r512 = true; break 'g512; }
    }
r512 } && !rt::truthy(&self::_asks_for_it_rather_than_got_it(&[v_norm.clone()])?) && !rt::truthy(&self::_a_letter_someone_else_got(&[v_norm.clone(), v_verb.clone()])?)));
    if (rt::is_none(&v_verb) || (rt::gt(&v_at, &v_verb)? && !rt::truthy(&v_letter_first))) {
        return Ok(V::None);
    }
    if { let mut r514 = false;
    'g514: for x515 in rt::iter(&rt::slice(&v_norm, &rt::b(B::max, &[V::Int(0), rt::sub(&v_verb, &V::Int(3))?], &[])?, &v_verb, &V::None)?)? {
    let v_word = x515;
    if rt::contains(&rt::g(n::G_SUMMONS_NOT), &v_word)? { r514 = true; break 'g514; }
    }
r514 } {
        return Ok(V::None);
    }
    if (rt::truthy(&v_letter_first) || { let mut r516 = false;
    'g516: for x517 in rt::iter(&rt::g(n::G_SUMMONS_WRITTEN))? {
    let v_phrase = x517;
    if rt::contains(&v_joined, &v_phrase)? { r516 = true; break 'g516; }
    }
r516 }) {
        return Ok({ let mut d518 = rt::Dict::default();
rt::dict_put(&mut d518, rt::k(K + 222 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d518, rt::k(K + 216 /* shape */).clone(), rt::k(K + 223 /* written */).clone())?;
V::dict(d518) });
    }
    v_rang = 'n519: {     for x520 in rt::iter(&rt::g(n::G_SUMMONS_RANG))? {
    let v_phrase = x520;
    if !rt::contains(&v_joined, &v_phrase)? { continue; }
    break 'n519 v_phrase.clone();
    }
V::None };
    if rt::truthy(&v_rang) {
        v_gap = rt::slice(&rt::split(&rt::index(&rt::method(&v_joined, "split", &[v_rang.clone(), V::Int(1)], &[])?, &V::Int(1))?)?, &V::None, &V::Int(3), &V::None)?;
        if (!rt::meets(&rt::b(B::set, &[v_gap.clone()], &[])?, &rt::g(n::G_SUMMONS_CALL_DONE))? && !rt::meets(&rt::b(B::set, &[v_gap.clone()], &[])?, &rt::g(n::G_SUMMONS_SAID))?) {
            return Ok({ let mut d521 = rt::Dict::default();
rt::dict_put(&mut d521, rt::k(K + 222 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d521, rt::k(K + 216 /* shape */).clone(), rt::k(K + 224 /* rang */).clone())?;
V::dict(d521) });
        }
    }
    if !rt::meets(&v_words, &rt::b(B::set, &[rt::g(n::G_SUMMONS_WANTS)], &[])?)? {
        return Ok(V::None);
    }
    if { let mut r522 = false;
    'g522: for x523 in rt::iter(&rt::g(n::G_SUMMONS_SEE))? {
    let v_phrase = x523;
    if rt::contains(&v_joined, &v_phrase)? { r522 = true; break 'g522; }
    }
r522 } {
        return Ok({ let mut d524 = rt::Dict::default();
rt::dict_put(&mut d524, rt::k(K + 222 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d524, rt::k(K + 216 /* shape */).clone(), rt::k(K + 225 /* see */).clone())?;
V::dict(d524) });
    }
    return Ok(V::None);
}
static SIG_summons_of: rt::Sig = rt::Sig { name: "summons_of", params: &["norm", "kind"], positional: 2, vararg: false, kwarg: false };

/// True when this word closes a short line as the person it is said to.
///
/// "thanks love", "morning pet", "cheers duck" and "night night love" end with a name for the
/// person, and the line above it is one of the ones people say to somebody: a thanks, a
/// greeting, a goodbye, a yes or a no. Anything else keeps its feeling word ("i love it",
/// "theres no love between them", "i love").
pub fn _said_to_somebody(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    if (!rt::eq(&v_index, &rt::sub(&V::int(rt::len(&v_norm)?), &V::Int(1))?) || !{ let c525_0 = V::Int(2); let c525_1 = V::int(rt::len(&v_norm)?); rt::le(&c525_0, &c525_1)? && { let c525_2 = V::Int(3); rt::le(&c525_1, &c525_2)? } }) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_ADDRESSED_LINES), &rt::index(&v_norm, &V::Int(0))?)?));
}
static SIG__said_to_somebody: rt::Sig = rt::Sig { name: "_said_to_somebody", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the feeling word at `index` is naming what is wrong with the stomach.
pub fn _a_body_not_a_mood(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_forward = V::Undef;
    v_forward = if rt::lt(&rt::add(&v_index, &V::Int(1))?, &V::int(rt::len(&v_norm)?))? { rt::index(&v_norm, &rt::add(&v_index, &V::Int(1))?)? } else { V::None };
    return Ok(V::Bool(rt::contains(&rt::g(n::G_STOMACH_WORDS), &v_forward)?));
}
static SIG__a_body_not_a_mood: rt::Sig = rt::Sig { name: "_a_body_not_a_mood", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the whole line asks what the bot's own last answer meant.
///
/// "what do you mean", "what does that mean", "how do you mean it" and the half a dozen ways
/// people type the same question ("wot u mean", "wdym", "whatcha mean", "whaddya mean by
/// that") name nothing of their own: they point at the line just given. The knowledge base read
/// them as a follow-up on the subject of the last answer and took the word "mean" for the thing
/// named, so after "my tomato plants have blight" the person got "The same goes for the wot u
/// mean: cut off and bin the affected leaves" - their own slip said back at them as the thing
/// being asked about, and the composer's own reply ("Just this: Brown-black patches ...") was
/// the right one all along.
///
/// The spellings are read in one place already, by the reply that answers this question
/// (`bot/memory/meant.py::MEAN`), so this borrows that rule rather than keeping a second list
/// that falls behind it. A thing named after "mean" is not this reading: "what does the boiler
/// pressure mean", "what does it mean to be a good friend" and "what does mean reversion mean"
/// are questions about a thing, and their card keeps the turn.
pub fn _asks_what_was_meant(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_asked = V::Undef;
    v_asked = rt::strip(&rt::str(&{ let o526 = v_text.clone(); if rt::truthy(&o526) { o526 } else { rt::k(K + 2 /*  */).clone() } }))?;
    if !rt::truthy(&v_asked) {
        return Ok(V::Bool(false));
    }
    let _ = rt::import_from(crate::memory::ID, "meant")?;
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(crate::memory::meant::n::G_MEAN), "match", &[v_asked.clone()], &[])?)));
}
static SIG__asks_what_was_meant: rt::Sig = rt::Sig { name: "_asks_what_was_meant", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// True when the line ends by handing the question back to the bot.
///
/// "not bad, and you?", "im fine thanks, yourself", "good thanks, u?" answer how the person is
/// and ask the bot the same thing in one breath. The reading called the whole line news about
/// them, so the reply said neither how the bot was nor took the question: "im fine thanks,
/// yourself" was answered "Thanks for telling me - I'm here if you want to dig into any of
/// that", which answers neither half.
///
/// Only the end of the line counts, and the "you" has to be a question rather than the object
/// of the line's own verb: "i love you", "is it ok with you", "i miss talking to you",
/// "thanks, youre alright you" and "i saw your mum and you" are none of them questions back.
pub fn _asks_back(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l527: Vec<V> = Vec::new();
    for x528 in rt::iter(&v_norm)? {
    let v_word = x528;
    if !rt::truthy(&v_word) { continue; }
    l527.push(v_word.clone());
    }
l527 });
    if (rt::lt(&V::int(rt::len(&v_words)?), &V::Int(2))? || !rt::contains(&rt::g(n::G_BACK_AT), &rt::index(&v_words, &V::Int(-1))?)?) {
        return Ok(V::Bool(false));
    }
    if ((rt::eq(&V::int(rt::len(&v_words)?), &V::Int(2)) && rt::contains(&rt::g(n::G_BACK_JOIN), &rt::index(&v_words, &V::Int(0))?)?) || (rt::eq(&V::int(rt::len(&v_words)?), &V::Int(3)) && rt::contains(&rt::g(n::G_BACK_ASKING), &rt::index(&v_words, &V::Int(0))?)? && rt::contains(&rt::g(n::G_BACK_JOIN), &rt::index(&v_words, &V::Int(1))?)?)) {
        return Ok(V::Bool(true));
    }
    if (rt::gt(&V::int(rt::len(&v_words)?), &V::Int(2))? && rt::contains(&rt::g(n::G_BACK_NOT_A_SUBJECT), &rt::index(&v_words, &V::Int(-3))?)?) {
        return Ok(V::Bool(false));
    }
    if { let mut r529 = false;
    'g529: for x530 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-1), &V::None)?)? {
    let v_word = x530;
    if (rt::contains(&rt::g(n::G_BACK_AT), &v_word)? || rt::contains(rt::k(K + 226), &v_word)?) { r529 = true; break 'g529; }
    }
r529 } {
        return Ok(V::Bool(false));
    }
    if (rt::eq_str(&rt::index(&v_words, &V::Int(-2))?, "about") && !{ let mut r531 = false;
    'g531: for x532 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-2), &V::None)?)? {
    let v_word = x532;
    if rt::contains(&rt::g(n::G_BACK_ASKING), &v_word)? { r531 = true; break 'g531; }
    }
r531 }) {
        return Ok(V::Bool(false));
    }
    if rt::contains(&rt::g(n::G_BACK_JOIN), &rt::index(&v_words, &V::Int(-2))?)? {
        return Ok(V::Bool((!rt::eq(&self::_polarity(&[v_norm.clone()])?, &V::Int(0)) || !rt::is_none(&self::emotion_of(&[rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?])?) || { let mut r535 = false;
        'g535: for x536 in rt::iter(&rt::slice(&v_words, &V::None, &V::Int(-2), &V::None)?)? {
        let v_word = x536;
        if rt::contains(&rt::g(n::G_BACK_AFTER), &v_word)? { r535 = true; break 'g535; }
        }
r535 })));
    }
    return Ok(V::Bool(rt::contains(&rt::g(n::G_BACK_AFTER), &rt::index(&v_words, &V::Int(-2))?)?));
}
static SIG__asks_back: rt::Sig = rt::Sig { name: "_asks_back", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line says how the speaker is with a word that is also another thing.
///
/// "im grand", "im sound thanks", "im chill": the reading has to see a feeling there, or the
/// line reads as news and the bot answers a bare "im chill" with "Say more if it helps".
/// "the sound of the boiler" and "the content of the email" are the other thing, so the word
/// only counts when it is said about the person.
pub fn says_how_they_are(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    return Ok(V::Bool({ let mut r537 = false;
    'g537: for x538 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
    let u539 = rt::unpack(&x538, 2)?;
    let v_index = u539[0].clone();
    let v_word = u539[1].clone();
    if (rt::contains(&rt::g(n::G_SAYS_HOW_THEY_ARE), &v_word)? && rt::truthy(&self::_a_state_of_the_speaker(&[v_norm.clone(), v_index.clone()])?)) { r537 = true; break 'g537; }
    }
r537 }));
}
static SIG_says_how_they_are: rt::Sig = rt::Sig { name: "says_how_they_are", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the word at `index` is a verdict on a thing named before it: "my job is a joke".
pub fn a_bad_verdict(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_index = a[1].clone();
    let mut v_back = V::Undef;
    let mut v_subject = V::Undef;
    if (rt::ge(&v_index, &V::int(rt::len(&v_norm)?))? || (!rt::contains(&rt::g(n::G_VERDICT_NOUNS), &rt::index(&v_norm, &v_index)?)? && !rt::contains(&rt::g(n::G_VERDICT_ADJECTIVES), &rt::index(&v_norm, &v_index)?)?)) {
        return Ok(V::Bool(false));
    }
    v_back = rt::sub(&v_index, &V::Int(1))?;
    'l540: loop {
        if !(rt::ge(&v_back, &V::Int(0))? && rt::contains(&rt::g(n::G_VERDICT_FILLER), &rt::index(&v_norm, &v_back)?)?) { break 'l540; }
        let z541 = V::Int(1);
        rt::isub(&mut v_back, &z541)?;
    }
    if (rt::lt(&v_back, &V::Int(0))? || !rt::contains(&rt::g(n::G_COPULAS), &rt::index(&v_norm, &v_back)?)?) {
        return Ok(V::Bool(false));
    }
    v_subject = rt::sub(&v_back, &V::Int(1))?;
    if (rt::lt(&v_subject, &V::Int(0))? || rt::contains(&rt::g(n::G_PRONOUN_SUBJECT), &rt::index(&v_norm, &v_subject)?)? || rt::contains(&rt::g(n::G_ASKING_SUBJECT), &rt::index(&v_norm, &v_subject)?)? || rt::contains(&rt::g(n::G_COPULAS), &rt::index(&v_norm, &v_subject)?)? || rt::contains(&rt::g(n::G_NOT_A_THING), &rt::index(&v_norm, &v_subject)?)?) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(true));
}
static SIG_a_bad_verdict: rt::Sig = rt::Sig { name: "a_bad_verdict", params: &["norm", "index"], positional: 2, vararg: false, kwarg: false };

/// True when the line calls something a joke, a nightmare, a shambles.
///
/// Read by the module that hands out jokes, and by the composer: "my landlord is a joke" has the
/// word in it and is a person with a problem, and a punchline under it is the bot not reading the
/// line at all. The sentence is tidied the way the reading tidies it, so "the trains are a total
/// joke" counts.
pub fn verdicts_a_thing(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_norm = V::Undef;
    v_text = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::method(&rt::lower(&rt::str(&{ let o542 = v_clean.clone(); if rt::truthy(&o542) { o542 } else { rt::k(K + 2 /*  */).clone() } }))?, "replace", &[rt::k(K + 30 /* ’ */).clone(), rt::k(K + 31 /* ' */).clone()], &[])?, "replace", &[rt::k(K + 31 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?)?], &[])?;
    v_norm = V::list({ let mut l543: Vec<V> = Vec::new();
    for x544 in { let mut l545: Vec<V> = Vec::new();
    for x546 in rt::iter(&rt::split(&v_text)?)? {
    let v_part = x546;
    l545.push(rt::b(B::re_sub, &[rt::k(K + 228 /* [^a-z0-9]+ */).clone(), rt::k(K + 2 /*  */).clone(), v_part.clone()], &[])?);
    }
l545 }.into_iter() {
    let v_word = x544;
    if !rt::truthy(&v_word) { continue; }
    l543.push(v_word.clone());
    }
l543 });
    return Ok(V::Bool({ let mut r547 = false;
    'g547: for x548 in rt::iter(&rt::b(B::range, &[V::int(rt::len(&v_norm)?)], &[])?)? {
    let v_index = x548;
    if rt::truthy(&self::a_bad_verdict(&[v_norm.clone(), v_index.clone()])?) { r547 = true; break 'g547; }
    }
r547 }));
}
static SIG_verdicts_a_thing: rt::Sig = rt::Sig { name: "verdicts_a_thing", params: &["clean"], positional: 1, vararg: false, kwarg: false };

/// -1, 0 or 1 for the feeling the line carries, with a negation turning it the other way.
///
/// "im not fine", "not feeling great" and "im not ok" carry a bad feeling even though every
/// feeling word in them is a good one, and "not bad" carries a good one. A line with words
/// both ways ("tired but happy") stays 0.
///
/// A negator turns the next feeling word only, so "i cant stop crying" and "i cant help
/// feeling sad" stay bad: there the negated verb is not about the feeling. "ok" counts only
/// as somebody's state ("im ok"), because on its own it is an acknowledgement or a question
/// about permission.
/// ''worry'' is left out on purpose: "should i worry about my knee" is a question about
/// whether to worry, not a line with a bad feeling in it.
pub fn _polarity(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_score = V::Undef;
    let mut v_negated = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_feeling = V::Undef;
    v_score = V::Int(0);
    v_negated = V::Bool(false);
    'l550: for x549 in rt::iter(&rt::b(B::enumerate, &[v_norm.clone()], &[])?)? {
        let w551 = x549;
        let u551 = rt::unpack(&w551, 2)?;
        v_index = u551[0].clone();
        v_word = u551[1].clone();
        if rt::contains(&rt::g(n::G_NEGATORS), &v_word)? {
            v_negated = V::Bool(true);
            continue 'l550;
        }
        if (rt::contains(&rt::g(n::G_TERMS_OF_ADDRESS), &v_word)? && rt::truthy(&self::_said_to_somebody(&[v_norm.clone(), v_index.clone()])?)) {
            v_negated = V::Bool(false);
            continue 'l550;
        }
        if (rt::contains(&rt::g(n::G_OK_WORDS), &v_word)? || rt::contains(&rt::g(n::G_SAYS_HOW_THEY_ARE), &v_word)?) {
            v_feeling = if rt::truthy(&self::_a_state_of_the_speaker(&[v_norm.clone(), v_index.clone()])?) { V::Int(1) } else { V::None };
        } else {
            if rt::contains(&rt::g(n::G_POSITIVE), &v_word)? {
                v_feeling = V::Int(1);
            } else {
                if rt::contains(&rt::g(n::G_NEGATIVE), &v_word)? {
                    v_feeling = if (!rt::contains(&rt::g(n::G_BODY_STATE_WORDS), &v_word)? || !rt::truthy(&self::_a_body_not_a_mood(&[v_norm.clone(), v_index.clone()])?)) { V::Int(-1) } else { V::None };
                } else {
                    if rt::truthy(&self::a_bad_verdict(&[v_norm.clone(), v_index.clone()])?) {
                        v_feeling = V::Int(-1);
                    } else {
                        v_feeling = V::None;
                    }
                }
            }
        }
        if rt::is_none(&v_feeling) {
            if !rt::contains(&rt::g(n::G_NEGATION_SKIP), &v_word)? {
                v_negated = V::Bool(false);
            }
            continue 'l550;
        }
        let z552 = if rt::truthy(&v_negated) { rt::neg(&v_feeling)? } else { v_feeling.clone() };
        rt::iadd(&mut v_score, &z552)?;
        v_negated = V::Bool(false);
    }
    return Ok(rt::sub(&V::Bool(rt::gt(&v_score, &V::Int(0))?), &V::Bool(rt::lt(&v_score, &V::Int(0))?))?);
}
static SIG__polarity: rt::Sig = rt::Sig { name: "_polarity", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when a thanks is followed by an ask that has no question word of its own.
///
/// A person who thanks the bot and then asks for advice on something often writes no question
/// word at all: "thanks, any tips for a cold". The advice word is the ask there, while in
/// "thanks for the advice" the same word is only what they are thanking the bot for.
pub fn _thanks_still_asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_words = V::Undef;
    let mut v_index = V::Undef;
    let mut v_word = V::Undef;
    let mut v_back = V::Undef;
    v_words = rt::b(B::list, &[v_norm.clone()], &[])?;
    'l554: for x553 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w555 = x553;
        let u555 = rt::unpack(&w555, 2)?;
        v_index = u555[0].clone();
        v_word = u555[1].clone();
        if !rt::contains(&rt::g(n::G_THANKS_ASK_WORDS), &v_word)? {
            continue 'l554;
        }
        v_back = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
        if rt::contains(&rt::g(n::G_GIVEN_ADVICE), &v_back)? {
            continue 'l554;
        }
        return Ok(V::Bool(true));
    }
    'l557: for x556 in rt::iter(&rt::b(B::enumerate, &[v_words.clone()], &[])?)? {
        let w558 = x556;
        let u558 = rt::unpack(&w558, 2)?;
        v_index = u558[0].clone();
        v_word = u558[1].clone();
        if !rt::contains(&rt::g(n::G_THANKS_ASK_NOUNS), &v_word)? {
            continue 'l557;
        }
        v_back = if rt::truthy(&v_index) { rt::index(&v_words, &rt::sub(&v_index, &V::Int(1))?)? } else { rt::k(K + 2 /*  */).clone() };
        if rt::contains(&rt::g(n::G_GIVEN_ADVICE), &v_back)? {
            continue 'l557;
        }
        if (rt::lt(&rt::add(&v_index, &V::Int(2))?, &V::int(rt::len(&v_words)?))? && rt::contains(&rt::g(n::G_THANKS_ASK_PREPS), &rt::index(&v_words, &rt::add(&v_index, &V::Int(1))?)?)? && rt::truthy(&rt::method(&rt::index(&v_words, &rt::add(&v_index, &V::Int(2))?)?, "isalpha", &[], &[])?)) {
            return Ok(V::Bool(true));
        }
    }
    return Ok(V::Bool(false));
}
static SIG__thanks_still_asks: rt::Sig = rt::Sig { name: "_thanks_still_asks", params: &["norm"], positional: 1, vararg: false, kwarg: false };

/// True when the line is nothing but a frame asking after something the last turn named.
///
/// "the best time to visit" is not a statement about the best time: it is the question "what
/// is the best time to visit?" with the subject left out, which is how people follow up. The
/// line names nobody ("i"/"we" makes it a statement about what they want), says nothing about
/// a subject ("is"/"was"), and is a short frame - a thing word, a quality or an ask, and "to
/// <verb>". A frame that picks one thing out is asking for a recommendation even when the ask
/// words missed it: "a good place to eat" asks for one as plainly as "the best way to eat".
pub fn _only_the_ask(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_asks = a[1].clone();
    let mut v_text = a[2].clone();
    let mut v_words = V::Undef;
    v_words = V::list({ let mut l559: Vec<V> = Vec::new();
    for x560 in rt::iter(&v_norm)? {
    let v_word = x560;
    if !!rt::contains(&rt::g(n::G_POLITE), &v_word)? { continue; }
    l559.push(v_word.clone());
    }
l559 });
    if (!rt::truthy(&v_words) || rt::gt(&V::int(rt::len(&v_words)?), &V::Int(8))?) {
        return Ok(V::Bool(false));
    }
    if rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::bit_or(&rt::g(n::G_SPEAKER), &rt::g(n::G_SAYS_WHAT_IT_IS))?)? {
        return Ok(V::Bool(false));
    }
    if !rt::contains(&rt::g(n::G_OPENS_A_FRAME), &rt::index(&v_words, &V::Int(0))?)? {
        return Ok(V::Bool(false));
    }
    if (!rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_PICKING))? || !rt::truthy(&rt::method(&rt::g(n::G_TO_A_VERB), "search", &[rt::str(&v_text)], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool((rt::truthy(&v_asks) || rt::meets(&rt::b(B::set, &[v_words.clone()], &[])?, &rt::g(n::G_PICKING_QUALITY))?)));
}
static SIG__only_the_ask: rt::Sig = rt::Sig { name: "_only_the_ask", params: &["norm", "asks", "text"], positional: 3, vararg: false, kwarg: false };

pub fn classify(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_text = V::Undef;
    let mut v_norm = V::Undef;
    let mut v_words = V::Undef;
    let mut v_signals = V::Undef;
    let mut v_clauses = V::Undef;
    let mut v_opens_like_question = V::Undef;
    let mut v_asks = V::Undef;
    let mut v_turned_back = V::Undef;
    let mut v_tag = V::Undef;
    let mut v_kind = V::Undef;
    let mut v_courtesy = V::Undef;
    let mut v_behind = V::Undef;
    let mut v_short = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_denied_bad = V::Undef;
    let mut v_intent = V::Undef;
    let mut v_state_owner = V::Undef;
    let mut v_limit = V::Undef;
    let mut v_suggestion = V::Undef;
    let mut v_ruled_out = V::Undef;
    let mut v_emotion = V::Undef;
    let mut v_polarity = V::Undef;
    let mut v_shortage = V::Undef;
    v_text = rt::index(&v_line, rt::k(K + 229 /* norm_text */))?;
    v_norm = rt::index(&v_line, rt::k(K + 206 /* norm */))?;
    v_words = rt::b(B::set, &[v_norm.clone()], &[])?;
    v_signals = rt::index(&v_line, rt::k(K + 207 /* signals */))?;
    v_clauses = rt::index(&v_line, rt::k(K + 142 /* clauses */))?;
    v_opens_like_question = V::Bool({ let mut r561 = false;
    'g561: for x562 in rt::iter(&rt::b(B::enumerate, &[v_clauses.clone()], &[])?)? {
    let u563 = rt::unpack(&x562, 2)?;
    let v_at = u563[0].clone();
    let v_clause = u563[1].clone();
    if (rt::truthy(&self::_opens_question(&[v_clause.clone()])?) && !rt::truthy(&self::_continues_the_sentence(&[v_clauses.clone(), v_at.clone()])?)) { r561 = true; break 'g561; }
    }
r561 });
    v_asks = self::_asks(&[v_norm.clone(), rt::add(&rt::add(rt::k(K + 1 /*   */), &v_text)?, rt::k(K + 1 /*   */))?])?;
    v_turned_back = { let o564 = self::_asks_it_back(&[v_norm.clone()])?; if rt::truthy(&o564) { o564 } else { self::_asks_about_the_bot_day(&[v_norm.clone()])? } };
    v_tag = self::_asks_for_confirmation(&[v_norm.clone()])?;
    v_kind = rt::k(K + 230 /* statement */).clone();
    v_courtesy = self::without_filler(&[v_norm.clone()])?;
    if !rt::truthy(&v_norm) {
        v_kind = rt::k(K + 231 /* empty */).clone();
    } else {
        if (rt::truthy(&rt::index(&v_signals, rt::k(K + 208 /* question_mark */))?) || rt::truthy(&self::_opens_question(&[v_norm.clone()])?) || rt::truthy(&v_opens_like_question) || rt::truthy(&self::_asks_the_bot(&[v_norm.clone()])?) || rt::truthy(&self::_asks_for_help(&[v_text.clone()])?) || rt::truthy(&v_tag) || rt::truthy(&self::_asks_after_any(&[v_norm.clone()])?) || (rt::truthy(&v_asks) && rt::truthy(&self::_starts_with(&[v_norm.clone(), rt::g(n::G_THANKS)])?) && (rt::truthy(&rt::index(&v_signals, rt::k(K + 208 /* question_mark */))?) || rt::meets(&rt::b(B::set, &[v_norm.clone()], &[])?, &rt::g(n::G_QUESTION_WORDS))? || rt::truthy(&self::_thanks_still_asks(&[v_norm.clone()])?)))) {
            v_kind = rt::k(K + 220 /* question */).clone();
        } else {
            if rt::truthy(&self::_only_the_ask(&[v_norm.clone(), v_asks.clone(), v_text.clone()])?) {
                v_kind = rt::k(K + 220 /* question */).clone();
                v_asks = rt::b(B::sorted, &[rt::bit_or(&rt::b(B::set, &[v_asks.clone()], &[])?, &rt::const_set(rt::k(K + 232), false))?], &[])?;
            } else {
                if (rt::truthy(&self::_starts_with(&[v_norm.clone(), rt::g(n::G_GREETINGS)])?) && rt::truthy(&self::greeting_only(&[v_norm.clone()])?)) {
                    v_kind = rt::k(K + 233 /* greeting */).clone();
                } else {
                    if ((rt::truthy(&self::_starts_with(&[v_courtesy.clone(), rt::g(n::G_THANKS)])?) && rt::truthy(&self::_thanks_only(&[v_courtesy.clone(), v_clauses.clone()])?)) || rt::truthy(&self::_says_the_help_was_good(&[v_norm.clone()])?)) {
                        v_kind = rt::k(K + 234 /* thanks */).clone();
                    } else {
                        if rt::truthy(&self::_ends_with_thanks(&[v_courtesy.clone()])?) {
                            v_kind = rt::k(K + 234 /* thanks */).clone();
                        }
                    }
                }
            }
        }
    }
    if rt::truthy(&v_turned_back) {
        v_asks = V::list(vec![]);
    }
    if !rt::eq_str(&v_kind, "question") {
        v_behind = V::set({ let mut t565 = rt::Set::default();
        for x566 in rt::iter(&rt::bit_or(&crate::understanding::normalize::background_clause(&[v_norm.clone()])?, &crate::understanding::normalize::background_positions(&[v_norm.clone()])?)?)? {
        let v_index = x566;
        let y565 = rt::index(&v_norm, &v_index)?;
        rt::set_put(&mut t565, y565)?;
        }
t565 });
        v_asks = V::list({ let mut l567: Vec<V> = Vec::new();
        for x568 in rt::iter(&v_asks)? {
        let v_ask = x568;
        if !!rt::contains(&v_behind, &v_ask)? { continue; }
        l567.push(v_ask.clone());
        }
l567 });
    }
    if (rt::eq_str(&v_kind, "question") && ((!rt::truthy(&v_turned_back) && { let mut r569 = false;
    'g569: for x570 in rt::iter(&rt::index(&v_line, rt::k(K + 142 /* clauses */))?)? {
    let v_clause = x570;
    if (rt::truthy(&rt::slice(&crate::understanding::normalize::strip_leaders(&[v_clause.clone()])?, &V::None, &V::Int(1), &V::None)?) && rt::contains(&rt::g(n::G_YESNO_STARTS), &rt::index(&crate::understanding::normalize::strip_leaders(&[v_clause.clone()])?, &V::Int(0))?)?) { r569 = true; break 'g569; }
    }
r569 }) || rt::truthy(&v_tag))) {
        v_asks = rt::b(B::sorted, &[rt::bit_or(&rt::b(B::set, &[v_asks.clone()], &[])?, &rt::const_set(rt::k(K + 235), false))?], &[])?;
    }
    v_short = V::Bool(rt::le(&V::int(rt::len(&v_norm)?), &V::Int(3))?);
    v_bare = V::list({ let mut l571: Vec<V> = Vec::new();
    for x572 in rt::iter(&v_norm)? {
    let v_word = x572;
    if !!rt::contains(&rt::g(n::G_POLITE), &v_word)? { continue; }
    l571.push(v_word.clone());
    }
l571 });
    v_denied_bad = V::set({ let mut t573 = rt::Set::default();
    for x574 in rt::iter(&v_words)? {
    let v_word = x574;
    if !(rt::contains(&rt::g(n::G_NEGATIVE), &v_word)? && rt::truthy(&self::denied(&[v_text.clone(), v_word.clone()])?)) { continue; }
    let y573 = v_word.clone();
    rt::set_put(&mut t573, y573)?;
    }
t573 });
    v_intent = rt::k(K + 230 /* statement */).clone();
    if rt::eq_str(&v_kind, "empty") {
        v_intent = rt::k(K + 231 /* empty */).clone();
    } else {
        if (rt::truthy(&rt::index(&v_signals, rt::k(K + 236 /* laughter */))?) && rt::le(&V::int(rt::len(&v_norm)?), &V::Int(5))?) {
            v_intent = rt::k(K + 237 /* laugh */).clone();
        } else {
            if (rt::truthy(&self::_starts_with(&[crate::understanding::normalize::strip_leaders(&[v_norm.clone()])?, rt::g(n::G_FAREWELLS)])?) && rt::truthy(&self::farewell_only(&[crate::understanding::normalize::strip_leaders(&[v_norm.clone()])?])?)) {
                v_intent = rt::k(K + 238 /* farewell */).clone();
            } else {
                if rt::truthy(&self::_about_bot(&[v_text.clone(), v_words.clone(), v_norm.clone()])?) {
                    v_intent = rt::k(K + 239 /* about_bot */).clone();
                } else {
                    if rt::eq_str(&v_kind, "greeting") {
                        v_intent = rt::k(K + 233 /* greeting */).clone();
                    } else {
                        if rt::eq_str(&v_kind, "thanks") {
                            v_intent = rt::k(K + 234 /* thanks */).clone();
                        } else {
                            if (rt::truthy(&self::_has_any(&[rt::add(&rt::add(rt::k(K + 1 /*   */), &v_text)?, rt::k(K + 1 /*   */))?, rt::g(n::G_CORRECTION)])?) && (rt::contains(&v_words, rt::k(K + 240 /* meant */))? || rt::contains(&v_words, rt::k(K + 241 /* mean */))?)) {
                                v_intent = rt::k(K + 242 /* correction */).clone();
                            } else {
                                if (rt::truthy(&self::_asks_it_back(&[v_norm.clone()])?) || rt::truthy(&self::_asks_about_the_bot_day(&[v_norm.clone()])?) || rt::truthy(&self::_asks_what_the_bot_is_doing(&[v_norm.clone()])?) || rt::truthy(&self::the_manners_question(&[v_norm.clone()])?) || rt::truthy(&self::asks_how_i_am(&[v_norm.clone()])?)) {
                                    v_intent = rt::k(K + 243 /* smalltalk */).clone();
                                } else {
                                    if rt::truthy(&self::agreement_of(&[v_text.clone()])?) {
                                        v_intent = rt::k(K + 244 /* ack */).clone();
                                    } else {
                                        if (rt::truthy(&self::_short_reply(&[v_text.clone()])?) && rt::le(&V::int(rt::len(&v_norm)?), &V::Int(6))?) {
                                            v_intent = rt::k(K + 244 /* ack */).clone();
                                        } else {
                                            if (rt::eq_str(&v_kind, "statement") && rt::truthy(&self::_agrees_to_try(&[v_norm.clone()])?)) {
                                                v_intent = rt::k(K + 244 /* ack */).clone();
                                            } else {
                                                if (rt::contains(rt::k(K + 245), &rt::index(&v_norm, &V::Int(0))?)? && rt::le(&V::int(rt::len(&v_norm)?), &V::Int(5))? && !rt::eq(&rt::slice(&v_norm, &V::Int(1), &V::Int(2), &V::None)?, &V::list(vec![rt::k(K + 140 /* one */).clone()]))) {
                                                    v_intent = rt::k(K + 246 /* deny */).clone();
                                                } else {
                                                    if (rt::contains(&rt::g(n::G_ACK), &rt::index(&v_norm, &V::Int(0))?)? && rt::le(&V::int(rt::len(&v_norm)?), &V::Int(4))?) {
                                                        v_intent = rt::k(K + 244 /* ack */).clone();
                                                    } else {
                                                        if (rt::le(&V::int(rt::len(&v_bare)?), &V::Int(3))? && rt::le(&rt::b(B::set, &[v_bare.clone()], &[])?, &rt::g(n::G_AFFIRM))?) {
                                                            v_intent = rt::k(K + 247 /* affirm */).clone();
                                                        } else {
                                                            if (rt::le(&V::int(rt::len(&v_bare)?), &V::Int(3))? && rt::le(&rt::b(B::set, &[v_bare.clone()], &[])?, &rt::g(n::G_DENY))?) {
                                                                v_intent = rt::k(K + 246 /* deny */).clone();
                                                            } else {
                                                                if (rt::le(&V::int(rt::len(&v_bare)?), &V::Int(3))? && (rt::le(&rt::b(B::set, &[v_bare.clone()], &[])?, &rt::g(n::G_ACK))? || rt::le(&rt::b(B::set, &[v_bare.clone()], &[])?, &rt::g(n::G_LAUGH))?)) {
                                                                    v_intent = rt::k(K + 244 /* ack */).clone();
                                                                } else {
                                                                    if rt::truthy(&self::small_talk_only(&[v_norm.clone()])?) {
                                                                        v_intent = rt::k(K + 243 /* smalltalk */).clone();
                                                                    } else {
                                                                        if rt::eq_str(&v_kind, "question") {
                                                                            v_intent = rt::k(K + 220 /* question */).clone();
                                                                        } else {
                                                                            if (rt::contains(&v_asks, rt::k(K + 179 /* recommend */))? || rt::truthy(&self::_asks_for_tips(&[v_text.clone(), v_norm.clone()])?) || rt::truthy(&self::_has_any(&[v_text.clone(), rt::g(n::G_STEPS)])?) || rt::meets(&v_words, &rt::const_set(rt::k(K + 248), true))?) {
                                                                                v_intent = rt::k(K + 249 /* request */).clone();
                                                                            } else {
                                                                                if (rt::truthy(&rt::slice(&v_norm, &V::None, &V::Int(1), &V::None)?) && rt::contains(rt::k(K + 250), &rt::index(&v_norm, &V::Int(0))?)?) {
                                                                                    v_intent = rt::k(K + 249 /* request */).clone();
                                                                                } else {
                                                                                    if (rt::contains(&v_words, rt::k(K + 251 /* i */))? && ({ let mut r575 = false;
                                                                                    'g575: for x576 in rt::iter(&v_words)? {
                                                                                    let v_w = x576;
                                                                                    if !!rt::contains(&v_denied_bad, &v_w)? { continue; }
                                                                                    if (rt::contains(&rt::g(n::G_NEGATIVE), &v_w)? || rt::contains(&rt::g(n::G_POSITIVE), &v_w)?) { r575 = true; break 'g575; }
                                                                                    }
r575 } || rt::truthy(&self::says_how_they_are(&[v_norm.clone()])?))) {
                                                                                        v_intent = rt::k(K + 252 /* feeling */).clone();
                                                                                    } else {
                                                                                        if ((rt::contains(&v_words, rt::k(K + 251 /* i */))? || rt::truthy(&self::_acts_on_the_speaker(&[v_text.clone()])?)) && rt::truthy(&self::emotion_of(&[v_text.clone()])?)) {
                                                                                            v_intent = rt::k(K + 252 /* feeling */).clone();
                                                                                        } else {
                                                                                            if rt::truthy(&self::_has_any(&[rt::add(&rt::add(rt::k(K + 1 /*   */), &v_text)?, rt::k(K + 1 /*   */))?, rt::g(n::G_NEWS)])?) {
                                                                                                v_intent = rt::k(K + 253 /* news */).clone();
                                                                                            } else {
                                                                                                if (rt::meets(&rt::const_set(rt::k(K + 254), true), &v_words)? && (rt::meets(&v_words, &rt::g(n::G_EVENT_WORDS))? || rt::le(&V::int(rt::len(&v_norm)?), &V::Int(12))?)) {
                                                                                                    v_intent = rt::k(K + 253 /* news */).clone();
                                                                                                } else {
                                                                                                    if (rt::truthy(&self::_has_any(&[v_text.clone(), rt::g(n::G_OPINION)])?) || (rt::meets(&v_words, &rt::const_set(rt::k(K + 255), false))? && rt::eq_str(&v_kind, "question"))) {
                                                                                                        v_intent = rt::k(K + 188 /* opinion */).clone();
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
                    }
                }
            }
        }
    }
    v_state_owner = self::_state_owner(&[rt::index(&v_line, rt::k(K + 142 /* clauses */))?])?;
    v_limit = self::_limit_of(&[v_text.clone()])?;
    v_suggestion = self::_a_suggestion_from_someone(&[v_norm.clone(), v_text.clone()])?;
    v_ruled_out = self::_ruled_out_of(&[v_text.clone()])?;
    v_emotion = V::None;
    if (rt::contains(&v_words, rt::k(K + 251 /* i */))? || rt::contains(&v_words, rt::k(K + 256 /* im */))? || rt::contains(&v_words, rt::k(K + 23 /* my */))? || !rt::eq_str(&v_kind, "question")) {
        v_emotion = self::emotion_of(&[v_text.clone()])?;
    }
    if (rt::contains(rt::k(K + 257), &v_state_owner)? && rt::truthy(&self::_somebody_elses_heart(&[v_text.clone()])?)) {
        v_state_owner = rt::k(K + 102 /* other */).clone();
    }
    if (rt::truthy(&v_emotion) && rt::contains(rt::k(K + 257), &v_state_owner)? && rt::truthy(&self::_a_broken_heart_is_theirs(&[v_text.clone()])?)) {
        v_state_owner = rt::k(K + 103 /* self */).clone();
    }
    if (!rt::truthy(&v_emotion) && rt::truthy(&self::_a_hedged_low(&[{ let o577 = rt::get(&v_line, rt::k(K + 210 /* clean */))?; if rt::truthy(&o577) { o577 } else { v_text.clone() } }])?)) {
        v_emotion = rt::k(K + 59 /* sad */).clone();
        if rt::contains(rt::k(K + 257), &v_state_owner)? {
            v_state_owner = rt::k(K + 103 /* self */).clone();
        }
    }
    v_polarity = self::_polarity(&[v_norm.clone()])?;
    v_shortage = self::shortage_of(&[v_text.clone()])?;
    if (rt::truthy(&v_shortage) && rt::is_none(&v_emotion)) {
        v_state_owner = V::None;
    }
    return Ok({ let mut d578 = rt::Dict::default();
rt::dict_put(&mut d578, rt::k(K + 258 /* kind */).clone(), v_kind.clone())?;
rt::dict_put(&mut d578, rt::k(K + 259 /* intent */).clone(), v_intent.clone())?;
rt::dict_put(&mut d578, rt::k(K + 260 /* asks */).clone(), v_asks.clone())?;
rt::dict_put(&mut d578, rt::k(K + 261 /* tag */).clone(), v_tag.clone())?;
rt::dict_put(&mut d578, rt::k(K + 262 /* emotion */).clone(), v_emotion.clone())?;
rt::dict_put(&mut d578, rt::k(K + 263 /* state_owner */).clone(), v_state_owner.clone())?;
rt::dict_put(&mut d578, rt::k(K + 264 /* shortage */).clone(), v_shortage.clone())?;
rt::dict_put(&mut d578, rt::k(K + 265 /* polarity */).clone(), v_polarity.clone())?;
rt::dict_put(&mut d578, rt::k(K + 266 /* short */).clone(), v_short.clone())?;
rt::dict_put(&mut d578, rt::k(K + 267 /* first_person */).clone(), V::Bool(rt::meets(&v_words, &rt::const_set(rt::k(K + 268), true))?))?;
rt::dict_put(&mut d578, rt::k(K + 269 /* asks_opinion */).clone(), V::Bool(rt::contains(&v_asks, rt::k(K + 188 /* opinion */))?))?;
rt::dict_put(&mut d578, rt::k(K + 270 /* asks_recommendation */).clone(), V::Bool(rt::contains(&v_asks, rt::k(K + 179 /* recommend */))?))?;
rt::dict_put(&mut d578, rt::k(K + 271 /* asks_steps */).clone(), V::Bool(rt::contains(&v_asks, rt::k(K + 187 /* steps */))?))?;
rt::dict_put(&mut d578, rt::k(K + 272 /* help_ask */).clone(), self::_asks_for_help(&[v_text.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 273 /* asks_a_verdict */).clone(), self::_asks_a_verdict(&[v_text.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 239 /* about_bot */).clone(), V::Bool(rt::eq_str(&v_intent, "about_bot")))?;
rt::dict_put(&mut d578, rt::k(K + 274 /* about_bot_kind */).clone(), if rt::eq_str(&v_intent, "about_bot") { self::_about_bot_kind(&[v_text.clone(), v_words.clone(), v_norm.clone()])? } else { V::None })?;
rt::dict_put(&mut d578, rt::k(K + 275 /* counts_the_bots_own_day */).clone(), self::_counts_its_own_doings(&[v_norm.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 276 /* replies_to_bot */).clone(), V::Bool(rt::contains(rt::k(K + 277), &v_intent)?))?;
rt::dict_put(&mut d578, rt::k(K + 278 /* agrees_to_try */).clone(), self::_agrees_to_try(&[v_norm.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 279 /* wants_a_quiz */).clone(), self::_hands_a_question_to_the_speaker(&[v_norm.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 280 /* agreement */).clone(), self::agreement_of(&[v_text.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 281 /* summons */).clone(), self::summons_of(&[v_norm.clone(), v_kind.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 282 /* asks_back */).clone(), self::_asks_back(&[v_norm.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 283 /* asks_what_was_meant */).clone(), self::_asks_what_was_meant(&[v_text.clone()])?)?;
rt::dict_put(&mut d578, rt::k(K + 284 /* excludes */).clone(), if rt::truthy(&v_limit) { V::list(vec![v_limit.clone()]) } else { V::list(vec![]) })?;
rt::dict_put(&mut d578, rt::k(K + 285 /* ruled_out */).clone(), v_ruled_out.clone())?;
rt::dict_put(&mut d578, rt::k(K + 286 /* constraint */).clone(), V::Bool(!rt::is_none(&v_limit)))?;
rt::dict_put(&mut d578, rt::k(K + 287 /* suggestion */).clone(), v_suggestion.clone())?;
V::dict(d578) });
}
static SIG_classify: rt::Sig = rt::Sig { name: "classify", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The shift pattern the line names ("late", "early", "night"), or None.
///
/// "im on lates this week" and "im on earlies" are how half the working country says a week of
/// two-till-ten or six-till-two. They are the hours of the week, not a late period: the word
/// "lates" was read as "late" and reached the cycle card.
pub fn shift_worked(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    v_text = if rt::isa(&v_text, &[B::str]) { v_text.clone() } else { rt::k(K + 2 /*  */).clone() };
    if rt::truthy(&rt::method(&rt::g(n::G_SHIFT_NIGHT), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 288 /* night */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHIFT_LATE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 289 /* late */).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G_SHIFT_EARLY), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 290 /* early */).clone());
    }
    return Ok(V::None);
}
static SIG_shift_worked: rt::Sig = rt::Sig { name: "shift_worked", params: &["text"], positional: 1, vararg: false, kwarg: false };

/// The advice somebody else gave, as {"who": "Your mate", "source": "my mate"}, or None.
///
/// Two parts, and both are needed: a report ("said", "says", "told", "reckons", "wants me
/// to", "i was told to") and a clause that is advice to the speaker ("i should", "me to rest").
/// A report of a fact is somebody else's news and keeps its own reading, and a suggestion with
/// no report in it ("i should try running") is the person's own plan, which the composer has.
///
/// The name comes from the line where the line gives one, because "Your mate may be onto
/// something" is a warmer reply than the same line with nobody in it. "my" becomes "Your":
/// the bot is not in the family.
pub fn _a_suggestion_from_someone(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_norm = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_said = V::Undef;
    let mut v_report = V::Undef;
    let mut v_before = V::Undef;
    let mut v_named = V::Undef;
    let mut v_found = V::Undef;
    let mut v_words = V::Undef;
    let mut v_who = V::Undef;
    v_said = rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::method(rt::k(K + 1 /*   */), "join", &[v_norm.clone()], &[])?)?, rt::k(K + 1 /*   */))?;
    v_report = rt::method(&rt::g(n::G_A_REPORTED_VERB), "search", &[v_said.clone()], &[])?;
    if !rt::truthy(&v_report) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_A_SUGGESTED_CLAUSE), "search", &[v_said.clone(), rt::method(&v_report, "start", &[], &[])?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_A_TOLD_TO), "search", &[v_said.clone()], &[])?)) {
        return Ok(V::None);
    }
    if rt::truthy(&rt::method(&rt::g(n::G_A_NOT_A_SUGGESTION), "search", &[v_said.clone()], &[])?) {
        return Ok(V::None);
    }
    v_before = rt::slice(&v_said, &V::None, &rt::method(&v_report, "start", &[], &[])?, &V::None)?;
    v_named = V::None;
    'l580: for x579 in rt::iter(&rt::method(&rt::g(n::G_A_SAID_BY), "finditer", &[v_before.clone()], &[])?)? {
        v_found = x579;
        v_named = rt::strip(&rt::method(&v_found, "group", &[V::Int(0)], &[])?)?;
    }
    if rt::truthy(&v_named) {
        v_words = rt::split(&v_named)?;
        if rt::contains(rt::k(K + 40), &rt::index(&v_words, &V::Int(0))?)? {
            let w581 = rt::k(K + 291 /* your */).clone();
            rt::set_index(&v_words, &V::Int(0), w581)?;
        }
        v_who = rt::method(rt::k(K + 1 /*   */), "join", &[v_words.clone()], &[])?;
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_A_SAID_BY_ANYONE), "search", &[v_before.clone()], &[])?) {
            v_who = rt::k(K + 2 /*  */).clone();
        } else {
            v_who = rt::k(K + 2 /*  */).clone();
        }
    }
    return Ok({ let mut d582 = rt::Dict::default();
rt::dict_put(&mut d582, rt::k(K + 222 /* who */).clone(), rt::add(&rt::method(&rt::slice(&v_who, &V::None, &V::Int(1), &V::None)?, "upper", &[], &[])?, &rt::slice(&v_who, &V::Int(1), &V::None, &V::None)?)?)?;
rt::dict_put(&mut d582, rt::k(K + 292 /* source */).clone(), { let o583 = v_named.clone(); if rt::truthy(&o583) { o583 } else { rt::k(K + 2 /*  */).clone() } })?;
V::dict(d582) });
}
static SIG__a_suggestion_from_someone: rt::Sig = rt::Sig { name: "_a_suggestion_from_someone", params: &["norm", "text"], positional: 2, vararg: false, kwarg: false };

/// True when the line reports a routine the speaker keeps, rather than asking about one.
///
/// "i walk the dog every day", "we eat out twice a month", "i water the plants every morning":
/// the person is the one doing it, the line asks nothing, and nothing in it is a fault or a
/// feeling. A card is about the thing a line names; on a routine the thing is what they do it
/// to, and the routine is the news, so a module that would answer the thing stands aside and
/// the habit tail says the routine back (bot/memory/ack.py::_plain).
///
/// False for a question ("how often should i walk the dog"), for a line whose subject is
/// something else ("my dog barks at the postman every day"), for a symptom ("i get headaches
/// most days") and for a feeling ("i cry every morning").
pub fn is_a_routine(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_text = V::Undef;
    v_read = { let o585 = v_read.clone(); if rt::truthy(&o585) { o585 } else { V::dict(rt::Dict::default()) } };
    if !rt::contains(rt::k(K + 293), &rt::get(&v_read, rt::k(K + 258 /* kind */))?)? {
        return Ok(V::Bool(false));
    }
    if rt::truthy(&rt::get(&v_read, rt::k(K + 260 /* asks */))?) {
        return Ok(V::Bool(false));
    }
    v_text = rt::strip(&rt::str(&{ let o588 = rt::get(&v_line, rt::k(K + 294 /* plain */))?; if rt::truthy(&o588) { o588 } else { { let o587 = rt::get(&v_line, rt::k(K + 210 /* clean */))?; if rt::truthy(&o587) { o587 } else { { let o586 = rt::get(&v_line, rt::k(K + 209 /* text */))?; if rt::truthy(&o586) { o586 } else { rt::k(K + 2 /*  */).clone() } } } } } }))?;
    if (!rt::truthy(&v_text) || rt::truthy(&rt::method(&v_text, "endswith", &[rt::k(K + 145 /* ? */).clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    if !rt::truthy(&rt::method(&rt::g(n::G__ROUTINE_SUBJECT), "match", &[v_text.clone()], &[])?) {
        return Ok(V::Bool(false));
    }
    if (rt::truthy(&rt::method(&rt::g(n::G_ROUTINE_IS_A_FAULT), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_ROUTINE_IN_THE_PAST), "search", &[v_text.clone()], &[])?)) {
        return Ok(V::Bool(false));
    }
    return Ok(V::Bool(rt::truthy(&rt::method(&rt::g(n::G_ROUTINE_SHAPE), "search", &[v_text.clone()], &[])?)));
}
static SIG_is_a_routine: rt::Sig = rt::Sig { name: "is_a_routine", params: &["line", "read"], positional: 2, vararg: false, kwarg: false };

/// The care home a line with no home in it is about, read from the conversation, or None.
///
/// "my mum moved into a home last month" places somebody; "what should i bring her" two turns
/// later is about that same visit, and on its own the only word in it that means anything is
/// "bring" - so the answer was the customs allowance ("Coming into the UK you can bring 4 litres
/// of spirits"). The line names neither a person nor a thing, so the subject is only clear from
/// the turn before it: that is what this reads, and `carried` says where the reading came from.
pub fn a_home_carried_forward(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_earlier_lines = a[1].clone();
    let mut v_line = V::Undef;
    let mut v_earlier = V::Undef;
    let mut v_read = V::Undef;
    let mut v_carried = V::Undef;
    v_line = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 295 /* ['\\u2019] */).clone(), rt::k(K + 2 /*  */).clone(), rt::str(&{ let o589 = v_text.clone(); if rt::truthy(&o589) { o589 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)?;
    if (!rt::truthy(&v_line) || rt::truthy(&self::a_care_home(&[v_line.clone()])?)) {
        return Ok(V::None);
    }
    if !(rt::truthy(&rt::method(&rt::g(n::G_CARE_HOME_BRING_ASKS), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_CARE_HOME_BRING_WORD), "search", &[v_line.clone()], &[])?) && rt::truthy(&rt::method(&rt::g(n::G_CARE_HOME_BRING_WHO), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    'l592: for x590 in rt::iter(&rt::b(B::reversed, &[rt::b(B::list, &[{ let o591 = v_earlier_lines.clone(); if rt::truthy(&o591) { o591 } else { rt::k(K + 153).clone() } }], &[])?], &[])?)? {
        v_earlier = x590;
        v_read = self::a_care_home(&[v_earlier.clone()])?;
        if rt::truthy(&v_read) {
            v_carried = rt::b(B::dict, &[v_read.clone()], &[])?;
            let w593 = rt::k(K + 296 /* bring */).clone();
            rt::set_index(&v_carried, rt::k(K + 216 /* shape */), w593)?;
            let w594 = rt::str(&v_earlier);
            rt::set_index(&v_carried, rt::k(K + 297 /* carried */), w594)?;
            return Ok(v_carried.clone());
        }
    }
    return Ok(V::None);
}
static SIG_a_home_carried_forward: rt::Sig = rt::Sig { name: "a_home_carried_forward", params: &["text", "earlier_lines"], positional: 2, vararg: false, kwarg: false };

/// The person living in a care home a line is about, or None.
///
/// `shape` says what the line is about there: "guilt" when it names the feeling, "visiting" when
/// it is about going, "moved" when somebody has just gone in, and "in" for the plain statement.
pub fn a_care_home(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_text = a[0].clone();
    let mut v_line = V::Undef;
    let mut v_lowered = V::Undef;
    let mut v_who = V::Undef;
    let mut v_relation = V::Undef;
    let mut v_match = V::Undef;
    let mut v_word = V::Undef;
    let mut v_pronoun = V::Undef;
    let mut v_shape = V::Undef;
    let _ = rt::import_from(crate::understanding::topics::ID, "RELATIONS")?;
    v_line = rt::strip(&rt::b(B::re_sub, &[rt::k(K + 295 /* ['\\u2019] */).clone(), rt::k(K + 2 /*  */).clone(), rt::str(&{ let o595 = v_text.clone(); if rt::truthy(&o595) { o595 } else { rt::k(K + 2 /*  */).clone() } })], &[])?)?;
    if (!rt::truthy(&v_line) || !rt::truthy(&rt::method(&rt::g(n::G_CARE_HOME_PLACE), "search", &[v_line.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G_CARE_HOME_NOT), "search", &[v_line.clone()], &[])?)) {
        return Ok(V::None);
    }
    v_lowered = rt::lower(&v_line)?;
    let p596_0 = rt::k(K + 2 /*  */).clone();
    let p596_1 = V::None;
    v_who = p596_0;
    v_relation = p596_1;
    'l598: for x597 in rt::iter(&rt::b(B::re_finditer, &[rt::k(K + 298 /* \\b(?:my|our|your)\\s+([a-z][a-z-]*) */).clone(), v_lowered.clone()], &[])?)? {
        v_match = x597;
        if (rt::contains(&rt::g(crate::understanding::topics::n::G_RELATIONS), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)? || rt::contains(&rt::g(n::G_CARE_HOME_KIN), &rt::method(&v_match, "group", &[V::Int(1)], &[])?)?) {
            v_relation = rt::method(&v_match, "group", &[V::Int(1)], &[])?;
            v_who = rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&v_match, "group", &[V::Int(0)], &[])?)?], &[])?;
            break 'l598;
        }
    }
    if !rt::truthy(&v_who) {
        'l600: for x599 in rt::iter(rt::k(K + 299))? {
            v_word = x599;
            if rt::truthy(&rt::b(B::re_search, &[rt::rem(rt::k(K + 300 /* \\b%s\\b */), &v_word)?, v_lowered.clone()], &[])?) {
                v_who = v_word.clone();
                break 'l600;
            }
        }
    }
    if !rt::truthy(&v_who) {
        return Ok(V::None);
    }
    if rt::contains(rt::k(K + 301), &v_relation)? {
        v_pronoun = rt::k(K + 302 /* he */).clone();
    } else {
        if rt::contains(rt::k(K + 303), &v_relation)? {
            v_pronoun = rt::k(K + 304 /* she */).clone();
        } else {
            if rt::contains(rt::k(K + 305), &v_relation)? {
                v_pronoun = rt::k(K + 306 /* they */).clone();
            } else {
                if rt::contains(rt::k(K + 307), &v_who)? {
                    v_pronoun = rt::k(K + 302 /* he */).clone();
                } else {
                    if rt::contains(rt::k(K + 308), &v_who)? {
                        v_pronoun = rt::k(K + 304 /* she */).clone();
                    } else {
                        v_pronoun = rt::k(K + 306 /* they */).clone();
                    }
                }
            }
        }
    }
    if rt::contains(rt::k(K + 309), &v_relation)? {
        v_pronoun = rt::k(K + 306 /* they */).clone();
    }
    if rt::truthy(&rt::method(&rt::g(n::G_CARE_HOME_GUILT), "search", &[v_lowered.clone()], &[])?) {
        v_shape = rt::k(K + 310 /* guilt */).clone();
    } else {
        if rt::truthy(&rt::method(&rt::g(n::G_CARE_HOME_VISIT), "search", &[v_lowered.clone()], &[])?) {
            v_shape = rt::k(K + 311 /* visiting */).clone();
        } else {
            if rt::truthy(&rt::method(&rt::g(n::G_CARE_HOME_MOVED), "search", &[v_lowered.clone()], &[])?) {
                v_shape = rt::k(K + 312 /* moved */).clone();
            } else {
                v_shape = rt::k(K + 313 /* in */).clone();
            }
        }
    }
    return Ok({ let mut d601 = rt::Dict::default();
rt::dict_put(&mut d601, rt::k(K + 209 /* text */).clone(), rt::method(rt::k(K + 1 /*   */), "join", &[rt::split(&rt::method(&rt::method(&rt::g(n::G_CARE_HOME_PLACE), "search", &[v_line.clone()], &[])?, "group", &[V::Int(0)], &[])?)?], &[])?)?;
rt::dict_put(&mut d601, rt::k(K + 222 /* who */).clone(), v_who.clone())?;
rt::dict_put(&mut d601, rt::k(K + 314 /* relation */).clone(), v_relation.clone())?;
rt::dict_put(&mut d601, rt::k(K + 315 /* pronoun */).clone(), v_pronoun.clone())?;
rt::dict_put(&mut d601, rt::k(K + 216 /* shape */).clone(), v_shape.clone())?;
V::dict(d601) });
}
static SIG_a_care_home: rt::Sig = rt::Sig { name: "a_care_home", params: &["text"], positional: 1, vararg: false, kwarg: false };

pub fn _AServiceOnADay___init__(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    let mut v_service = a[1].clone();
    let mut v_when = a[2].clone();
    let p602_0 = v_service.clone();
    let p602_1 = v_when.clone();
    let w603 = p602_0;
    rt::setattr(&v_self, "service", w603)?;
    let w604 = p602_1;
    rt::setattr(&v_self, "when", w604)?;
    Ok(V::None)
}
static SIG__AServiceOnADay___init__: rt::Sig = rt::Sig { name: "__init__", params: &["self", "service", "when"], positional: 3, vararg: false, kwarg: false };
fn _AServiceOnADay___init___defaults() -> R<Vec<V>> { Ok(vec![]) }

pub fn _AServiceOnADay_search(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_self = a[0].clone();
    let mut v_text = a[1].clone();
    let mut v_service = V::Undef;
    let mut v_when = V::Undef;
    v_service = rt::method(&rt::getattr(&v_self, "service")?, "search", &[v_text.clone()], &[])?;
    if rt::is_none(&v_service) {
        return Ok(V::None);
    }
    v_when = rt::method(&rt::getattr(&v_self, "when")?, "search", &[v_text.clone()], &[])?;
    if rt::is_none(&v_when) {
        return Ok(V::None);
    }
    return Ok(if rt::le(&rt::method(&v_service, "start", &[], &[])?, &rt::method(&v_when, "start", &[], &[])?)? { v_service.clone() } else { v_when.clone() });
}
static SIG__AServiceOnADay_search: rt::Sig = rt::Sig { name: "search", params: &["self", "text"], positional: 2, vararg: false, kwarg: false };
fn _AServiceOnADay_search_defaults() -> R<Vec<V>> { Ok(vec![]) }
static CLASS__AServiceOnADay: rt::Class = rt::Class { name: "_AServiceOnADay", methods: &[("__init__", &SIG__AServiceOnADay___init__, _AServiceOnADay___init__, _AServiceOnADay___init___defaults), ("search", &SIG__AServiceOnADay_search, _AServiceOnADay_search, _AServiceOnADay_search_defaults)] };

/// Whether the line asks for something to be told or checked, so a fact is what it wants.
///
/// A request to *do* something - "i need to cancel my booking" - is not an ask about the world,
/// so only a question counts here. The things a line was read as asking about (`asks`) and a
/// question mark stand on their own.
pub fn _a_line_asks(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_said = a[1].clone();
    if rt::eq_str(&rt::get(&v_read, rt::k(K + 258 /* kind */))?, "question") {
        return Ok(V::Bool(true));
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_REPORTS_THE_ASK), "search", &[v_said.clone()], &[])?) {
        return Ok(V::Bool((rt::contains(&v_said, rt::k(K + 145 /* ? */))? || rt::truthy(&rt::method(&rt::g(n::G__ASKS_WITH_A_QUESTION_WORD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS_WITH_AN_AUXILIARY), "match", &[rt::strip(&v_said)?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS_AFTER_A_COMMA_WORD), "search", &[rt::method(&v_said, "replace", &[rt::k(K + 316 /*  , */).clone(), rt::k(K + 16 /* , */).clone()], &[])?], &[])?))));
    }
    if rt::truthy(&rt::get(&v_read, rt::k(K + 260 /* asks */))?) {
        return Ok(V::Bool(true));
    }
    if rt::eq_str(&rt::get(&v_read, rt::k(K + 259 /* intent */))?, "question") {
        return Ok(V::Bool(true));
    }
    if rt::contains(&v_said, rt::k(K + 145 /* ? */))? {
        return Ok(V::Bool(true));
    }
    return Ok(V::Bool((rt::truthy(&rt::method(&rt::g(n::G__ASKS_WITH_A_QUESTION_WORD), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS_MID_LINE), "search", &[v_said.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS_AFTER_A_COMMA), "search", &[rt::method(&v_said, "replace", &[rt::k(K + 316 /*  , */).clone(), rt::k(K + 16 /* , */).clone()], &[])?], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__ASKS_WITH_AN_AUXILIARY), "match", &[rt::strip(&v_said)?], &[])?))));
}
static SIG__a_line_asks: rt::Sig = rt::Sig { name: "_a_line_asks", params: &["read", "said"], positional: 2, vararg: false, kwarg: false };

/// The line exactly as it was typed, lower case and padded, signs and digits kept.
pub fn _as_typed(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = { let o606 = rt::get(&v_line, rt::k(K + 209 /* text */))?; if rt::truthy(&o606) { o606 } else { { let o605 = rt::get(&v_line, rt::k(K + 210 /* clean */))?; if rt::truthy(&o605) { o605 } else { rt::k(K + 2 /*  */).clone() } } } };
    if !rt::isa(&v_said, &[B::str]) {
        v_said = rt::k(K + 2 /*  */).clone();
    }
    return Ok(rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::lower(&rt::strip(&v_said)?)?)?, rt::k(K + 1 /*   */))?);
}
static SIG__as_typed: rt::Sig = rt::Sig { name: "_as_typed", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// The reading a short follow-up carries on from the last line, or None.
///
/// After "how much is a single to leeds", "and a return" and "is it cheaper after 9" ask the same
/// question about the same kind of thing, and read on their own they say nothing about it. The
/// carry-on needs all of: this line read as a follow-up, few words, the last line's answer still
/// standing, and a different line than the last one - so "and the icing" after a cake is not a
/// price, and a reading written during the same turn never carries itself on.
pub fn _carried_on(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_read = a[0].clone();
    let mut v_previous = a[1].clone();
    let mut v_words = a[2].clone();
    if (!rt::isa(&v_previous, &[B::dict]) || !rt::truthy(&rt::get(&v_previous, rt::k(K + 317 /* over_time */))?)) {
        return Ok(V::None);
    }
    if (!rt::truthy(&rt::get(&v_read, rt::k(K + 318 /* followup */))?) || rt::gt(&V::int(rt::len(&v_words)?), &rt::g(n::G__A_FOLLOW_UP_WORDS))?) {
        return Ok(V::None);
    }
    if (rt::truthy(&rt::get(&v_previous, rt::k(K + 209 /* text */))?) && rt::eq(&rt::get(&v_previous, rt::k(K + 209 /* text */))?, &rt::get(&v_read, rt::k(K + 209 /* text */))?)) {
        return Ok(V::None);
    }
    return Ok(V::tuple(vec![V::Bool(true), rt::get(&v_previous, rt::k(K + 319 /* over_time_what */))?]));
}
static SIG__carried_on: rt::Sig = rt::Sig { name: "_carried_on", params: &["read", "previous", "words"], positional: 3, vararg: false, kwarg: false };

/// The line for matching, in the spelling the writer meant, space-padded for whole words.
pub fn _text(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_said = V::Undef;
    v_said = { let o608 = rt::get(&v_line, rt::k(K + 294 /* plain */))?; if rt::truthy(&o608) { o608 } else { { let o607 = rt::get(&v_line, rt::k(K + 210 /* clean */))?; if rt::truthy(&o607) { o607 } else { rt::k(K + 2 /*  */).clone() } } } };
    if !rt::isa(&v_said, &[B::str]) {
        v_said = rt::k(K + 2 /*  */).clone();
    }
    return Ok(rt::add(&rt::add(rt::k(K + 1 /*   */), &rt::lower(&rt::strip(&v_said)?)?)?, rt::k(K + 1 /*   */))?);
}
static SIG__text: rt::Sig = rt::Sig { name: "_text", params: &["line"], positional: 1, vararg: false, kwarg: false };

/// Whether the line asks about something that holds only for the day: (True/False/None, what).
///
/// See the module docstring. `what` is the class of changing thing (`price`, `hours`,
/// `weather`, `news`, `availability`, `timetable`, `rate`, `event`, `post`) when the answer is
/// True, and None for the other two answers. `previous` is the last turn's reading, used only
/// for a follow-up that says nothing of its own: `carrying_on` asks for that second look alone,
/// once the reading of this line is complete, and answers None when the line carries nothing on.
pub fn over_time(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_line = a[0].clone();
    let mut v_read = a[1].clone();
    let mut v_previous = a[2].clone();
    let mut v_carrying_on = a[3].clone();
    let mut v_text = V::Undef;
    let mut v_asking = V::Undef;
    let mut v_words = V::Undef;
    let mut v_bare = V::Undef;
    let mut v_fresh = V::Undef;
    let mut v_what = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_found = V::Undef;
    let mut v_tail = V::Undef;
    v_read = if rt::isa(&v_read, &[B::dict]) { v_read.clone() } else { V::dict(rt::Dict::default()) };
    v_text = self::_text(&[if rt::isa(&v_line, &[B::dict]) { v_line.clone() } else { V::dict(rt::Dict::default()) }])?;
    v_asking = self::_a_line_asks(&[v_read.clone(), v_text.clone()])?;
    v_words = rt::split(&v_text)?;
    v_bare = V::Bool(rt::le(&V::int(rt::len(&v_words)?), &rt::g(n::G__A_BARE_ASK))?);
    if (rt::truthy(&v_asking) && rt::truthy(&rt::method(&rt::g(n::G__A_HOW_IT_WORKS), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_SAYS_NOW), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 320).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_ARITHMETIC), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_ARITHMETIC), "search", &[self::_as_typed(&[v_line.clone()])?], &[])?)) {
        return Ok(rt::k(K + 320).clone());
    }
    if (rt::meets(&rt::g(n::G__SEALED_ASKS), &rt::b(B::set, &[{ let o611 = rt::get(&v_read, rt::k(K + 260 /* asks */))?; if rt::truthy(&o611) { o611 } else { rt::k(K + 153).clone() } }], &[])?)? && rt::truthy(&rt::method(&rt::g(n::G__A_HAS_A_NUMBER), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_AN_AMOUNT_OF_A_THING), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 320).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_PAST_YEAR), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_HOW_OLD_IS_THE_WORLD), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_HISTORY_ITSELF), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 320).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_A_DIFFERENCE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 320).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_HOW_A_THING_MEASURES), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_WEATHER_HERE), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 320).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_A_TRAFFIC_LIGHT), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 321).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_A_PLAN_ABOUT_THE_WEATHER), "search", &[v_text.clone()], &[])?) && !rt::truthy(&rt::method(&rt::g(n::G__A_WEATHER_HERE), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 321).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_HOW_MUCH_IT_HOLDS), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_HOW_MUCH_IS_IN), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_HOW_MUCH_ENOUGH), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_HOW_MUCH_A_FEELING), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 320).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_AN_OCCASION_OF_THEIR_OWN), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 321).clone());
    }
    if (!rt::truthy(&rt::method(&rt::g(n::G__MONEY), "search", &[v_text.clone()], &[])?) && (rt::truthy(&rt::method(&rt::g(n::G__A_A_CONVERSION), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_HOW_MUCH_OF_A_UNIT), "search", &[v_text.clone()], &[])?))) {
        return Ok(rt::k(K + 320).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_HOW_MUCH_I_SPENT), "search", &[v_text.clone()], &[])?) || rt::truthy(&rt::method(&rt::g(n::G__A_MY_OWN_FIGURE), "search", &[v_text.clone()], &[])?)) {
        return Ok(rt::k(K + 321).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_THE_CLOCK), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 321).clone());
    }
    if rt::truthy(&rt::method(&rt::g(n::G__A_DID_YOU_SEE), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 321).clone());
    }
    if (rt::truthy(&rt::method(&rt::g(n::G__A_BARE_RECORD), "search", &[v_text.clone()], &[])?) && !rt::truthy(&v_asking)) {
        return Ok(rt::k(K + 320).clone());
    }
    v_fresh = rt::method(&rt::g(n::G__A_FRESHENING), "sub", &[rt::k(K + 1 /*   */).clone(), v_text.clone()], &[])?;
    if rt::truthy(&rt::method(&rt::g(n::G__A_WORD_MEANS), "search", &[v_text.clone()], &[])?) {
        return Ok(rt::k(K + 320).clone());
    }
    'l613: for x612 in rt::iter(&rt::g(n::G__A_BARE_LIVE))? {
        let w614 = x612;
        let u614 = rt::unpack(&w614, 2)?;
        v_what = u614[0].clone();
        v_pattern = u614[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_fresh.clone()], &[])?;
        if (rt::truthy(&v_found) && !rt::truthy(&rt::method(&rt::g(n::G__A_REPORTS), "search", &[v_text.clone()], &[])?) && rt::le(&V::int(rt::len(&v_words)?), &rt::g(n::G__A_BARE_LIVE_WORDS))?) {
            return Ok(V::tuple(vec![V::Bool(true), v_what.clone()]));
        }
    }
    'l616: for x615 in rt::iter(&rt::g(n::G__CHANGING))? {
        let w617 = x615;
        let u617 = rt::unpack(&w617, 2)?;
        v_what = u617[0].clone();
        v_pattern = u617[1].clone();
        v_found = rt::method(&v_pattern, "search", &[v_fresh.clone()], &[])?;
        if !rt::truthy(&v_found) {
            continue 'l616;
        }
        if (rt::contains(rt::k(K + 322), &v_what)? && rt::truthy(&rt::method(&rt::g(n::G__A_MY_OWN_PLAN), "search", &[v_text.clone()], &[])?)) {
            continue 'l616;
        }
        if (rt::truthy(&rt::method(&rt::g(n::G__A_DEFINITION), "search", &[v_text.clone()], &[])?) && rt::contains(rt::k(K + 323), &rt::strip(&rt::slice(&v_fresh, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?)? && !rt::truthy(&rt::method(&rt::slice(&v_fresh, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?, "strip", &[rt::k(K + 324 /*  ?!., */).clone()], &[])?)) {
            return Ok(rt::k(K + 320).clone());
        }
        if rt::truthy(&v_asking) {
            return Ok(V::tuple(vec![V::Bool(true), v_what.clone()]));
        }
        if (rt::truthy(&v_bare) && !rt::truthy(&rt::method(&rt::g(n::G__A_REPORTS), "search", &[v_text.clone()], &[])?)) {
            v_tail = rt::strip(&rt::slice(&v_fresh, &rt::method(&v_found, "end", &[], &[])?, &V::None, &V::None)?)?;
            if (rt::contains(&rt::g(n::G__A_DETERMINER), &rt::strip(&rt::slice(&v_fresh, &V::None, &rt::method(&v_found, "start", &[], &[])?, &V::None)?)?)? && (!rt::truthy(&v_tail) || rt::truthy(&rt::method(&rt::g(n::G__A_BARE_TAIL), "match", &[v_tail.clone()], &[])?))) {
                return Ok(V::tuple(vec![V::Bool(true), v_what.clone()]));
            }
        }
    }
    if rt::truthy(&v_carrying_on) {
        return Ok(self::_carried_on(&[v_read.clone(), v_previous.clone(), v_words.clone()])?);
    }
    if !rt::truthy(&v_asking) {
        return Ok(rt::k(K + 321).clone());
    }
    if rt::meets(&rt::g(n::G__SEALED_ASKS), &rt::b(B::set, &[{ let o618 = rt::get(&v_read, rt::k(K + 260 /* asks */))?; if rt::truthy(&o618) { o618 } else { rt::k(K + 153).clone() } }], &[])?)? {
        return Ok(rt::k(K + 320).clone());
    }
    'l620: for x619 in rt::iter(&rt::g(n::G__SETTLED))? {
        v_pattern = x619;
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_text.clone()], &[])?) {
            return Ok(rt::k(K + 320).clone());
        }
    }
    return Ok(rt::k(K + 321).clone());
}
static SIG_over_time: rt::Sig = rt::Sig { name: "over_time", params: &["line", "read", "previous", "carrying_on"], positional: 4, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_lexicon, rt::import_from(crate::understanding::ID, "lexicon")?);
    rt::gset(n::G_KIN, rt::import_from(crate::understanding::normalize::ID, "KIN")?);
    rt::gset(n::G_UP_TO_LEADS, rt::import_from(crate::understanding::normalize::ID, "UP_TO_LEADS")?);
    rt::gset(n::G_background_clause, rt::import_from(crate::understanding::normalize::ID, "background_clause")?);
    rt::gset(n::G_background_positions, rt::import_from(crate::understanding::normalize::ID, "background_positions")?);
    rt::gset(n::G_opens_without_subject, rt::import_from(crate::understanding::normalize::ID, "opens_without_subject")?);
    rt::gset(n::G_strip_leaders, rt::import_from(crate::understanding::normalize::ID, "strip_leaders")?);
    rt::gset(n::G_NEGATIONS, rt::g_checked(crate::understanding::lexicon::n::G_NEGATIONS, "NEGATIONS")?);
    rt::gset(n::G_PRONOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 325 /* i you we they he she it there that this these those one */))?], &[])?);
    rt::gset(n::G_SUBJECT_NEGATIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 326 /* no nobody none nothing neither nor */))?], &[])?);
    rt::gset(n::G_GREETINGS, rt::k(K + 327).clone());
    rt::gset(n::G_FAREWELLS, rt::k(K + 328).clone());
    rt::gset(n::G_THANKS, rt::k(K + 329).clone());
    rt::gset(n::G_QUESTION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 330 /* what why how when where who which whose */))?], &[])?);
    rt::gset(n::G_THANKS_ASK_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 331 /* advice tip tips idea ideas suggestion suggestions */))?], &[])?);
    rt::gset(n::G_THANKS_ASK_PREPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 332 /* for on about with */))?], &[])?);
    rt::gset(n::G_THANKS_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 333 /* any need needs looking */))?], &[])?);
    rt::gset(n::G_GIVEN_ADVICE, rt::b(B::frozenset, &[rt::split(rt::k(K + 334 /* the your my our his her its their this that no */))?], &[])?);
    rt::gset(n::G_QUESTION_STARTS, rt::const_set(rt::k(K + 335), true));
    rt::gset(n::G_YESNO_STARTS, rt::sub(&rt::g_checked(n::G_QUESTION_STARTS, "QUESTION_STARTS")?, &rt::const_set(rt::k(K + 336), true))?);
    rt::gset(n::G_AFFIRM, rt::b(B::frozenset, &[rt::split(rt::k(K + 337))?], &[])?);
    rt::gset(n::G_DENY, rt::b(B::frozenset, &[rt::split(rt::k(K + 338 /* no nope nah never not nothing none neither */))?], &[])?);
    rt::gset(n::G_ACK, rt::b(B::frozenset, &[rt::split(rt::k(K + 339))?], &[])?);
    rt::gset(n::G_LAUGH, rt::b(B::frozenset, &[rt::g_checked(crate::understanding::lexicon::n::G_LAUGHTER, "LAUGHTER")?], &[])?);
    rt::gset(n::G_POLITE, rt::b(B::frozenset, &[rt::split(rt::k(K + 340 /* please pls plz ta mate */))?], &[])?);
    rt::gset(n::G_RECOMMEND, rt::b(B::frozenset, &[rt::split(rt::k(K + 341))?], &[])?);
    rt::gset(n::G_TIPS, rt::pattern(rt::k(K + 342 /* \\b(tips|hints|pointers|tip|hint|pointer)\\b */), &V::Int(0))?);
    rt::gset(n::G_TIPS_WANTED, rt::pattern(rt::k(K + 343), &V::Int(0))?);
    rt::gset(n::G_TIPS_ABOUT, rt::pattern(rt::k(K + 344 /* \\s+(?:for|on|about|when|to)\\s+\\w */), &V::Int(0))?);
    rt::gset(n::G_TIPS_SUBJECT, rt::pattern(rt::k(K + 345), &V::Int(0))?);
    rt::gset(n::G_TIPS_AMOUNT, rt::pattern(rt::k(K + 346 /* (?:\\d|%|\\b(?:a|the)\\s+\\w+\\s*%)\\s*$ */), &V::Int(0))?);
    rt::gset(n::G_HELP_ASK, rt::pattern(rt::k(K + 347), &V::Int(0))?);
    rt::gset(n::G_HELP_ASK_SUBJECT, rt::pattern(rt::k(K + 348), &V::Int(0))?);
    rt::gset(n::G_HELP_ASK_TAIL_CLAUSE, rt::pattern(rt::k(K + 349 /* \\|\\s*\\w+\\s+\\w+ */), &V::Int(0))?);
    rt::gset(n::G_HELP_ASK_NOT, rt::pattern(rt::k(K + 350), &V::Int(0))?);
    rt::gset(n::G_HELP_ASK_OWN_SUBJECT, rt::pattern(rt::k(K + 351 /* \\b(?:my|our|his|her|their|your|the|a|an)\\s+[a-z] */), &V::Int(0))?);
    rt::gset(n::G__asks_for_help, rt::def(&SIG__asks_for_help, vec![], self::_asks_for_help));
    rt::gset(n::G_VERDICT_ASK, rt::pattern(rt::k(K + 352), &V::Int(0))?);
    rt::gset(n::G_QUESTION_WORD, rt::pattern(rt::k(K + 353 /* \\b(?:why|when|where|how|who|whom|whose|which|what)\\b */), &V::Int(0))?);
    rt::gset(n::G__asks_a_verdict, rt::def(&SIG__asks_a_verdict, vec![], self::_asks_a_verdict));
    rt::gset(n::G_LIMIT_SHAPES, V::tuple(vec![V::tuple(vec![rt::k(K + 354 /* no */).clone(), rt::pattern(rt::k(K + 355 /* \\bno\\s+(?:more\\s+)?([a-z][a-z' -]*?)\\s*$ */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 12 /* nothing */).clone(), rt::pattern(rt::k(K + 356 /* \\bnothing\\s+([a-z][a-z' -]*?)\\s*$ */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 122 /* not */).clone(), rt::pattern(rt::k(K + 357 /* \\bnot\\s+(?:too|very|that|so|any)\\s+([a-z][a-z' -]*?)\\s*$ */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 358 /* not_the */).clone(), rt::pattern(rt::k(K + 359 /* \\bnot\\s+the\\s+([a-z][a-z' -]*?)\\s+ones?\\s*$ */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 360 /* without */).clone(), rt::pattern(rt::k(K + 361 /* \\bwithout\\s+(?:the\\s+|any\\s+)?([a-z][a-z' -]*?)\\s*$ */), &V::Int(0))?]), V::tuple(vec![rt::k(K + 362 /* skip */).clone(), rt::pattern(rt::k(K + 363), &V::Int(0))?]), V::tuple(vec![rt::k(K + 364 /* dont */).clone(), rt::pattern(rt::k(K + 365), &V::Int(0))?]), V::tuple(vec![rt::k(K + 366 /* allergic */).clone(), rt::pattern(rt::k(K + 367 /* \\bi\\s+(?:am|m)\\s+allergic\\s+to\\s+([a-z][a-z' -]*?)\\s*$ */), &V::Int(0))?])]));
    rt::gset(n::G_LIMIT_SOFT_BEFORE, rt::pattern(rt::k(K + 368), &V::Int(0))?);
    rt::gset(n::G_LIMIT_SOFT_AFTER, rt::pattern(rt::k(K + 369), &V::Int(0))?);
    rt::gset(n::G_LIMIT_ROOM, V::Int(3));
    rt::gset(n::G_LIMIT_REFUSAL, rt::b(B::frozenset, &[rt::split(rt::k(K + 370))?], &[])?);
    rt::gset(n::G_LIMIT_A_FACT, rt::b(B::frozenset, &[rt::split(rt::k(K + 371))?], &[])?);
    rt::gset(n::G_LIMIT_NOT_A_START, rt::b(B::frozenset, &[rt::split(rt::k(K + 372))?], &[])?);
    rt::gset(n::G_PAST_ENDS, rt::pattern(rt::k(K + 373), &V::Int(0))?);
    rt::gset(n::G_A_THING_NOT_A_CLAIM, rt::b(B::frozenset, &[rt::split(rt::k(K + 374))?], &[])?);
    rt::gset(n::G_CLAIM_ENDS, rt::k(K + 375).clone());
    rt::gset(n::G_CLAIM_STEMS, rt::freeze({ let mut t621 = rt::Set::default();
    for x622 in rt::iter(&rt::g_checked(n::G_A_THING_NOT_A_CLAIM, "A_THING_NOT_A_CLAIM")?)? {
    let v_form = x622;
    let y621 = if (rt::truthy(&rt::method(&v_form, "endswith", &[rt::k(K + 6 /* s */).clone()], &[])?) && rt::gt(&V::int(rt::len(&v_form)?), &V::Int(3))?) { rt::slice(&v_form, &V::None, &V::Int(-1), &V::None)? } else { v_form.clone() };
    rt::set_put(&mut t621, y621)?;
    }
t621 }));
    rt::gset(n::G__claim_forms, rt::def(&SIG__claim_forms, vec![], self::_claim_forms));
    rt::gset(n::G_names_a_claim, rt::def(&SIG_names_a_claim, vec![], self::names_a_claim));
    rt::gset(n::G_LIMIT_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 376))?], &[])?);
    rt::gset(n::G_RULED_OUT, rt::pattern(rt::k(K + 377), &V::Int(2))?);
    rt::gset(n::G_RULED_OUT_ENDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 378))?], &[])?);
    rt::gset(n::G_RULED_OUT_NO_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 379))?], &[])?);
    rt::gset(n::G__A_CLASS_OF_THING, V::list(vec![]));
    rt::gset(n::G__a_class_of_thing, rt::def(&SIG__a_class_of_thing, vec![], self::_a_class_of_thing));
    rt::gset(n::G_RULED_OUT_CORRECTION, rt::pattern(rt::k(K + 380), &V::Int(2))?);
    rt::gset(n::G__ruled_out_of, rt::def(&SIG__ruled_out_of, vec![], self::_ruled_out_of));
    rt::gset(n::G__limit_of, rt::def(&SIG__limit_of, vec![], self::_limit_of));
    rt::gset(n::G_RECOMMEND_PHRASES, rt::k(K + 381).clone());
    rt::gset(n::G_OPINION, rt::k(K + 382).clone());
    rt::gset(n::G_CHOICE, rt::k(K + 383).clone());
    rt::gset(n::G_OPPOSITE_PAIRS, rt::k(K + 384).clone());
    rt::gset(n::G_SCALE_ASK, rt::pattern(rt::k(K + 385), &V::Int(0))?);
    rt::gset(n::G_two_ends_of_one_scale, rt::def(&SIG_two_ends_of_one_scale, vec![], self::two_ends_of_one_scale));
    rt::gset(n::G_REFUSED_PAIR, rt::pattern(rt::k(K + 386), &V::Int(0))?);
    rt::gset(n::G__turns_the_pair_down, rt::def(&SIG__turns_the_pair_down, vec![], self::_turns_the_pair_down));
    rt::gset(n::G_COMPARE, rt::k(K + 387).clone());
    rt::gset(n::G_REQUEST, rt::b(B::frozenset, &[rt::split(rt::k(K + 388))?], &[])?);
    rt::gset(n::G_STEPS, rt::k(K + 389).clone());
    rt::gset(n::G_STEPS_WORD, rt::pattern(rt::k(K + 390 /* \\bsteps\\b */), &V::Int(0))?);
    rt::gset(n::G_WRITE, rt::k(K + 391).clone());
    rt::gset(n::G_A_COMPARISON, rt::b(B::frozenset, &[rt::k(K + 392).clone()], &[])?);
    rt::gset(n::G_SELF_ONLY_CUES, rt::k(K + 393).clone());
    rt::gset(n::G_CONFUSED_SELF_ONLY, rt::b(B::frozenset, &[rt::k(K + 394).clone()], &[])?);
    rt::gset(n::G_LABEL_ON_A_PERSON, rt::b(B::frozenset, &[rt::k(K + 395).clone()], &[])?);
    rt::gset(n::G_THING_OR_PERSON_CUES, rt::b(B::frozenset, &[rt::k(K + 396).clone()], &[])?);
    rt::gset(n::G_OWN_PERIOD_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 397))?], &[])?);
    rt::gset(n::G_OWN_PERIOD_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 398))?], &[])?);
    rt::gset(n::G_OWN_PERIOD_HEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 399 /* i we i've ive me today yesterday tonight */))?], &[])?);
    rt::gset(n::G_OWN_PERIOD_STOPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 400))?], &[])?);
    rt::gset(n::G_NOT_THE_SPEAKERS_DAY, rt::b(B::frozenset, &[rt::k(K + 401).clone()], &[])?);
    rt::gset(n::G_OWN_PERIOD_REACH, V::Int(6));
    rt::gset(n::G_PERIOD_CUES, rt::b(B::frozenset, &[rt::k(K + 402).clone()], &[])?);
    rt::gset(n::G_A_PERIOD, rt::pattern(rt::k(K + 403), &V::Int(0))?);
    rt::gset(n::G_A_MONTH_PERIOD, rt::pattern(rt::k(K + 404 /* \\b(?:month|monthly)\\b|\\bpay ?day\\b */), &V::Int(0))?);
    rt::gset(n::G_A_MONEY_SUBJECT, rt::pattern(rt::k(K + 405), &V::Int(0))?);
    rt::gset(n::G_A_LIMIT_ABOUT_PEOPLE, rt::pattern(rt::k(K + 406), &V::Int(0))?);
    rt::gset(n::G_LAUGHED_OFF_AFTER, rt::pattern(rt::k(K + 407), &V::Int(0))?);
    rt::gset(n::G__laughed_off, rt::def(&SIG__laughed_off, vec![], self::_laughed_off));
    rt::gset(n::G_SAD_PLAIN_CUES, rt::k(K + 408).clone());
    rt::gset(n::G_SELF_ONLY_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 409))?], &[])?);
    rt::gset(n::G_BODY_STATE_CUES, rt::b(B::frozenset, &[rt::k(K + 410).clone()], &[])?);
    rt::gset(n::G_IDIOM_STATES, rt::pattern(rt::k(K + 411), &V::Int(0))?);
    rt::gset(n::G_HEART_DEGREES, rt::k(K + 412).clone());
    rt::gset(n::G_HEART_IN_A_STATE, rt::pattern(&rt::add(&rt::add(rt::k(K + 413), &rt::g_checked(n::G_HEART_DEGREES, "HEART_DEGREES")?)?, rt::k(K + 414))?, &V::Int(0))?);
    rt::gset(n::G_BROKEN_HEARTED, rt::pattern(rt::k(K + 415 /* \\b(?:broken[\\s-]?hearted|heart[\\s-]?broken)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_BROKEN_HEART, rt::pattern(rt::k(K + 416 /* \\b(?:a|an|my|our|her|his|their|your)\\s+broken\\s+heart\\b */), &V::Int(0))?);
    rt::gset(n::G_BROKE_A_HEART, rt::pattern(rt::k(K + 417), &V::Int(0))?);
    rt::gset(n::G_EMOTION_WORDS, { let mut d623 = rt::Dict::default();
rt::dict_put(&mut d623, rt::k(K + 59 /* sad */).clone(), rt::add(&rt::add(rt::k(K + 418), &rt::g_checked(n::G_SELF_ONLY_CUES, "SELF_ONLY_CUES")?)?, &rt::g_checked(n::G_SAD_PLAIN_CUES, "SAD_PLAIN_CUES")?)?)?;
rt::dict_put(&mut d623, rt::k(K + 419 /* lonely */).clone(), rt::k(K + 420).clone())?;
rt::dict_put(&mut d623, rt::k(K + 421 /* angry */).clone(), rt::k(K + 422).clone())?;
rt::dict_put(&mut d623, rt::k(K + 423 /* anxious */).clone(), rt::k(K + 424).clone())?;
rt::dict_put(&mut d623, rt::k(K + 425 /* tired */).clone(), rt::k(K + 426).clone())?;
rt::dict_put(&mut d623, rt::k(K + 427 /* happy */).clone(), rt::k(K + 428).clone())?;
rt::dict_put(&mut d623, rt::k(K + 429 /* grateful */).clone(), rt::k(K + 430).clone())?;
rt::dict_put(&mut d623, rt::k(K + 431 /* bored */).clone(), rt::k(K + 432).clone())?;
rt::dict_put(&mut d623, rt::k(K + 433 /* confused */).clone(), rt::k(K + 434).clone())?;
rt::dict_put(&mut d623, rt::k(K + 435 /* unwell */).clone(), rt::k(K + 436).clone())?;
rt::dict_put(&mut d623, rt::k(K + 437 /* condition */).clone(), rt::k(K + 438).clone())?;
V::dict(d623) });
    Ok(())
}

fn init_1() -> R<()> {
    rt::gset(n::G_ALWAYS_SELF_ONLY, rt::b(B::frozenset, &[rt::k(K + 439).clone()], &[])?);
    rt::gset(n::G_SAID_AS_A_NEGATION, rt::b(B::frozenset, &[rt::k(K + 440).clone()], &[])?);
    rt::gset(n::G_NOT_A_MOOD_THERE, { let mut d624 = rt::Dict::default();
rt::dict_put(&mut d624, rt::k(K + 441 /* dead */).clone(), rt::pattern(rt::k(K + 442), &V::Int(0))?)?;
rt::dict_put(&mut d624, rt::k(K + 443 /* fried */).clone(), rt::pattern(rt::k(K + 444), &V::Int(0))?)?;
rt::dict_put(&mut d624, rt::k(K + 445 /* think straight */).clone(), rt::pattern(rt::k(K + 446), &V::Int(0))?)?;
V::dict(d624) });
    rt::gset(n::G_GOOD_EMOTION_NAMES, rt::b(B::frozenset, &[rt::k(K + 447).clone()], &[])?);
    rt::gset(n::G_NEGATIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 448))?], &[])?);
    rt::gset(n::G_POSITIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 449))?], &[])?);
    rt::gset(n::G_TERMS_OF_ADDRESS, rt::b(B::frozenset, &[rt::split(rt::k(K + 450))?], &[])?);
    rt::gset(n::G_ADDRESSED_LINES, rt::b(B::frozenset, &[rt::split(rt::k(K + 451))?], &[])?);
    rt::gset(n::G_OK_WORDS, rt::b(B::frozenset, &[rt::k(K + 452).clone()], &[])?);
    rt::gset(n::G_SAYS_HOW_THEY_ARE, rt::b(B::frozenset, &[rt::split(rt::k(K + 453))?], &[])?);
    rt::gset(n::G_STATING_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 454))?], &[])?);
    rt::gset(n::G_SPEAKER, rt::b(B::frozenset, &[rt::k(K + 130).clone()], &[])?);
    rt::gset(n::G_NEWS, rt::k(K + 455).clone());
    rt::gset(n::G_ABOUT_BOT, rt::k(K + 456).clone());
    rt::gset(n::G_ABOUT_BOT_END, rt::k(K + 457).clone());
    rt::gset(n::G_ROBOT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 458 /* bot chatbot robot ai human person machine program real alive */))?], &[])?);
    rt::gset(n::G_GENDER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 459 /* male female man woman men women boy girl */))?], &[])?);
    rt::gset(n::G_TASTE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 460 /* like love prefer fancy enjoy hate dislike */))?], &[])?);
    rt::gset(n::G__a_person_they_like, rt::def(&SIG__a_person_they_like, vec![], self::_a_person_they_like));
    rt::gset(n::G_LEARNED_ON, rt::b(B::frozenset, &[rt::split(rt::k(K + 461 /* data internet */))?], &[])?);
    rt::gset(n::G__a_thing_they_own, rt::def(&SIG__a_thing_they_own, vec![], self::_a_thing_they_own));
    rt::gset(n::G_ASSISTANT_NAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 462 /* claude chatgpt gpt gemini copilot siri alexa bard */))?], &[])?);
    rt::gset(n::G_PRODUCT_ASK_WORDS, V::Int(7));
    rt::gset(n::G_PRODUCT_ASK_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 463))?], &[])?);
    rt::gset(n::G_SELF_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 464))?], &[])?);
    rt::gset(n::G_SELF_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 465))?], &[])?);
    rt::gset(n::G_SELF_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 466))?], &[])?);
    rt::gset(n::G_NOT_AFTER_THE_BOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 467 /* you youre your u ur ya are is this it thats that */))?], &[])?);
    rt::gset(n::G_NOT_BEFORE_THE_BOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 468 /* you u ur ya your yourself yours */))?], &[])?);
    rt::gset(n::G_NOT_AUX, rt::b(B::frozenset, &[rt::split(rt::k(K + 469))?], &[])?);
    rt::gset(n::G_CLAUSE_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 470))?], &[])?);
    rt::gset(n::G_CAPABILITY, rt::k(K + 471).clone());
    rt::gset(n::G_CAPABILITY_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 472))?], &[])?);
    rt::gset(n::G_CAPABILITY_CARRIER, rt::b(B::frozenset, &[rt::split(rt::k(K + 473))?], &[])?);
    rt::gset(n::G_CORRECTION, rt::k(K + 474).clone());
    rt::gset(n::G_GOING_ON_WHEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 475))?], &[])?);
    rt::gset(n::G_DOING_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 476))?], &[])?);
    rt::gset(n::G_BEEN_WHEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 477))?], &[])?);
    rt::gset(n::G_BEEN_SAID, rt::b(B::frozenset, &[rt::split(rt::k(K + 478 /* did done been were was had doing do up where get got */))?], &[])?);
    rt::gset(n::G_SPENT_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 479))?], &[])?);
    rt::gset(n::G_STILL_COMING, rt::b(B::frozenset, &[rt::split(rt::k(K + 480 /* tomorrow tonight later next */))?], &[])?);
    rt::gset(n::G_SMALL_TALK, rt::k(K + 481).clone());
    rt::gset(n::G_ASK_KEYS, rt::k(K + 482).clone());
    rt::gset(n::G_SHORT_REPLIES, rt::k(K + 483).clone());
    rt::gset(n::G_AGREEMENT_IDIOMS, rt::k(K + 484).clone());
    rt::gset(n::G_agreement_of, rt::def(&SIG_agreement_of, vec![], self::agreement_of));
    rt::gset(n::G_EVENT_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 485))?], &[])?);
    rt::gset(n::G_MATH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 486))?], &[])?);
    rt::gset(n::G_DEFINITION, rt::k(K + 487).clone());
    rt::gset(n::G_ASKS_ABOUT_A_PERSON, rt::pattern(rt::k(K + 488 /* \\bwhat (?:is|are|r) (?:you|u|ya|we|us|they)\\b */), &V::Int(0))?);
    rt::gset(n::G_BARE_DEFINITION, rt::pattern(rt::k(K + 489), &V::Int(2))?);
    rt::gset(n::G_NOT_A_DEFINITION_HEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 490))?], &[])?);
    rt::gset(n::G__has_any, rt::def(&SIG__has_any, vec![], self::_has_any));
    rt::gset(n::G_SMALL_TALK_WORDS, V::tuple({ let mut l625: Vec<V> = Vec::new();
    for x626 in rt::iter(&rt::g_checked(n::G_SMALL_TALK, "SMALL_TALK")?)? {
    let v_phrase = x626;
    l625.push(rt::b(B::tuple, &[rt::split(&rt::method(&rt::method(&v_phrase, "replace", &[rt::k(K + 38 /* 's */).clone(), rt::k(K + 491 /*  is */).clone()], &[])?, "replace", &[rt::k(K + 31 /* ' */).clone(), rt::k(K + 2 /*  */).clone()], &[])?)?], &[])?);
    }
l625 }));
    rt::gset(n::G_ADDRESS_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 492))?], &[])?);
    rt::gset(n::G_SMALL_TALK_LEFTOVER, rt::bit_or(&rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 493))?], &[])?, &rt::g_checked(n::G_ADDRESS_WORDS, "ADDRESS_WORDS")?)?, &rt::freeze({ let mut t627 = rt::Set::default();
    for x628 in rt::iter(&rt::g_checked(n::G_GREETINGS, "GREETINGS")?)? {
    let v_greeting = x628;
    for x629 in rt::iter(&rt::split(&v_greeting)?)? {
    let v_word = x629;
    let y627 = v_word.clone();
    rt::set_put(&mut t627, y627)?;
    }
    }
t627 }))?);
    rt::gset(n::G_small_talk_only, rt::def(&SIG_small_talk_only, vec![], self::small_talk_only));
    rt::gset(n::G_CUE_FOLLOW, rt::b(B::frozenset, &[rt::split(rt::k(K + 494))?], &[])?);
    rt::gset(n::G_PHRASE_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 495))?], &[])?);
    rt::gset(n::G_CLAUSE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 496))?], &[])?);
    rt::gset(n::G_CLAUSE_HELPERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 497))?], &[])?);
    rt::gset(n::G_STATE_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 498))?], &[])?);
    rt::gset(n::G_STATE_TAIL, rt::pattern(rt::k(K + 499), &V::Int(0))?);
    rt::gset(n::G_SPEAKER_TAIL, rt::pattern(rt::k(K + 500), &V::Int(0))?);
    rt::gset(n::G_cue_about_person, rt::def(&SIG_cue_about_person, vec![], self::cue_about_person));
    rt::gset(n::G_ING_THINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 501))?], &[])?);
    rt::gset(n::G_ING_TAKES_NO_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 502))?], &[])?);
    rt::gset(n::G__a_verb_holds_it, rt::def(&SIG__a_verb_holds_it, vec![], self::_a_verb_holds_it));
    rt::gset(n::G__state_before, rt::def(&SIG__state_before, vec![], self::_state_before));
    rt::gset(n::G__speaker_before, rt::def(&SIG__speaker_before, vec![], self::_speaker_before));
    rt::gset(n::G__verb_after, rt::def(&SIG__verb_after, vec![], self::_verb_after));
    rt::gset(n::G__clause_follows, rt::def(&SIG__clause_follows, vec![], self::_clause_follows));
    rt::gset(n::G_BODY_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 503))?], &[])?);
    rt::gset(n::G__a_body_part_before, rt::def(&SIG__a_body_part_before, vec![], self::_a_body_part_before));
    rt::gset(n::G_STATE_JOINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 504))?], &[])?);
    rt::gset(n::G_OBJECT_MARKERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 505))?], &[])?);
    rt::gset(n::G_TIME_MARKERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 506 /* this that these those every each */))?], &[])?);
    rt::gset(n::G_TAIL_STOPS, rt::b(B::frozenset, &[rt::split(rt::k(K + 507))?], &[])?);
    rt::gset(n::G__takes_an_object, rt::def(&SIG__takes_an_object, vec![], self::_takes_an_object));
    rt::gset(n::G__object_after, rt::def(&SIG__object_after, vec![], self::_object_after));
    rt::gset(n::G__state_cue, rt::def(&SIG__state_cue, vec![], self::_state_cue));
    rt::gset(n::G_VERB_ONLY_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 508 /* pooped */))?], &[])?);
    rt::gset(n::G_COPULA_BEFORE, rt::b(B::frozenset, &[rt::split(rt::k(K + 509))?], &[])?);
    rt::gset(n::G__a_copula_before, rt::def(&SIG__a_copula_before, vec![], self::_a_copula_before));
    rt::gset(n::G__state_of_a_person, rt::def(&SIG__state_of_a_person, vec![], self::_state_of_a_person));
    rt::gset(n::G__said_of_the_speaker, rt::def(&SIG__said_of_the_speaker, vec![], self::_said_of_the_speaker));
    rt::gset(n::G_ABILITY_AT, rt::pattern(rt::k(K + 510), &V::Int(0))?);
    rt::gset(n::G_EPISODE_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 511 /* attack attacks episode episodes spell spells */))?], &[])?);
    rt::gset(n::G__names_an_episode, rt::def(&SIG__names_an_episode, vec![], self::_names_an_episode));
    rt::gset(n::G_STATE_AS_FEELING, rt::b(B::frozenset, &[rt::k(K + 512).clone()], &[])?);
    rt::gset(n::G_FEELING_NOT_MOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 513 /* for to on at */))?], &[])?);
    rt::gset(n::G_FEELING_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 514))?], &[])?);
    rt::gset(n::G_FEELING_COPULA, rt::b(B::frozenset, &[rt::split(rt::k(K + 515))?], &[])?);
    rt::gset(n::G_FEELING_CUES_BEFORE, rt::bit_or(&rt::g_checked(n::G_FEELING_COPULA, "FEELING_COPULA")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 516 /* feel feels feeling felt */))?], &[])?)?);
    rt::gset(n::G_a_broken_heart_shape, rt::def(&SIG_a_broken_heart_shape, vec![], self::a_broken_heart_shape));
    rt::gset(n::G_NOT_THEIR_OWN, rt::b(B::frozenset, &[rt::split(rt::k(K + 517))?], &[])?);
    rt::gset(n::G_A_PERSON_ELSE, rt::b(B::frozenset, &[rt::split(rt::k(K + 518))?], &[])?);
    rt::gset(n::G_A_PERSON_IS_THE_SUBJECT, rt::pattern(rt::k(K + 519 /* ^(?:he|she|they|him|them)\\b */), &V::Int(0))?);
    rt::gset(n::G_A_POSSESSED_HEART, rt::pattern(rt::k(K + 520), &V::Int(0))?);
    rt::gset(n::G__somebody_elses_heart, rt::def(&SIG__somebody_elses_heart, vec![], self::_somebody_elses_heart));
    rt::gset(n::G_HAVE_A_BROKEN_HEART, rt::pattern(rt::k(K + 521), &V::Int(0))?);
    rt::gset(n::G__a_broken_heart_is_theirs, rt::def(&SIG__a_broken_heart_is_theirs, vec![], self::_a_broken_heart_is_theirs));
    rt::gset(n::G_HEDGED_LOW, rt::b(B::frozenset, &[rt::k(K + 522).clone()], &[])?);
    rt::gset(n::G_HEDGED_DOUBT, rt::k(K + 523).clone());
    rt::gset(n::G_HEDGED_OK, rt::b(B::frozenset, &[rt::k(K + 524).clone()], &[])?);
    rt::gset(n::G_HEDGED_WRAPPER, rt::b(B::frozenset, &[rt::split(rt::k(K + 525))?], &[])?);
    rt::gset(n::G__a_hedged_low, rt::def(&SIG__a_hedged_low, vec![], self::_a_hedged_low));
    rt::gset(n::G__copula_just_before, rt::def(&SIG__copula_just_before, vec![], self::_copula_just_before));
    rt::gset(n::G__state_as_feeling, rt::def(&SIG__state_as_feeling, vec![], self::_state_as_feeling));
    rt::gset(n::G_WORK_ON_ME, rt::k(K + 526).clone());
    rt::gset(n::G_ACT_ON_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 527))?], &[])?);
    rt::gset(n::G_PARTS_OF_ME, rt::bit_or(&rt::g_checked(n::G_BODY_SUBJECT, "BODY_SUBJECT")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 528))?], &[])?)?);
    rt::gset(n::G_ACT_ON_LEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 529))?], &[])?);
    rt::gset(n::G__works_on_the_speaker, rt::def(&SIG__works_on_the_speaker, vec![], self::_works_on_the_speaker));
    rt::gset(n::G__skeleton, rt::def(&SIG__skeleton, vec![], self::_skeleton));
    rt::gset(n::G__SOUND_CUES, V::None);
    rt::gset(n::G__sound_cues, rt::def(&SIG__sound_cues, vec![], self::_sound_cues));
    rt::gset(n::G_feeling_by_sound, rt::def(&SIG_feeling_by_sound, vec![], self::feeling_by_sound));
    rt::gset(n::G_FEELING_SOUND_FRAME, rt::pattern(rt::k(K + 530), &V::Int(0))?);
    rt::gset(n::G_SOUND_FOLLOWS, rt::b(B::frozenset, &[rt::split(rt::k(K + 531))?], &[])?);
    rt::gset(n::G__a_feeling_can_end_here, rt::def(&SIG__a_feeling_can_end_here, vec![], self::_a_feeling_can_end_here));
    rt::gset(n::G__feeling_said_as_a_sound, rt::def(&SIG__feeling_said_as_a_sound, vec![], self::_feeling_said_as_a_sound));
    rt::gset(n::G__a_period_of_their_own, rt::def(&SIG__a_period_of_their_own, vec![], self::_a_period_of_their_own));
    rt::gset(n::G_ACTS_ON_THE_SPEAKER, rt::k(K + 532).clone());
    rt::gset(n::G_LAUGH_AT_THE_END, rt::pattern(rt::k(K + 533), &V::Int(0))?);
    rt::gset(n::G_A_BODY_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 534))?], &[])?);
    rt::gset(n::G__acts_on_the_speaker, rt::def(&SIG__acts_on_the_speaker, vec![], self::_acts_on_the_speaker));
    rt::gset(n::G_GETTING_WORSE, rt::pattern(rt::k(K + 535 /* \\b(i'?m|i am)\\s+getting\\s+(worse)\\b */), &V::Int(2))?);
    rt::gset(n::G_NO_BETTER, rt::pattern(rt::k(K + 536 /* \\bno\\s+better\\b */), &V::Int(2))?);
    rt::gset(n::G_BETTER_OFF, rt::pattern(rt::k(K + 537 /* \\b(?:no\\s+)?better\\s+off\\b|\\bworse\\s+off\\b */), &V::Int(2))?);
    rt::gset(n::G_GOOD_WORD_MISSING, rt::pattern(rt::k(K + 538), &V::Int(2))?);
    rt::gset(n::G_GOOD_WORD_COMPARED, rt::pattern(rt::k(K + 539), &V::Int(2))?);
    Ok(())
}

fn init_2() -> R<()> {
    rt::gset(n::G_GOOD_WORD_BY_COMPARISON, rt::pattern(rt::k(K + 540 /* \\b(?:better|best)\\b */), &V::Int(2))?);
    rt::gset(n::G_emotion_of, rt::def(&SIG_emotion_of, vec![], self::emotion_of));
    rt::gset(n::G_REFERRING, rt::b(B::frozenset, &[rt::split(rt::k(K + 541 /* about for with to in on */))?], &[])?);
    rt::gset(n::G_POINTED_AT, rt::b(B::frozenset, &[rt::split(rt::k(K + 542 /* this that these those it them */))?], &[])?);
    rt::gset(n::G__capability_question, rt::def(&SIG__capability_question, vec![], self::_capability_question));
    rt::gset(n::G_ME_ASKS, rt::k(K + 543).clone());
    rt::gset(n::G_ME_TAIL, rt::k(K + 544).clone());
    rt::gset(n::G_ME_LEAD, rt::k(K + 545).clone());
    rt::gset(n::G__asks_how_the_bot_sees_me, rt::def(&SIG__asks_how_the_bot_sees_me, vec![], self::_asks_how_the_bot_sees_me));
    rt::gset(n::G_WHO_TALKING, rt::b(B::frozenset, &[rt::split(rt::k(K + 546))?], &[])?);
    rt::gset(n::G_WHO_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 547 /* bot robot chatbot ai machine computer program human person */))?], &[])?);
    rt::gset(n::G_WHO_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 548 /* then please pls anyway again */))?], &[])?);
    rt::gset(n::G__asks_who_this_is, rt::def(&SIG__asks_who_this_is, vec![], self::_asks_who_this_is));
    rt::gset(n::G_WHERE_BOT_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 549))?], &[])?);
    rt::gset(n::G__asks_where_the_bot_is, rt::def(&SIG__asks_where_the_bot_is, vec![], self::_asks_where_the_bot_is));
    rt::gset(n::G_ANSWERING_A_QUOTED_ASK, rt::pattern(rt::k(K + 550), &V::Int(2))?);
    rt::gset(n::G_WHILE_ASK, rt::pattern(rt::k(K + 551), &V::Int(0))?);
    rt::gset(n::G_KEEPING_ASK, rt::pattern(rt::k(K + 552), &V::Int(0))?);
    rt::gset(n::G_STOP_ASK, rt::pattern(rt::k(K + 553), &V::Int(0))?);
    rt::gset(n::G_STOP_ASK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 554))?], &[])?);
    rt::gset(n::G_a_stop_ask, rt::def(&SIG_a_stop_ask, vec![], self::a_stop_ask));
    rt::gset(n::G__about_bot_kind, rt::def(&SIG__about_bot_kind, vec![V::Undef, V::Undef, rt::k(K + 153).clone()], self::_about_bot_kind));
    rt::gset(n::G_STATE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 555))?], &[])?);
    rt::gset(n::G_PERSON_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 556))?], &[])?);
    rt::gset(n::G_OTHER_PEOPLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 557))?], &[])?);
    rt::gset(n::G_MOOD_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 558))?], &[])?);
    rt::gset(n::G_PERSON_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 559))?], &[])?);
    rt::gset(n::G_BEFORE_STATE, rt::sub(&rt::b(B::frozenset, &[rt::split(rt::k(K + 560))?], &[])?, &rt::const_set(rt::k(K + 561), false))?);
    rt::gset(n::G_PERSON_PREPOSITIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 562 /* of with about in at on */))?], &[])?);
    rt::gset(n::G_CONJUNCTIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 563))?], &[])?);
    rt::gset(n::G_BETWEEN_STATE_AND_NOUN, rt::b(B::frozenset, &[rt::split(rt::k(K + 564))?], &[])?);
    rt::gset(n::G_TIME_FILLERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 565))?], &[])?);
    rt::gset(n::G_MOOD_TAIL, rt::k(K + 566).clone());
    rt::gset(n::G_MOOD_TAIL_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 567 /* tbh tbf ngl honestly though tho */))?], &[])?);
    rt::gset(n::G_MOOD_TAIL_TAKEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 568))?], &[])?);
    rt::gset(n::G__without_mood_tail, rt::def(&SIG__without_mood_tail, vec![], self::_without_mood_tail));
    rt::gset(n::G__last_subject_pos, rt::def(&SIG__last_subject_pos, vec![], self::_last_subject_pos));
    rt::gset(n::G__last_subject, rt::def(&SIG__last_subject, vec![], self::_last_subject));
    rt::gset(n::G_PARTICLE_STATES, rt::b(B::frozenset, &[rt::split(rt::k(K + 569 /* down up out off in on */))?], &[])?);
    rt::gset(n::G_COPULA_STATES, rt::b(B::frozenset, &[rt::split(rt::k(K + 570 /* ill */))?], &[])?);
    rt::gset(n::G_NOUN_STATES, rt::b(B::frozenset, &[rt::split(rt::k(K + 571 /* flat */))?], &[])?);
    rt::gset(n::G_SUPPLY_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 572 /* low short */))?], &[])?);
    rt::gset(n::G_SUPPLY_PREPOSITIONS, rt::b(B::frozenset, &[rt::split(rt::k(K + 573 /* on in of */))?], &[])?);
    rt::gset(n::G_OWN_RESERVES, rt::b(B::frozenset, &[rt::split(rt::k(K + 574))?], &[])?);
    rt::gset(n::G_DEGREE, rt::b(B::frozenset, &[rt::split(rt::k(K + 575))?], &[])?);
    rt::gset(n::G_DETERMINERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 576))?], &[])?);
    rt::gset(n::G_MOTION_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 577))?], &[])?);
    rt::gset(n::G_TIME_AFTER_A_PARTICLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 578))?], &[])?);
    rt::gset(n::G__particle_is_a_place, rt::def(&SIG__particle_is_a_place, vec![], self::_particle_is_a_place));
    rt::gset(n::G__a_direction, rt::def(&SIG__a_direction, vec![], self::_a_direction));
    rt::gset(n::G_MANIPULATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 579))?], &[])?);
    rt::gset(n::G_COPULA, rt::b(B::frozenset, &[rt::split(rt::k(K + 580))?], &[])?);
    rt::gset(n::G__copula_before, rt::def(&SIG__copula_before, vec![], self::_copula_before));
    rt::gset(n::G__noun_reading, rt::def(&SIG__noun_reading, vec![], self::_noun_reading));
    rt::gset(n::G__thing_turned_down, rt::def(&SIG__thing_turned_down, vec![], self::_thing_turned_down));
    rt::gset(n::G_NUMBER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 581))?], &[])?);
    rt::gset(n::G_EVENT_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 582))?], &[])?);
    rt::gset(n::G__is_person, rt::def(&SIG__is_person, vec![], self::_is_person));
    rt::gset(n::G__names_a_thing, rt::def(&SIG__names_a_thing, vec![], self::_names_a_thing));
    rt::gset(n::G_RELATIVE_SUBJECTS, rt::b(B::frozenset, &[rt::k(K + 583).clone()], &[])?);
    rt::gset(n::G__names_somebody_else, rt::def(&SIG__names_somebody_else, vec![], self::_names_somebody_else));
    rt::gset(n::G__whose_state, rt::def(&SIG__whose_state, vec![V::Undef, V::Undef, V::None], self::_whose_state));
    rt::gset(n::G_BE_FORMS, rt::b(B::frozenset, &[rt::split(rt::k(K + 584 /* am is are was were */))?], &[])?);
    rt::gset(n::G_ECHO_CARRIERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 585))?], &[])?);
    rt::gset(n::G__echoed_state, rt::def(&SIG__echoed_state, vec![], self::_echoed_state));
    rt::gset(n::G__carried_over, rt::def(&SIG__carried_over, vec![], self::_carried_over));
    rt::gset(n::G__state_owner, rt::def(&SIG__state_owner, vec![], self::_state_owner));
    rt::gset(n::G__about_a_supply, rt::def(&SIG__about_a_supply, vec![], self::_about_a_supply));
    rt::gset(n::G_shortage_of, rt::def(&SIG_shortage_of, vec![], self::shortage_of));
    rt::gset(n::G_BOT_LIFE, rt::b(B::frozenset, &[rt::split(rt::k(K + 586))?], &[])?);
    rt::gset(n::G_BOT_LIFE_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 587))?], &[])?);
    rt::gset(n::G_BOT_LIFE_ASK, rt::pattern(rt::k(K + 588), &V::Int(64))?);
    rt::gset(n::G_ITSELF_LONG, rt::pattern(rt::k(K + 589), &V::Int(64))?);
    rt::gset(n::G_ITSELF_LIFE, rt::b(B::frozenset, &[rt::split(rt::k(K + 590))?], &[])?);
    rt::gset(n::G__how_long_itself, rt::def(&SIG__how_long_itself, vec![], self::_how_long_itself));
    rt::gset(n::G_ITSELF_WHEN, rt::pattern(rt::k(K + 591), &V::Int(64))?);
    rt::gset(n::G_ITSELF_WHEN_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 592))?], &[])?);
    rt::gset(n::G__when_itself, rt::def(&SIG__when_itself, vec![], self::_when_itself));
    rt::gset(n::G_BOT_DOINGS, rt::b(B::frozenset, &[rt::split(rt::k(K + 593))?], &[])?);
    rt::gset(n::G_BOT_COUNTED, rt::b(B::frozenset, &[rt::split(rt::k(K + 594))?], &[])?);
    rt::gset(n::G_COUNT_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 595 /* so and but then also */))?], &[])?);
    rt::gset(n::G_BOT_HAVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 596 /* have has had having */))?], &[])?);
    rt::gset(n::G_BOT_CHATS, rt::b(B::frozenset, &[rt::split(rt::k(K + 597))?], &[])?);
    rt::gset(n::G_BOT_DOERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 598))?], &[])?);
    rt::gset(n::G_COUNT_FILLERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 599))?], &[])?);
    rt::gset(n::G__counts_its_own_doings, rt::def(&SIG__counts_its_own_doings, vec![], self::_counts_its_own_doings));
    rt::gset(n::G__a_count_of_chats, rt::def(&SIG__a_count_of_chats, vec![], self::_a_count_of_chats));
    rt::gset(n::G__the_doer_is_the_bot, rt::def(&SIG__the_doer_is_the_bot, vec![], self::_the_doer_is_the_bot));
    rt::gset(n::G__asks_about_its_experience, rt::def(&SIG__asks_about_its_experience, vec![], self::_asks_about_its_experience));
    rt::gset(n::G_EXPERIENCE_ASK, rt::pattern(rt::k(K + 600), &V::Int(64))?);
    rt::gset(n::G_EXPERIENCE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 601))?], &[])?);
    rt::gset(n::G_THEIR_PROBLEM, rt::b(B::frozenset, &[rt::split(rt::k(K + 602))?], &[])?);
    rt::gset(n::G_KIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 603))?], &[])?);
    rt::gset(n::G_A_YOUR_KIN, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 604 /* \\b(?:(?:was|were|are|is)\\s+(?:your|ur|yours)\\s+(?: */), &rt::method(rt::k(K + 10 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_KIN, "KIN")?], &[])?], &[])?)?, rt::k(K + 605 /* )|(?:do|does|did|have|has)\\s+(?:your|ur)\\s+(?: */))?, &rt::method(rt::k(K + 10 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_KIN, "KIN")?], &[])?], &[])?)?, rt::k(K + 606 /* ))\\b */))?, &V::Int(0))?);
    rt::gset(n::G_A_YOUR_OWN_THING, rt::pattern(&rt::add(&rt::add(rt::k(K + 607 /* \\b(?:(?:what|how)\\s+about|and)\\s+(?:your|ur)\\s+(?: */), &rt::method(rt::k(K + 10 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_BOT_LIFE, "BOT_LIFE")?], &[])?], &[])?)?, rt::k(K + 608 /* )(?:\\s+(?:too|then|either|as\\s+well))?\\s*[?.!]*$ */))?, &V::Int(0))?);
    rt::gset(n::G_A_HOW_MANY_OF_THE_BOTS_OWN, rt::pattern(rt::k(K + 609), &V::Int(0))?);
    rt::gset(n::G_A_WHAT_ITS_LIKE, rt::pattern(rt::k(K + 610 /* \\b(?:what|whats|what's)\\b.*\\blike\\s+being\\s+(?:you|u|ya)\\b */), &V::Int(0))?);
    rt::gset(n::G__asks_about_its_own_life, rt::def(&SIG__asks_about_its_own_life, vec![], self::_asks_about_its_own_life));
    rt::gset(n::G_JOIN_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 611 /* and */))?], &[])?);
    rt::gset(n::G_A_PERSON_AFTER_A_POSSESSIVE, rt::b(B::frozenset, &[rt::split(rt::k(K + 612))?], &[])?);
    rt::gset(n::G_LEARNING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 613))?], &[])?);
    rt::gset(n::G_A_HAVING, rt::b(B::frozenset, &[rt::split(rt::k(K + 614))?], &[])?);
    rt::gset(n::G_CHILD_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 615 /* boy girl son daughter child kid kids baby babies twins */))?], &[])?);
    rt::gset(n::G_POSSESSIVE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 616 /* your my our his her their */))?], &[])?);
    rt::gset(n::G_MAKER_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 617))?], &[])?);
    rt::gset(n::G__the_bots_own_not, rt::def(&SIG__the_bots_own_not, vec![], self::_the_bots_own_not));
    rt::gset(n::G__I_SAID_IT, rt::pattern(rt::k(K + 618), &V::Int(2))?);
    rt::gset(n::G__recalls_their_own_line, rt::def(&SIG__recalls_their_own_line, vec![], self::_recalls_their_own_line));
    rt::gset(n::G__self_ask, rt::def(&SIG__self_ask, vec![], self::_self_ask));
    rt::gset(n::G__about_bot, rt::def(&SIG__about_bot, vec![V::Undef, V::Undef, rt::k(K + 153).clone()], self::_about_bot));
    rt::gset(n::G__asks_if_the_bot_is_a_product, rt::def(&SIG__asks_if_the_bot_is_a_product, vec![], self::_asks_if_the_bot_is_a_product));
    rt::gset(n::G__starts_with, rt::def(&SIG__starts_with, vec![], self::_starts_with));
    rt::gset(n::G_BEFORE_COURTESY, rt::b(B::frozenset, &[rt::split(rt::k(K + 619 /* aw aww ah ahh oh ohh ooh awe ha haha um umm er hmm */))?], &[])?);
    rt::gset(n::G_without_filler, rt::def(&SIG_without_filler, vec![], self::without_filler));
    rt::gset(n::G_COURTESY_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 620))?], &[])?);
    rt::gset(n::G__a_thing_named_after_the_courtesy, rt::def(&SIG__a_thing_named_after_the_courtesy, vec![], self::_a_thing_named_after_the_courtesy));
    rt::gset(n::G__after_thanks, rt::def(&SIG__after_thanks, vec![], self::_after_thanks));
    rt::gset(n::G_the_line_after_a_courtesy, rt::def(&SIG_the_line_after_a_courtesy, vec![], self::the_line_after_a_courtesy));
    rt::gset(n::G_NEEDS_ANSWER, rt::b(B::frozenset, &[rt::split(rt::k(K + 621))?], &[])?);
    rt::gset(n::G_STILL_WRONG, rt::pattern(rt::k(K + 622), &V::Int(64))?);
    rt::gset(n::G_FOUND, rt::b(B::frozenset, &[rt::split(rt::k(K + 623))?], &[])?);
    rt::gset(n::G_SLIPPED_FROM, rt::b(B::frozenset, &[rt::split(rt::k(K + 624 /* across upon into through by away past */))?], &[])?);
    rt::gset(n::G_FALL, rt::b(B::frozenset, &[rt::split(rt::k(K + 625 /* fallen fainted */))?], &[])?);
    rt::gset(n::G_FELL_WORDS, rt::bit_or(&rt::g_checked(n::G_FALL, "FALL")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 626))?], &[])?)?);
    rt::gset(n::G__a_fall, rt::def(&SIG__a_fall, vec![], self::_a_fall));
    rt::gset(n::G_GREETING_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 627))?], &[])?);
    rt::gset(n::G_INTRODUCES, rt::k(K + 628).clone());
    rt::gset(n::G__after_greeting, rt::def(&SIG__after_greeting, vec![], self::_after_greeting));
    rt::gset(n::G_after_greeting, rt::def(&SIG_after_greeting, vec![], self::after_greeting));
    rt::gset(n::G_FAREWELL_TAIL, rt::b(B::frozenset, &[rt::split(rt::k(K + 629))?], &[])?);
    rt::gset(n::G__SAID_ON_ITS_OWN, rt::b(B::frozenset, &[V::list({ let mut l630: Vec<V> = Vec::new();
    for x631 in rt::iter(&rt::add(&rt::g_checked(n::G_THANKS, "THANKS")?, &rt::g_checked(n::G_FAREWELLS, "FAREWELLS")?)?)? {
    let v_phrase = x631;
    for x632 in rt::iter(&rt::split(&v_phrase)?)? {
    let v_word = x632;
    l630.push(v_word.clone());
    }
    }
l630 })], &[])?);
    rt::gset(n::G__THANKS_WORDS, rt::b(B::frozenset, &[V::list({ let mut l633: Vec<V> = Vec::new();
    for x634 in rt::iter(&rt::g_checked(n::G_THANKS, "THANKS")?)? {
    let v_phrase = x634;
    for x635 in rt::iter(&rt::split(&v_phrase)?)? {
    let v_word = x635;
    l633.push(v_word.clone());
    }
    }
l633 })], &[])?);
    rt::gset(n::G__NIGHT_WISHES, rt::k(K + 630).clone());
    rt::gset(n::G__WISH_WORDS, rt::b(B::frozenset, &[rt::split(&rt::method(rt::k(K + 1 /*   */), "join", &[rt::g_checked(n::G__NIGHT_WISHES, "_NIGHT_WISHES")?], &[])?)?], &[])?);
    rt::gset(n::G__after_farewell, rt::def(&SIG__after_farewell, vec![], self::_after_farewell));
    rt::gset(n::G_farewell_only, rt::def(&SIG_farewell_only, vec![], self::farewell_only));
    rt::gset(n::G_greeting_only, rt::def(&SIG_greeting_only, vec![], self::greeting_only));
    rt::gset(n::G_NAMING_WORDS, rt::b(B::frozenset, &[rt::k(K + 631).clone()], &[])?);
    rt::gset(n::G__says_what_they_are, rt::def(&SIG__says_what_they_are, vec![], self::_says_what_they_are));
    rt::gset(n::G__a_name, rt::def(&SIG__a_name, vec![], self::_a_name));
    rt::gset(n::G_HELP_WAS_GOOD, rt::b(B::frozenset, &[rt::k(K + 632).clone()], &[])?);
    rt::gset(n::G_BEFORE_HELP_WAS_GOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 633 /* ok okay yeah yep yes ah oh right cool so */))?], &[])?);
    rt::gset(n::G_AFTER_HELP_WAS_GOOD, rt::b(B::frozenset, &[rt::split(rt::k(K + 634))?], &[])?);
    rt::gset(n::G_AFTER_HELP_WAS_GOOD_SAID_OUT, rt::k(K + 635).clone());
    rt::gset(n::G__says_the_help_was_good, rt::def(&SIG__says_the_help_was_good, vec![], self::_says_the_help_was_good));
    rt::gset(n::G__thanks_only, rt::def(&SIG__thanks_only, vec![V::Undef, V::None], self::_thanks_only));
    rt::gset(n::G_THANKS_ABOUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 636 /* that this it they them those these which */))?], &[])?);
    rt::gset(n::G_BETTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 637))?], &[])?);
    rt::gset(n::G_SAYS_ABOUT_YOU, rt::b(B::frozenset, &[rt::split(rt::k(K + 638 /* you your yours u ya */))?], &[])?);
    rt::gset(n::G_PRAISING, rt::b(B::frozenset, &[rt::split(rt::k(K + 639))?], &[])?);
    rt::gset(n::G_PRAISING_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 640))?], &[])?);
    rt::gset(n::G_PRAISE_SAID, rt::pattern(rt::k(K + 641 /* \\b(?:went|gone)\\s+down\\s+(?:well|a\\s+treat|great|nicely)\\b */), &V::Int(0))?);
    rt::gset(n::G_TURNED_ROUND, rt::b(B::frozenset, &[rt::split(rt::k(K + 642 /* but though although except however */))?], &[])?);
    rt::gset(n::G_STEP_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 643))?], &[])?);
    rt::gset(n::G_STEP_ANY_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 644 /* put set did gave changed */))?], &[])?);
    rt::gset(n::G_STEP_WRONG, rt::b(B::frozenset, &[rt::split(rt::k(K + 645))?], &[])?);
    Ok(())
}

fn init_3() -> R<()> {
    rt::gset(n::G_SIGNING_OFF, rt::pattern(rt::k(K + 646), &V::Int(64))?);
    rt::gset(n::G__a_clause_of_its_own, rt::def(&SIG__a_clause_of_its_own, vec![V::Undef, V::None], self::_a_clause_of_its_own));
    rt::gset(n::G__a_step_done, rt::def(&SIG__a_step_done, vec![], self::_a_step_done));
    rt::gset(n::G__the_step_went_wrong, rt::def(&SIG__the_step_went_wrong, vec![], self::_the_step_went_wrong));
    rt::gset(n::G__a_fall_that_is_not_one, rt::def(&SIG__a_fall_that_is_not_one, vec![], self::_a_fall_that_is_not_one));
    rt::gset(n::G__praises_the_thing, rt::def(&SIG__praises_the_thing, vec![], self::_praises_the_thing));
    rt::gset(n::G_AGREE_TAIL, rt::bit_or(&rt::b(B::frozenset, &[rt::split(rt::k(K + 647))?], &[])?, &rt::g_checked(n::G_AFFIRM, "AFFIRM")?)?);
    rt::gset(n::G_AGREE_AFTER_NOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 648 /* bad half wrong shabby */))?], &[])?);
    rt::gset(n::G_NOT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 649 /* too that so very much all quite a an to even really feeling */))?], &[])?);
    rt::gset(n::G_THANKS_NOISE, rt::b(B::frozenset, &[rt::split(rt::k(K + 650 /* oh ah aha aah ahh ohh ooh aw aww mm mmm */))?], &[])?);
    rt::gset(n::G_ADDRESSED, rt::b(B::frozenset, &[rt::split(rt::k(K + 651))?], &[])?);
    rt::gset(n::G__agrees, rt::def(&SIG__agrees, vec![], self::_agrees));
    rt::gset(n::G__ends_with_thanks, rt::def(&SIG__ends_with_thanks, vec![], self::_ends_with_thanks));
    rt::gset(n::G_OPENING_FRAME, rt::pattern(rt::k(K + 652), &V::Int(64))?);
    rt::gset(n::G_OPENING_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 653))?], &[])?);
    rt::gset(n::G_OPENING_MAX, V::Int(9));
    rt::gset(n::G_TALK_ASK_VERBS, rt::k(K + 654 /* (?:vent|rant|moan|whinge|grumble|offload|unload) */).clone());
    rt::gset(n::G_TALK_TAIL_WORDS, rt::k(K + 655).clone());
    rt::gset(n::G_TALK_ASK_OPENERS, rt::k(K + 656).clone());
    rt::gset(n::G_TALK_OPENING, rt::pattern(&rt::method(rt::k(K + 10 /* | */), "join", &[V::tuple(vec![rt::add(&rt::add(rt::k(K + 657), &rt::g_checked(n::G_TALK_ASK_VERBS, "TALK_ASK_VERBS")?)?, &rt::g_checked(n::G_TALK_TAIL_WORDS, "TALK_TAIL_WORDS")?)?, rt::add(&rt::add(rt::k(K + 658 /* (?:can|could|may)\\s+(?:i|we)\\s+(?:just\\s+)?(?:have\\s+a\\s+)? */), &rt::g_checked(n::G_TALK_ASK_VERBS, "TALK_ASK_VERBS")?)?, &rt::g_checked(n::G_TALK_TAIL_WORDS, "TALK_TAIL_WORDS")?)?, rt::add(rt::k(K + 659), &rt::g_checked(n::G_TALK_TAIL_WORDS, "TALK_TAIL_WORDS")?)?, rt::k(K + 660).clone(), rt::add(rt::k(K + 661), &rt::g_checked(n::G_TALK_TAIL_WORDS, "TALK_TAIL_WORDS")?)?, rt::k(K + 662).clone(), rt::k(K + 663 /* (?:can|could|may)\\s+i\\s+(?:have\\s+a\\s+word) */).clone(), rt::k(K + 664 /* (?:i\\s+)?(?:need|want)\\s+a\\s+word */).clone(), rt::add(&rt::add(&rt::g_checked(n::G_TALK_ASK_OPENERS, "TALK_ASK_OPENERS")?, rt::k(K + 665))?, &rt::g_checked(n::G_TALK_TAIL_WORDS, "TALK_TAIL_WORDS")?)?, rt::add(&rt::add(&rt::g_checked(n::G_TALK_ASK_OPENERS, "TALK_ASK_OPENERS")?, rt::k(K + 666 /* \\s+(?:pick\\s+your\\s+brains?|bend\\s+your\\s+ear) */))?, &rt::g_checked(n::G_TALK_TAIL_WORDS, "TALK_TAIL_WORDS")?)?, rt::add(&rt::add(&rt::g_checked(n::G_TALK_ASK_OPENERS, "TALK_ASK_OPENERS")?, rt::k(K + 667))?, &rt::g_checked(n::G_TALK_TAIL_WORDS, "TALK_TAIL_WORDS")?)?])], &[])?, &V::Int(0))?);
    rt::gset(n::G_TALK_HEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 668 /* right ok okay so look well honestly listen alright now then */))?], &[])?);
    rt::gset(n::G_TALK_TAIL, rt::k(K + 669).clone());
    rt::gset(n::G__talk_opening, rt::def(&SIG__talk_opening, vec![], self::_talk_opening));
    rt::gset(n::G_talk_frame, rt::def(&SIG_talk_frame, vec![], self::talk_frame));
    rt::gset(n::G_opening_line, rt::def(&SIG_opening_line, vec![], self::opening_line));
    rt::gset(n::G__short_reply, rt::def(&SIG__short_reply, vec![], self::_short_reply));
    rt::gset(n::G_COMMIT_OPEN, rt::b(B::frozenset, &[rt::split(rt::k(K + 670))?], &[])?);
    rt::gset(n::G_COMMIT_TRY, rt::b(B::frozenset, &[rt::split(rt::k(K + 671 /* try give go see have take */))?], &[])?);
    rt::gset(n::G_COMMIT_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 672 /* i we */))?], &[])?);
    rt::gset(n::G_COMMIT_ALONE, rt::k(K + 673).clone());
    rt::gset(n::G_COMMIT_ALONE_TAIL, rt::k(K + 674).clone());
    rt::gset(n::G_HEDGED_COMMIT, rt::b(B::frozenset, &[rt::split(rt::k(K + 675 /* might could may */))?], &[])?);
    rt::gset(n::G_HEDGED_ALONE, rt::add(&rt::g_checked(n::G_COMMIT_ALONE, "COMMIT_ALONE")?, rt::k(K + 676))?);
    rt::gset(n::G_COMMIT_NO_HARM, rt::k(K + 677).clone());
    rt::gset(n::G_HEDGE_LEAD_ONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 678 /* maybe probably suppose guess honestly */))?], &[])?);
    rt::gset(n::G_HEDGE_LEAD_TWO, rt::k(K + 679).clone());
    rt::gset(n::G_NO_HARM_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 680 /* it its that this there */))?], &[])?);
    rt::gset(n::G_COMMIT_STOP, rt::b(B::frozenset, &[rt::split(rt::k(K + 681 /* you u ya your yourself yall */))?], &[])?);
    rt::gset(n::G__cant_for_cannot, rt::def(&SIG__cant_for_cannot, vec![], self::_cant_for_cannot));
    rt::gset(n::G__agrees_to_try, rt::def(&SIG__agrees_to_try, vec![], self::_agrees_to_try));
    rt::gset(n::G_ASK_THE_ROOM, rt::b(B::frozenset, &[rt::split(rt::k(K + 682))?], &[])?);
    rt::gset(n::G_ASK_THE_ROOM_ANY, rt::b(B::frozenset, &[rt::split(rt::k(K + 683 /* anyone anybody any1 */))?], &[])?);
    rt::gset(n::G_ASK_THE_ROOM_WANTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 684))?], &[])?);
    rt::gset(n::G_ASK_THE_ROOM_VERB, rt::b(B::frozenset, &[rt::split(rt::k(K + 685))?], &[])?);
    rt::gset(n::G__asks_the_room, rt::def(&SIG__asks_the_room, vec![], self::_asks_the_room));
    rt::gset(n::G_TAIL_ASKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 686))?], &[])?);
    rt::gset(n::G_TAIL_ASK_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 687 /* any some more your please a quick few */))?], &[])?);
    rt::gset(n::G_SETUP_MOST_WORDS, V::Int(45));
    rt::gset(n::G_SETUP_NOTHING, rt::b(B::frozenset, &[rt::split(rt::k(K + 688))?], &[])?);
    rt::gset(n::G_SETUP_CONNECTIVES, rt::b(B::frozenset, &[rt::split(rt::k(K + 689))?], &[])?);
    rt::gset(n::G__asks_at_the_end, rt::def(&SIG__asks_at_the_end, vec![], self::_asks_at_the_end));
    rt::gset(n::G_FRAME_NOT_A_SETUP, rt::pattern(rt::k(K + 690), &V::Int(0))?);
    rt::gset(n::G_A_FRAME_IN_FRONT, rt::pattern(rt::k(K + 691), &V::Int(2))?);
    rt::gset(n::G__says_nothing_but_the_floor, rt::def(&SIG__says_nothing_but_the_floor, vec![], self::_says_nothing_but_the_floor));
    rt::gset(n::G_the_setup, rt::def(&SIG_the_setup, vec![], self::the_setup));
    rt::gset(n::G__opens_question, rt::def(&SIG__opens_question, vec![], self::_opens_question));
    rt::gset(n::G_TIPS_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 692))?], &[])?);
    rt::gset(n::G_QUESTION_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 693 /* q qs question questions query queries */))?], &[])?);
    rt::gset(n::G_ASKING_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 694 /* ask asks asked asking */))?], &[])?);
    rt::gset(n::G_ASK_ABOUT, rt::b(B::frozenset, &[rt::split(rt::k(K + 695 /* about abt bout re regarding on with something anything */))?], &[])?);
    rt::gset(n::G_ASK_FRAMES, rt::b(B::frozenset, &[rt::split(rt::k(K + 696))?], &[])?);
    rt::gset(n::G_PAST_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 697 /* asked told answered repeated mentioned */))?], &[])?);
    rt::gset(n::G_ALREADY_ASKED, rt::b(B::frozenset, &[rt::split(rt::k(K + 698 /* what why how when where who which whose whether */))?], &[])?);
    rt::gset(n::G_ASK_MODALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 699))?], &[])?);
    rt::gset(n::G_ASK_AUX, rt::b(B::frozenset, &[rt::split(rt::k(K + 700))?], &[])?);
    rt::gset(n::G_ASK_TARGET, rt::b(B::frozenset, &[rt::split(rt::k(K + 701 /* you u something somethin anyone anybody */))?], &[])?);
    rt::gset(n::G_HAND_OVER_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 702))?], &[])?);
    rt::gset(n::G_HAND_OVER_TO, rt::b(B::frozenset, &[rt::split(rt::k(K + 703 /* me us */))?], &[])?);
    rt::gset(n::G_HAND_OVER_MINE, rt::b(B::frozenset, &[rt::split(rt::k(K + 704 /* knowledge trivia quiz quizzes iq memory brain */))?], &[])?);
    rt::gset(n::G_HAND_OVER_LEADS, rt::b(B::frozenset, &[rt::split(rt::k(K + 705))?], &[])?);
    rt::gset(n::G_HAND_OVER_MODALS, rt::b(B::frozenset, &[rt::split(rt::k(K + 706 /* can could will would should */))?], &[])?);
    rt::gset(n::G_HAND_OVER_SUBJECTS, rt::b(B::frozenset, &[rt::split(rt::k(K + 707 /* you u ya */))?], &[])?);
    rt::gset(n::G__hands_a_question_to_the_speaker, rt::def(&SIG__hands_a_question_to_the_speaker, vec![], self::_hands_a_question_to_the_speaker));
    rt::gset(n::G__asks_a_question_coming, rt::def(&SIG__asks_a_question_coming, vec![], self::_asks_a_question_coming));
    rt::gset(n::G__asks_for_tips, rt::def(&SIG__asks_for_tips, vec![V::Undef, rt::k(K + 153).clone()], self::_asks_for_tips));
    rt::gset(n::G_YOU_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 708 /* you u ya ur dya */))?], &[])?);
    rt::gset(n::G_ASK_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 709 /* think reckon guess recommend suggest mind */))?], &[])?);
    rt::gset(n::G_ASK_FOLLOW, rt::b(B::frozenset, &[rt::split(rt::k(K + 710))?], &[])?);
    rt::gset(n::G__asks_the_bot, rt::def(&SIG__asks_the_bot, vec![], self::_asks_the_bot));
    rt::gset(n::G_ANY_ANSWER_WANTED, rt::b(B::frozenset, &[rt::split(rt::k(K + 711))?], &[])?);
    rt::gset(n::G_ANY_ANSWER_LINKS, rt::b(B::frozenset, &[rt::split(rt::k(K + 712 /* on about with from of for regarding concerning re */))?], &[])?);
    rt::gset(n::G_ANY_ALREADY_ASKS, rt::b(B::frozenset, &[rt::k(K + 713).clone()], &[])?);
    rt::gset(n::G_after_any_link, rt::def(&SIG_after_any_link, vec![], self::after_any_link));
    rt::gset(n::G__asks_after_any, rt::def(&SIG__asks_after_any, vec![], self::_asks_after_any));
    rt::gset(n::G__names_a_person, rt::def(&SIG__names_a_person, vec![], self::_names_a_person));
    rt::gset(n::G_ASK_FOR_A_NAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 714))?], &[])?);
    rt::gset(n::G_COMPARATIVE, rt::b(B::frozenset, &[rt::k(K + 715).clone()], &[])?);
    rt::gset(n::G_DESCRIBES, rt::b(B::frozenset, &[rt::k(K + 716).clone()], &[])?);
    rt::gset(n::G_AFTER_COMPARATIVE, rt::b(B::frozenset, &[rt::k(K + 717).clone()], &[])?);
    rt::gset(n::G_A_PERSON_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 718))?], &[])?);
    rt::gset(n::G_A_PERSON_NAMED, rt::bit_or(&rt::bit_or(&rt::bit_or(&rt::g_checked(n::G_A_PERSON_AFTER_A_POSSESSIVE, "A_PERSON_AFTER_A_POSSESSIVE")?, &rt::g_checked(n::G_KIN, "KIN")?)?, &rt::g_checked(n::G_A_PERSON_AFTER, "A_PERSON_AFTER")?)?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 719))?], &[])?)?);
    rt::gset(n::G_OWNS_A_PERSON, rt::b(B::frozenset, &[rt::k(K + 720).clone()], &[])?);
    rt::gset(n::G_COMPARISON, rt::pattern(rt::k(K + 721), &V::Int(0))?);
    rt::gset(n::G_ASKS_IT_BACK, rt::k(K + 722).clone());
    rt::gset(n::G_FILLER_BEFORE, rt::k(K + 723).clone());
    rt::gset(n::G_FILLER_AFTER, rt::k(K + 724).clone());
    rt::gset(n::G_BOUT, rt::k(K + 725).clone());
    rt::gset(n::G__ask_words, rt::def(&SIG__ask_words, vec![], self::_ask_words));
    rt::gset(n::G__asks_it_back, rt::def(&SIG__asks_it_back, vec![], self::_asks_it_back));
    rt::gset(n::G_GREETING_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 726))?], &[])?);
    rt::gset(n::G_GREETING_ASK_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 727))?], &[])?);
    rt::gset(n::G_GREETING_ASK_STATE, rt::b(B::frozenset, &[rt::split(rt::k(K + 728 /* ok okay alright good fine well */))?], &[])?);
    rt::gset(n::G_GREETING_ASK_ABOUT_SOMETHING, rt::b(B::frozenset, &[rt::split(rt::k(K + 729 /* with about to for if when on at in */))?], &[])?);
    rt::gset(n::G_GREETING_ASK_SECOND_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 730 /* you u ya your yours yourself yourselves */))?], &[])?);
    rt::gset(n::G_GREETING_WHAT_SAYING, rt::b(B::frozenset, &[rt::split(rt::k(K + 731))?], &[])?);
    rt::gset(n::G_asks_how_i_am, rt::def(&SIG_asks_how_i_am, vec![], self::asks_how_i_am));
    rt::gset(n::G_TAG_RIGHT_NOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 732))?], &[])?);
    rt::gset(n::G_TAG_ENDINGS, rt::b(B::frozenset, &[rt::k(K + 733).clone()], &[])?);
    rt::gset(n::G_TAG_PLAN, rt::bit_or(&rt::g_checked(n::G_GOING_ON_WHEN, "GOING_ON_WHEN")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 734))?], &[])?)?);
    rt::gset(n::G_TAG_TIME_NUMBER, rt::b(B::frozenset, &[rt::split(rt::k(K + 735))?], &[])?);
    rt::gset(n::G_TAG_CHECKABLE, rt::b(B::frozenset, &[rt::split(rt::k(K + 736))?], &[])?);
    rt::gset(n::G__tag_tells_a_plan, rt::def(&SIG__tag_tells_a_plan, vec![], self::_tag_tells_a_plan));
    rt::gset(n::G__tag_checks_a_fact, rt::def(&SIG__tag_checks_a_fact, vec![], self::_tag_checks_a_fact));
    rt::gset(n::G__asks_for_confirmation, rt::def(&SIG__asks_for_confirmation, vec![], self::_asks_for_confirmation));
    rt::gset(n::G_BOT_DAY_WORDS, rt::method(rt::k(K + 10 /* | */), "join", &[rt::k(K + 737).clone()], &[])?);
    rt::gset(n::G_BOT_DAY_SHAPES, V::tuple({ let mut l636: Vec<V> = Vec::new();
    for x637 in rt::iter(rt::k(K + 738))? {
    let v_pattern = x637;
    l636.push(rt::pattern(&rt::method(&v_pattern, "format", &[], &[("day", rt::g_checked(n::G_BOT_DAY_WORDS, "BOT_DAY_WORDS")?)])?, &V::Int(0))?);
    }
l636 }));
    rt::gset(n::G__asks_about_the_bot_day, rt::def(&SIG__asks_about_the_bot_day, vec![], self::_asks_about_the_bot_day));
    rt::gset(n::G_ASKS_IF_ANYTHING, rt::b(B::frozenset, &[rt::split(rt::k(K + 739 /* anything something nothing owt */))?], &[])?);
    rt::gset(n::G_SPENDS_ITS_TIME, rt::pattern(rt::k(K + 740), &V::Int(0))?);
    rt::gset(n::G__asks_how_it_spends_its_time, rt::def(&SIG__asks_how_it_spends_its_time, vec![], self::_asks_how_it_spends_its_time));
    rt::gset(n::G_ABOUT_AT_A_TIME, rt::b(B::frozenset, &[rt::split(rt::k(K + 741))?], &[])?);
    rt::gset(n::G_FREE_OR_BUSY, rt::b(B::frozenset, &[rt::split(rt::k(K + 742 /* busy free */))?], &[])?);
    rt::gset(n::G_FIRST_PERSON, rt::b(B::frozenset, &[rt::split(rt::k(K + 743 /* i im id ive me my mine we us our */))?], &[])?);
    rt::gset(n::G_MANNERS_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 744 /* up doing much keeps keeping */))?], &[])?);
    rt::gset(n::G__asks_whether_the_bot_is_about, rt::def(&SIG__asks_whether_the_bot_is_about, vec![], self::_asks_whether_the_bot_is_about));
    rt::gset(n::G_MANNERS_OPENERS, rt::b(B::frozenset, &[rt::split(rt::k(K + 745 /* what whats wats */))?], &[])?);
    rt::gset(n::G_WHEN_IN_THE_ASK, rt::b(B::frozenset, &[rt::split(rt::k(K + 746))?], &[])?);
    rt::gset(n::G_SAYS_WHAT_ARE_YOU, rt::b(B::frozenset, &[rt::split(rt::k(K + 747 /* watcha whatcha wotcha watchu whatchu watchya whatchya */))?], &[])?);
    rt::gset(n::G_KEEPS_BUSY_SHAPE, rt::b(B::frozenset, &[rt::split(rt::k(K + 748))?], &[])?);
    rt::gset(n::G_the_manners_question, rt::def(&SIG_the_manners_question, vec![], self::the_manners_question));
    rt::gset(n::G_NEW_ASK_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 749))?], &[])?);
    rt::gset(n::G_NEW_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 750 /* new going happening been */))?], &[])?);
    rt::gset(n::G_NEW_ASK_AHEAD, rt::b(B::frozenset, &[rt::split(rt::k(K + 751))?], &[])?);
    rt::gset(n::G__asks_what_is_new_with_the_bot, rt::def(&SIG__asks_what_is_new_with_the_bot, vec![], self::_asks_what_is_new_with_the_bot));
    rt::gset(n::G__asks_what_the_bot_is_doing, rt::def(&SIG__asks_what_the_bot_is_doing, vec![], self::_asks_what_the_bot_is_doing));
    rt::gset(n::G__asks_what_the_bot_has_been_doing, rt::def(&SIG__asks_what_the_bot_has_been_doing, vec![], self::_asks_what_the_bot_has_been_doing));
    rt::gset(n::G__wants_a_recommendation, rt::def(&SIG__wants_a_recommendation, vec![], self::_wants_a_recommendation));
    rt::gset(n::G_GRATITUDE_OBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 752))?], &[])?);
    rt::gset(n::G_GRATITUDE_JOINERS, rt::b(B::frozenset, &[rt::k(K + 753).clone()], &[])?);
    rt::gset(n::G_GRATITUDE_ASK_AGAIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 754 /* any some what how which more another */))?], &[])?);
    rt::gset(n::G_TIP_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 755 /* tips hints pointers tip hint pointer */))?], &[])?);
    rt::gset(n::G_COURTESY_WORD, rt::freeze({ let mut t638 = rt::Set::default();
    for x639 in rt::iter(&rt::g_checked(n::G_THANKS, "THANKS")?)? {
    let v_phrase = x639;
    for x640 in rt::iter(&rt::split(&v_phrase)?)? {
    let v_word = x640;
    let y638 = v_word.clone();
    rt::set_put(&mut t638, y638)?;
    }
    }
t638 }));
    rt::gset(n::G__the_thing_a_thank_you_is_for, rt::def(&SIG__the_thing_a_thank_you_is_for, vec![], self::_the_thing_a_thank_you_is_for));
    rt::gset(n::G__asks, rt::def(&SIG__asks, vec![], self::_asks));
    rt::gset(n::G_A_DATE_FIGURE, rt::pattern(rt::k(K + 756), &V::Int(2))?);
    rt::gset(n::G__a_bare_definition, rt::def(&SIG__a_bare_definition, vec![], self::_a_bare_definition));
    rt::gset(n::G__ask_labels, rt::def(&SIG__ask_labels, vec![], self::_ask_labels));
    rt::gset(n::G_NOUN_REQUEST_MAX, V::Int(8));
    rt::gset(n::G_PLACE_WORD, rt::b(B::frozenset, &[rt::split(rt::k(K + 757 /* in at near around from to */))?], &[])?);
    rt::gset(n::G_NOUN_REQUEST_SELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 758))?], &[])?);
    Ok(())
}

fn init_4() -> R<()> {
    rt::gset(n::G_VERBISH, rt::b(B::frozenset, &[rt::split(rt::k(K + 759))?], &[])?);
    rt::gset(n::G_BARE_VERBS, rt::b(B::frozenset, &[rt::split(rt::k(K + 760))?], &[])?);
    rt::gset(n::G_VERB_FORMS, rt::bit_or(&rt::g_checked(n::G_BARE_VERBS, "BARE_VERBS")?, &rt::freeze({ let mut t641 = rt::Set::default();
    for x642 in rt::iter(&rt::sub(&rt::g_checked(n::G_VERBISH, "VERBISH")?, &rt::const_set(rt::k(K + 761), true))?)? {
    let v_stem = x642;
    if !(rt::gt(&V::int(rt::len(&v_stem)?), &V::Int(2))? && rt::truthy(&rt::method(&v_stem, "isalpha", &[], &[])?)) { continue; }
    let y641 = if rt::truthy(&rt::method(&v_stem, "endswith", &[rt::k(K + 5 /* e */).clone()], &[])?) { rt::add(&rt::slice(&v_stem, &V::None, &V::Int(-1), &V::None)?, rt::k(K + 4 /* ing */))? } else { rt::add(&v_stem, rt::k(K + 4 /* ing */))? };
    rt::set_put(&mut t641, y641)?;
    }
t641 }))?);
    rt::gset(n::G__third_person, rt::def(&SIG__third_person, vec![], self::_third_person));
    rt::gset(n::G_VERB_THIRD, rt::freeze({ let mut t643 = rt::Set::default();
    for x644 in rt::iter(&rt::bit_or(&rt::g_checked(n::G_VERBISH, "VERBISH")?, &rt::g_checked(n::G_BARE_VERBS, "BARE_VERBS")?)?)? {
    let v_word = x644;
    if !(rt::truthy(&rt::method(&v_word, "isalpha", &[], &[])?) && !rt::contains(rt::k(K + 762), &v_word)?) { continue; }
    let y643 = self::_third_person(&[v_word.clone()])?;
    rt::set_put(&mut t643, y643)?;
    }
t643 }));
    rt::gset(n::G_PAST_AUX, rt::b(B::frozenset, &[rt::split(rt::k(K + 763 /* was were been had has have */))?], &[])?);
    rt::gset(n::G__verb_form, rt::def(&SIG__verb_form, vec![V::Undef, rt::k(K + 2 /*  */).clone()], self::_verb_form));
    rt::gset(n::G_noun_phrase_request, rt::def(&SIG_noun_phrase_request, vec![], self::noun_phrase_request));
    rt::gset(n::G_INTEREST_HEAD, rt::pattern(rt::k(K + 764), &V::Int(2))?);
    rt::gset(n::G_INTEREST_NOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 765))?], &[])?);
    rt::gset(n::G_INTEREST_TAIL, rt::pattern(rt::k(K + 766), &V::Int(2))?);
    rt::gset(n::G_STARTED_OUT, rt::pattern(rt::k(K + 767 /* \\b(?:got|getting|started)\\s+(?:back\\s+)?into\\b */), &V::Int(2))?);
    rt::gset(n::G_BACK_INTO, rt::pattern(rt::k(K + 768 /* \\bback\\s+into\\b */), &V::Int(2))?);
    rt::gset(n::G_taking_up, rt::def(&SIG_taking_up, vec![V::Undef, V::None], self::taking_up));
    rt::gset(n::G_WH_CONTINUES, rt::b(B::frozenset, &[rt::split(rt::k(K + 769 /* which who whom whose that */))?], &[])?);
    rt::gset(n::G_NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::add(&rt::add(&rt::add(&V::list({ let mut l645: Vec<V> = Vec::new();
    for x646 in rt::iter(&rt::add(&rt::add(&rt::g_checked(n::G_GREETINGS, "GREETINGS")?, &rt::g_checked(n::G_THANKS, "THANKS")?)?, &rt::g_checked(n::G_FAREWELLS, "FAREWELLS")?)?)? {
    let v_phrase = x646;
    for x647 in rt::iter(&rt::split(&v_phrase)?)? {
    let v_word = x647;
    l645.push(v_word.clone());
    }
    }
l645 }), &rt::b(B::list, &[rt::g_checked(n::G_ACK, "ACK")?], &[])?)?, &rt::b(B::list, &[rt::g_checked(n::G_LAUGH, "LAUGH")?], &[])?)?, &rt::split(rt::k(K + 770))?)?], &[])?);
    rt::gset(n::G_SUBJECT_OF_ITS_OWN, rt::bit_or(&rt::g_checked(n::G_PRONOUNS, "PRONOUNS")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 771 /* anyone someone everyone nobody anybody somebody one */))?], &[])?)?);
    rt::gset(n::G__bare_subject, rt::def(&SIG__bare_subject, vec![], self::_bare_subject));
    rt::gset(n::G__continues_the_sentence, rt::def(&SIG__continues_the_sentence, vec![], self::_continues_the_sentence));
    rt::gset(n::G_NEGATORS, rt::b(B::frozenset, &[rt::split(rt::k(K + 772))?], &[])?);
    rt::gset(n::G_NEGATION_SKIP, rt::b(B::frozenset, &[rt::split(rt::k(K + 773))?], &[])?);
    rt::gset(n::G_DENY_BETWEEN, rt::bit_or(&rt::g_checked(n::G_NEGATION_SKIP, "NEGATION_SKIP")?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 774))?], &[])?)?);
    rt::gset(n::G_DENY_BEFORE, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 55 /* \\b(?: */), &rt::method(rt::k(K + 10 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_NEGATORS, "NEGATORS")?], &[])?], &[])?)?, rt::k(K + 775 /* )\\b(?:\\s+(?: */))?, &rt::method(rt::k(K + 10 /* | */), "join", &[rt::b(B::sorted, &[rt::g_checked(n::G_DENY_BETWEEN, "DENY_BETWEEN")?], &[])?], &[])?)?, rt::k(K + 776 /* )){0,4}\\s*$ */))?, &V::Int(2))?);
    rt::gset(n::G_denied, rt::def(&SIG_denied, vec![], self::denied));
    rt::gset(n::G__a_state_of_the_speaker, rt::def(&SIG__a_state_of_the_speaker, vec![], self::_a_state_of_the_speaker));
    rt::gset(n::G_SUMMONS_WHO, rt::b(B::frozenset, &[rt::split(rt::k(K + 777))?], &[])?);
    rt::gset(n::G_SUMMONS_WHO_PHRASES, rt::k(K + 778).clone());
    rt::gset(n::G_SUMMONS_SEE, rt::k(K + 779).clone());
    rt::gset(n::G_SUMMONS_WRITTEN, rt::k(K + 780).clone());
    rt::gset(n::G_LETTER_RECEIVED, rt::b(B::frozenset, &[rt::split(rt::k(K + 781 /* got received had came come arrives arrived */))?], &[])?);
    rt::gset(n::G_LETTER_ASKED_FOR, rt::b(B::frozenset, &[rt::split(rt::k(K + 782))?], &[])?);
    rt::gset(n::G_LETTER_SOMEONE_ELSES, rt::b(B::frozenset, &[rt::split(rt::k(K + 783 /* my his her their our */))?], &[])?);
    rt::gset(n::G_LETTER_ITSELF, rt::b(B::frozenset, &[rt::split(rt::k(K + 784 /* letter letters note email reply */))?], &[])?);
    rt::gset(n::G_SUMMONS_RANG, rt::k(K + 785).clone());
    rt::gset(n::G_SUMMONS_CALL_DONE, rt::b(B::frozenset, &[rt::split(rt::k(K + 786))?], &[])?);
    rt::gset(n::G_SUMMONS_SAID, rt::b(B::frozenset, &[rt::split(rt::k(K + 787))?], &[])?);
    rt::gset(n::G_SUMMONS_WANTS, rt::k(K + 788).clone());
    rt::gset(n::G_SUMMONS_VERB, rt::bit_or(&rt::b(B::frozenset, &[rt::g_checked(n::G_SUMMONS_WANTS, "SUMMONS_WANTS")?], &[])?, &rt::b(B::frozenset, &[rt::split(rt::k(K + 789 /* written wrote rang phoned called sent\n    letter message */))?], &[])?)?);
    rt::gset(n::G_SUMMONS_NOT, rt::b(B::frozenset, &[rt::split(rt::k(K + 790 /* not hasnt havent didnt doesnt dont wont never no still yet */))?], &[])?);
    rt::gset(n::G__asks_for_it_rather_than_got_it, rt::def(&SIG__asks_for_it_rather_than_got_it, vec![], self::_asks_for_it_rather_than_got_it));
    rt::gset(n::G__a_letter_someone_else_got, rt::def(&SIG__a_letter_someone_else_got, vec![], self::_a_letter_someone_else_got));
    rt::gset(n::G_summons_of, rt::def(&SIG_summons_of, vec![], self::summons_of));
    rt::gset(n::G__said_to_somebody, rt::def(&SIG__said_to_somebody, vec![], self::_said_to_somebody));
    rt::gset(n::G_STOMACH_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 791))?], &[])?);
    rt::gset(n::G_BODY_STATE_WORDS, rt::b(B::frozenset, &[rt::split(rt::k(K + 792 /* upset */))?], &[])?);
    rt::gset(n::G__a_body_not_a_mood, rt::def(&SIG__a_body_not_a_mood, vec![], self::_a_body_not_a_mood));
    rt::gset(n::G_BACK_AT, rt::b(B::frozenset, &[rt::split(rt::k(K + 793 /* you yourself u urself ya */))?], &[])?);
    rt::gset(n::G_BACK_JOIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 794 /* and about */))?], &[])?);
    rt::gset(n::G_BACK_ASKING, rt::b(B::frozenset, &[rt::k(K + 795).clone()], &[])?);
    rt::gset(n::G_BACK_NOT_A_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 796 /* me us him her them i we my our your */))?], &[])?);
    rt::gset(n::G_BACK_AFTER, rt::b(B::frozenset, &[rt::split(rt::k(K + 797))?], &[])?);
    rt::gset(n::G__asks_what_was_meant, rt::def(&SIG__asks_what_was_meant, vec![], self::_asks_what_was_meant));
    rt::gset(n::G_MEANT_APPLIED_TO, rt::pattern(rt::k(K + 798 /* \\bfor\\s+(?:my|our)\\s+([a-z'\\u2019-]+) */), &V::Int(2))?);
    rt::gset(n::G__asks_back, rt::def(&SIG__asks_back, vec![], self::_asks_back));
    rt::gset(n::G_says_how_they_are, rt::def(&SIG_says_how_they_are, vec![], self::says_how_they_are));
    rt::gset(n::G_VERDICT_NOUNS, rt::b(B::frozenset, &[rt::split(rt::k(K + 799))?], &[])?);
    rt::gset(n::G_COPULAS, rt::b(B::frozenset, &[rt::split(rt::k(K + 800 /* is are was were am be being been becomes became */))?], &[])?);
    rt::gset(n::G_VERDICT_FILLER, rt::b(B::frozenset, &[rt::split(rt::k(K + 801))?], &[])?);
    rt::gset(n::G_VERDICT_ADJECTIVES, rt::b(B::frozenset, &[rt::split(rt::k(K + 802))?], &[])?);
    rt::gset(n::G_PRONOUN_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 803 /* it that this there he she they we i you */))?], &[])?);
    rt::gset(n::G_ASKING_SUBJECT, rt::b(B::frozenset, &[rt::split(rt::k(K + 804))?], &[])?);
    rt::gset(n::G_NOT_A_THING, rt::b(B::frozenset, &[rt::split(rt::k(K + 805))?], &[])?);
    rt::gset(n::G_a_bad_verdict, rt::def(&SIG_a_bad_verdict, vec![], self::a_bad_verdict));
    rt::gset(n::G_verdicts_a_thing, rt::def(&SIG_verdicts_a_thing, vec![], self::verdicts_a_thing));
    rt::gset(n::G__polarity, rt::def(&SIG__polarity, vec![], self::_polarity));
    rt::gset(n::G__thanks_still_asks, rt::def(&SIG__thanks_still_asks, vec![], self::_thanks_still_asks));
    rt::gset(n::G_PICKING, rt::b(B::frozenset, &[rt::split(rt::k(K + 806))?], &[])?);
    rt::gset(n::G_TO_A_VERB, rt::pattern(rt::k(K + 807 /* \\bto\\s+[a-z]+ */), &V::Int(2))?);
    rt::gset(n::G_SAYS_WHAT_IT_IS, rt::b(B::frozenset, &[rt::split(rt::k(K + 808 /* is are was were am im i'm its it's be been */))?], &[])?);
    rt::gset(n::G_OPENS_A_FRAME, rt::b(B::frozenset, &[rt::split(rt::k(K + 809))?], &[])?);
    rt::gset(n::G_PICKING_QUALITY, rt::b(B::frozenset, &[rt::split(rt::k(K + 810 /* best better cheapest cheaper good great nice decent */))?], &[])?);
    rt::gset(n::G__only_the_ask, rt::def(&SIG__only_the_ask, vec![], self::_only_the_ask));
    rt::gset(n::G_classify, rt::def(&SIG_classify, vec![], self::classify));
    rt::gset(n::G_ROUTINE_SHAPE, rt::pattern(rt::k(K + 811), &V::Int(2))?);
    rt::gset(n::G_ROUTINE_IS_A_FAULT, rt::pattern(rt::k(K + 812), &V::Int(2))?);
    rt::gset(n::G_ROUTINE_IN_THE_PAST, rt::pattern(rt::k(K + 813), &V::Int(2))?);
    rt::gset(n::G__ROUTINE_SUBJECT, rt::pattern(rt::k(K + 814), &V::Int(2))?);
    rt::gset(n::G_SHIFT_LATE, rt::pattern(rt::k(K + 815), &V::Int(2))?);
    rt::gset(n::G_SHIFT_EARLY, rt::pattern(rt::k(K + 816), &V::Int(2))?);
    rt::gset(n::G_SHIFT_NIGHT, rt::pattern(rt::k(K + 817), &V::Int(2))?);
    rt::gset(n::G_shift_worked, rt::def(&SIG_shift_worked, vec![], self::shift_worked));
    rt::gset(n::G_A_REPORTED_VERB, rt::pattern(rt::k(K + 818), &V::Int(2))?);
    rt::gset(n::G_A_SUGGESTED_CLAUSE, rt::pattern(rt::k(K + 819), &V::Int(2))?);
    rt::gset(n::G_A_TOLD_TO, rt::pattern(rt::k(K + 820 /* \\b(?:was|were|am|im|been|be|got) told to\\b */), &V::Int(2))?);
    rt::gset(n::G_A_NOT_A_SUGGESTION, rt::pattern(rt::k(K + 821), &V::Int(2))?);
    rt::gset(n::G_A_SAID_BY, rt::pattern(rt::k(K + 822), &V::Int(2))?);
    rt::gset(n::G_A_SAID_BY_ANYONE, rt::pattern(rt::k(K + 823 /* \\b(?:everyone|everybody|people|they|he|she)\\b */), &V::Int(2))?);
    rt::gset(n::G__a_suggestion_from_someone, rt::def(&SIG__a_suggestion_from_someone, vec![], self::_a_suggestion_from_someone));
    rt::gset(n::G_is_a_routine, rt::def(&SIG_is_a_routine, vec![V::Undef, V::None], self::is_a_routine));
    rt::gset(n::G_CARE_HOME_PLACE, rt::pattern(rt::k(K + 824), &V::Int(2))?);
    rt::gset(n::G_CARE_HOME_NOT, rt::pattern(rt::k(K + 825), &V::Int(2))?);
    rt::gset(n::G_CARE_HOME_KIN, rt::b(B::frozenset, &[rt::split(rt::k(K + 826))?], &[])?);
    rt::gset(n::G_CARE_HOME_MOVED, rt::pattern(rt::k(K + 827), &V::Int(2))?);
    rt::gset(n::G_CARE_HOME_VISIT, rt::pattern(rt::k(K + 828), &V::Int(2))?);
    rt::gset(n::G_CARE_HOME_GUILT, rt::pattern(rt::k(K + 829), &V::Int(2))?);
    rt::gset(n::G_CARE_HOME_BRING_ASKS, rt::pattern(rt::k(K + 830), &V::Int(2))?);
    rt::gset(n::G_CARE_HOME_BRING_WORD, rt::pattern(rt::k(K + 831 /* \\b(?:bring|brings|bringing|take|takes|taking)\\b */), &V::Int(2))?);
    rt::gset(n::G_CARE_HOME_BRING_WHO, rt::pattern(rt::k(K + 832 /* \\b(?:her|him|them|she|he|they)\\b */), &V::Int(2))?);
    rt::gset(n::G_a_home_carried_forward, rt::def(&SIG_a_home_carried_forward, vec![], self::a_home_carried_forward));
    rt::gset(n::G_a_care_home, rt::def(&SIG_a_care_home, vec![], self::a_care_home));
    rt::gset(n::G__MONEY_NOUN, rt::pattern(rt::k(K + 833), &V::Int(0))?);
    rt::gset(n::G__A_PRICE_ASK, rt::pattern(rt::k(K + 834), &V::Int(0))?);
    rt::gset(n::G__A_POST_HOLDER, rt::pattern(rt::k(K + 835), &V::Int(0))?);
    rt::gset(n::G__A_HOW_MUCH_I_SPENT, rt::pattern(rt::k(K + 836), &V::Int(0))?);
    rt::gset(n::G__A_MY_OWN_FIGURE, rt::pattern(rt::k(K + 837), &V::Int(0))?);
    rt::gset(n::G__MONEY, rt::pattern(rt::k(K + 838), &V::Int(0))?);
    rt::gset(n::G__UNITS, rt::k(K + 839).clone());
    rt::gset(n::G__UNITS_BOUGHT, rt::k(K + 840).clone());
    rt::gset(n::G__A_AN_AMOUNT_OF_A_THING, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 841 /* \\b\\d+\\s*(?: */), &rt::g_checked(n::G__UNITS, "_UNITS")?)?, rt::k(K + 842))?, &rt::g_checked(n::G__UNITS_BOUGHT, "_UNITS_BOUGHT")?)?, rt::k(K + 843 /* )\\s+of\\b */))?, &V::Int(0))?);
    rt::gset(n::G__A_A_CONVERSION, rt::pattern(&rt::add(&rt::add(rt::k(K + 844 /* \\bhow\\s+(?:much|many)\\b[^?]{0,30}?\\b(?:\\d+)?\\s*(?: */), &rt::g_checked(n::G__UNITS, "_UNITS")?)?, rt::k(K + 845 /* )\\b\\s+(?:in|to|into)\\s+\\w */))?, &V::Int(0))?);
    rt::gset(n::G__A_HOW_MUCH_OF_A_UNIT, rt::pattern(&rt::add(&rt::add(rt::k(K + 846), &rt::g_checked(n::G__UNITS_BOUGHT, "_UNITS_BOUGHT")?)?, rt::k(K + 847 /* )\\b(?!\\s+of\\b) */))?, &V::Int(0))?);
    rt::gset(n::G__A_THE_CLOCK, rt::pattern(rt::k(K + 848 /* \\bwhat\\s+time\\s+is\\s+it\\b|\\bwhats\\s+the\\s+time\\b */), &V::Int(0))?);
    rt::gset(n::G__A_HOW_MUCH_IT_HOLDS, rt::pattern(rt::k(K + 849), &V::Int(0))?);
    rt::gset(n::G__A_HOW_MUCH_ENOUGH, rt::pattern(rt::k(K + 850), &V::Int(0))?);
    rt::gset(n::G__A_HOW_MUCH_IS_IN, rt::pattern(rt::k(K + 851), &V::Int(0))?);
    rt::gset(n::G__A_HOW_MUCH_A_FEELING, rt::pattern(rt::k(K + 852), &V::Int(0))?);
    rt::gset(n::G__A_ARITHMETIC, rt::pattern(rt::k(K + 853), &V::Int(0))?);
    rt::gset(n::G__A_HAS_A_NUMBER, rt::pattern(rt::k(K + 854 /* \\d|\\b(?:one|two|three|four|five|six|seven|eight|nine|ten)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_A_DIFFERENCE, rt::pattern(rt::k(K + 855), &V::Int(0))?);
    rt::gset(n::G__A_DID_YOU_SEE, rt::pattern(rt::k(K + 856), &V::Int(0))?);
    rt::gset(n::G__A_BARE_RECORD, rt::pattern(rt::k(K + 857), &V::Int(0))?);
    rt::gset(n::G__A_PAST_YEAR, rt::pattern(rt::k(K + 858 /* \\b(?:back\\s+)?in\\s+(?:1[0-9]{3}|20[0-2][0-9])\\b */), &V::Int(0))?);
    rt::gset(n::G__A_HISTORY_ITSELF, rt::pattern(rt::k(K + 859), &V::Int(0))?);
    rt::gset(n::G__A_HOW_A_THING_MEASURES, rt::pattern(rt::k(K + 860), &V::Int(0))?);
    rt::gset(n::G__A_A_TRAFFIC_LIGHT, rt::pattern(rt::k(K + 861 /* \\btraffic\\s+lights?\\b */), &V::Int(0))?);
    rt::gset(n::G__A_A_PLAN_ABOUT_THE_WEATHER, rt::pattern(rt::k(K + 862), &V::Int(0))?);
    rt::gset(n::G__A_WEATHER_HERE, rt::pattern(rt::k(K + 863), &V::Int(0))?);
    rt::gset(n::G__A_HOW_OLD_IS_THE_WORLD, rt::pattern(rt::k(K + 864), &V::Int(0))?);
    rt::gset(n::G__MONEY_ASKED, rt::pattern(rt::k(K + 865), &V::Int(0))?);
    rt::gset(n::G__MONEY_FOR, rt::pattern(rt::k(K + 866 /* \\bhow\\s+much\\s+for\\b */), &V::Int(0))?);
    rt::gset(n::G__A_PLACE_THAT_KEEPS_HOURS, rt::pattern(rt::k(K + 867), &V::Int(0))?);
    rt::gset(n::G__A_LINE_THAT_NAMES_A_PLACE, rt::add(&rt::add(rt::k(K + 868 /* (?=[^\\n]* */), &rt::getattr(&rt::g_checked(n::G__A_PLACE_THAT_KEEPS_HOURS, "_A_PLACE_THAT_KEEPS_HOURS")?, "pattern")?)?, rt::k(K + 56 /* ) */))?);
    rt::gset(n::G__NOT_A_FITTING_THAT_OPENS, rt::k(K + 869).clone());
    rt::gset(n::G__A_DAY_WORD, rt::k(K + 870).clone());
    rt::gset(n::G__NOT_OPEN_TO_SOMEBODY, rt::k(K + 871).clone());
    Ok(())
}

fn init_5() -> R<()> {
    rt::gset(n::G__HOURS, rt::pattern(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(&rt::add(rt::k(K + 872), &rt::g_checked(n::G__A_LINE_THAT_NAMES_A_PLACE, "_A_LINE_THAT_NAMES_A_PLACE")?)?, &rt::g_checked(n::G__NOT_A_FITTING_THAT_OPENS, "_NOT_A_FITTING_THAT_OPENS")?)?, &rt::g_checked(n::G__NOT_OPEN_TO_SOMEBODY, "_NOT_OPEN_TO_SOMEBODY")?)?, rt::k(K + 873))?, &rt::g_checked(n::G__A_LINE_THAT_NAMES_A_PLACE, "_A_LINE_THAT_NAMES_A_PLACE")?)?, &rt::g_checked(n::G__NOT_A_FITTING_THAT_OPENS, "_NOT_A_FITTING_THAT_OPENS")?)?, &rt::g_checked(n::G__NOT_OPEN_TO_SOMEBODY, "_NOT_OPEN_TO_SOMEBODY")?)?, rt::k(K + 874))?, &rt::g_checked(n::G__A_DAY_WORD, "_A_DAY_WORD")?)?, rt::k(K + 875 /* )| */))?, &rt::g_checked(n::G__NOT_A_FITTING_THAT_OPENS, "_NOT_A_FITTING_THAT_OPENS")?)?, &rt::g_checked(n::G__NOT_OPEN_TO_SOMEBODY, "_NOT_OPEN_TO_SOMEBODY")?)?, rt::k(K + 876))?, &rt::getattr(&rt::g_checked(n::G__A_PLACE_THAT_KEEPS_HOURS, "_A_PLACE_THAT_KEEPS_HOURS")?, "pattern")?)?, rt::k(K + 877 /* \\s+(?:open|opens|closed|closes|shut|shuts)\\b| */))?, &rt::g_checked(n::G__NOT_A_FITTING_THAT_OPENS, "_NOT_A_FITTING_THAT_OPENS")?)?, &rt::g_checked(n::G__NOT_OPEN_TO_SOMEBODY, "_NOT_OPEN_TO_SOMEBODY")?)?, &rt::getattr(&rt::g_checked(n::G__A_PLACE_THAT_KEEPS_HOURS, "_A_PLACE_THAT_KEEPS_HOURS")?, "pattern")?)?, rt::k(K + 878))?, &rt::g_checked(n::G__A_DAY_WORD, "_A_DAY_WORD")?)?, rt::k(K + 875 /* )| */))?, &rt::g_checked(n::G__NOT_OPEN_TO_SOMEBODY, "_NOT_OPEN_TO_SOMEBODY")?)?, rt::k(K + 879))?, &V::Int(0))?);
    rt::gset(n::G__WEATHER, rt::pattern(rt::k(K + 880), &V::Int(0))?);
    rt::gset(n::G__NEWS, rt::pattern(rt::k(K + 881), &V::Int(0))?);
    rt::gset(n::G__AVAILABILITY, rt::pattern(rt::k(K + 882), &V::Int(0))?);
    rt::gset(n::G__TIMETABLE, rt::pattern(rt::k(K + 883), &V::Int(0))?);
    rt::gset(n::G__A_SERVICE, rt::pattern(rt::k(K + 884), &V::Int(0))?);
    rt::gset(n::G__A_DAY_OR_TIME, rt::pattern(rt::k(K + 885), &V::Int(0))?);
    rt::gset(n::G__AServiceOnADay, V::Class(&CLASS__AServiceOnADay));
    rt::gset(n::G__A_SERVICE_STATE, rt::pattern(rt::k(K + 886), &V::Int(0))?);
    rt::gset(n::G__SERVICE_ON_A_DAY, rt::call(&rt::g_checked(n::G__AServiceOnADay, "_AServiceOnADay")?, &[rt::g_checked(n::G__A_SERVICE, "_A_SERVICE")?, rt::g_checked(n::G__A_DAY_OR_TIME, "_A_DAY_OR_TIME")?], &[])?);
    rt::gset(n::G__RATE, rt::pattern(rt::k(K + 887), &V::Int(0))?);
    rt::gset(n::G__EVENT, rt::pattern(rt::k(K + 888), &V::Int(0))?);
    rt::gset(n::G__A_FRESHENING, rt::pattern(rt::k(K + 889), &V::Int(0))?);
    rt::gset(n::G__CHANGING, V::tuple(vec![V::tuple(vec![rt::k(K + 890 /* rate */).clone(), rt::g_checked(n::G__RATE, "_RATE")?]), V::tuple(vec![rt::k(K + 891 /* price */).clone(), rt::g_checked(n::G__A_PRICE_ASK, "_A_PRICE_ASK")?]), V::tuple(vec![rt::k(K + 892 /* post */).clone(), rt::g_checked(n::G__A_POST_HOLDER, "_A_POST_HOLDER")?]), V::tuple(vec![rt::k(K + 893 /* timetable */).clone(), rt::g_checked(n::G__SERVICE_ON_A_DAY, "_SERVICE_ON_A_DAY")?]), V::tuple(vec![rt::k(K + 893 /* timetable */).clone(), rt::g_checked(n::G__A_SERVICE_STATE, "_A_SERVICE_STATE")?]), V::tuple(vec![rt::k(K + 893 /* timetable */).clone(), rt::g_checked(n::G__TIMETABLE, "_TIMETABLE")?]), V::tuple(vec![rt::k(K + 894 /* hours */).clone(), rt::g_checked(n::G__HOURS, "_HOURS")?]), V::tuple(vec![rt::k(K + 895 /* weather */).clone(), rt::g_checked(n::G__WEATHER, "_WEATHER")?]), V::tuple(vec![rt::k(K + 253 /* news */).clone(), rt::g_checked(n::G__NEWS, "_NEWS")?]), V::tuple(vec![rt::k(K + 896 /* availability */).clone(), rt::g_checked(n::G__AVAILABILITY, "_AVAILABILITY")?]), V::tuple(vec![rt::k(K + 897 /* event */).clone(), rt::g_checked(n::G__EVENT, "_EVENT")?])]));
    rt::gset(n::G__A_HOW_IT_WORKS, rt::pattern(rt::k(K + 898), &V::Int(0))?);
    rt::gset(n::G__A_MY_OWN_PLAN, rt::pattern(rt::k(K + 899), &V::Int(0))?);
    rt::gset(n::G__A_AN_OCCASION_OF_THEIR_OWN, rt::pattern(rt::k(K + 900), &V::Int(0))?);
    rt::gset(n::G__A_SAYS_NOW, rt::pattern(rt::k(K + 901), &V::Int(0))?);
    rt::gset(n::G__A_HOW_MANY, rt::pattern(rt::k(K + 902 /* \\bhow\\s+many\\b */), &V::Int(0))?);
    rt::gset(n::G__A_COUNT, rt::pattern(rt::k(K + 903), &V::Int(0))?);
    rt::gset(n::G__A_RECORD, rt::pattern(rt::k(K + 904), &V::Int(0))?);
    rt::gset(n::G__A_DEFINITION, rt::pattern(rt::k(K + 905), &V::Int(0))?);
    rt::gset(n::G__A_WORKING, rt::pattern(rt::k(K + 906), &V::Int(0))?);
    rt::gset(n::G__A_HISTORY, rt::pattern(rt::k(K + 907), &V::Int(0))?);
    rt::gset(n::G__A_MEASURE, rt::pattern(rt::k(K + 908), &V::Int(0))?);
    rt::gset(n::G__A_MADE_OF, rt::pattern(rt::k(K + 909 /* \\bmade\\s+(?:of|from|out\\s+of)\\b */), &V::Int(0))?);
    rt::gset(n::G__A_METHOD, rt::pattern(rt::k(K + 910), &V::Int(0))?);
    rt::gset(n::G__A_WORD_MEANS, rt::pattern(rt::k(K + 911), &V::Int(0))?);
    rt::gset(n::G__SETTLED, V::tuple(vec![rt::g_checked(n::G__A_COUNT, "_A_COUNT")?, rt::g_checked(n::G__A_RECORD, "_A_RECORD")?, rt::g_checked(n::G__A_DEFINITION, "_A_DEFINITION")?, rt::g_checked(n::G__A_WORKING, "_A_WORKING")?, rt::g_checked(n::G__A_HISTORY, "_A_HISTORY")?, rt::g_checked(n::G__A_MEASURE, "_A_MEASURE")?, rt::g_checked(n::G__A_MADE_OF, "_A_MADE_OF")?, rt::g_checked(n::G__A_METHOD, "_A_METHOD")?]));
    rt::gset(n::G__SEALED_ASKS, rt::b(B::frozenset, &[rt::k(K + 912).clone()], &[])?);
    rt::gset(n::G__ASKS_WITH_A_QUESTION_WORD, rt::pattern(rt::k(K + 913), &V::Int(0))?);
    rt::gset(n::G__ASKS_MID_LINE, rt::pattern(rt::k(K + 914), &V::Int(0))?);
    rt::gset(n::G__ASKS_AFTER_A_COMMA, rt::pattern(rt::k(K + 915), &V::Int(0))?);
    rt::gset(n::G__ASKS_AFTER_A_COMMA_WORD, rt::pattern(rt::k(K + 916), &V::Int(0))?);
    rt::gset(n::G__ASKS_WITH_AN_AUXILIARY, rt::pattern(rt::k(K + 917), &V::Int(0))?);
    rt::gset(n::G__A_REPORTS_THE_ASK, rt::pattern(rt::k(K + 918), &V::Int(0))?);
    rt::gset(n::G__a_line_asks, rt::def(&SIG__a_line_asks, vec![], self::_a_line_asks));
    rt::gset(n::G__as_typed, rt::def(&SIG__as_typed, vec![], self::_as_typed));
    rt::gset(n::G__carried_on, rt::def(&SIG__carried_on, vec![], self::_carried_on));
    rt::gset(n::G__text, rt::def(&SIG__text, vec![], self::_text));
    rt::gset(n::G__BARE_LIVE_LEAD, rt::k(K + 919).clone());
    rt::gset(n::G__A_BARE_LIVE, V::tuple(vec![V::tuple(vec![rt::k(K + 253 /* news */).clone(), rt::pattern(&rt::add(&rt::g_checked(n::G__BARE_LIVE_LEAD, "_BARE_LIVE_LEAD")?, rt::k(K + 920 /* (?:the\\s+|any\\s+|got\\s+any\\s+)?(?:news|headlines?)\\b */))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 894 /* hours */).clone(), rt::pattern(&rt::add(&rt::g_checked(n::G__BARE_LIVE_LEAD, "_BARE_LIVE_LEAD")?, rt::k(K + 921))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 893 /* timetable */).clone(), rt::pattern(&rt::add(&rt::g_checked(n::G__BARE_LIVE_LEAD, "_BARE_LIVE_LEAD")?, rt::k(K + 922))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 895 /* weather */).clone(), rt::pattern(&rt::add(&rt::g_checked(n::G__BARE_LIVE_LEAD, "_BARE_LIVE_LEAD")?, rt::k(K + 923 /* (?:the\\s+|any\\s+)?(?:weather|forecast)\\b */))?, &V::Int(0))?]), V::tuple(vec![rt::k(K + 891 /* price */).clone(), rt::pattern(&rt::add(&rt::g_checked(n::G__BARE_LIVE_LEAD, "_BARE_LIVE_LEAD")?, rt::k(K + 924))?, &V::Int(0))?])]));
    rt::gset(n::G__A_REPORTS, rt::pattern(rt::k(K + 925), &V::Int(0))?);
    rt::gset(n::G__A_BARE_ASK, V::Int(4));
    rt::gset(n::G__A_BARE_LIVE_WORDS, V::Int(9));
    rt::gset(n::G__A_FOLLOW_UP_WORDS, V::Int(7));
    rt::gset(n::G__A_BARE_TAIL, rt::pattern(rt::k(K + 926), &V::Int(0))?);
    rt::gset(n::G__A_DETERMINER, rt::b(B::frozenset, &[rt::k(K + 927).clone()], &[])?);
    rt::gset(n::G_over_time, rt::def(&SIG_over_time, vec![V::Undef, V::Undef, V::None, V::Bool(false)], self::over_time));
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
    Ok(())
}
